//! Host layer: drive a real pi (or pi-rust) subprocess over its RPC mode.
//!
//! Both binaries speak the same protocol (`pi --mode rpc`): strict JSONL
//! on stdin/stdout — commands with an optional `id`, `response` records
//! correlating by that id, session events streaming without one, and
//! extension UI records. Framing splits on LF only (U+2028/U+2029 are
//! valid inside JSON strings), an optional CR is stripped, stdout is
//! protocol-only and diagnostics go to stderr.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};

/// Which binary to drive: the original pi or pi-rust. Same protocol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PiBinary {
    Pi,
    PiRust,
    Custom(String),
}

impl PiBinary {
    pub fn program(&self) -> &str {
        match self {
            PiBinary::Pi => "pi",
            PiBinary::PiRust => "pi",
            PiBinary::Custom(path) => path,
        }
    }
}

/// How to start the subprocess: working directory, session behaviour,
/// model selection — the CLI options RPC mode still honours.
#[derive(Clone, Debug, Default)]
pub struct PiRpcOptions {
    pub cwd: Option<String>,
    pub no_session: bool,
    pub session_dir: Option<String>,
    pub session: Option<String>,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub extra_args: Vec<String>,
}

impl PiRpcOptions {
    pub fn args(&self) -> Vec<String> {
        let mut args = vec!["--mode".to_string(), "rpc".to_string()];
        if self.no_session {
            args.push("--no-session".to_string());
        }
        if let Some(dir) = &self.session_dir {
            args.push("--session-dir".to_string());
            args.push(dir.clone());
        }
        if let Some(session) = &self.session {
            args.push("--session".to_string());
            args.push(session.clone());
        }
        if let Some(provider) = &self.provider {
            args.push("--provider".to_string());
            args.push(provider.clone());
        }
        if let Some(model) = &self.model {
            args.push("--model".to_string());
            args.push(model.clone());
        }
        args.extend(self.extra_args.iter().cloned());
        args
    }
}

/// One stdout record, classified by its `type`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PiRpcRecord {
    /// `{"type":"response",...}` answering a command id.
    Response { id: Option<String>, line: String },
    /// `{"type":"extension_ui_request",...}`.
    ExtensionUiRequest { id: Option<String>, line: String },
    /// A session event (agent/message/tool/queue/compaction/retry).
    Event { event_type: String, line: String },
}

/// Extract a top-level string field from a JSON object line without a
/// full parse: the first `"key":"value"` at depth 1.
pub fn json_string_field(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let mut search_from = 0;
    while let Some(at) = line[search_from..].find(&needle) {
        let at = search_from + at;
        // Depth check: braces before this key.
        let depth = line[..at].matches('{').count() as i64 - line[..at].matches('}').count() as i64;
        let rest = line[at + needle.len()..].trim_start();
        if depth == 1 {
            if let Some(rest) = rest.strip_prefix(':') {
                let rest = rest.trim_start();
                if let Some(rest) = rest.strip_prefix('"') {
                    let mut value = String::new();
                    let mut chars = rest.chars();
                    while let Some(ch) = chars.next() {
                        match ch {
                            '"' => return Some(value),
                            '\\' => match chars.next() {
                                Some('n') => value.push('\n'),
                                Some('t') => value.push('\t'),
                                Some('r') => value.push('\r'),
                                Some(other) => value.push(other),
                                None => return None,
                            },
                            other => value.push(other),
                        }
                    }
                    return None;
                }
                return None;
            }
        }
        search_from = at + needle.len();
    }
    None
}

/// Classify one stdout line. Empty lines are not records.
pub fn classify_record(line: &str) -> Option<PiRpcRecord> {
    let line = line.trim_end_matches(['\r', '\n']);
    if line.trim().is_empty() {
        return None;
    }
    let record_type = json_string_field(line, "type").unwrap_or_default();
    let id = json_string_field(line, "id");
    Some(match record_type.as_str() {
        "response" => PiRpcRecord::Response {
            id,
            line: line.to_string(),
        },
        "extension_ui_request" => PiRpcRecord::ExtensionUiRequest {
            id,
            line: line.to_string(),
        },
        _ => PiRpcRecord::Event {
            event_type: record_type,
            line: line.to_string(),
        },
    })
}

