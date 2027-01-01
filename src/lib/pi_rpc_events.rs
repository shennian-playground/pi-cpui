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
    User { text: String, timestamp_ms: u64, image: String, entry_id: String },
    Assistant { duration_ms: u64, text: String, model: String, streaming: bool, output_tokens: u64, input_tokens: u64, cache_read: u64, timestamp_ms: u64, thinking: String, stop_reason: String, error_message: String, entry_id: String },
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
        /// apply_patch: patch document text and the files it wrote.
        patch_text: String,
        written_files: Vec<String>,
        /// Usage of the owning assistant message, on its last tool row
        /// (web: stats line under the whole message).
        input_tokens: u64,
        output_tokens: u64,
        cache_read: u64,
        args_text: String,
        diff_text: String,
        body_text: String,
        entry_id: String,
    },
    Compaction { summary: String, tokens_before: u64, timestamp_ms: u64, cost_text: String, entry_id: String },
    Custom { custom_type: String, text: String, timestamp_ms: u64, details_text: String, entry_id: String },
}

/// `auto_retry_start` info (useAgentSession retryInfo): attempt/maxAttempts
/// and the provider error that triggered the retry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetryInfo {
    pub attempt: u64,
    pub max_attempts: u64,
    pub error_message: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConversationState {
    pub rows: Vec<ConversationRow>,
    pub agent_running: bool,
    pub settled: bool,
    pub retry_info: Option<RetryInfo>,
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
fn tool_detail(name: &str, args: Option<&SettingsValue>) -> String {
    // lib/tool-fields.ts toolInputPreview order.
    let get = |key: &str| text_of(args.and_then(|a| field(a, key)));
    let clean = |v: String| v.replace(['\n', '\r', '|'], " ");
    if name == "grep" || name == "find" {
        let pattern = get("pattern");
        if !pattern.is_empty() { return clean(pattern); }
    }
    for key in ["command", "path", "file_path"] {
        // argv-style command joins with spaces.
        if key == "command" {
            if let Some(SettingsValue::Array(items)) = args.and_then(|a| field(a, key)) {
                let joined: Vec<String> = items.iter().map(|i| text_of(Some(i))).collect();
                if !joined.is_empty() { return clean(joined.join(" ")); }
            }
        }
        let value = get(key);
        if !value.is_empty() {
            let value = if key != "command" && ["read", "edit", "write", "ls"].contains(&name) {
                shorten_home(&value)
            } else { value };
            return clean(value);
        }
    }
    for key in ["pattern", "query"] {
        let value = get(key);
        if !value.is_empty() { return clean(value); }
    }
    if let Some(SettingsValue::Object(map)) = args {
        for value in map.values() {
            let text = text_of(Some(value));
            if !text.is_empty() { return clean(text); }
        }
    }
    String::new()
}

fn shorten_home(path: &str) -> String {
    if let Ok(home) = std::env::var("HOME") {
        if let Some(rest) = path.strip_prefix(&home) {
            return format!("~{rest}");
        }
    }
    path.to_string()
}

/// Apply-patch input text from a tool call's arguments (`input.input` or a
/// string argument) — getApplyPatchInputText.
fn apply_patch_input_text(args: Option<&SettingsValue>) -> String {
    match args {
        Some(SettingsValue::String(text)) => text.clone(),
        Some(args) => text_of(field(args, "input")),
        None => String::new(),
    }
}

/// Fallback paths from a V4A patch document: parseApplyPatchInput ->
/// SplitDiffFile::newPath (deletes have none).
fn apply_patch_input_paths(patch_text: &str) -> Vec<String> {
    match crate::lib::apply_patch::parse_apply_patch_input(patch_text) {
        Some(files) => files.into_iter().filter_map(|file| file.new_path).collect(),
        None => Vec::new(),
    }
}

/// Collect the delete paths from details.preview.files and the patch text
/// (collectApplyPatchDeletePaths), as a set.
fn apply_patch_deleted_paths(patch_text: &str, details: Option<&SettingsValue>) -> Vec<String> {
    let mut deleted: Vec<String> = Vec::new();
    if let Some(details) = details {
        if let Some(SettingsValue::Array(files)) = field(details, "preview")
            .and_then(|preview| field(preview, "files"))
        {
            for entry in files {
                if text_of(field(entry, "operation")) == "delete" {
                    let path = text_of(field(entry, "filePath"));
                    if !path.is_empty() && !deleted.contains(&path) {
                        deleted.push(path);
                    }
                }
            }
        }
    }
    for line in patch_text.lines() {
        if let Some(rest) = line.strip_prefix("*** Delete File: ") {
            let path = rest.trim();
            if !path.is_empty() && !deleted.contains(&path.to_string()) {
                deleted.push(path.to_string());
            }
        }
    }
    deleted
}

/// The paths an apply_patch result wrote (readApplyPatchPaths): prefer
/// details.result.appliedFiles, then failures -> nothing, then
/// details.preview.files' new paths, then the patch document.
fn apply_patch_result_paths(patch_text: &str, result: Option<&SettingsValue>) -> Vec<String> {
    let details = result.and_then(|r| field(r, "details"));
    let deleted = apply_patch_deleted_paths(patch_text, details);
    if let Some(applied) = crate::lib::apply_patch::get_apply_patch_applied_files(details) {
        return applied.into_iter().filter(|p| !deleted.contains(p)).collect();
    }
    if crate::lib::apply_patch::apply_patch_result_has_failures(details) {
        return Vec::new();
    }
    if let Some(details) = details {
        if let Some(SettingsValue::Array(files)) = field(details, "preview")
            .and_then(|preview| field(preview, "files"))
        {
            let preview: Vec<crate::lib::apply_patch::ApplyPatchPreviewFile> = files.iter().map(|entry| {
                let opt = |k: &str| {
                    let s = text_of(field(entry, k));
                    if s.is_empty() { None } else { Some(s) }
                };
                crate::lib::apply_patch::ApplyPatchPreviewFile {
                    file_path: opt("filePath"),
                    move_path: opt("movePath"),
                    operation: opt("operation"),
                    diff: opt("diff"),
                }
            }).collect();
            if let Some(files) = crate::lib::apply_patch::apply_patch_preview_to_files(Some(&preview)) {
                let written: Vec<String> = files.into_iter().filter_map(|file| file.new_path).collect();
                if !written.is_empty() {
                    return written;
                }
            }
        }
    }
    apply_patch_input_paths(patch_text)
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
            // compaction_start/end: web shows state/banner only
            // (useAgentSession.ts:1884), never a transcript row.
            "compaction_start" | "compaction_end" => {}
            "auto_retry_start" => {
                self.retry_info = Some(RetryInfo {
                    attempt: match field(&event, "attempt") { Some(SettingsValue::Number(n)) => *n as u64, _ => 0 },
                    max_attempts: match field(&event, "maxAttempts") { Some(SettingsValue::Number(n)) => *n as u64, _ => 0 },
                    error_message: text_of(field(&event, "errorMessage")),
                });
            }
            "auto_retry_end" => {
                self.retry_info = None;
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
                        let image = message_images(message);
                        if !text.is_empty() || !image.is_empty() {
                            self.rows.push(ConversationRow::User { text, timestamp_ms: timestamp_ms(message), image, entry_id: String::new() });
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
                            thinking,
                            stop_reason,
                            error_message, ..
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
                                *stop_reason = text_of(field(message, "stopReason"));
                                *error_message = text_of(field(message, "errorMessage"));
                                return;
                            }
                        }
                        let stop_reason = text_of(field(message, "stopReason"));
                        let error_message = text_of(field(message, "errorMessage"));
                        if !text.is_empty() || !error_message.trim().is_empty() || stop_reason == "error" {
                            self.rows.push(ConversationRow::Assistant { duration_ms: 0, model: String::new(),
                                text,
                                streaming: false,
                                output_tokens: usage_output(message), input_tokens: usage_field(message, "input"), cache_read: usage_field(message, "cacheRead"), timestamp_ms: timestamp_ms(message), thinking: thinking_text(message),
                                stop_reason, error_message, entry_id: String::new(),
                            });
                        }
                    }
                    "custom" => {
                        if let Some(row) = custom_row(message) { self.rows.push(row); }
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
                    _ => self.rows.push(ConversationRow::Assistant { duration_ms: 0, model: String::new(),
                        text,
                        streaming: true,
                        output_tokens: 0,
                        input_tokens: 0,
                        cache_read: 0,
                        timestamp_ms: 0,
                        thinking: thinking_text(message),
                        stop_reason: String::new(),
                        error_message: String::new(),
                        entry_id: String::new(),
                    }),
                }
            }
            "tool_execution_start" => {
                let name = text_of(field(&event, "toolName"));
                let args = field(&event, "args");
                let patch_text = if crate::lib::tool_names::is_apply_patch_tool_name(&name) {
                    apply_patch_input_text(args)
                } else { String::new() };
                let written_files = if patch_text.is_empty() { Vec::new() }
                    else { apply_patch_input_paths(&patch_text) };
                self.rows.push(ConversationRow::Tool { image: String::new(), model: String::new(),
                    tool_call_id: text_of(field(&event, "toolCallId")),
                    detail: tool_detail(&name, args),
                    output: edit_diff(args),
                    running: true,
                    is_error: false,
                    duration_ms: 0,
                    started_ms: now_ms(),
                    patch_text,
                    written_files,
                    name: name.clone(),
                    input_tokens: 0,
                    output_tokens: 0,
                    cache_read: 0,
                    args_text: args_rows(args),
                    diff_text: edit_preview_diff(&name, args),
                    body_text: tool_body_text(&name, args),
                    entry_id: String::new(),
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
                        patch_text,
                        written_files,
                        name,
                        args_text,
                        ..
                    } = row
                    {
                        if *tool_call_id == id {
                            if name == "codemode" {
                                let encoded = codemode_args_text(result.and_then(|r| field(r, "details")));
                                if !encoded.is_empty() { *args_text = encoded; }
                            }
                            if !output.is_empty() {
                                *current = output;
                                if name == "codemode" {
                                    let mut lines = current.lines();
                                    if let (Some(first), Some(second), Some(third)) = (lines.next(), lines.next(), lines.next()) {
                                        if (first == "Script completed" || first == "Script failed")
                                            && second.starts_with("Wall time ") && third == "Output:" {
                                            *current = lines.collect::<Vec<_>>().join("\n");
                                        }
                                    }
                                }
                            }
                            if event_type == "tool_execution_end" {
                                *running = false;
                                *row_error = is_error;
                                if *started_ms > 0 {
                                    *duration_ms = now_ms().saturating_sub(*started_ms);
                                }
                                *written_files = apply_patch_result_paths(patch_text, result);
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
        assert_eq!(state.rows[0], ConversationRow::User { text: "run the tool".into(), timestamp_ms: 0, image: String::new(), entry_id: String::new() });
        assert!(matches!(&state.rows[1], ConversationRow::Tool { name, detail, output, running: false, .. } if name == "bash" && detail == "echo mock-tool-ran" && output.contains("mock-tool-ran")));
        assert_eq!(
            state.rows[2],
            ConversationRow::Assistant { duration_ms: 0, text: "mock reply done".into(), model: String::new(), streaming: false, output_tokens: 0, input_tokens: 0, cache_read: 0, timestamp_ms: 0, thinking: String::new(), stop_reason: String::new(), error_message: String::new(), entry_id: String::new() }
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
    // Parse only the suffix that can contribute: walk lines from the
    // end counting message entries, skip JSON parsing for earlier lines
    // (a 1MiB tail chunk holds far more than `tail` messages).
    let lines: Vec<&str> = text.lines().collect();
    let mut needed_from = 0;
    let mut seen = 0;
    for (i, line) in lines.iter().enumerate().rev() {
        if line.contains("\"type\":\"message\"") || line.contains("\"type\": \"message\"")
            || line.contains("\"type\":\"branch_summary\"") || line.contains("\"type\":\"custom_message\"")
            || line.contains("\"type\":\"compaction\"")
        {
            seen += 1;
            if seen > tail + 8 {
                needed_from = i + 1;
                break;
            }
        }
    }
    let mut messages = Vec::new();
    for line in &lines[needed_from..] {
        let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
        if let Some(message) = entry_message(&root) { messages.push(message); }
    }
    let has_more = messages.len() > tail || needed_from > 0;
    if has_more { messages.drain(..messages.len() - tail); }
    (rows_from_messages(&messages), has_more)
}


/// One session-file entry as a display message (message / branch_summary /
/// custom_message / compaction), details and usage carried through.
fn entry_message(root: &SettingsValue) -> Option<SettingsValue> {
    let entry_id = text_of(field(root, "id"));
    let tag = |mut message: SettingsValue| -> SettingsValue {
        if let SettingsValue::Object(map) = &mut message {
            map.insert("__entryId".to_string(), SettingsValue::String(entry_id.clone()));
        }
        message
    };
    match text_of(field(root, "type")).as_str() {
        "message" => field(root, "message").cloned().map(tag),
        "branch_summary" => {
            let summary = text_of(field(root, "summary"));
            if summary.is_empty() { return None; }
            let mut map = std::collections::BTreeMap::new();
            map.insert("role".to_string(), SettingsValue::String("user".into()));
            map.insert("content".to_string(), SettingsValue::String(format!(
                "*The conversation briefly explored another branch and returned with this summary:*

{summary}")));
            map.insert("timestamp".to_string(), SettingsValue::Number(iso_timestamp_ms(&text_of(field(root, "timestamp"))) as f64));
            Some(tag(SettingsValue::Object(map)))
        }
        "custom_message" => {
            if field(root, "display") == Some(&SettingsValue::Bool(false)) { return None; }
            let mut map = std::collections::BTreeMap::new();
            map.insert("role".to_string(), SettingsValue::String("custom".into()));
            map.insert("customType".to_string(), SettingsValue::String(text_of(field(root, "customType"))));
            if let Some(v) = field(root, "content") { map.insert("content".to_string(), v.clone()); }
            if let Some(v) = field(root, "details") { map.insert("details".to_string(), v.clone()); }
            map.insert("timestamp".to_string(), SettingsValue::Number(iso_timestamp_ms(&text_of(field(root, "timestamp"))) as f64));
            Some(tag(SettingsValue::Object(map)))
        }
        "compaction" => {
            let mut map = std::collections::BTreeMap::new();
            map.insert("role".to_string(), SettingsValue::String("compaction".into()));
            map.insert("summary".to_string(), SettingsValue::String(text_of(field(root, "summary"))));
            if let Some(v) = field(root, "tokensBefore") { map.insert("tokensBefore".to_string(), v.clone()); }
            if let Some(v) = field(root, "usage") { map.insert("usage".to_string(), v.clone()); }
            map.insert("timestamp".to_string(), SettingsValue::Number(iso_timestamp_ms(&text_of(field(root, "timestamp"))) as f64));
            Some(tag(SettingsValue::Object(map)))
        }
        _ => None,
    }
}

pub fn rows_from_session_file(path: &str) -> Vec<ConversationRow> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let mut messages = Vec::new();
    for line in text.lines() {
        let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
        if let Some(message) = entry_message(&root) { messages.push(message); }
    }
    rows_from_messages(&messages)
}


/// `safeJson`: JSON.stringify(value, null, 2) for a details value.
fn pretty_value(value: &SettingsValue, indent: usize) -> String {
    let pad = "  ".repeat(indent);
    let child = "  ".repeat(indent + 1);
    match value {
        SettingsValue::Object(map) if !map.is_empty() => {
            let body = map.iter().map(|(k, v)| format!("{child}{}: {}", crate::lib::builtin_extensions::json_string(k), pretty_value(v, indent + 1))).collect::<Vec<_>>().join(",\n");
            format!("{{\n{body}\n{pad}}}")
        }
        SettingsValue::Array(items) if !items.is_empty() => {
            let body = items.iter().map(|v| format!("{child}{}", pretty_value(v, indent + 1))).collect::<Vec<_>>().join(",\n");
            format!("[\n{body}\n{pad}]")
        }
        SettingsValue::String(s) => crate::lib::builtin_extensions::json_string(s),
        SettingsValue::Number(n) => if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{n}") },
        SettingsValue::Bool(b) => b.to_string(),
        _ => "null".to_string(),
    }
}

/// transcriptNotice.compactionCost from compaction usage
/// (lib/transcript-notices-server.ts summaryCostNotice): tokens are
/// input+output+cacheRead+cacheWrite, cost suffix from a cent up.
fn compaction_cost_text(usage: Option<&SettingsValue>) -> String {
    let Some(usage) = usage else { return String::new() };
    let num = |k: &str| match field(usage, k) { Some(SettingsValue::Number(n)) if n.is_finite() => *n, _ => 0.0 };
    let tokens = num("input") + num("output") + num("cacheRead") + num("cacheWrite");
    if tokens <= 0.0 { return String::new(); }
    let cost = field(usage, "cost").and_then(|c| field(c, "total"));
    let suffix = match cost { Some(SettingsValue::Number(c)) if *c >= 0.01 => format!("（约 ${c:.2}）"), _ => String::new() };
    format!("本次压缩计费 {} Token{suffix}", crate::lib::transcript_notices::format_notice_tokens(tokens))
}

/// A custom-role message as a row: hidden (display:false) shows nothing,
/// customType compaction is the compaction card, else CustomMessageView.
fn custom_row(message: &SettingsValue) -> Option<ConversationRow> {
    if field(message, "display") == Some(&SettingsValue::Bool(false)) { return None; }
    let custom_type = text_of(field(message, "customType"));
    if custom_type == "compaction" {
        let details = field(message, "details");
        return Some(ConversationRow::Compaction {
            summary: message_text(message),
            tokens_before: match details.and_then(|d| field(d, "tokensBefore")) { Some(SettingsValue::Number(n)) => *n as u64, _ => 0 },
            timestamp_ms: timestamp_ms(message),
            cost_text: compaction_cost_text(field(message, "usage")),
            entry_id: text_of(field(message, "__entryId")),
        });
    }
    Some(ConversationRow::Custom {
        custom_type,
        text: message_text(message),
        timestamp_ms: timestamp_ms(message),
        details_text: field(message, "details").map(|d| pretty_value(d, 0)).unwrap_or_default(),
        entry_id: text_of(field(message, "__entryId")),
    })
}

/// CodemodeCallList rows encoded for the card: omitted/total header lines
/// marked with \u{1}, then name/args/status/durationMs/cost/error per call
/// (components/CodemodeToolView.tsx; lib/codemode-view.ts codemodeCalls).
fn codemode_args_text(details: Option<&SettingsValue>) -> String {
    let Some(details) = details else { return String::new() };
    let clean = |s: String| s.replace(['\t', '\n', '\r'], " ");
    let mut lines = Vec::new();
    if let Some(SettingsValue::Number(n)) = field(details, "omittedCalls") {
        if *n > 0.0 { lines.push(format!("\u{1}omitted\t{}", n.floor() as u64)); }
    }
    let mut priced: Vec<f64> = Vec::new();
    if let Some(SettingsValue::Array(calls)) = field(details, "calls") {
        for call in calls {
            let name = text_of(field(call, "name"));
            if name.is_empty() { continue; }
            let status = text_of(field(call, "status"));
            let status = if ["running", "ok", "error", "cancelled"].contains(&status.as_str()) { status } else { "ok".to_string() };
            let dur = match field(call, "durationMs") { Some(SettingsValue::Number(n)) => format!("{n}"), _ => String::new() };
            let cost = match field(call, "cost") { Some(SettingsValue::Number(n)) if *n > 0.0 => { priced.push(*n); format!("{n}") }, _ => String::new() };
            lines.push(format!("{}\t{}\t{status}\t{dur}\t{cost}\t{}", clean(name), clean(text_of(field(call, "args"))), clean(text_of(field(call, "error")))));
        }
    }
    if priced.len() > 1 {
        lines.push(format!("\u{1}total\t{}", priced.iter().sum::<f64>()));
    }
    if lines.iter().all(|l| l.starts_with('\u{1}')) { return String::new(); }
    lines.join("\n")
}

fn tool_body_text(name: &str, args: Option<&SettingsValue>) -> String {
    let Some(SettingsValue::Object(map)) = args else { return String::new() };
    let lower = name.to_lowercase();
    // write: file text in place of JSON when only path/file_path/content.
    if lower == "write" || lower.starts_with("write_") || lower.ends_with(".write") || lower.ends_with("_write") {
        if map.keys().all(|k| ["path", "file_path", "content"].contains(&k.as_str())) {
            let content = text_of(map.get("content"));
            if !content.is_empty() { return content; }
        }
        return String::new();
    }
    // apply_patch: the patch text itself, parsed as split files.
    if crate::lib::tool_names::is_apply_patch_tool_name(name) {
        for key in ["patch", "input", "text", "content"] {
            let t = text_of(map.get(key));
            if !t.is_empty() { return t; }
        }
        return String::new();
    }
    // codemode: the script in place of its JSON.
    if lower == "codemode" {
        for key in ["code", "script"] {
            let t = text_of(map.get(key));
            if !t.is_empty() { return t; }
        }
    }
    String::new()
}

/// Pending edit preview (lib/edit-preview.ts): edits oldText/newText as a
/// unified patch; a real result diff overwrites it on toolResult.
fn edit_preview_diff(name: &str, args: Option<&SettingsValue>) -> String {
    let lower = name.to_lowercase();
    let is_edit = lower == "edit" || lower.starts_with("edit_") || lower.ends_with(".edit")
        || lower.ends_with("_edit") || lower.contains("str_replace");
    if !is_edit { return String::new(); }
    let Some(SettingsValue::Object(map)) = args else { return String::new() };
    let mut out = String::new();
    let mut push_pair = |old: &str, new: &str, out: &mut String| {
        for line in old.lines() { out.push_str("-"); out.push_str(line); out.push('\n'); }
        for line in new.lines() { out.push_str("+"); out.push_str(line); out.push('\n'); }
    };
    match map.get("edits") {
        Some(SettingsValue::Array(edits)) => {
            for edit in edits {
                if let SettingsValue::Object(e) = edit {
                    push_pair(&text_of(e.get("oldText")), &text_of(e.get("newText")), &mut out);
                }
            }
        }
        _ => push_pair(&text_of(map.get("oldText")), &text_of(map.get("newText")), &mut out),
    }
    if out.is_empty() { out } else { format!("@@ -1 +1 @@\n{out}") }
}

fn args_rows(args: Option<&SettingsValue>) -> String {
    let Some(SettingsValue::Object(map)) = args else { return String::new() };
    let mut rows = Vec::new();
    for (k, v) in map {
        let value = match v {
            SettingsValue::String(t) => t.clone(),
            SettingsValue::Number(n) => {
                if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{n}") }
            }
            SettingsValue::Bool(b) => b.to_string(),
            _ => return String::new(),
        };
        rows.push(format!("{k}\t{}", value.replace('\t', " ")));
    }
    rows.join("\n")
}

fn result_diff_text(message: &SettingsValue) -> String {
    let Some(details) = field(message, "details") else { return String::new() };
    for key in ["patch", "diff"] {
        let t = text_of(field(details, key));
        if !t.is_empty() { return t; }
    }
    String::new()
}


/// Image blocks of a message, base64 newline-joined (imageSrc inline
/// data; URL-sourced images have no inline bytes to draw).
fn message_images(message: &SettingsValue) -> String {
    let mut out = String::new();
    if let Some(SettingsValue::Array(blocks)) = field(message, "content") {
        for block in blocks {
            if text_of(field(block, "type")) == "image" {
                let data = text_of(field(block, "data"));
                if !data.is_empty() {
                    if !out.is_empty() { out.push('\n'); }
                    out.push_str(&data);
                }
            }
        }
    }
    out
}

fn rows_from_messages(messages: &[SettingsValue]) -> Vec<ConversationRow> {
    let mut rows = Vec::new();
    for message in messages {
        match text_of(field(message, "role")).as_str() {
            "user" => {
                let text = message_text(message);
                let image = message_images(message);
                if !text.is_empty() || !image.is_empty() {
                    rows.push(ConversationRow::User { text, timestamp_ms: timestamp_ms(message), image, entry_id: text_of(field(message, "__entryId")) });
                }
            }
            "assistant" => {
                let text = message_text(message);
                let tool_count = match field(message, "content") {
                    Some(SettingsValue::Array(blocks)) => blocks.iter().filter(|b| text_of(field(b, "type")) == "toolCall").count(),
                    _ => 0,
                };
                // Web: one header + one stats line per assistant message.
                // Header on the text row when present else first tool;
                // stats under the last block (last tool, else the text).
                let has_text = !text.is_empty();
                let file_stop_reason = text_of(field(message, "stopReason"));
                let file_error_message = text_of(field(message, "errorMessage"));
                if has_text || !file_error_message.trim().is_empty() || file_stop_reason == "error" {
                    let (it, ot, cr) = if tool_count > 0 { (0, 0, 0) } else { (usage_field(message, "input"), usage_output(message), usage_field(message, "cacheRead")) };
                    rows.push(ConversationRow::Assistant { duration_ms: match field(message, "durationMs") { Some(SettingsValue::Number(n)) => *n as u64, _ => 0 }, text, model: text_of(field(message, "model")), streaming: false, output_tokens: ot, input_tokens: it, cache_read: cr, timestamp_ms: timestamp_ms(message), thinking: thinking_text(message), stop_reason: file_stop_reason, error_message: file_error_message, entry_id: text_of(field(message, "__entryId")) });
                }
                let mut tool_seen = 0usize;
                if let Some(SettingsValue::Array(blocks)) = field(message, "content") {
                    for block in blocks {
                        if text_of(field(block, "type")) == "toolCall" {
                            let args = field(block, "arguments");
                            let name = text_of(field(block, "name"));
                            let patch_text = if crate::lib::tool_names::is_apply_patch_tool_name(&name) {
                                apply_patch_input_text(args)
                            } else { String::new() };
                            let written_files = if patch_text.is_empty() { Vec::new() }
                                else { apply_patch_input_paths(&patch_text) };
                            tool_seen += 1;
                            let header_model = if !has_text && tool_seen == 1 { text_of(field(message, "model")) } else { String::new() };
                            let (it, ot, cr) = if tool_seen == tool_count { (usage_field(message, "input"), usage_output(message), usage_field(message, "cacheRead")) } else { (0, 0, 0) };
                            rows.push(ConversationRow::Tool { image: String::new(), model: header_model,
                                tool_call_id: text_of(field(block, "id")),
                                detail: tool_detail(&name, args),
                                output: String::new(),
                                running: false,
                                is_error: false,
                                duration_ms: 0,
                                started_ms: timestamp_ms(message),
                                patch_text,
                                written_files,
                                name: name.clone(),
                                input_tokens: it,
                                output_tokens: ot,
                                cache_read: cr,
                                args_text: args_rows(args),
                                diff_text: edit_preview_diff(&name, args),
                                body_text: tool_body_text(&name, args),
                                entry_id: text_of(field(message, "__entryId")),
                            });
                        }
                    }
                }
            }
            "toolResult" => {
                let id = text_of(field(message, "toolCallId"));
                if let Some(ConversationRow::Tool { output, is_error, duration_ms, started_ms, image, patch_text, written_files, diff_text, args_text, name, .. }) = rows
                    .iter_mut()
                    .rev()
                    .find(|row| matches!(row, ConversationRow::Tool { tool_call_id, .. } if *tool_call_id == id))
                {
                    *output = message_text(message);
                    if name == "codemode" {
                        // stripCodemodeHeader: Script completed/failed + Wall time + Output:
                        let mut lines = output.lines();
                        if let (Some(first), Some(second), Some(third)) = (lines.next(), lines.next(), lines.next()) {
                            if (first == "Script completed" || first == "Script failed")
                                && second.starts_with("Wall time ") && third == "Output:" {
                                *output = lines.collect::<Vec<_>>().join("\n");
                            }
                        }
                    }
                    if name == "codemode" {
                        let encoded = codemode_args_text(field(message, "details"));
                        if !encoded.is_empty() { *args_text = encoded; }
                    }
                    let result_diff = result_diff_text(message);
                    if !result_diff.is_empty() { *diff_text = result_diff; }
                    if !patch_text.is_empty() {
                        *written_files = apply_patch_result_paths(patch_text, Some(message));
                    }
                    if let Some(SettingsValue::Array(blocks)) = field(message, "content") {
                        for block in blocks {
                            if text_of(field(block, "type")) == "image" {
                                let data = text_of(field(block, "data"));
                                if !data.is_empty() {
                                    if !image.is_empty() { image.push('\n'); }
                                    image.push_str(&data);
                                }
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
            "compaction" => {
                rows.push(ConversationRow::Compaction {
                    summary: text_of(field(message, "summary")),
                    tokens_before: match field(message, "tokensBefore") {
                        Some(SettingsValue::Number(n)) => *n as u64,
                        _ => 0,
                    },
                    timestamp_ms: timestamp_ms(message),
                    cost_text: compaction_cost_text(field(message, "usage")),
                    entry_id: text_of(field(message, "__entryId")),
                });
            }
            "custom" => {
                if let Some(row) = custom_row(message) { rows.push(row); }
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
    fn apply_patch_rows_carry_detail_applied_files() {
        let line = r#"{"id":"9","type":"response","command":"get_messages","success":true,"data":{"messages":[{"role":"assistant","content":[{"type":"toolCall","id":"c1","name":"apply_patch","arguments":{"input":"*** Begin Patch\n*** Add File: a.ts\n+x\n*** Update File: old.ts\n*** Move to: b.ts\n*** Delete File: gone.ts\n*** End Patch"}}]},{"role":"toolResult","toolCallId":"c1","content":[{"type":"text","text":"ok"}],"details":{"result":{"appliedFiles":["a.ts","b.ts","gone.ts"],"failures":[]},"preview":{"files":[{"filePath":"gone.ts","operation":"delete"}]}},"isError":false}]}}"#;
        let rows = rows_from_get_messages(line);
        assert!(matches!(&rows[0], ConversationRow::Tool { written_files, .. }
            if written_files == &vec!["a.ts".to_string(), "b.ts".to_string()]));
    }

    #[test]
    fn apply_patch_rows_fall_back_to_patch_document_and_failures_clear() {
        let line = r#"{"id":"9","type":"response","command":"get_messages","success":true,"data":{"messages":[{"role":"assistant","content":[{"type":"toolCall","id":"c1","name":"apply_patch","arguments":{"input":"*** Begin Patch\n*** Update File: old.ts\n*** Move to: new.ts\n*** End Patch"}}]},{"role":"toolResult","toolCallId":"c1","content":[{"type":"text","text":"patch failed"}],"details":{"result":{"failures":[{"filePath":"old.ts","message":"boom"}]}},"isError":false}]}}"#;
        let rows = rows_from_get_messages(line);
        assert!(matches!(&rows[0], ConversationRow::Tool { written_files, .. } if written_files.is_empty()));
    }


    #[test]
    fn custom_compaction_and_codemode_rows_are_wired() {
        let line = r#"{"id":"9","type":"response","command":"get_messages","success":true,"data":{"messages":[{"role":"custom","customType":"note","content":"hi","details":{"a":1},"timestamp":1000},{"role":"custom","customType":"hidden","content":"x","display":false},{"role":"compaction","summary":"s","tokensBefore":5000,"usage":{"input":1000,"output":200,"cacheRead":300,"cacheWrite":0,"cost":{"total":0.05}},"timestamp":2000},{"role":"assistant","content":[{"type":"toolCall","id":"c1","name":"codemode","arguments":{"code":"x"}}]},{"role":"toolResult","toolCallId":"c1","content":[{"type":"text","text":"ok"}],"details":{"calls":[{"name":"read","args":"{}","status":"error","durationMs":1500,"cost":0.02,"error":"boom"},{"name":"grep","args":"y","status":"ok","cost":0.03}],"omittedCalls":7},"isError":false}]}}"#;
        let rows = rows_from_get_messages(line);
        assert_eq!(rows.len(), 3, "{rows:?}");
        assert!(matches!(&rows[0], ConversationRow::Custom { custom_type, details_text, .. } if custom_type == "note" && details_text.contains("\"a\": 1")));
        assert!(matches!(&rows[1], ConversationRow::Compaction { cost_text, .. } if cost_text == "本次压缩计费 1.5k Token（约 $0.05）"), "{:?}", rows[1]);
        assert!(matches!(&rows[2], ConversationRow::Tool { args_text, .. } if args_text.contains("omitted\t7") && args_text.contains("error") && args_text.contains("boom") && args_text.contains("total\t0.05")), "{:?}", rows[2]);
    }

    #[test]
    fn backfills_history_rows() {
        let line = r#"{"id":"9","type":"response","command":"get_messages","success":true,"data":{"messages":[{"role":"user","content":"hi"},{"role":"assistant","content":[{"type":"text","text":"yo"},{"type":"toolCall","id":"c1","name":"bash","arguments":{"command":"ls"}}]},{"role":"toolResult","toolCallId":"c1","content":[{"type":"text","text":"file.txt"}],"isError":false}]}}"#;
        let rows = rows_from_get_messages(line);
        assert_eq!(rows.len(), 3);
        assert!(matches!(&rows[2], ConversationRow::Tool { output, .. } if output == "file.txt"));
    }
}

/// `provider/model` from a `get_state` response.
/// (provider, id) of the live model from a get_state response.
pub fn model_ref_from_state(line: &str) -> Option<(String, String)> {
    let root = crate::lib::global_settings_file::parse_json_value(line).ok()?;
    let model = field(&root, "data").and_then(|data| field(data, "model"))?;
    let provider = text_of(field(model, "provider"));
    let id = text_of(field(model, "id"));
    if provider.is_empty() || id.is_empty() { None } else { Some((provider, id)) }
}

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

/// `get_available_models`' per-model input modalities (image support): the
/// Model.input array (`["text","image"]`), keyed by (provider, id).
pub fn model_inputs_from_response(line: &str) -> std::collections::HashMap<(String, String), Vec<String>> {
    let mut out = std::collections::HashMap::new();
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { return out };
    if let Some(SettingsValue::Array(models)) = field(&root, "data").and_then(|d| field(d, "models")) {
        for model in models {
            let key = (text_of(field(model, "provider")), text_of(field(model, "id")));
            if key.1.is_empty() { continue; }
            if let Some(SettingsValue::Array(input)) = field(model, "input") {
                let modalities: Vec<String> = input.iter().filter_map(|v| match v {
                    SettingsValue::String(t) => Some(t.clone()),
                    _ => None,
                }).collect();
                out.insert(key, modalities);
            }
        }
    }
    out
}

/// thinkingLevel from `get_state`.
pub fn thinking_from_state(line: &str) -> Option<String> {
    let root = crate::lib::global_settings_file::parse_json_value(line).ok()?;
    let level = text_of(field(&root, "data").and_then(|data| field(data, "thinkingLevel")));
    if level.is_empty() { None } else { Some(level) }
}

/// `get_state` response's pendingMessageCount (queued prompts the agent
/// holds: steer + follow-up).
pub fn pending_message_count_from_state(line: &str) -> Option<usize> {
    let root = crate::lib::global_settings_file::parse_json_value(line).ok()?;
    match field(&root, "data").and_then(|data| field(data, "pendingMessageCount")) {
        Some(SettingsValue::Number(n)) => Some(*n as usize),
        _ => None,
    }
}

/// `clear_queue` response's queued texts: `{ steering: string[], followUp: string[] }`.
pub fn queue_from_clear_response(line: &str) -> Option<(Vec<String>, Vec<String>)> {
    let root = crate::lib::global_settings_file::parse_json_value(line).ok()?;
    let data = field(&root, "data")?;
    let texts = |key: &str| -> Vec<String> {
        match field(data, key) {
            Some(SettingsValue::Array(items)) => items.iter().filter_map(|item| match item {
                SettingsValue::String(t) => Some(t.clone()),
                _ => None,
            }).collect(),
            _ => Vec::new(),
        }
    };
    Some((texts("steering"), texts("followUp")))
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

fn iso_timestamp_ms(text: &str) -> u64 {
    if text.len() < 19 { return 0; }
    let num = |a: usize, z: usize| text.get(a..z).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let (y, mo, d) = (num(0, 4), num(5, 7), num(8, 10));
    let (h, mi, sec) = (num(11, 13), num(14, 16), num(17, 19));
    let yy = if mo <= 2 { y - 1 } else { y };
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    ((days * 86400 + h * 3600 + mi * 60 + sec) * 1000).max(0) as u64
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

/// Slash command catalogue from a get_commands response: each entry's
/// name, description, source and sourceInfo.path (lib/composer-slash-commands).
pub fn slash_commands_from_response(line: &str) -> Vec<crate::lib::composer_slash_commands::SlashCommandPaletteItem> {
    use crate::lib::composer_slash_commands::{SlashCommandPaletteItem, SlashCommandSource};
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else {
        return Vec::new();
    };
    let Some(data) = field(&root, "data") else { return Vec::new() };
    let Some(crate::lib::codemode_settings::SettingsValue::Array(commands)) =
        field(data, "commands") else { return Vec::new() };
    commands.iter().filter_map(|command| {
        let name = text_of(field(command, "name"));
        if name.is_empty() { return None; }
        let source = match text_of(field(command, "source")).as_str() {
            "prompt" => SlashCommandSource::Prompt,
            "skill" => SlashCommandSource::Skill,
            _ => SlashCommandSource::Extension,
        };
        let description = text_of(field(command, "description"));
        let path = field(command, "sourceInfo").and_then(|si| field(si, "path"));
        let source_info_path = {
            let p = text_of(path);
            if p.is_empty() { None } else { Some(p) }
        };
        Some(SlashCommandPaletteItem {
            name,
            description,
            source,
            available_while_streaming: false,
            source_info_path,
        })
    }).collect()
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
    const ORDER: [&str; 12] = [
        "preamble", "tools", "rules", "docs", "project_context", "skills",
        "model", "cwd", "codemode", "mcp_servers", "append", "custom",
    ];
    #[derive(Clone, Default)]
    struct State {
        consumed: u64,
        found: std::collections::BTreeMap<String, String>,
    }
    static CACHE: std::sync::Mutex<Option<std::collections::HashMap<String, State>>> = std::sync::Mutex::new(None);
    // System-prompt entries sit near the head of the (possibly 100MB+)
    // session file; scan each byte range once and only parse new lines.
    let len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let (mut state, from) = CACHE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().and_then(|m| m.get(path).cloned()))
        .map(|st| if st.consumed <= len { let f = st.consumed; (st, f) } else { (State::default(), 0) })
        .unwrap_or_else(|| (State::default(), 0));
    let mut changed = from == 0;
    if from < len {
        if let Ok(mut file) = std::fs::File::open(path) {
            use std::io::{Read, Seek, SeekFrom};
            if file.seek(SeekFrom::Start(from)).is_ok() {
                let mut buf = Vec::new();
                if file.read_to_end(&mut buf).is_ok() {
                    if let Some(last_nl) = buf.iter().rposition(|b| *b == b'\n') {
                        let text = String::from_utf8_lossy(&buf[..last_nl]);
                        for line in text.lines() {
                            if !line.contains("\"role\":\"system\"") && !line.contains("\"role\": \"system\"") { continue; }
                            let Ok(root) = serde_json::from_str::<serde_json::Value>(line) else { continue };
                            let Some(sections) = root.get("message").and_then(|m| m.get("sections")).and_then(|v| v.as_object()) else { continue };
                            for (key, value) in sections {
                                if let Some(t) = value.as_str() {
                                    if !t.is_empty() {
                                        state.found.insert(key.clone(), t.to_string());
                                    }
                                }
                            }
                        }
                        state.consumed = from + last_nl as u64 + 1;
                        changed = true;
                    }
                }
            }
        }
    }
    if changed {
        if let Ok(mut guard) = CACHE.lock() {
            guard.get_or_insert_with(Default::default).insert(path.to_string(), state.clone());
        }
    }
    let mut found: std::collections::BTreeMap<String, String> = state.found.clone();
    let mut out: Vec<(String, String)> = ORDER.iter()
        .filter_map(|k| found.remove(*k).map(|v| (k.to_string(), v))).collect();
    out.extend(found);
    out
}

/// One MCP server's state as the session's latest system prompt reports it
/// (the codemode section lists `mcp__<name> (connecting: ...)` while tools
/// are not listed yet and `mcp__<name>: <tools>` once connected).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpSessionState {
    pub connected: bool,
    pub timestamp_ms: u64,
}

/// Per-server MCP state from the session's latest system prompt (mirrors
/// what pi-web's mcp-host records for an open session). Incremental and
/// cached per path.
pub fn mcp_session_states(path: &str) -> std::collections::HashMap<String, McpSessionState> {
    #[derive(Clone, Default)]
    struct State {
        consumed: u64,
        states: std::collections::HashMap<String, McpSessionState>,
    }
    static CACHE: std::sync::Mutex<Option<std::collections::HashMap<String, State>>> = std::sync::Mutex::new(None);
    let len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let (mut state, from) = CACHE
        .lock()
        .ok()
        .and_then(|mut g| g.as_mut().and_then(|m| m.remove(path)))
        .map(|st| if st.consumed <= len { let f = st.consumed; (st, f) } else { (State::default(), 0) })
        .unwrap_or_else(|| (State::default(), 0));
    if from < len {
        if let Ok(mut file) = std::fs::File::open(path) {
            use std::io::{Read, Seek, SeekFrom};
            if file.seek(SeekFrom::Start(from)).is_ok() {
                let mut buf = Vec::new();
                if file.read_to_end(&mut buf).is_ok() {
                    if let Some(last_nl) = buf.iter().rposition(|b| *b == b'\n') {
                        let text = String::from_utf8_lossy(&buf[..last_nl]);
                        for line in text.lines() {
                            if !line.contains("mcp__") { continue; }
                            let Ok(root) = serde_json::from_str::<serde_json::Value>(line) else { continue };
                            let msg = root.get("message");
                            let is_system = msg.and_then(|m| m.get("role")).and_then(|v| v.as_str()) == Some("system");
                            if !is_system { continue; }
                            let Some(sections) = msg.and_then(|m| m.get("sections")).and_then(|v| v.as_object()) else { continue };
                            let mut section_text = String::new();
                            for key in ["codemode", "mcp_servers"] {
                                if let Some(t) = sections.get(key).and_then(|v| v.as_str()) {
                                    section_text.push_str(t);
                                    section_text.push('\n');
                                }
                            }
                            if !section_text.contains("mcp__") { continue; }
                            let ts = crate::lib::session_timing::parse_timestamp(
                                root.get("timestamp").and_then(|v| v.as_str()).unwrap_or(""))
                                .unwrap_or(0.0);
                            let mut snapshot: std::collections::HashMap<String, McpSessionState> = Default::default();
                            for l in section_text.lines() {
                                let Some(rest) = l.trim_start().strip_prefix("- mcp__") else { continue };
                                let name: String = rest.chars()
                                    .take_while(|ch| ch.is_alphanumeric() || *ch == '_' || *ch == '-' || *ch == '.')
                                    .collect();
                                if name.is_empty() { continue; }
                                let connected = !l.contains("(connecting");
                                snapshot.insert(name, McpSessionState { connected, timestamp_ms: ts as u64 });
                            }
                            state.states = snapshot;
                        }
                        state.consumed = from + last_nl as u64 + 1;
                    }
                }
            }
        }
    }
    let out = state.states.clone();
    if let Ok(mut guard) = CACHE.lock() {
        guard.get_or_insert_with(Default::default).insert(path.to_string(), state);
    }
    out
}

/// Branch navigator rows from a session transcript (lib/branch-navigator:
/// build the entry tree, selectTopLevelBranches, compressChain per row).
///
/// The generic tree walk clones whole subtrees on every compressChain step
/// (O(n²) on a linear session: a 40k-entry file never finished). Here the
/// entries are kept flat (parent/children/label per id), parsed incrementally
/// with serde_json, and chains are walked by id only.
pub fn branch_tree_rows(
    path: &str,
) -> Vec<crate::components::branch_navigator::BranchRow> {
    use crate::components::branch_navigator as bn;
    use std::collections::HashMap;
    #[derive(Clone)]
    struct Meta {
        entry_type: String,
        role: Option<String>,
        label: String,
    }
    #[derive(Clone, Default)]
    struct State {
        consumed: u64,
        parents: HashMap<String, Option<String>>,
        children: HashMap<String, Vec<String>>,
        roots: Vec<String>,
        last_id: String,
        meta: HashMap<String, Meta>,
    }
    static ROWS: std::sync::Mutex<Option<(String, u64, Vec<bn::BranchRow>)>> = std::sync::Mutex::new(None);
    static STATE: std::sync::Mutex<Option<HashMap<String, State>>> = std::sync::Mutex::new(None);
    let len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if let Ok(guard) = ROWS.lock() {
        if let Some((p, l, rows)) = &*guard {
            if p == path && *l == len {
                return rows.clone();
            }
        }
    }
    // Take the state out instead of cloning the entry maps on every call.
    let (mut state, from) = STATE
        .lock()
        .ok()
        .and_then(|mut g| g.as_mut().and_then(|m| m.remove(path)))
        .map(|st| if st.consumed <= len { let f = st.consumed; (st, f) } else { (State::default(), 0) })
        .unwrap_or_else(|| (State::default(), 0));
    if from < len {
        if let Ok(mut file) = std::fs::File::open(path) {
            use std::io::{Read, Seek, SeekFrom};
            if file.seek(SeekFrom::Start(from)).is_ok() {
                let mut buf = Vec::new();
                if file.read_to_end(&mut buf).is_ok() {
                    if let Some(last_nl) = buf.iter().rposition(|b| *b == b'\n') {
                        let text = String::from_utf8_lossy(&buf[..last_nl]);
                        for line in text.lines() {
                            let Ok(root) = serde_json::from_str::<serde_json::Value>(line) else { continue };
                            let id = root.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            if id.is_empty() { continue; }
                            let parent = root.get("parentId").and_then(|v| v.as_str())
                                .filter(|p| !p.is_empty()).map(|p| p.to_string());
                            match &parent {
                                Some(p) => state.children.entry(p.clone()).or_default().push(id.clone()),
                                None => state.roots.push(id.clone()),
                            }
                            state.parents.insert(id.clone(), parent);
                            let entry_type = root.get("type").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            let message = root.get("message").map(|m| bn::EntryMessage {
                                role: m.get("role").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                                content: bn::EntryContent::Text(match m.get("content") {
                                    Some(serde_json::Value::String(t)) => t.clone(),
                                    Some(serde_json::Value::Array(blocks)) => blocks.iter()
                                        .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
                                        .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
                                        .collect::<Vec<_>>().join(""),
                                    _ => String::new(),
                                }),
                            });
                            let entry = bn::SessionEntry { id: id.clone(), entry_type: entry_type.clone(), message };
                            let label = bn::get_label(&entry);
                            let role = entry.message.as_ref().map(|m| m.role.clone());
                            state.meta.insert(id.clone(), Meta { entry_type, role, label });
                            state.last_id = id;
                        }
                        state.consumed = from + last_nl as u64 + 1;
                    }
                }
            }
        }
    }
    // Active path: last_id up through parent links (buildActivePath).
    let mut active: Vec<String> = Vec::new();
    let mut cur = Some(state.last_id.clone()).filter(|s| !s.is_empty());
    while let Some(id) = cur {
        active.push(id.clone());
        cur = state.parents.get(&id).cloned().flatten();
    }
    // chain_info: (final id, skipped, label entry id) following single children.
    let chain_info = |start: &str| -> (String, usize, String) {
        let mut cur = start.to_string();
        let mut skipped = 0usize;
        let mut label_id = String::new();
        let mut consider = |id: &str, label_id: &mut String| {
            if label_id.is_empty() {
                if let Some(meta) = state.meta.get(id) {
                    if meta.entry_type == "message" && meta.role.as_deref() != Some("system") {
                        *label_id = id.to_string();
                    }
                }
            }
        };
        consider(&cur, &mut label_id);
        while state.children.get(&cur).map(|k| k.len()) == Some(1) {
            cur = state.children.get(&cur).unwrap()[0].clone();
            skipped += 1;
            consider(&cur, &mut label_id);
        }
        if label_id.is_empty() { label_id = cur.clone(); }
        (cur, skipped, label_id)
    };
    let top: Vec<String> = if state.roots.len() > 1 {
        state.roots.clone()
    } else if let Some(first) = state.roots.first() {
        let (final_id, _, _) = chain_info(first);
        let kids = state.children.get(&final_id).cloned().unwrap_or_default();
        if kids.len() > 1 { kids } else { Vec::new() }
    } else {
        Vec::new()
    };
    let count = top.len();
    let mut rows: Vec<bn::BranchRow> = Vec::new();
    let mut stack: Vec<(String, bool, Vec<bool>)> = top.iter().enumerate().rev()
        .map(|(i, id)| (id.clone(), i + 1 == count, Vec::new()))
        .collect();
    while let Some((cur, last, lines)) = stack.pop() {
        let (final_id, skipped, label_id) = chain_info(&cur);
        let label_meta = state.meta.get(&label_id);
        let label = label_meta.map(|m| m.label.clone()).unwrap_or_default();
        let role = label_meta.and_then(|m| {
            if m.entry_type != "message" || m.role.as_deref() == Some("system") {
                return None;
            }
            match m.role.as_deref() {
                Some("user") => Some(bn::RowRole::User),
                Some("assistant") => Some(bn::RowRole::Assistant),
                _ => None,
            }
        });
        let is_active = active.iter().any(|a| *a == final_id);
        let is_on_path = active.iter().any(|a| *a == cur) || active.iter().any(|a| *a == final_id);
        rows.push(bn::BranchRow {
            id: final_id.clone(),
            label,
            active: is_active,
            on_path: is_on_path,
            skipped,
            entry_labels: Vec::new(),
            role,
            dot_background: if is_active { bn::BRANCH_ACTIVE_COLOR } else if is_on_path { bn::BRANCH_ON_PATH_COLOR } else { bn::BRANCH_BORDER },
            dot_border: if is_active { "none" } else { bn::BRANCH_DOT_BORDER },
            label_color: if is_active { bn::BRANCH_LABEL_COLOR_ACTIVE } else if is_on_path { bn::BRANCH_LABEL_COLOR_ON_PATH } else { bn::BRANCH_LABEL_COLOR },
            label_weight: if is_active { bn::BRANCH_LABEL_WEIGHT_ACTIVE } else { bn::BRANCH_LABEL_WEIGHT },
            cursor: "pointer",
            parent_lines: lines.clone(),
            is_last: last,
        });
        let kids = state.children.get(&final_id).cloned().unwrap_or_default();
        let child_count = kids.len();
        for (index, child) in kids.into_iter().enumerate().rev() {
            let mut next = lines.clone();
            next.push(!last);
            stack.push((child, index + 1 == child_count, next));
        }
    }
    if let Ok(mut guard) = STATE.lock() {
        guard.get_or_insert_with(Default::default).insert(path.to_string(), state);
    }
    if let Ok(mut guard) = ROWS.lock() {
        *guard = Some((path.to_string(), len, rows.clone()));
    }
    rows
}

/// lib/session-timing.ts computeSessionTotalActiveMs over the file, cached
/// by mtime; plus the session title (sessionTitle: name, else first
/// message, else id prefix) for the Agents panel's main row.
pub fn session_active_ms_and_title(path: &str) -> (f64, String) {
    // Session files are append-only and can be very large. Keep per-path
    // state up to the last complete line and only scan bytes appended since
    // (a fresh scan runs once per path, or when the file shrank).
    #[derive(Clone, Default)]
    struct State {
        consumed: u64,
        total: f64,
        prev: Option<f64>,
        name: String,
        first: String,
    }
    static CACHE: std::sync::Mutex<Option<std::collections::HashMap<String, State>>> = std::sync::Mutex::new(None);
    let len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let (mut state, from) = CACHE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().and_then(|m| m.get(path).cloned()))
        .map(|st| {
            if st.consumed <= len {
                let from = st.consumed;
                (st, from)
            } else {
                (State::default(), 0)
            }
        })
        .unwrap_or_else(|| (State::default(), 0));
    if from < len {
        if let Ok(mut file) = std::fs::File::open(path) {
            use std::io::{Read, Seek, SeekFrom};
            if file.seek(SeekFrom::Start(from)).is_ok() {
                let mut buf = Vec::new();
                if file.read_to_end(&mut buf).is_ok() {
                    // Only consume complete lines; a half-written tail waits
                    // for the next call.
                    if let Some(last_nl) = buf.iter().rposition(|b| *b == b'\n') {
                        let text = String::from_utf8_lossy(&buf[..last_nl]);
                        for line in text.lines() {
                            // serde_json is ~4x faster than the generic
                            // SettingsValue parser on these big lines.
                            let Ok(root) = serde_json::from_str::<serde_json::Value>(line) else { continue };
                            let ty = root.get("type").and_then(|v| v.as_str()).unwrap_or("");
                            if ty == "session_info" {
                                let n = root.get("name").and_then(|v| v.as_str()).unwrap_or("");
                                if !n.is_empty() { state.name = n.to_string(); }
                            }
                            if !crate::lib::session_timing::is_timing_entry(ty) { continue }
                            let Some(ts) = crate::lib::session_timing::parse_timestamp(
                                root.get("timestamp").and_then(|v| v.as_str()).unwrap_or("")) else { continue };
                            let msg = root.get("message");
                            let role = msg.and_then(|m| m.get("role")).and_then(|v| v.as_str()).unwrap_or("");
                            if role == "user" {
                                if state.first.is_empty() {
                                    if let Some(m) = msg {
                                        let content = m.get("content");
                                        let text = match content {
                                            Some(serde_json::Value::String(t)) => t.clone(),
                                            Some(serde_json::Value::Array(blocks)) => blocks.iter()
                                                .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
                                                .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
                                                .collect::<Vec<_>>().join(""),
                                            _ => String::new(),
                                        };
                                        state.first = text.lines().next().unwrap_or("").trim().to_string();
                                    }
                                }
                                state.prev = Some(ts);
                                continue;
                            }
                            if role == "bashExecution" {
                                state.prev = Some(ts);
                                continue;
                            }
                            if let Some(p) = state.prev {
                                if ts > p { state.total += ts - p; }
                            }
                            state.prev = Some(ts);
                        }
                        state.consumed = from + last_nl as u64 + 1;
                    }
                }
            }
        }
    }
    if let Ok(mut guard) = CACHE.lock() {
        guard.get_or_insert_with(Default::default).insert(path.to_string(), state.clone());
    }
    let title = if !state.name.is_empty() { state.name } else { state.first };
    (state.total, title)
}

/// AgentSessionPanel family data (lib/session-family.ts + session-reader
/// relation resolution): sessions beside the root whose metadata entry
/// (custom pi-web:side / pi-web:subagent) names the root as parent.
#[derive(Clone, Debug)]
pub struct FamilyMember {
    pub path: String,
    pub kind: &'static str, // "side" | "subagent"
    pub title: String,
    pub profile: String,
    pub status: String,
    pub modified_ms: f64,
    pub model: String,
    pub thinking: String,
    pub created_ms: f64,
}

fn header_id(path: &str) -> String {
    use std::io::BufRead;
    let Ok(file) = std::fs::File::open(path) else { return String::new() };
    let mut lines = std::io::BufReader::new(file).lines();
    if let Some(Ok(first)) = lines.next() {
        if let Ok(root) = crate::lib::global_settings_file::parse_json_value(&first) {
            return text_of(field(&root, "id"));
        }
    }
    String::new()
}

pub fn family_members(root_path: &str) -> Vec<FamilyMember> {
    use std::io::BufRead;
    use std::sync::Mutex;
    static CACHE: Mutex<Option<(String, std::time::SystemTime, Vec<FamilyMember>)>> = Mutex::new(None);
    let dir = std::path::Path::new(root_path).parent().map(|d| d.to_path_buf());
    let Some(dir) = dir else { return Vec::new() };
    let dir_mtime = std::fs::metadata(&dir).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
    if let Ok(guard) = CACHE.lock() {
        if let Some((p, t, v)) = &*guard {
            if p == root_path && *t == dir_mtime { return v.clone(); }
        }
    }
    let root_id = header_id(root_path);
    let mut members = Vec::new();
    if let Ok(read) = std::fs::read_dir(&dir) {
        for entry in read.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e != "jsonl").unwrap_or(true) { continue }
            let path_str = path.to_string_lossy().to_string();
            if path_str == root_path { continue }
            // Relation metadata sits right after the header (side) or near
            // the head (subagent); scan the first lines only.
            let Ok(file) = std::fs::File::open(&path) else { continue };
            let mut kind = "";
            let mut profile = String::new();
            let mut description = String::new();
            let mut name = String::new();
            let mut model = String::new();
            let mut thinking = String::new();
            for line in std::io::BufReader::new(file).lines().take(40).map_while(Result::ok) {
                if line.contains("model_change") || line.contains("thinking_level_change") {
                    if let Ok(root) = crate::lib::global_settings_file::parse_json_value(&line) {
                        let m = text_of(field(&root, "modelId"));
                        if !m.is_empty() { model = m; }
                        let t = text_of(field(&root, "thinkingLevel"));
                        if !t.is_empty() { thinking = t; }
                    }
                    continue;
                }
                if !line.contains("pi-web:") && !line.contains("session_info") { continue }
                let Ok(root) = crate::lib::global_settings_file::parse_json_value(&line) else { continue };
                let ty = text_of(field(&root, "type"));
                if ty == "session_info" {
                    let n = text_of(field(&root, "name"));
                    if !n.is_empty() { name = n; }
                    continue;
                }
                if ty != "custom" { continue }
                let custom = text_of(field(&root, "customType"));
                let Some(data) = field(&root, "data") else { continue };
                let parent_id = text_of(field(data, "parentSessionId"));
                let parent_path = text_of(field(data, "parentSessionPath"));
                if custom == "pi-web:side" && parent_id == root_id && !root_id.is_empty() {
                    kind = "side";
                } else if custom == "pi-web:subagent"
                    && (parent_path == root_path || (parent_id == root_id && !root_id.is_empty()))
                {
                    kind = "subagent";
                    profile = text_of(field(data, "profile"));
                    description = text_of(field(data, "description"));
                }
            }
            if kind.is_empty() { continue }
            let modified_ms = entry.metadata().and_then(|m| m.modified()).ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as f64).unwrap_or(0.0);
            // Subagent status: last lifecycle entry (result/status custom).
            let mut status = if kind == "subagent" { "interrupted".to_string() } else { String::new() };
            if kind == "subagent" {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    for line in text.lines().rev() {
                        if line.contains("pi-web:subagent-result") || line.contains("pi-web:subagent-status") {
                            if let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) {
                                if let Some(data) = field(&root, "data") {
                                    let st = text_of(field(data, "status"));
                                    if !st.is_empty() { status = st; }
                                }
                            }
                            break;
                        }
                    }
                }
            }
            let title = if !name.is_empty() && name != "Side chat" {
                name
            } else if kind == "side" {
                "Side chat".to_string()
            } else if !description.is_empty() {
                description
            } else {
                "Subagent".to_string()
            };
            let created_ms = entry.metadata().and_then(|m| m.created()).ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as f64).unwrap_or(modified_ms);
            members.push(FamilyMember {
                path: path_str,
                kind,
                title,
                profile: if profile.is_empty() { "general-purpose".into() } else { profile },
                status,
                modified_ms,
                model,
                thinking,
                created_ms,
            });
        }
    }
    // sideChatTitle: unnamed side chats numbered by creation order.
    let mut unnamed: Vec<usize> = members.iter().enumerate()
        .filter(|(_, m)| m.kind == "side" && m.title == "Side chat")
        .map(|(i, _)| i).collect();
    unnamed.sort_by(|&a, &b| members[a].created_ms.partial_cmp(&members[b].created_ms).unwrap_or(std::cmp::Ordering::Equal));
    if unnamed.len() > 1 {
        for (n, i) in unnamed.into_iter().enumerate() {
            members[i].title = format!("Side chat {}", n + 1);
        }
    }
    members.sort_by(|a, b| b.modified_ms.partial_cmp(&a.modified_ms).unwrap_or(std::cmp::Ordering::Equal));
    if let Ok(mut guard) = CACHE.lock() { *guard = Some((root_path.to_string(), dir_mtime, members.clone())); }
    members
}

fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        use std::io::Read;
        let _ = f.read_exact(&mut buf);
    }
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

fn iso_now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64).unwrap_or(0);
    let days = secs.div_euclid(86400);
    let tod = secs.rem_euclid(86400);
    // civil-from-days (Howard Hinnant).
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.000Z", tod / 3600, (tod % 3600) / 60, tod % 60)
}

/// lib/session-fork.ts createSideSession on disk: copy the active branch
/// beside the source, header parentSession = source, pi-web:side metadata
/// directly after the header, name "Side chat", hidden boundary last.
/// Refuses side/subagent sources and empty sessions like the source.
pub fn create_side_session(source_path: &str) -> Result<String, String> {
    let text = std::fs::read_to_string(source_path).map_err(|_| "Session not found".to_string())?;
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.len() < 2 { return Err("Nothing to fork: the session has no messages".into()) }
    let header = crate::lib::global_settings_file::parse_json_value(lines[0])
        .map_err(|_| "Session not found".to_string())?;
    let source_id = text_of(field(&header, "id"));
    let cwd = text_of(field(&header, "cwd"));
    // Active branch: chain from the last entry through parentId.
    let mut by_id: std::collections::HashMap<String, usize> = Default::default();
    let mut ids: Vec<String> = Vec::new();
    let mut parents: Vec<String> = Vec::new();
    let mut has_message = false;
    for (i, line) in lines.iter().enumerate().skip(1) {
        let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
        let ty = text_of(field(&root, "type"));
        if ty == "custom" {
            let custom = text_of(field(&root, "customType"));
            if custom == "pi-web:side" { return Err("A side chat cannot be forked".into()) }
            if custom == "pi-web:subagent" { return Err("A subagent session cannot be forked".into()) }
        }
        if ty == "message" { has_message = true; }
        let id = text_of(field(&root, "id"));
        if !id.is_empty() { by_id.insert(id.clone(), i); }
        ids.push(id);
        parents.push(text_of(field(&root, "parentId")));
    }
    if !has_message { return Err("Nothing to fork: the session has no messages".into()) }
    let mut branch: Vec<usize> = Vec::new();
    let mut cur = lines.len() - 1;
    loop {
        branch.push(cur);
        let parent = &parents[cur - 1];
        if parent.is_empty() { break }
        match by_id.get(parent) {
            Some(&next) if next < cur => cur = next,
            _ => break,
        }
    }
    branch.reverse();
    let new_id = format!("{}-{}-4{}-a{}-{}", &random_hex(4), &random_hex(2), &random_hex(2)[1..], &random_hex(2)[1..], random_hex(6));
    let now = iso_now();
    let esc = crate::lib::builtin_extensions::json_string;
    let new_header = format!(
        "{{\"type\":\"session\",\"version\":3,\"id\":{},\"timestamp\":{},\"cwd\":{},\"parentSession\":{}}}",
        esc(&new_id), esc(&now), esc(&cwd), esc(source_path)
    );
    let meta_id = format!("side-{new_id}");
    let metadata = format!(
        "{{\"type\":\"custom\",\"customType\":\"pi-web:side\",\"data\":{{\"version\":1,\"parentSessionId\":{},\"createdAt\":{}}},\"id\":{},\"parentId\":null,\"timestamp\":{}}}",
        esc(&source_id), esc(&now), esc(&meta_id), esc(&now)
    );
    let mut out: Vec<String> = vec![new_header, metadata];
    for (n, &i) in branch.iter().enumerate() {
        let mut line = lines[i].to_string();
        if n == 0 {
            // First copied entry chains under the metadata entry.
            if let Some(pos) = line.find("\"parentId\":") {
                let rest = &line[pos + 11..];
                let end = rest.find([',', '}']).unwrap_or(rest.len());
                line = format!("{}\"parentId\":{}{}", &line[..pos], esc(&meta_id), &rest[end..]);
            }
        }
        out.push(line);
    }
    let leaf_id = ids[branch[branch.len() - 1] - 1].clone();
    let name_id = random_hex(4);
    out.push(format!(
        "{{\"type\":\"session_info\",\"id\":{},\"parentId\":{},\"timestamp\":{},\"name\":\"Side chat\"}}",
        esc(&name_id), esc(&leaf_id), esc(&now)
    ));
    let boundary_text = crate::lib::side_session::side_boundary_text(&["read".into(), "bash".into()]);
    out.push(format!(
        "{{\"type\":\"custom_message\",\"customType\":\"pi-web:side-boundary\",\"content\":{},\"display\":false,\"id\":{},\"parentId\":{},\"timestamp\":{}}}",
        esc(&boundary_text), esc(&format!("side-boundary-{new_id}")), esc(&name_id), esc(&now)
    ));
    let dir = std::path::Path::new(source_path).parent().ok_or("Session not found")?;
    let file_name = format!("{}_{}.jsonl", now.replace(':', "-").replace('.', "-"), new_id);
    let path = dir.join(file_name);
    std::fs::write(&path, out.join("\n") + "\n").map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

/// lib/session-fork.ts forkSessionBranch on disk: copy the active branch
/// beside the source (header parentSession = source) and name the copy after
/// the source's title plus 4 random hex digits (forkSessionName). Refuses
/// side/subagent sources and empty sessions.
pub fn fork_session_branch(source_path: &str) -> Result<(String, String), String> {
    let text = std::fs::read_to_string(source_path).map_err(|_| "Session not found".to_string())?;
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.len() < 2 { return Err("Nothing to fork: the session has no messages".into()) }
    let header = crate::lib::global_settings_file::parse_json_value(lines[0])
        .map_err(|_| "Session not found".to_string())?;
    let source_id = text_of(field(&header, "id"));
    let source_is_fork = matches!(field(&header, "parentSession"), Some(SettingsValue::String(t)) if !t.is_empty());
    let cwd = text_of(field(&header, "cwd"));
    let mut by_id: std::collections::HashMap<String, usize> = Default::default();
    let mut ids: Vec<String> = Vec::new();
    let mut parents: Vec<String> = Vec::new();
    let mut has_message = false;
    let mut newest_name = String::new();
    let mut first_user = String::new();
    for (i, line) in lines.iter().enumerate().skip(1) {
        let Ok(root) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
        let ty = text_of(field(&root, "type"));
        if ty == "custom" {
            let custom = text_of(field(&root, "customType"));
            if custom == "pi-web:side" { return Err("A side chat cannot be forked".into()) }
            if custom == "pi-web:subagent" { return Err("A subagent session cannot be forked".into()) }
        }
        if ty == "message" {
            has_message = true;
            if first_user.is_empty() {
                if let Some(m) = field(&root, "message") {
                    if text_of(field(m, "role")) == "user" {
                        first_user = message_text(m).lines().next().unwrap_or("").trim().to_string();
                    }
                }
            }
        }
        if ty == "session_info" {
            let n = text_of(field(&root, "name"));
            if !n.is_empty() { newest_name = n; }
        }
        let id = text_of(field(&root, "id"));
        if !id.is_empty() { by_id.insert(id.clone(), i); }
        ids.push(id);
        parents.push(text_of(field(&root, "parentId")));
    }
    if !has_message { return Err("Nothing to fork: the session has no messages".into()) }
    let mut branch: Vec<usize> = Vec::new();
    let mut cur = lines.len() - 1;
    loop {
        branch.push(cur);
        let parent = &parents[cur - 1];
        if parent.is_empty() { break }
        match by_id.get(parent) {
            Some(&next) if next < cur => cur = next,
            _ => break,
        }
    }
    branch.reverse();
    // readForkSourceTitle: newest session_info name, else first user text,
    // else (shell-only/no user text) the source id — never the "(no messages)"
    // placeholder. Blank falls back to the source id.
    let title = if !newest_name.is_empty() { newest_name.clone() }
        else if !first_user.is_empty() { crate::lib::session_fork_name::session_display_title(&source_id, None, &first_user) }
        else { source_id.chars().take(12).collect::<String>() };
    let suffix = random_hex(2);
    let name = crate::lib::session_fork_name::fork_session_name(&title, &suffix, source_is_fork);
    let new_id = format!("{}-{}-4{}-a{}-{}", &random_hex(4), &random_hex(2), &random_hex(2)[1..], &random_hex(2)[1..], random_hex(6));
    let now = iso_now();
    let esc = crate::lib::builtin_extensions::json_string;
    let new_header = format!(
        "{{\"type\":\"session\",\"version\":3,\"id\":{},\"timestamp\":{},\"cwd\":{},\"parentSession\":{}}}",
        esc(&new_id), esc(&now), esc(&cwd), esc(source_path)
    );
    let mut out: Vec<String> = vec![new_header];
    for &i in &branch { out.push(lines[i].to_string()); }
    let leaf_id = ids[branch[branch.len() - 1] - 1].clone();
    let name_id = random_hex(4);
    out.push(format!(
        "{{\"type\":\"session_info\",\"id\":{},\"parentId\":{},\"timestamp\":{},\"name\":{}}}",
        esc(&name_id), esc(&leaf_id), esc(&now), esc(&name)
    ));
    let dir = std::path::Path::new(source_path).parent().ok_or("Session not found")?;
    let file_name = format!("{}_{}.jsonl", now.replace(':', "-").replace('.', "-"), new_id);
    let path = dir.join(file_name);
    std::fs::write(&path, out.join("\n") + "\n").map_err(|e| e.to_string())?;
    Ok((path.to_string_lossy().to_string(), new_id))
}

/// The family root for a selected session: itself, unless it is a side
/// chat / subagent whose header parentSession points at the root
/// (getSessionFamily). Forks stay their own root.
pub fn family_root_path(selected_path: &str) -> String {
    use std::io::BufRead;
    let Ok(file) = std::fs::File::open(selected_path) else { return selected_path.to_string() };
    let mut parent = String::new();
    let mut is_member = false;
    for line in std::io::BufReader::new(file).lines().take(40).map_while(Result::ok) {
        if parent.is_empty() && line.contains("parentSession") {
            if let Ok(root) = crate::lib::global_settings_file::parse_json_value(&line) {
                parent = text_of(field(&root, "parentSession"));
            }
        }
        if line.contains("\"pi-web:side\"") || line.contains("\"pi-web:subagent\"") {
            is_member = true;
        }
    }
    if is_member && !parent.is_empty() && std::path::Path::new(&parent).exists() {
        parent
    } else {
        selected_path.to_string()
    }
}

/// sideChatNameFrom (lib/session-family.ts): a side chat's first real
/// message names it (first line, 40 code points), replacing "Side chat".
pub fn rename_side_on_first_message(path: &str, text: &str) {
    let trimmed = text.trim();
    if trimmed.starts_with('/') || trimmed.starts_with('!') { return }
    let line = trimmed.lines().next().unwrap_or("").trim();
    if line.is_empty() { return }
    let points: Vec<char> = line.chars().collect();
    let name = if points.len() > 40 {
        format!("{}…", points[..40].iter().collect::<String>().trim_end())
    } else {
        line.to_string()
    };
    let Ok(content) = std::fs::read_to_string(path) else { return };
    if !content.contains("\"pi-web:side\"") { return }
    let (_, current) = session_active_ms_and_title(path);
    if !current.is_empty() && current != "Side chat" { return }
    let last_id = content.lines().rev().find_map(|l| {
        crate::lib::global_settings_file::parse_json_value(l).ok()
            .map(|r| text_of(field(&r, "id"))).filter(|id| !id.is_empty())
    }).unwrap_or_default();
    let esc = crate::lib::builtin_extensions::json_string;
    let entry = format!(
        "{{\"type\":\"session_info\",\"id\":{},\"parentId\":{},\"timestamp\":{},\"name\":{}}}\n",
        esc(&random_hex(4)), esc(&last_id), esc(&iso_now()), esc(&name)
    );
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(path) {
        let _ = f.write_all(entry.as_bytes());
    }
}

/// deleteFamilyMember: remove the member's session file.
pub fn delete_family_member(path: &str) -> Result<(), String> {
    std::fs::remove_file(path).map_err(|e| e.to_string())
}

/// pi-web lib/session-stats.ts computeSessionStats: aggregate usage over
/// ALL session-file entries (assistant/toolResult messages plus
/// compaction/branch_summary/usage entries), mtime-cached. Returns
/// (input, output, cacheRead, cost).

pub fn file_stats(path: &str) -> Option<(u64, u64, u64, f64)> {
    use std::collections::HashMap;
    use std::io::{Read, Seek, SeekFrom};
    use std::sync::Mutex;
    // Incremental: session files are append-only, so cache (scanned
    // bytes, totals) per path in memory and persisted in agent_dir.
    // A whole-file rescan of a 99MB session took 591ms on open.
    type Totals = (u64, u64, u64, f64);
    static CACHE: Mutex<Option<HashMap<String, (u64, Totals)>>> = Mutex::new(None);
    fn cache_file() -> String {
        format!("{}/pi-cpui-file-stats.txt", crate::agent_dir())
    }
    fn load_cache() -> HashMap<String, (u64, Totals)> {
        let mut map = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(cache_file()) {
            for line in text.lines() {
                let f: Vec<&str> = line.split('\t').collect();
                if f.len() == 6 {
                    if let (Ok(bytes), Ok(i), Ok(o), Ok(c), Ok(cost)) = (
                        f[1].parse(), f[2].parse(), f[3].parse(), f[4].parse(), f[5].parse(),
                    ) {
                        map.insert(f[0].to_string(), (bytes, (i, o, c, cost)));
                    }
                }
            }
        }
        map
    }
    fn save_cache(map: &HashMap<String, (u64, Totals)>) {
        let mut text = String::new();
        for (path, (bytes, (i, o, c, cost))) in map {
            text.push_str(&format!("{path}\t{bytes}\t{i}\t{o}\t{c}\t{cost}\n"));
        }
        let _ = std::fs::write(cache_file(), text);
    }
    let len = std::fs::metadata(path).ok()?.len();
    let mut guard = CACHE.lock().ok()?;
    let map = guard.get_or_insert_with(load_cache);
    let (mut scanned, mut totals) = match map.get(path) {
        Some(&(bytes, totals)) if bytes <= len => (bytes, totals),
        _ => (0, (0, 0, 0, 0.0)),
    };
    if scanned == len {
        return Some(totals);
    }
    // Scan only the appended tail; back up to the last newline so a
    // partially-written final line is rescanned next time.
    let mut file = std::fs::File::open(path).ok()?;
    file.seek(SeekFrom::Start(scanned)).ok()?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).ok()?;
    let complete = match buf.iter().rposition(|&b| b == b'\n') {
        Some(pos) => pos + 1,
        None => 0,
    };
    let text = String::from_utf8_lossy(&buf[..complete]);
    let (mut input, mut output, mut cache, mut cost) = totals;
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
    totals = (input, output, cache, cost);
    scanned += complete as u64;
    map.insert(path.to_string(), (scanned, totals));
    save_cache(map);
    Some(totals)
}

/// `get_session_stats` RPC data → the info panel's SessionStatsView.
/// pi returns sessionFile/sessionId/counts/tokens/cost/contextUsage; the web
/// wrapper adds sessionName and totalActiveMs (filled by the caller).
pub fn session_stats_view_from_response(line: &str) -> Option<crate::components::app_shell::SessionStatsView> {
    use crate::components::app_shell::{ContextUsage, SessionStatsView, StatsTokens};
    let root = parse_json_value(line).ok()?;
    let data = field(&root, "data")?;
    let num = |v: Option<&SettingsValue>| match v {
        Some(SettingsValue::Number(n)) => *n,
        _ => 0.0,
    };
    let tokens_obj = field(data, "tokens");
    let ctx_obj = field(data, "contextUsage");
    let ctx = ctx_obj.map(|c| ContextUsage {
        percent: field(c, "percent").map(|p| num(Some(p))),
        context_window: num(field(c, "contextWindow")) as i64,
    });
    let session_file = match field(data, "sessionFile") {
        Some(SettingsValue::String(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    };
    Some(SessionStatsView {
        tokens: StatsTokens {
            input: num(tokens_obj.and_then(|t| field(t, "input"))) as u64,
            output: num(tokens_obj.and_then(|t| field(t, "output"))) as u64,
            cache_read: num(tokens_obj.and_then(|t| field(t, "cacheRead"))) as u64,
            cache_write: num(tokens_obj.and_then(|t| field(t, "cacheWrite"))) as u64,
            total: num(tokens_obj.and_then(|t| field(t, "total"))) as u64,
        },
        cost: num(field(data, "cost")),
        user_messages: num(field(data, "userMessages")) as u64,
        assistant_messages: num(field(data, "assistantMessages")) as u64,
        tool_calls: num(field(data, "toolCalls")) as u64,
        tool_results: num(field(data, "toolResults")) as u64,
        total_messages: num(field(data, "totalMessages")) as u64,
        total_active_ms: num(field(data, "totalActiveMs")),
        session_id: text_of(field(data, "sessionId")),
        session_file,
        session_name: match field(data, "sessionName") {
            Some(SettingsValue::String(s)) if !s.is_empty() => Some(s.clone()),
            _ => None,
        },
        context_usage: ctx,
    })
}

/// The stats popover's file-based totals (lib/session-stats.ts
/// computeSessionStats): used before the RPC answers or when it is absent.
/// Cached by path + mtime.
pub fn session_stats_from_file(path: &str) -> Option<crate::components::app_shell::SessionStatsView> {
    use crate::components::app_shell::{SessionStatsView, StatsTokens};
    #[derive(Clone, Default)]
    struct Acc {
        consumed: u64,
        input: f64,
        output: f64,
        cache_read: f64,
        cache_write: f64,
        cost: f64,
        total_messages: u64,
        user_messages: u64,
        tool_results: u64,
        assistant_messages: u64,
        tool_calls: u64,
    }
    static CACHE: std::sync::Mutex<Option<std::collections::HashMap<String, Acc>>> = std::sync::Mutex::new(None);
    // Session files are append-only and can be huge: scan each byte range
    // once and only parse bytes appended since the previous call.
    let len = std::fs::metadata(path).ok()?.len();
    let (mut acc, from) = CACHE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().and_then(|m| m.get(path).cloned()))
        .map(|a| if a.consumed <= len { let f = a.consumed; (a, f) } else { (Acc::default(), 0) })
        .unwrap_or_else(|| (Acc::default(), 0));
    let mut changed = from == 0;
    if from < len {
        if let Ok(mut file) = std::fs::File::open(path) {
            use std::io::{Read, Seek, SeekFrom};
            if file.seek(SeekFrom::Start(from)).is_ok() {
                let mut buf = Vec::new();
                if file.read_to_end(&mut buf).is_ok() {
                    if let Some(last_nl) = buf.iter().rposition(|b| *b == b'\n') {
                        let text = String::from_utf8_lossy(&buf[..last_nl]);
                        let num = |v: Option<&serde_json::Value>| v.and_then(|x| x.as_f64()).unwrap_or(0.0);
                        for line in text.lines() {
                            let Ok(root) = serde_json::from_str::<serde_json::Value>(line) else { continue };
                            let ty = root.get("type").and_then(|v| v.as_str()).unwrap_or("");
                            let usage = if matches!(ty, "compaction" | "branch_summary" | "usage") {
                                root.get("usage")
                            } else if ty == "message" {
                                root.get("message").and_then(|m| {
                                    let role = m.get("role").and_then(|v| v.as_str()).unwrap_or("");
                                    if role == "assistant" || role == "toolResult" { m.get("usage") } else { None }
                                })
                            } else { None };
                            if let Some(u) = usage {
                                acc.input += num(u.get("input"));
                                acc.output += num(u.get("output"));
                                acc.cache_read += num(u.get("cacheRead"));
                                acc.cache_write += num(u.get("cacheWrite"));
                                acc.cost += num(u.get("cost").and_then(|c| c.get("total")));
                            }
                            if ty != "message" { continue }
                            acc.total_messages += 1;
                            let Some(m) = root.get("message") else { continue };
                            match m.get("role").and_then(|v| v.as_str()).unwrap_or("") {
                                "user" => acc.user_messages += 1,
                                "toolResult" => acc.tool_results += 1,
                                "assistant" => {
                                    acc.assistant_messages += 1;
                                    if let Some(blocks) = m.get("content").and_then(|v| v.as_array()) {
                                        for b in blocks {
                                            if b.get("type").and_then(|t| t.as_str()) == Some("toolCall") {
                                                acc.tool_calls += 1;
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        acc.consumed = from + last_nl as u64 + 1;
                        changed = true;
                    }
                }
            }
        }
    }
    if changed || CACHE.lock().ok().map(|g| g.is_none()).unwrap_or(false) {
        if let Ok(mut guard) = CACHE.lock() {
            guard.get_or_insert_with(Default::default).insert(path.to_string(), acc.clone());
        }
    }
    let name = std::path::Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or("");
    let view = SessionStatsView {
        tokens: StatsTokens {
            input: acc.input as u64,
            output: acc.output as u64,
            cache_read: acc.cache_read as u64,
            cache_write: acc.cache_write as u64,
            total: (acc.input + acc.output + acc.cache_read + acc.cache_write) as u64,
        },
        cost: acc.cost,
        user_messages: acc.user_messages,
        assistant_messages: acc.assistant_messages,
        tool_calls: acc.tool_calls,
        tool_results: acc.tool_results,
        total_messages: acc.total_messages,
        total_active_ms: 0.0,
        session_id: name.rsplit('_').next().unwrap_or(name).trim_end_matches(".jsonl").to_string(),
        session_file: Some(path.to_string()),
        session_name: None,
        context_usage: None,
    };
    Some(view)
}

/// `git rev-parse --abbrev-ref HEAD`, cached 2s so a frame never spawns git.
pub fn git_branch(dir: &str) -> Option<String> {
    use std::sync::Mutex;
    static CACHE: Mutex<Option<(String, std::time::Instant, Option<String>)>> = Mutex::new(None);
    if let Ok(guard) = CACHE.lock() {
        if let Some((d, at, v)) = &*guard {
            if d == dir && at.elapsed().as_secs_f32() < 2.0 { return v.clone(); }
        }
    }
    let out = std::process::Command::new("git").args(["-C", dir, "rev-parse", "--abbrev-ref", "HEAD"])
        .output().ok();
    let branch = out.and_then(|o| {
        if !o.status.success() { return None; }
        let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if s.is_empty() || s == "HEAD" { None } else { Some(s) }
    });
    if let Ok(mut guard) = CACHE.lock() { *guard = Some((dir.to_string(), std::time::Instant::now(), branch.clone())); }
    branch
}

#[cfg(test)]
mod family_tests {
    use super::*;
    #[test]
    fn side_session_roundtrip() {
        let dir = std::env::temp_dir().join(format!("cpui-side-{}", random_hex(4)));
        std::fs::create_dir_all(&dir).unwrap();
        let root = dir.join("root.jsonl");
        std::fs::write(&root, concat!(
            "{\"type\":\"session\",\"version\":3,\"id\":\"root-id\",\"timestamp\":\"2026-12-28T00:00:00Z\",\"cwd\":\"/tmp\"}\n",
            "{\"type\":\"message\",\"id\":\"e1\",\"parentId\":null,\"timestamp\":\"2026-12-28T00:00:01Z\",\"message\":{\"role\":\"user\",\"content\":\"hi\"}}\n",
            "{\"type\":\"message\",\"id\":\"e2\",\"parentId\":\"e1\",\"timestamp\":\"2026-12-28T00:00:02Z\",\"message\":{\"role\":\"assistant\",\"content\":\"yo\"}}\n",
        )).unwrap();
        let side = create_side_session(root.to_str().unwrap()).unwrap();
        let text = std::fs::read_to_string(&side).unwrap();
        assert!(text.contains("pi-web:side"), "{text}");
        assert!(text.contains("pi-web:side-boundary"));
        assert!(text.contains("\"parentSession\""));
        let members = family_members(root.to_str().unwrap());
        assert_eq!(members.len(), 1);
        assert_eq!(members[0].kind, "side");
        // A side chat cannot be forked again.
        assert!(create_side_session(&side).is_err());
        delete_family_member(&side).unwrap();
        std::fs::remove_dir_all(&dir).ok();
    }
}


/// readSessionToolSelection (lib/session-tool-selection.ts): newest valid
/// `pi-web:tool-selection` custom entry in the session file; None means the
/// session follows settings.json defaultTools again (or carries no pin).
pub fn read_session_tool_selection_file(path: &str) -> Option<Vec<String>> {
    // Session files are append-only and can be very large (100MB+). Keep a
    // per-path cache of (len, newest pin): an unchanged file answers at once,
    // an appended file only scans the new bytes, and a full scan (new path or
    // truncated file) walks backwards with a raw byte search, JSON-parsing
    // only the line that mentions the custom type.
    struct Entry { len: u64, result: Option<Vec<String>> }
    static CACHE: std::sync::Mutex<Option<std::collections::HashMap<String, Entry>>> = std::sync::Mutex::new(None);
    let Ok(meta) = std::fs::metadata(path) else { return None };
    let len = meta.len();
    let prev = CACHE.lock().ok().and_then(|g| g.as_ref().and_then(|m| m.get(path).map(|e| (e.len, e.result.clone()))));
    if let Some((old_len, old_result)) = prev {
        if old_len == len {
            return old_result;
        }
        if old_len < len {
            // Appended since: scan only the new tail; if no valid entry there,
            // the previous answer still stands.
            let result = scan_tool_selection_bytes(path, old_len, len)
                .unwrap_or(old_result);
            if let Ok(mut guard) = CACHE.lock() {
                guard.get_or_insert_with(Default::default).insert(path.to_string(), Entry { len, result: result.clone() });
            }
            return result;
        }
    }
    let result = scan_tool_selection_bytes(path, 0, len).unwrap_or(None);
    if let Ok(mut guard) = CACHE.lock() {
        guard.get_or_insert_with(Default::default).insert(path.to_string(), Entry { len, result: result.clone() });
    }
    result
}

/// Scan `path` bytes in [from, to) backwards for the newest valid
/// `pi-web:tool-selection` custom entry: `Some(Some(tools))` for a pin,
/// `Some(None)` for a cleared marker, `None` when none was found.
fn scan_tool_selection_bytes(path: &str, from: u64, to: u64) -> Option<Option<Vec<String>>> {
    use crate::lib::session_tool_selection::{TOOL_SELECTION_TYPE, parse_tool_selection_data, ParsedToolSelection};
    use crate::lib::session_file_references_core::EntryValue;
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = std::fs::File::open(path) else { return None };
    fn conv(v: &crate::lib::codemode_settings::SettingsValue) -> Option<EntryValue> {
        use crate::lib::codemode_settings::SettingsValue as S;
        Some(match v {
            S::Undefined | S::Null => EntryValue::Null,
            S::Bool(b) => EntryValue::Bool(*b),
            S::Number(n) => EntryValue::Number(*n),
            S::String(s) => EntryValue::Text(s.clone()),
            S::Array(a) => EntryValue::Array(a.iter().filter_map(conv).collect()),
            S::Object(o) => EntryValue::Object(
                o.iter().map(|(k, v)| (k.clone(), conv(v).unwrap_or(EntryValue::Null))).collect(),
            ),
        })
    }
    let needle = TOOL_SELECTION_TYPE.as_bytes();
    let mut end = to;
    while end > from {
        let start = end.saturating_sub(1024 * 1024).max(from);
        if file.seek(SeekFrom::Start(start)).is_err() { return None; }
        let mut buf = Vec::with_capacity((end - start) as usize);
        if file.by_ref().take(end - start).read_to_end(&mut buf).is_err() { return None; }
        // The window's first line may start before `start`.
        let first_nl = if start > from { buf.iter().position(|b| *b == b'\n') } else { Some(0) };
        let slice: &[u8] = match first_nl {
            Some(p) if start > from => &buf[p + 1..],
            _ => &buf[..],
        };
        let mut search_end = slice.len();
        while let Some(pos) = memchr::memmem::rfind(&slice[..search_end], needle) {
            let line_start = slice[..pos].iter().rposition(|b| *b == b'\n').map(|p| p + 1).unwrap_or(0);
            let line_end = slice[pos..].iter().position(|b| *b == b'\n').map(|p| pos + p).unwrap_or(slice.len());
            search_end = line_start;
            let Ok(line) = std::str::from_utf8(&slice[line_start..line_end]) else { continue };
            let Ok(value) = crate::lib::global_settings_file::parse_json_value(line) else { continue };
            let Some(obj) = value.as_object() else { continue };
            let text_of = |k: &str| match obj.get(k) {
                Some(crate::lib::codemode_settings::SettingsValue::String(s)) => s.clone(),
                _ => String::new(),
            };
            if text_of("type") != "custom" || text_of("customType") != TOOL_SELECTION_TYPE {
                continue;
            }
            let data = obj.get("data").and_then(conv);
            match parse_tool_selection_data(data.as_ref()) {
                Some(ParsedToolSelection::Tools(tools)) => return Some(Some(tools)),
                Some(ParsedToolSelection::Cleared) => return Some(None),
                None => continue,
            }
        }
        match first_nl {
            Some(p) if start > from => {
                // Re-read the partial line (up to and including its newline)
                // in the next, earlier window.
                end = start + p as u64 + 1;
            }
            _ => break,
        }
    }
    None
}

/// appendSessionToolSelection / appendClearedSessionToolSelection: write the
/// pin (or its clear marker) as a custom entry on the session branch tail.
pub fn append_session_tool_selection(path: &str, tools: Option<&[String]>) {
    let Ok(content) = std::fs::read_to_string(path) else { return };
    let last_id = content.lines().rev().find_map(|l| {
        crate::lib::global_settings_file::parse_json_value(l).ok()
            .map(|r| text_of(field(&r, "id"))).filter(|id| !id.is_empty())
    }).unwrap_or_default();
    let esc = crate::lib::builtin_extensions::json_string;
    let data = match tools {
        Some(tools) => format!(
            "{{\"version\":1,\"tools\":[{}]}}",
            tools.iter().map(|t| esc(t)).collect::<Vec<_>>().join(",")
        ),
        None => "{\"version\":1,\"cleared\":true}".to_string(),
    };
    let entry = format!(
        "{{\"type\":\"custom\",\"customType\":\"pi-web:tool-selection\",\"data\":{},\"id\":{},\"parentId\":{},\"timestamp\":{}}}\n",
        data, esc(&random_hex(4)), esc(&last_id), esc(&iso_now())
    );
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(path) {
        let _ = f.write_all(entry.as_bytes());
    }
}

/// Append a session_info name entry (auto-name result).
pub fn append_session_name(path: &str, name: &str) {
    let Ok(content) = std::fs::read_to_string(path) else { return };
    let last_id = content.lines().rev().find_map(|l| {
        crate::lib::global_settings_file::parse_json_value(l).ok()
            .map(|r| text_of(field(&r, "id"))).filter(|id| !id.is_empty())
    }).unwrap_or_default();
    let esc = crate::lib::builtin_extensions::json_string;
    let entry = format!(
        "{{\"type\":\"session_info\",\"id\":{},\"parentId\":{},\"timestamp\":{},\"name\":{}}}\n",
        esc(&random_hex(4)), esc(&last_id), esc(&iso_now()), esc(name)
    );
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(path) {
        let _ = f.write_all(entry.as_bytes());
    }
}

#[cfg(test)]
mod fork_branch_tests {
    use super::*;

    #[test]
    fn fork_copies_branch_and_names_copy() {
        let dir = std::env::temp_dir().join(format!("pi-cpui-fork-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("2026-01-01T00-00-00-000Z_root_id.jsonl");
        let content = concat!(
            "{\"type\":\"session\",\"version\":3,\"id\":\"root_id\",\"timestamp\":\"2026-01-01T00:00:00.000Z\",\"cwd\":\"/tmp\"}\n",
            "{\"type\":\"message\",\"id\":\"a1\",\"parentId\":null,\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"hello world\"}]}}\n",
            "{\"type\":\"message\",\"id\":\"a2\",\"parentId\":\"a1\",\"timestamp\":\"2026-01-01T00:00:02.000Z\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"hi\"}]}}\n",
        );
        std::fs::write(&src, content).unwrap();
        let (path, _id) = fork_session_branch(&src.to_string_lossy()).unwrap();
        assert_ne!(path, src.to_string_lossy());
        let copy = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = copy.lines().collect();
        assert!(lines[0].contains("\"parentSession\""));
        assert!(lines.iter().any(|l| l.contains("\"type\":\"message\"") && l.contains("hello world")));
        // session_info name appended at the tail, starting with the source title.
        let last = lines.last().unwrap();
        assert!(last.contains("\"type\":\"session_info\""));
        assert!(last.contains("hello world"), "{last}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod tool_selection_pin_tests {
    use super::*;

    #[test]
    fn pin_roundtrip_and_clear() {
        let path = std::env::temp_dir().join(format!("pi-cpui-pin-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::fs::write(&path, "{\"type\":\"session\",\"id\":\"root\",\"timestamp\":\"t\"}\n").unwrap();
        let p = path.to_string_lossy().to_string();
        assert_eq!(read_session_tool_selection_file(&p), None);
        append_session_tool_selection(&p, Some(&["read".to_string(), "bash".to_string()]));
        assert_eq!(read_session_tool_selection_file(&p), Some(vec!["read".to_string(), "bash".to_string()]));
        append_session_tool_selection(&p, Some(&[]));
        assert_eq!(read_session_tool_selection_file(&p), Some(Vec::new()));
        append_session_tool_selection(&p, None);
        assert_eq!(read_session_tool_selection_file(&p), None);
        let _ = std::fs::remove_file(&path);
    }
}

#[cfg(test)]
mod branch_rows_tests {
    use super::*;

    #[test]
    fn branch_tree_rows_matches_tree_walk() {
        use crate::components::branch_navigator as bn;
        let dir = std::env::temp_dir().join(format!("pi-cpui-branch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("s.jsonl");
        let body = concat!(
            "{\"type\":\"session\",\"id\":\"root\",\"timestamp\":\"2026-01-01T00:00:00.000Z\"}\n",
            "{\"type\":\"message\",\"id\":\"a1\",\"parentId\":null,\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"hello\"}]}}\n",
            "{\"type\":\"message\",\"id\":\"a2\",\"parentId\":\"a1\",\"timestamp\":\"2026-01-01T00:00:02.000Z\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"hi\"}]}}\n",
            "{\"type\":\"message\",\"id\":\"a3\",\"parentId\":\"a1\",\"timestamp\":\"2026-01-01T00:00:03.000Z\",\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"branch b\"}]}}\n",
            "{\"type\":\"message\",\"id\":\"a4\",\"parentId\":\"a3\",\"timestamp\":\"2026-01-01T00:00:04.000Z\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"b2\"}]}}\n",
        );
        std::fs::write(&path, body).unwrap();
        let p = path.to_string_lossy().to_string();
        let new_rows = branch_tree_rows(&p);
        // Reference: build the generic tree and call branch_rows.
        let mut entries: std::collections::HashMap<String, bn::SessionEntry> = Default::default();
        let mut children: std::collections::HashMap<String, Vec<String>> = Default::default();
        let mut roots: Vec<String> = Vec::new();
        let mut last_id = String::new();
        for line in body.lines() {
            let Ok(root) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            let id = root.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if id.is_empty() { continue; }
            let parent = root.get("parentId").and_then(|v| v.as_str()).filter(|p| !p.is_empty()).map(|p| p.to_string());
            match &parent { Some(p) => children.entry(p.clone()).or_default().push(id.clone()), None => roots.push(id.clone()) }
            let message = root.get("message").map(|m| bn::EntryMessage {
                role: m.get("role").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                content: bn::EntryContent::Text(match m.get("content") {
                    Some(serde_json::Value::String(t)) => t.clone(),
                    Some(serde_json::Value::Array(blocks)) => blocks.iter()
                        .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
                        .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
                        .collect::<Vec<_>>().join(""),
                    _ => String::new(),
                }),
            });
            entries.insert(id.clone(), bn::SessionEntry { id: id.clone(), entry_type: root.get("type").and_then(|v| v.as_str()).unwrap_or("").to_string(), message });
            last_id = id;
        }
        fn build(id: &str, entries: &std::collections::HashMap<String, bn::SessionEntry>, children: &std::collections::HashMap<String, Vec<String>>) -> bn::SessionTreeNode {
            bn::SessionTreeNode {
                entry: entries.get(id).cloned().unwrap_or_default(),
                children: children.get(id).map(|kids| kids.iter().map(|k| build(k, entries, children)).collect()).unwrap_or_default(),
                label: None,
                compressed_entry_ids: None,
                branch_preview: None,
            }
        }
        let tree: Vec<bn::SessionTreeNode> = roots.iter().map(|r| build(r, &entries, &children)).collect();
        let active = bn::build_active_path(&tree, Some(&last_id));
        let top = bn::select_top_level_branches(&tree);
        let count = top.len();
        let ref_rows: Vec<bn::BranchRow> = top.iter().enumerate()
            .flat_map(|(i, node)| bn::branch_rows(node, &active, i + 1 == count, &[], true, None))
            .collect();
        assert_eq!(new_rows.len(), ref_rows.len(), "row count");
        for (a, b) in new_rows.iter().zip(ref_rows.iter()) {
            assert_eq!(a.id, b.id, "id");
            assert_eq!(a.label, b.label, "label {}", a.id);
            assert_eq!(a.active, b.active, "active {}", a.id);
            assert_eq!(a.on_path, b.on_path, "on_path {}", a.id);
            assert_eq!(a.skipped, b.skipped, "skipped {}", a.id);
            assert_eq!(a.role, b.role, "role {}", a.id);
            assert_eq!(a.parent_lines, b.parent_lines, "parent_lines {}", a.id);
            assert_eq!(a.is_last, b.is_last, "is_last {}", a.id);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod session_stats_tests {
    use super::*;

    #[test]
    fn session_stats_incremental_counts() {
        let p = std::env::temp_dir().join(format!("pi-cpui-stats-{}.jsonl", std::process::id()));
        let body = concat!(
            "{\"type\":\"session\",\"id\":\"root\",\"timestamp\":\"2026-01-01T00:00:00.000Z\"}\n",
            "{\"type\":\"message\",\"id\":\"a1\",\"parentId\":null,\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"message\":{\"role\":\"user\",\"content\":\"hi\"}}\n",
            "{\"type\":\"message\",\"id\":\"a2\",\"parentId\":\"a1\",\"timestamp\":\"2026-01-01T00:00:02.000Z\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"toolCall\",\"id\":\"c1\",\"name\":\"bash\",\"arguments\":{}}],\"usage\":{\"input\":10,\"output\":5,\"cacheRead\":2,\"cacheWrite\":1,\"cost\":{\"total\":0.5}}}}\n",
            "{\"type\":\"message\",\"id\":\"a3\",\"parentId\":\"a2\",\"timestamp\":\"2026-01-01T00:00:03.000Z\",\"message\":{\"role\":\"toolResult\",\"content\":[{\"type\":\"text\",\"text\":\"ok\"}],\"usage\":{\"input\":1,\"output\":2,\"cacheRead\":0,\"cacheWrite\":0,\"cost\":{\"total\":0.1}}}}\n",
        );
        std::fs::write(&p, body).unwrap();
        let s = p.to_string_lossy().to_string();
        let v = session_stats_from_file(&s).expect("stats");
        assert_eq!(v.total_messages, 3);
        assert_eq!(v.user_messages, 1);
        assert_eq!(v.assistant_messages, 1);
        assert_eq!(v.tool_results, 1);
        assert_eq!(v.tool_calls, 1);
        assert_eq!(v.tokens.input, 11);
        assert!((v.cost - 0.6).abs() < 1e-9, "{}", v.cost);
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(&p).unwrap();
        f.write_all(b"{\"type\":\"message\",\"id\":\"a4\",\"parentId\":\"a3\",\"timestamp\":\"2026-01-01T00:00:04.000Z\",\"message\":{\"role\":\"user\",\"content\":\"again\"}}\n").unwrap();
        let v = session_stats_from_file(&s).expect("stats");
        assert_eq!(v.total_messages, 4);
        assert_eq!(v.user_messages, 2);
        assert_eq!(v.tokens.input, 11);
        let _ = std::fs::remove_file(&p);
    }
}

#[cfg(test)]
mod system_sections_tests {
    use super::*;

    #[test]
    fn system_sections_incremental() {
        let p = std::env::temp_dir().join(format!("pi-cpui-sys-{}.jsonl", std::process::id()));
        let line1 = "{\"type\":\"message\",\"id\":\"s1\",\"parentId\":null,\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"message\":{\"role\":\"system\",\"sections\":{\"cwd\":\"/tmp\",\"preamble\":\"you are pi\"}}}\n";
        std::fs::write(&p, line1).unwrap();
        let s = p.to_string_lossy().to_string();
        let sec = system_sections_from_session_file(&s);
        assert_eq!(sec.len(), 2);
        assert_eq!(sec[0].0, "preamble");
        assert_eq!(sec[0].1, "you are pi");
        // Append a second system section: incremental scan picks it up.
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(&p).unwrap();
        f.write_all(b"{\"type\":\"message\",\"id\":\"s2\",\"parentId\":\"s1\",\"timestamp\":\"2026-01-01T00:00:02.000Z\",\"message\":{\"role\":\"system\",\"sections\":{\"model\":\"x\"}}}\n").unwrap();
        let sec = system_sections_from_session_file(&s);
        assert_eq!(sec.len(), 3, "{sec:?}");
        let _ = std::fs::remove_file(&p);
    }
}

#[cfg(test)]
mod mcp_session_tests {
    use super::*;

    #[test]
    fn mcp_session_states_reads_latest_system_prompt() {
        let p = std::env::temp_dir().join(format!("pi-cpui-mcp-s-{}.jsonl", std::process::id()));
        let line1 = "{\"type\":\"message\",\"id\":\"s1\",\"parentId\":null,\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"message\":{\"role\":\"system\",\"sections\":{\"codemode\":\"<codemode>\\n- mcp__alpha (connecting: its tools are not listed yet)\\n- mcp__beta: tool desc\\n</codemode>\"}}}\n";
        std::fs::write(&p, line1).unwrap();
        let s = p.to_string_lossy().to_string();
        let m = mcp_session_states(&s);
        assert_eq!(m.get("alpha").map(|s| s.connected), Some(false));
        assert_eq!(m.get("beta").map(|s| s.connected), Some(true));
        assert!(m.get("beta").unwrap().timestamp_ms > 0);
        // Appended later system prompt: alpha now connected, gamma new.
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(&p).unwrap();
        f.write_all(b"{\"type\":\"message\",\"id\":\"s2\",\"parentId\":\"s1\",\"timestamp\":\"2026-01-01T00:05:00.000Z\",\"message\":{\"role\":\"system\",\"sections\":{\"codemode\":\"<codemode>\\n- mcp__alpha: alpha tool desc\\n- mcp__beta: beta desc\\n</codemode>\"}}}\n").unwrap();
        let m = mcp_session_states(&s);
        assert_eq!(m.get("alpha").map(|s| s.connected), Some(true));
        assert_eq!(m.len(), 2);
        let _ = std::fs::remove_file(&p);
    }
}
