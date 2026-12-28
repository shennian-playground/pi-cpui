//! Map pi RPC session events into the conversation view state.
//!
//! The event stream (`--mode rpc` stdout) is the same one pi-web renders:
//! `agent_start`/`turn_start`, `message_start`/`message_update`/
//! `message_end` carrying the message, `tool_execution_start`/`update`/
//! `end`, `turn_end`, `agent_end`, `agent_settled`. This reducer folds
//! them into rows the UI draws: user bubbles, assistant text (streamed),
//! tool cards with running/done state and output.

use crate::lib::codemode_settings::SettingsValue;
use crate::lib::global_settings_file::parse_json_value;
use crate::lib::pi_rpc_client::PiRpcRecord;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConversationRow {
    User { text: String, timestamp_ms: u64 },
    Assistant { text: String, model: String, streaming: bool, output_tokens: u64, input_tokens: u64, cache_read: u64, timestamp_ms: u64, thinking: String },
    Tool {
        image: String,
        model: String,
        tool_call_id: String,
        name: String,
        detail: String,
        output: String,
        running: bool,
        is_error: bool,
        duration_ms: u64,
        started_ms: u64,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConversationState {
    pub rows: Vec<ConversationRow>,
    pub agent_running: bool,
    pub settled: bool,
}

fn field<'a>(value: &'a SettingsValue, key: &str) -> Option<&'a SettingsValue> {
    match value {
        SettingsValue::Object(map) => map.get(key),
        _ => None,
    }
}

fn text_of(value: Option<&SettingsValue>) -> String {
    match value {
        Some(SettingsValue::String(text)) => text.clone(),
        _ => String::new(),
    }
}