/// Build one command line: `{"id":...,"type":...,<fields>}` + LF.
/// `fields_json` is a raw JSON fragment without braces, or empty.
pub fn command_line(id: &str, command_type: &str, fields_json: &str) -> String {
    let id_json = crate::lib::builtin_extensions::json_string(id);
    let type_json = crate::lib::builtin_extensions::json_string(command_type);
    if fields_json.trim().is_empty() {
        format!("{{\"id\":{id_json},\"type\":{type_json}}}\n")
    } else {
        format!("{{\"id\":{id_json},\"type\":{type_json},{fields_json}}}\n")
    }
}

/// A running pi/pi-rust RPC subprocess.
pub struct PiRpcClient {
    child: Child,
    stdin: Arc<Mutex<ChildStdin>>,
    next_id: AtomicU64,
    records: mpsc::Receiver<PiRpcRecord>,
}

impl PiRpcClient {
    /// Spawn the binary in RPC mode and start reading stdout records.
    pub fn spawn(binary: &PiBinary, options: &PiRpcOptions) -> std::io::Result<Self> {
        let mut command = Command::new(binary.program());
        command
            .args(options.args())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(cwd) = &options.cwd {
            command.current_dir(cwd);
        }
        let mut child = command.spawn()?;
        let stdin = child.stdin.take().expect("stdin piped");
        let stdout = child.stdout.take().expect("stdout piped");
        let (sender, records) = mpsc::channel();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                if let Some(record) = classify_record(&line) {
                    if sender.send(record).is_err() {
                        break;
                    }
                }
            }
        });
        Ok(Self {
            child,
            stdin: Arc::new(Mutex::new(stdin)),
            next_id: AtomicU64::new(1),
            records,
        })
    }

    /// Send one command; answers its correlation id.
    pub fn send_command(
        &self,
        command_type: &str,
        fields_json: &str,
    ) -> std::io::Result<String> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst).to_string();
        let line = command_line(&id, command_type, fields_json);
        let mut stdin = self.stdin.lock().expect("stdin lock");
        stdin.write_all(line.as_bytes())?;
        stdin.flush()?;
        Ok(id)
    }

    /// Send one raw JSONL record (extension_ui_response has no command id).
    pub fn send_raw(&self, line: &str) -> std::io::Result<()> {
        let mut stdin = self.stdin.lock().unwrap();
        use std::io::Write;
        stdin.write_all(line.as_bytes())?;
        stdin.write_all(b"\n")?;
        stdin.flush()
    }

    /// The next stdout record if one is already queued.
    pub fn try_next_record(&self) -> Option<PiRpcRecord> {
        self.records.try_recv().ok()
    }

    /// The next stdout record, blocking.
    pub fn next_record(&self) -> Option<PiRpcRecord> {
        self.records.recv().ok()
    }

    /// Send a command and wait for its response, collecting events seen
    /// on the way. The response line is returned raw.
    pub fn call(
        &self,
        command_type: &str,
        fields_json: &str,
    ) -> std::io::Result<(String, Vec<PiRpcRecord>)> {
        let id = self.send_command(command_type, fields_json)?;
        let mut events = Vec::new();
        while let Some(record) = self.next_record() {
            match &record {
                PiRpcRecord::Response {
                    id: Some(response_id),
                    line,
                } if *response_id == id => return Ok((line.clone(), events)),
                _ => events.push(record),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "pi rpc subprocess closed stdout",
        ))
    }

    /// Whether the subprocess is still running.
    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Kill the subprocess.
    pub fn shutdown(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for PiRpcClient {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod pi_rpc_client_tests {
    use super::*;

    #[test]
    fn options_build_rpc_args() {
        let options = PiRpcOptions {
            no_session: true,
            model: Some("agentline/muse-spark-1.3".to_string()),
            ..Default::default()
        };
        assert_eq!(
            options.args(),
            vec!["--mode", "rpc", "--no-session", "--model", "agentline/muse-spark-1.3"]
        );
        assert_eq!(PiBinary::Pi.program(), "pi");
        assert_eq!(PiBinary::PiRust.program(), "pi");
    }

    #[test]
    fn records_classify_by_type() {
        assert_eq!(
            classify_record("{\"id\":\"1\",\"type\":\"response\",\"success\":true}"),
            Some(PiRpcRecord::Response {
                id: Some("1".to_string()),
                line: "{\"id\":\"1\",\"type\":\"response\",\"success\":true}".to_string(),
            })
        );
        assert!(matches!(
            classify_record("{\"type\":\"agent_settled\"}\r"),
            Some(PiRpcRecord::Event { event_type, .. }) if event_type == "agent_settled"
        ));
        assert_eq!(classify_record("  "), None);
        // A nested type does not shadow the top-level one.
        assert_eq!(
            json_string_field("{\"data\":{\"type\":\"x\"},\"type\":\"response\"}", "type"),
            Some("response".to_string())
        );
    }

    #[test]
    fn command_lines_are_jsonl() {
        assert_eq!(
            command_line("1", "get_state", ""),
            "{\"id\":\"1\",\"type\":\"get_state\"}\n"
        );
        assert_eq!(
            command_line("2", "prompt", "\"message\":\"hi\""),
            "{\"id\":\"2\",\"type\":\"prompt\",\"message\":\"hi\"}\n"
        );
    }

    #[test]
    #[ignore = "spawns the real pi binary"]
    fn live_pi_get_state() {
        let options = PiRpcOptions {
            no_session: true,
            cwd: Some("/tmp".to_string()),
            ..Default::default()
        };
        let mut client = PiRpcClient::spawn(&PiBinary::Pi, &options).unwrap();
        let (response, _events) = client.call("get_state", "").unwrap();
        assert!(response.contains("success"), "{response}");
        assert!(response.contains("sessionId"));
        client.shutdown();
    }

    #[test]
    #[ignore = "spawns pi against tools/mock_model.py"]
    fn live_pi_mock_prompt_tool_round() {
        let agent_dir = std::env::temp_dir().join(format!("pi-cpui-mock-agent-{}", std::process::id()));
        std::fs::create_dir_all(&agent_dir).unwrap();
        let models = concat!(
            "{\"providers\":{\"mock\":{\"baseUrl\":\"http://127.0.0.1:18932/v1\",",
            "\"api\":\"openai-completions\",\"apiKey\":\"mock\",\"models\":[{\"id\":\"mock-1\",",
            "\"name\":\"Mock 1\",\"reasoning\":false,\"input\":[\"text\"],\"contextWindow\":128000,",
            "\"maxTokens\":4096,\"cost\":{\"input\":0,\"output\":0,\"cacheRead\":0,\"cacheWrite\":0}}]}}}"
        );
        std::fs::write(agent_dir.join("models.json"), models).unwrap();
        let mut mock = std::process::Command::new("python3")
            .args(["tools/mock_model.py", "18932"])
            .spawn()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(700));
        let options = PiRpcOptions {
            no_session: true,
            cwd: Some("/tmp".to_string()),
            provider: Some("mock".to_string()),
            model: Some("mock-1".to_string()),
            extra_args: vec!["--agent-dir".to_string(), agent_dir.to_string_lossy().into_owned()],
            ..Default::default()
        };
        let mut client = PiRpcClient::spawn(&PiBinary::Pi, &options).unwrap();
        client.send_command("prompt", "\"message\":\"run the tool\"").unwrap();
        let mut saw_tool = false;
        let mut saw_text = false;
        let mut conversation = crate::lib::pi_rpc_events::ConversationState::default();
        loop {
            let record = client.next_record().expect("record");
            conversation.apply(&record);
            if let PiRpcRecord::Event { event_type, line } = &record {
                if event_type == "tool_execution_end" && line.contains("mock-tool-ran") {
                    saw_tool = true;
                }
                if line.contains("mock reply done") {
                    saw_text = true;
                }
                if event_type == "agent_settled" {
                    break;
                }
            }
        }
        assert!(saw_tool && saw_text);
        assert!(conversation.settled);
        assert_eq!(conversation.rows.len(), 3);
        client.shutdown();
        let _ = mock.kill();
        let _ = std::fs::remove_dir_all(&agent_dir);
    }
}