/// The visible text of a message's content blocks.
fn message_text(message: &SettingsValue) -> String {
    match field(message, "content") {
        Some(SettingsValue::String(text)) => text.clone(),
        Some(SettingsValue::Array(blocks)) => blocks
            .iter()
            .filter(|block| text_of(field(block, "type")) == "text")
            .map(|block| text_of(field(block, "text")))
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

/// Thinking blocks of a message, joined.
fn thinking_text(message: &SettingsValue) -> String {
    match field(message, "content") {
        Some(SettingsValue::Array(blocks)) => blocks
            .iter()
            .filter(|block| text_of(field(block, "type")) == "thinking")
            .map(|block| text_of(field(block, "thinking")))
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

/// A tool card's one-line detail: the command/path argument when present.
fn tool_detail(args: Option<&SettingsValue>) -> String {
    for key in ["command", "path", "file_path", "pattern", "query"] {
        let value = text_of(args.and_then(|args| field(args, key)));
        if !value.is_empty() {
            return value.replace(['\n', '\r', '|'], " ");
        }
    }
    String::new()
}

impl ConversationState {
    /// Fold one RPC record into the state. Responses and extension UI
    /// requests are not conversation rows.
    pub fn apply(&mut self, record: &PiRpcRecord) {
        let PiRpcRecord::Event { event_type, line } = record else {
            return;
        };
        let Ok(event) = parse_json_value(line) else {
            return;
        };
        match event_type.as_str() {
            "agent_start" => {
                self.agent_running = true;
                self.settled = false;
            }
            "compaction_start" => {
                self.rows.push(ConversationRow::Assistant { text: "（压缩上下文中…）".to_string(), model: String::new(), streaming: true, output_tokens: 0, input_tokens: 0, cache_read: 0, timestamp_ms: 0, thinking: String::new() });
            }
            "compaction_end" => {
                if let Some(ConversationRow::Assistant { text, streaming, .. }) = self.rows.last_mut() {
                    if *streaming && text.starts_with("（压缩") {
                        *text = "（上下文已压缩）".to_string();
                        *streaming = false;
                    }
                }
            }
            "agent_settled" => {
                self.agent_running = false;
                self.settled = true;
            }
            "message_end" => {
                let Some(message) = field(&event, "message") else {
                    return;
                };
                match text_of(field(message, "role")).as_str() {
                    "user" => {
                        let text = message_text(message);
                        if !text.is_empty() {
                            self.rows.push(ConversationRow::User { text, timestamp_ms: timestamp_ms(message) });
                        }
                    }
                    "assistant" => {
                        let text = message_text(message);
                        if let Some(ConversationRow::Assistant {
                            text: current,
                            streaming,
                            output_tokens,
                            input_tokens,
                            cache_read,
                            timestamp_ms,
                            thinking, ..
                        }) = self.rows.last_mut()
                        {
                            if *streaming {
                                *current = text;
                                *streaming = false;
                                *output_tokens = usage_output(message);
                                *input_tokens = usage_field(message, "input");
                                *cache_read = usage_field(message, "cacheRead");
                                *timestamp_ms = timestamp_ms_of(message);
                                *thinking = thinking_text(message);
                                return;
                            }
                        }
                        if !text.is_empty() {
                            self.rows.push(ConversationRow::Assistant { model: String::new(),
                                text,
                                streaming: false,
                                output_tokens: usage_output(message), input_tokens: usage_field(message, "input"), cache_read: usage_field(message, "cacheRead"), timestamp_ms: timestamp_ms(message), thinking: thinking_text(message),
                            });
                        }
                    }
                    _ => {}
                }
            }
            "message_update" => {
                let Some(message) = field(&event, "message") else {
                    return;
                };
                if text_of(field(message, "role")) != "assistant" {
                    return;
                }
                let text = message_text(message);
                match self.rows.last_mut() {
                    Some(ConversationRow::Assistant {
                        text: current,
                        streaming,
                        ..
                    }) if *streaming => {
                        *current = text;
                    }
                    _ => self.rows.push(ConversationRow::Assistant { model: String::new(),
                        text,
                        streaming: true,
                        output_tokens: 0,
                        input_tokens: 0,
                        cache_read: 0,
                        timestamp_ms: 0,
                        thinking: thinking_text(message),
                    }),
                }
            }
            "tool_execution_start" => {
                self.rows.push(ConversationRow::Tool { image: String::new(), model: String::new(),
                    tool_call_id: text_of(field(&event, "toolCallId")),
                    name: text_of(field(&event, "toolName")),
                    detail: tool_detail(field(&event, "args")),
                    output: edit_diff(field(&event, "args")),
                    running: true,
                    is_error: false,
                    duration_ms: 0,
                    started_ms: now_ms(),
                });
            }
            "tool_execution_update" | "tool_execution_end" => {
                let id = text_of(field(&event, "toolCallId"));
                let result = if event_type == "tool_execution_end" {
                    field(&event, "result")
                } else {
                    field(&event, "partialResult")
                };
                let output = result.map(message_text).unwrap_or_default();
                let is_error = matches!(
                    result.and_then(|result| field(result, "isError")),
                    Some(SettingsValue::Bool(true))
                ) || matches!(field(&event, "isError"), Some(SettingsValue::Bool(true)));
                for row in self.rows.iter_mut().rev() {
                    if let ConversationRow::Tool {
                        tool_call_id,
                        output: current,
                        running,
                        is_error: row_error,
                        duration_ms,
                        started_ms,
                        ..
                    } = row
                    {
                        if *tool_call_id == id {
                            if !output.is_empty() {
                                *current = output;
                            }
                            if event_type == "tool_execution_end" {
                                *running = false;
                                *row_error = is_error;
                                if *started_ms > 0 {
                                    *duration_ms = now_ms().saturating_sub(*started_ms);
                                }
                            }
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod pi_rpc_events_tests {
    use super::*;
    use crate::lib::pi_rpc_client::classify_record;

    fn apply(state: &mut ConversationState, line: &str) {
        state.apply(&classify_record(line).unwrap());
    }

    #[test]
    fn mock_round_folds_into_rows() {
        let mut state = ConversationState::default();
        apply(&mut state, "{\"type\":\"agent_start\"}");
        apply(&mut state, "{\"type\":\"message_end\",\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"run the tool\"}]}}");
        apply(&mut state, "{\"type\":\"tool_execution_start\",\"toolCallId\":\"call-1\",\"toolName\":\"bash\",\"args\":{\"command\":\"echo mock-tool-ran\"}}");
        apply(&mut state, "{\"type\":\"tool_execution_end\",\"toolCallId\":\"call-1\",\"toolName\":\"bash\",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"mock-tool-ran\\n\"}]}}");
        apply(&mut state, "{\"type\":\"message_update\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"mock \"}]}}");
        apply(&mut state, "{\"type\":\"message_end\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"mock reply done\"}]}}");
        apply(&mut state, "{\"type\":\"agent_settled\",\"aborted\":false}");
        assert!(state.settled && !state.agent_running);
        assert_eq!(state.rows.len(), 3);
        assert_eq!(state.rows[0], ConversationRow::User { text: "run the tool".into(), timestamp_ms: 0 });
        assert!(matches!(&state.rows[1], ConversationRow::Tool { name, detail, output, running: false, .. } if name == "bash" && detail == "echo mock-tool-ran" && output.contains("mock-tool-ran")));
        assert_eq!(
            state.rows[2],
            ConversationRow::Assistant { text: "mock reply done".into(), model: String::new(), streaming: false, output_tokens: 0, input_tokens: 0, cache_read: 0, timestamp_ms: 0, thinking: String::new() }
        );
    }
}

/// Fold a `get_messages` response line into rows (history backfill after
/// `switch_session`): user/assistant text and tool calls in order.
pub fn rows_from_get_messages(line: &str) -> Vec<ConversationRow> {
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else {
        return Vec::new();
    };
    let messages = match field(&root, "data").and_then(|data| field(data, "messages")) {
        Some(SettingsValue::Array(messages)) => messages,
        _ => return Vec::new(),
    };
    rows_from_messages(messages)
}

/// Display history straight from the session file: switch_session RPC
/// takes seconds (MCP init), the file is already on disk.
pub fn rows_from_session_file_tail(path: &str, tail: usize) -> (Vec<ConversationRow>, bool) {
    // True tail read: seek from EOF in chunks until enough message
    // lines are covered; never read the whole file for a page.
    let text = {
        use std::io::{Read, Seek, SeekFrom};
        let Ok(mut file) = std::fs::File::open(path) else { return (Vec::new(), false) };
        let len = file.metadata().map(|m| m.len()).unwrap_or(0);
        let mut chunk: u64 = 1 << 20;
        loop {
            let start = len.saturating_sub(chunk);
            if file.seek(SeekFrom::Start(start)).is_err() { return (Vec::new(), false); }
            let mut buf = Vec::new();
            if file.read_to_end(&mut buf).is_err() { return (Vec::new(), false); }
            let text = String::from_utf8_lossy(&buf).into_owned();
            let msg_lines = text.matches("\"type\":\"message\"").count()
                + text.matches("\"type\": \"message\"").count();
            if start == 0 || msg_lines > tail + 8 { break text; }
            chunk = chunk.saturating_mul(4);
        }
    };
    let mut messages = Vec::new();
    for line in text.lines() {
        let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
        if text_of(field(&root, "type")) == "message" {
            if let Some(message) = field(&root, "message") { messages.push(message.clone()); }
        }
    }
    let has_more = messages.len() > tail;
    if has_more { messages.drain(..messages.len() - tail); }
    (rows_from_messages(&messages), has_more)
}

pub fn rows_from_session_file(path: &str) -> Vec<ConversationRow> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let mut messages = Vec::new();
    for line in text.lines() {
        let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
        if text_of(field(&root, "type")) == "message" {
            if let Some(message) = field(&root, "message") {
                messages.push(message.clone());
            }
        }
    }
    rows_from_messages(&messages)
}

fn rows_from_messages(messages: &[SettingsValue]) -> Vec<ConversationRow> {
    let mut rows = Vec::new();
    for message in messages {
        match text_of(field(message, "role")).as_str() {
            "user" => {
                let text = message_text(message);
                if !text.is_empty() {
                    rows.push(ConversationRow::User { text, timestamp_ms: timestamp_ms(message) });
                }
            }
            "assistant" => {
                let text = message_text(message);
                if !text.is_empty() {
                    rows.push(ConversationRow::Assistant { text, model: text_of(field(message, "model")), streaming: false, output_tokens: usage_output(message), input_tokens: usage_field(message, "input"), cache_read: usage_field(message, "cacheRead"), timestamp_ms: timestamp_ms(message), thinking: thinking_text(message) });
                }
                if let Some(SettingsValue::Array(blocks)) = field(message, "content") {
                    for block in blocks {
                        if text_of(field(block, "type")) == "toolCall" {
                            let args = field(block, "arguments");
                            rows.push(ConversationRow::Tool { image: String::new(), model: text_of(field(message, "model")),
                                tool_call_id: text_of(field(block, "id")),
                                name: text_of(field(block, "name")),
                                detail: tool_detail(args),
                                output: String::new(),
                                running: false,
                                is_error: false,
                                duration_ms: 0,
                                started_ms: timestamp_ms(message),
                            });
                        }
                    }
                }
            }
            "toolResult" => {
                let id = text_of(field(message, "toolCallId"));
                if let Some(ConversationRow::Tool { output, is_error, duration_ms, started_ms, image, .. }) = rows
                    .iter_mut()
                    .rev()
                    .find(|row| matches!(row, ConversationRow::Tool { tool_call_id, .. } if *tool_call_id == id))
                {
                    *output = message_text(message);
                    if let Some(SettingsValue::Array(blocks)) = field(message, "content") {
                        for block in blocks {
                            if text_of(field(block, "type")) == "image" {
                                *image = text_of(field(block, "data"));
                            }
                        }
                    }
                    *is_error = matches!(field(message, "isError"), Some(SettingsValue::Bool(true)));
                    let end = timestamp_ms(message);
                    if *started_ms > 0 && end > *started_ms {
                        *duration_ms = end - *started_ms;
                    }
                }
            }
            _ => {}
        }
    }
    rows
}

#[cfg(test)]
mod history_tests {
    use super::*;

    #[test]
    fn backfills_history_rows() {
        let line = r#"{"id":"9","type":"response","command":"get_messages","success":true,"data":{"messages":[{"role":"user","content":"hi"},{"role":"assistant","content":[{"type":"text","text":"yo"},{"type":"toolCall","id":"c1","name":"bash","arguments":{"command":"ls"}}]},{"role":"toolResult","toolCallId":"c1","content":[{"type":"text","text":"file.txt"}],"isError":false}]}}"#;
        let rows = rows_from_get_messages(line);
        assert_eq!(rows.len(), 3);
        assert!(matches!(&rows[2], ConversationRow::Tool { output, .. } if output == "file.txt"));
    }
}

/// `provider/model` from a `get_state` response.
pub fn model_label_from_state(line: &str) -> Option<String> {
    let root = crate::lib::global_settings_file::parse_json_value(line).ok()?;
    let model = field(&root, "data").and_then(|data| field(data, "model"))?;
    let id = text_of(field(model, "id"));
    let name = text_of(field(model, "name"));
    if id.is_empty() {
        None
    } else if !name.is_empty() {
        Some(name)
    } else {
        Some(id)
    }
}

/// (percent, context_window, input, output, cache_read) from stats.
pub fn stats_from_response(line: &str) -> Option<(f64, u64, u64, u64, u64, f64)> {
    let root = crate::lib::global_settings_file::parse_json_value(line).ok()?;
    let data = field(&root, "data")?;
    let usage = field(data, "contextUsage");
    let tokens = field(data, "tokens");
    let num = |value: Option<&SettingsValue>| match value {
        Some(SettingsValue::Number(n)) => *n,
        _ => 0.0,
    };
    Some((
        num(usage.and_then(|u| field(u, "percent"))),
        num(usage.and_then(|u| field(u, "contextWindow"))) as u64,
        num(tokens.and_then(|t| field(t, "input"))) as u64,
        num(tokens.and_then(|t| field(t, "output"))) as u64,
        num(tokens.and_then(|t| field(t, "cacheRead"))) as u64,
        num(field(data, "cost")),
    ))
}

/// One extension UI request waiting for an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionUiRequest {
    pub id: String,
    pub method: String,
    pub title: String,
    pub options: Vec<String>,
}

pub fn parse_extension_ui(line: &str) -> Option<ExtensionUiRequest> {
    let root = crate::lib::global_settings_file::parse_json_value(line).ok()?;
    let options = match field(&root, "options") {
        Some(SettingsValue::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                SettingsValue::String(text) => Some(text.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    Some(ExtensionUiRequest {
        id: text_of(field(&root, "id")),
        method: text_of(field(&root, "method")),
        title: text_of(field(&root, "title")),
        options,
    })
}

/// (provider, id) pairs from `get_available_models`.
pub fn models_from_response(line: &str) -> Vec<(String, String)> {
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else {
        return Vec::new();
    };
    match field(&root, "data").and_then(|data| field(data, "models")) {
        Some(SettingsValue::Array(models)) => models
            .iter()
            .map(|model| (text_of(field(model, "provider")), text_of(field(model, "id"))))
            .filter(|(_, id)| !id.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

/// thinkingLevel from `get_state`.
pub fn thinking_from_state(line: &str) -> Option<String> {
    let root = crate::lib::global_settings_file::parse_json_value(line).ok()?;
    let level = text_of(field(&root, "data").and_then(|data| field(data, "thinkingLevel")));
    if level.is_empty() { None } else { Some(level) }
}

fn usage_output(message: &SettingsValue) -> u64 {
    usage_field(message, "output")
}

fn usage_field(message: &SettingsValue, key: &str) -> u64 {
    match field(message, "usage").and_then(|usage| field(usage, key)) {
        Some(SettingsValue::Number(n)) => *n as u64,
        _ => 0,
    }
}

fn timestamp_ms(message: &SettingsValue) -> u64 {
    timestamp_ms_of(message)
}

fn timestamp_ms_of(message: &SettingsValue) -> u64 {
    match field(message, "timestamp") {
        Some(SettingsValue::Number(n)) => *n as u64,
        _ => 0,
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// pi-web tool-card duration label: 7.8s / 5m 11s.
pub fn format_duration_ms(duration_ms: u64) -> String {
    if duration_ms == 0 {
        return String::new();
    }
    let seconds = duration_ms as f64 / 1000.0;
    if seconds < 60.0 {
        format!("{seconds:.1}s")
    } else {
        format!("{}m {}s", seconds as u64 / 60, seconds as u64 % 60)
    }
}

/// Command names from a get_commands response: data.commands[].name.
pub fn commands_from_response(line: &str) -> Vec<String> {
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else {
        return Vec::new();
    };
    let Some(data) = field(&root, "data") else {
        return Vec::new();
    };
    let Some(crate::lib::codemode_settings::SettingsValue::Array(commands)) =
        field(data, "commands")
    else {
        return Vec::new();
    };
    commands
        .iter()
        .map(|command| text_of(field(command, "name"))).filter(|name| !name.is_empty())
        .map(|name| format!("/{name}"))
        .collect()
}

/// Edit/write args as a +/- diff preview for the tool card.
fn edit_diff(args: Option<&SettingsValue>) -> String {
    let old = text_of(args.and_then(|args| field(args, "oldText")));
    let new = text_of(args.and_then(|args| field(args, "newText")));
    if old.is_empty() && new.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for line in old.lines() {
        out.push_str("- ");
        out.push_str(line);
        out.push('\n');
    }
    for line in new.lines() {
        out.push_str("+ ");
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// System prompt sections from a session transcript: Pi 0.86 records
/// them as system messages with named sections; latest value wins,
/// ordered as the prompt assembles them.
pub fn system_sections_from_session_file(path: &str) -> Vec<(String, String)> {
    use std::sync::Mutex;
    static CACHE: Mutex<Option<(String, std::time::SystemTime, Vec<(String, String)>)>> = Mutex::new(None);
    let mtime = std::fs::metadata(path).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
    if let Ok(guard) = CACHE.lock() {
        if let Some((p, t, v)) = &*guard {
            if p == path && *t == mtime { return v.clone(); }
        }
    }
    let value = system_sections_uncached(path);
    if let Ok(mut guard) = CACHE.lock() { *guard = Some((path.to_string(), mtime, value.clone())); }
    value
}

fn system_sections_uncached(path: &str) -> Vec<(String, String)> {
    const ORDER: [&str; 12] = [
        "preamble", "tools", "rules", "docs", "project_context", "skills",
        "model", "cwd", "codemode", "mcp_servers", "append", "custom",
    ];
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let mut found: std::collections::HashMap<String, String> = Default::default();
    for line in text.lines() {
        if !line.contains("\"role\":\"system\"") { continue; }
        let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
        let Some(message) = field(&root, "message") else { continue };
        if let Some(SettingsValue::Object(sections)) = field(message, "sections") {
            for (key, value) in sections {
                if let SettingsValue::String(text) = value {
                    if !text.is_empty() { found.insert(key.clone(), text.clone()); }
                }
            }
        }
    }
    let mut out: Vec<(String, String)> = ORDER.iter()
        .filter_map(|k| found.remove(*k).map(|v| (k.to_string(), v))).collect();
    let mut rest: Vec<_> = found.into_iter().collect();
    rest.sort();
    out.extend(rest);
    out
}

/// Branch navigator rows from a session transcript: user-message
/// entries in tree order (depth, preview, on-active-path). Linear
/// chains compress to their branching/leaf user entry, mirroring
/// BranchNavigator compressChain.
pub fn branch_rows_from_session_file(path: &str) -> Vec<(usize, String, bool)> {
    use std::sync::Mutex;
    static CACHE: Mutex<Option<(String, std::time::SystemTime, Vec<(usize, String, bool)>)>> = Mutex::new(None);
    let mtime = std::fs::metadata(path).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
    if let Ok(guard) = CACHE.lock() {
        if let Some((p, t, v)) = &*guard {
            if p == path && *t == mtime { return v.clone(); }
        }
    }
    let value = branch_rows_uncached(path);
    if let Ok(mut guard) = CACHE.lock() { *guard = Some((path.to_string(), mtime, value.clone())); }
    value
}

fn branch_rows_uncached(path: &str) -> Vec<(usize, String, bool)> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    // (id, parent, preview) for user entries; all ids for structure.
    let mut parent_of: std::collections::HashMap<String, Option<String>> = Default::default();
    let mut children: std::collections::HashMap<String, Vec<String>> = Default::default();
    let mut preview: std::collections::HashMap<String, String> = Default::default();
    let mut roots: Vec<String> = Vec::new();
    let mut last_id = String::new();
    for line in text.lines() {
        let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
        let id = text_of(field(&root, "id"));
        if id.is_empty() { continue; }
        let parent = match field(&root, "parentId") {
            Some(SettingsValue::String(p)) if !p.is_empty() => Some(p.clone()),
            _ => None,
        };
        match &parent {
            Some(p) => children.entry(p.clone()).or_default().push(id.clone()),
            None => roots.push(id.clone()),
        }
        parent_of.insert(id.clone(), parent);
        last_id = id.clone();
        if let Some(message) = field(&root, "message") {
            if text_of(field(message, "role")) == "user" {
                let t = message_text(message);
                let first = t.lines().next().unwrap_or("").trim().to_string();
                if !first.is_empty() { preview.insert(id, first); }
            }
        }
    }
    // Active path: last entry up to root.
    let mut active: std::collections::HashSet<String> = Default::default();
    let mut cur = Some(last_id);
    while let Some(id) = cur {
        if !active.insert(id.clone()) { break; }
        cur = parent_of.get(&id).cloned().flatten();
    }
    // DFS; emit user entries that branch, are leaves, or start a chain.
    let mut out = Vec::new();
    let mut stack: Vec<(String, usize)> = roots.iter().rev().map(|r| (r.clone(), 0)).collect();
    let mut guard = 0usize;
    while let Some((id, depth)) = stack.pop() {
        guard += 1;
        if guard > 200_000 { break; }
        let kids = children.get(&id).cloned().unwrap_or_default();
        if let Some(text) = preview.get(&id) {
            let branching = kids.len() != 1;
            if branching || active.contains(&id) && kids.is_empty() {
                out.push((depth, text.clone(), active.contains(&id)));
            } else if kids.len() == 1 {
                // compress: only show first user entry of a chain segment
                let parent_is_user = parent_of.get(&id).cloned().flatten()
                    .map(|p| preview.contains_key(&p)).unwrap_or(false);
                if !parent_is_user {
                    out.push((depth, text.clone(), active.contains(&id)));
                }
            }
        }
        let child_depth = if kids.len() > 1 { depth + 1 } else { depth };
        for kid in kids.iter().rev() {
            stack.push((kid.clone(), child_depth));
        }
    }
    out
}

/// pi-web lib/session-stats.ts computeSessionStats: aggregate usage over
/// ALL session-file entries (assistant/toolResult messages plus
/// compaction/branch_summary/usage entries), mtime-cached. Returns
/// (input, output, cacheRead, cost).
pub fn file_stats(path: &str) -> Option<(u64, u64, u64, f64)> {
    use std::sync::Mutex;
    static CACHE: Mutex<Option<(String, std::time::SystemTime, (u64, u64, u64, f64))>> = Mutex::new(None);
    let mtime = std::fs::metadata(path).ok()?.modified().ok()?;
    if let Ok(guard) = CACHE.lock() {
        if let Some((p, t, v)) = &*guard {
            if p == path && *t == mtime { return Some(*v); }
        }
    }
    let text = std::fs::read_to_string(path).ok()?;
    let (mut input, mut output, mut cache, mut cost) = (0u64, 0u64, 0u64, 0f64);
    for line in text.lines() {
        if !line.contains("\"usage\"") { continue; }
        let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
        let ty = match field(&root, "type") { Some(SettingsValue::String(s)) => s.as_str(), _ => "" };
        let usage = if matches!(ty, "compaction" | "branch_summary" | "usage") {
            field(&root, "usage")
        } else if ty == "message" {
            field(&root, "message").and_then(|m| {
                let role = match field(m, "role") { Some(SettingsValue::String(s)) => s.as_str(), _ => "" };
                if role == "assistant" || role == "toolResult" { field(m, "usage") } else { None }
            })
        } else { None };
        if let Some(u) = usage {
            let num = |k: &str| match field(u, k) { Some(SettingsValue::Number(n)) => *n, _ => 0.0 };
            input += num("input") as u64;
            output += num("output") as u64;
            cache += num("cacheRead") as u64;
            if let Some(c) = field(u, "cost") {
                if let Some(SettingsValue::Number(n)) = field(c, "total") { cost += *n; }
            }
        }
    }
    let v = (input, output, cache, cost);
    if let Ok(mut guard) = CACHE.lock() { *guard = Some((path.to_string(), mtime, v)); }
    Some(v)
}
