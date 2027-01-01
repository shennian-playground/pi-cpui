//! Translated from pi-web components/MessageView.tsx, function by function:
//! the token estimate and its streamed-delta cache, the thinking cache and its
//! loader, the model name and time formats, the message text rules, the diff
//! parsing a tool card shows (patch, apply_patch, an edit's preview), the stats
//! line and its parts, and the decisions each message kind takes. The React
//! tree itself is not translated (see the TODO list at the bottom).
//!
//! Shapes this file needs but pi-cpui's `lib/` does not have yet are declared
//! here with a note on where integration should move them:
//! - `TextContent` / `ThinkingContent` / `ToolCallContent` / `AssistantContentBlock`
//!   / `UserMessage` / `AssistantMessage` / `ToolResultMessage` / `CustomMessage`
//!   / `BashExecutionMessage` / `AgentUsage` / `ImageBlock` → `lib/types.rs`
//! - `parse_unified_patch` / `unified_diff_lines` / `diff_gap_label` / the
//!   `SplitDiff*` shapes → `lib/patch.rs` (that module has the cell-type names
//!   only)
//! - `codemode_script` / `codemode_calls` / `strip_codemode_header` /
//!   `codemode_script_preview` → `lib/codemode_view.rs`
//! - `get_apply_patch_input_text` / `apply_patch_result_has_failures` /
//!   `parse_apply_patch_input` / `apply_patch_preview_to_files`
//!   → `lib/apply_patch.rs` (that module has `extract_apply_patch_paths` only)
//! - `edit_preview_edits` / `edit_preview_file` → `lib/edit_preview.rs`
//! - `split_session_references` and its `SessionReferenceView`
//!   → `lib/session_reference_block.rs`
//! - `split_final_assistant_blocks` / `has_assistant_answer` /
//!   `is_empty_thinking_block` → `lib/message_display.rs`
//! - `tool_call_start_times` / `format_step_start` → `lib/step_start.rs`
//! - `pretty_mcp_result_text` → `lib/mcp_tool_display.rs`
//! - `format_message_bytes` → `lib/text_cut.rs` (nothing similar there yet)

use cpui::Ui;

use crate::lib::ansi::strip_ansi;
use crate::lib::apply_patch::extract_apply_patch_paths;
use crate::lib::compaction_summary::parse_compaction_summary;
use crate::lib::edit_preview::{
    clip_line, same_line, text_lines, TextLines, EDIT_PREVIEW_CONTEXT_LINES,
    EDIT_PREVIEW_MAX_LINE_CHARS, EDIT_PREVIEW_MAX_ROWS,
};
use crate::lib::mcp_tool_display::{pretty_json_candidate, McpToolLabel};
use crate::lib::message_display::{
    assistant_error_message, split_thinking_pieces, thinking_preview,
};
use crate::lib::session_stats_format::format_compact_count;
use crate::lib::text_cut::slice_text;
use crate::lib::tool_clock::{tool_clock_ms, ToolClock};
use crate::lib::tool_fields::{tool_fields_of_input, tool_input_preview, ToolField};
use crate::lib::tool_names::{is_apply_patch_tool_name, is_edit_tool_name, is_write_tool_name};
use crate::lib::transcript_notices::format_notice_tokens;
use crate::lib::turn_duration::{format_turn_duration, recorded_ms};
use crate::model::Role;
use crate::theme::c;
use crate::{markdown, theme};

pub const MODULE: &str = "components/MessageView.tsx";

// ── The message shapes this file reads ───────────────────────────────────────

/// `TextContent`: `{ type: "text", text }`.
#[derive(Clone, Debug, PartialEq)]
pub struct TextContent {
    pub text: String,
}

/// `ImageContent`: inline base64, or the `source` a history upload keeps.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ImageBlock {
    pub data: String,
    pub mime_type: String,
    /// `source.uploadBytes` — the message's image came from an upload that can
    /// be restored before an edit or a fork.
    pub upload_bytes: Option<u64>,
}

/// `ThinkingContent`: the thought, and whether it is still in the session file.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ThinkingContent {
    pub thinking: String,
    pub deferred: bool,
}

/// `ToolCallContent`.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolCallContent {
    pub tool_call_id: String,
    pub tool_name: String,
    pub input: Json,
    /// The JSON as it streams in, before the arguments parse.
    pub raw_input: Option<String>,
}

/// `AssistantContentBlock`.
#[derive(Clone, Debug, PartialEq)]
pub enum AssistantContentBlock {
    Text(TextContent),
    Image(ImageBlock),
    Thinking(ThinkingContent),
    ToolCall(ToolCallContent),
}

impl AssistantContentBlock {
    /// The block's `type` discriminant.
    pub fn type_name(&self) -> &'static str {
        match self {
            AssistantContentBlock::Text(_) => "text",
            AssistantContentBlock::Image(_) => "image",
            AssistantContentBlock::Thinking(_) => "thinking",
            AssistantContentBlock::ToolCall(_) => "toolCall",
        }
    }

    pub fn text_of(blocks: &[AssistantContentBlock]) -> String {
        blocks
            .iter()
            .filter_map(|block| match block {
                AssistantContentBlock::Text(text) => Some(text.text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// `AssistantMessage.usage`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AgentUsage {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub cost_total: f64,
}

/// `AssistantMessage`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AssistantMessage {
    pub content: Vec<AssistantContentBlock>,
    pub model: String,
    pub provider: String,
    pub stop_reason: Option<String>,
    pub error_message: Option<String>,
    pub timestamp: Option<f64>,
    pub duration_ms: Option<f64>,
    pub usage: Option<AgentUsage>,
}

/// `ToolResultMessage`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ToolResultMessage {
    pub tool_call_id: String,
    pub tool_name: Option<String>,
    pub content: Vec<AssistantContentBlock>,
    pub is_error: bool,
    pub details: Json,
    pub timestamp: Option<f64>,
    pub duration_ms: Option<f64>,
}

/// A user message's `content`: one string, or blocks.
#[derive(Clone, Debug, PartialEq)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<AssistantContentBlock>),
}

/// `UserMessage`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UserMessage {
    pub content: MessageContent,
    pub timestamp: Option<f64>,
}

impl Default for MessageContent {
    fn default() -> Self {
        MessageContent::Text(String::new())
    }
}

/// `CustomMessage`: an extension's message, shown as the app decides.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CustomMessage {
    pub custom_type: String,
    pub content: MessageContent,
    pub details: Json,
    pub timestamp: Option<f64>,
    pub display: Option<bool>,
}

/// `BashExecutionMessage`: a `!` command the user ran.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BashExecutionMessage {
    pub command: String,
    pub output: String,
    pub exit_code: Option<i32>,
    pub cancelled: bool,
    pub truncated: bool,
    pub full_output_path: Option<String>,
    pub full_output_error: Option<String>,
    pub exclude_from_context: bool,
    pub timestamp: Option<f64>,
}

/// `AgentMessage`: the transcript's message kinds.
#[derive(Clone, Debug, PartialEq)]
pub enum AgentMessage {
    User(UserMessage),
    Assistant(AssistantMessage),
    ToolResult(ToolResultMessage),
    Custom(CustomMessage),
    BashExecution(BashExecutionMessage),
}

impl AgentMessage {
    pub fn role(&self) -> &'static str {
        match self {
            AgentMessage::User(_) => "user",
            AgentMessage::Assistant(_) => "assistant",
            AgentMessage::ToolResult(_) => "toolResult",
            AgentMessage::Custom(_) => "custom",
            AgentMessage::BashExecution(_) => "bashExecution",
        }
    }
}

// ── The token estimate ───────────────────────────────────────────────────────

/// CJK chars ~1 token each (GLM/DeepSeek/GPT-o200k); other chars ~4 chars/token.
/// The source's `CJK_PATTERN`.
pub fn is_cjk(ch: char) -> bool {
    matches!(ch as u32,
        0x3000..=0x30ff | 0x3400..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x2fa1f | 0xac00..=0xd7af)
}

pub fn estimate_tokens(text: &str) -> f64 {
    let mut cjk = 0u64;
    let mut rest = 0u64;
    for ch in text.chars() {
        if is_cjk(ch) {
            cjk += 1;
        } else {
            rest += 1;
        }
    }
    cjk as f64 + rest as f64 / 4.0
}

/// `TokenEstimateCacheEntry`.
#[derive(Clone, Debug, PartialEq)]
pub struct TokenEstimateCacheEntry {
    pub text: String,
    pub tokens: f64,
}

pub fn get_token_estimate_text(block: &AssistantContentBlock) -> Option<String> {
    match block {
        AssistantContentBlock::Text(text) => Some(text.text.clone()),
        AssistantContentBlock::Thinking(thinking) => Some(thinking.thinking.clone()),
        AssistantContentBlock::ToolCall(call) => Some(
            call.raw_input
                .clone()
                .unwrap_or_else(|| json_compact(&call.input)),
        ),
        AssistantContentBlock::Image(_) => None,
    }
}

pub fn is_high_surrogate(code_unit: u16) -> bool {
    (0xd800..=0xdbff).contains(&code_unit)
}

pub fn is_low_surrogate(code_unit: u16) -> bool {
    (0xdc00..=0xdfff).contains(&code_unit)
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text.slice(start)` with `start` a UTF-16 offset, as the source's string
/// methods count.
fn utf16_slice_from(text: &str, start: usize) -> String {
    let mut out = String::new();
    let mut offset = 0usize;
    for ch in text.chars() {
        if offset >= start {
            out.push(ch);
        }
        offset += ch.len_utf16();
    }
    out
}

fn utf16_unit_at(text: &str, index: usize) -> Option<u16> {
    text.encode_utf16().nth(index)
}

/// A streamed delta that only appends: the previous estimate plus the delta.
pub fn estimate_updated_tokens(previous: Option<&TokenEstimateCacheEntry>, text: &str) -> f64 {
    let Some(previous) = previous else {
        return estimate_tokens(text);
    };
    if !text.starts_with(previous.text.as_str()) {
        return estimate_tokens(text);
    }

    let mut base_tokens = previous.tokens;
    let mut suffix_start = utf16_len(&previous.text);
    // A streamed delta can complete a surrogate pair that was counted as two
    // non-CJK code points in the previous update.
    if suffix_start > 0 && suffix_start < utf16_len(text) {
        let before = utf16_unit_at(&previous.text, suffix_start - 1);
        let after = utf16_unit_at(text, suffix_start);
        if before.is_some_and(is_high_surrogate) && after.is_some_and(is_low_surrogate) {
            base_tokens -= 1.0 / 4.0;
            suffix_start -= 1;
        }
    }
    base_tokens + estimate_tokens(&utf16_slice_from(text, suffix_start))
}

/// `JSON.stringify(value ?? {})`: compact JSON, `{}` for a missing input.
pub fn json_compact(value: &Json) -> String {
    match value {
        Json::Null => "null".to_string(),
        Json::Bool(true) => "true".to_string(),
        Json::Bool(false) => "false".to_string(),
        Json::Number(number) => {
            if number.fract() == 0.0 && number.is_finite() && number.abs() < 1e15 {
                format!("{}", *number as i64)
            } else {
                format!("{number}")
            }
        }
        Json::Text(text) => json_quote(text),
        Json::Array(items) => format!(
            "[{}]",
            items.iter().map(json_compact).collect::<Vec<_>>().join(",")
        ),
        Json::Object(entries) => format!(
            "{{{}}}",
            entries
                .iter()
                .map(|(key, value)| format!("{}:{}", json_quote(key), json_compact(value)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

/// `JSON.stringify(value, null, 2)`.
pub fn json_pretty(value: &Json) -> String {
    fn indent(depth: usize) -> String {
        "  ".repeat(depth)
    }
    fn write(value: &Json, depth: usize, out: &mut String) {
        match value {
            Json::Array(items) if items.is_empty() => out.push_str("[]"),
            Json::Array(items) => {
                out.push_str("[\n");
                for (index, item) in items.iter().enumerate() {
                    out.push_str(&indent(depth + 1));
                    write(item, depth + 1, out);
                    if index + 1 < items.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&indent(depth));
                out.push(']');
            }
            Json::Object(entries) if entries.is_empty() => out.push_str("{}"),
            Json::Object(entries) => {
                out.push_str("{\n");
                for (index, (key, item)) in entries.iter().enumerate() {
                    out.push_str(&indent(depth + 1));
                    out.push_str(&json_quote(key));
                    out.push_str(": ");
                    write(item, depth + 1, out);
                    if index + 1 < entries.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&indent(depth));
                out.push('}');
            }
            other => out.push_str(&json_compact(other)),
        }
    }
    let mut out = String::new();
    write(value, 0, &mut out);
    out
}

/// A JSON string literal, as `JSON.stringify` writes it.
pub fn json_quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

// ── The thinking cache ───────────────────────────────────────────────────────

/// `MAX_THINKING_CACHE_ENTRIES`: the cache holds this many entries, dropping
/// the oldest first.
pub const MAX_THINKING_CACHE_ENTRIES: usize = 100;

/// `MAX_MARKDOWN_CHARS`: messages larger than this skip markdown rendering.
pub const MAX_MARKDOWN_CHARS: usize = 100_000;

/// `USER_TEXT_MAX_HEIGHT`: a user message's text scrolls inside this many px.
pub const USER_TEXT_MAX_HEIGHT: f64 = 300.0;

/// The thinking loader's cache: an insertion-ordered map whose oldest entry is
/// dropped past `MAX_THINKING_CACHE_ENTRIES`. `get` moves the entry to the end,
/// as the source's `Map` does; a failed request is removed so it can be retried.
#[derive(Debug, Default)]
pub struct ThinkingContentCache {
    entries: Vec<(String, String)>,
}

impl ThinkingContentCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The cache key the source builds: `sessionId:entryId:blockIndex`.
    pub fn key(session_id: &str, entry_id: &str, block_index: usize) -> String {
        format!("{session_id}:{entry_id}:{block_index}")
    }

    /// `get`: a hit moves to the end, the order the size cap drops by.
    pub fn get(&mut self, key: &str) -> Option<String> {
        let index = self.entries.iter().position(|(held, _)| held == key)?;
        let entry = self.entries.remove(index);
        let value = entry.1.clone();
        self.entries.push(entry);
        Some(value)
    }

    /// `set` plus the cap: past `MAX_THINKING_CACHE_ENTRIES`, the oldest goes.
    pub fn set(&mut self, key: String, value: String) {
        self.entries.push((key, value));
        if self.entries.len() > MAX_THINKING_CACHE_ENTRIES {
            self.entries.remove(0);
        }
    }

    /// The `.catch` path: a failed load leaves the cache so it can be retried.
    pub fn remove(&mut self, key: &str) {
        if let Some(index) = self.entries.iter().position(|(held, _)| held == key) {
            self.entries.remove(index);
        }
    }
}

/// The URL `loadThinkingContent` fetches.
pub fn thinking_content_url(session_id: &str, entry_id: &str, block_index: usize) -> String {
    format!(
        "/api/sessions/{}/entries/{}/thinking?blockIndex={block_index}",
        encode_uri_component(session_id),
        encode_uri_component(entry_id)
    )
}

/// `encodeURIComponent`: everything but `A-Z a-z 0-9 - _ . ! ~ * ' ( )`.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || "-_.!~*'()".contains(ch) {
            out.push(ch);
        } else {
            let mut buffer = [0u8; 4];
            for byte in ch.encode_utf8(&mut buffer).as_bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    out
}

/// The loader's response check: `typeof data.thinking === "string"`.
pub fn thinking_from_response(thinking: Option<&str>) -> Result<String, &'static str> {
    match thinking {
        Some(text) => Ok(text.to_string()),
        None => Err("Invalid thinking response"),
    }
}

// ── Formats ─────────────────────────────────────────────────────────────────

pub fn format_message_bytes(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1} MB", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{} KB", (n as f64 / 1_000.0).round() as i64)
    } else {
        format!("{n} B")
    }
}

/// `getModelDisplayName`: a configured name for the provider and response
/// model, else `provider/responseModel`.
pub fn get_model_display_name(
    provider: &str,
    response_model: &str,
    model_names: &[(String, String)],
) -> String {
    let normalized_provider = provider.to_lowercase();
    let normalized_response = response_model.to_lowercase();
    let configured: Vec<(String, &str)> = model_names
        .iter()
        .flat_map(|(key, name)| match key.find(':') {
            Some(separator)
                if separator > 0 && key[..separator].to_lowercase() == normalized_provider =>
            {
                vec![(key[separator + 1..].to_lowercase(), name.as_str())]
            }
            _ => Vec::new(),
        })
        .collect();
    if let Some((_, name)) = configured.iter().find(|(id, _)| *id == normalized_response) {
        return (*name).to_string();
    }
    let suffix = format!("/{normalized_response}");
    let _ = suffix;
    if let Some((_, name)) = configured
        .iter()
        .find(|(id, _)| normalized_response.ends_with(&format!("/{id}")))
    {
        return (*name).to_string();
    }
    if let Some((_, name)) = model_names
        .iter()
        .find(|(key, _)| key.to_lowercase() == normalized_response)
    {
        return name.clone();
    }
    format!("{provider}/{response_model}")
}

/// `Intl` month names the chat's five languages use, as `toLocaleDateString`
/// with `{ month: "short" }` writes them.
fn month_short(locale: &str, month: u32) -> String {
    let en = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    match locale {
        "zh-CN" => format!("{month}月"),
        "zh-TW" => format!("{month}月"),
        "ko" => format!("{month}월"),
        "ru" => [
            "янв.",
            "февр.",
            "мар.",
            "апр.",
            "мая",
            "июн.",
            "июл.",
            "авг.",
            "сент.",
            "окт.",
            "нояб.",
            "дек.",
        ][month.saturating_sub(1) as usize]
            .to_string(),
        _ => en[month.saturating_sub(1) as usize].to_string(),
    }
}

/// `toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })`: English
/// writes a 12-hour clock with AM/PM, the others a 24-hour one.
pub fn format_clock(locale: &str, hour: u32, minute: u32) -> String {
    if locale == "en" || locale.is_empty() {
        let suffix = if hour < 12 { "AM" } else { "PM" };
        let hour12 = match hour % 12 {
            0 => 12,
            other => other,
        };
        format!("{hour12}:{minute:02} {suffix}")
    } else {
        format!("{hour:02}:{minute:02}")
    }
}

/// `formatTime(ts)`: the clock for today, the date too for an older message.
pub fn format_time(ts: Option<f64>, now_ms: f64, locale: &str) -> Option<String> {
    let ts = ts?;
    let then = civil_parts(ts);
    let now = civil_parts(now_ms);
    let time = format_clock(locale, then.hour, then.minute);
    if (then.year, then.month, then.day) == (now.year, now.month, now.day) {
        return Some(time);
    }
    let month = month_short(locale, then.month);
    let date = if then.year != now.year {
        match locale {
            "zh-CN" | "zh-TW" | "ko" => format!("{}{}日 {}", then.year, month, then.day),
            _ => format!("{month} {}, {}", then.day, then.year),
        }
    } else {
        match locale {
            "zh-CN" | "zh-TW" | "ko" => format!("{}{}日", month, then.day),
            "ru" => format!("{} {}", then.day, month),
            _ => format!("{month} {}", then.day),
        }
    };
    Some(format!("{date} {time}"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CivilParts {
    pub year: i64,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// `new Date(ms)` in the browser's local zone; the tests use UTC, so this does
/// too, and the caller passes a local-adjusted instant when it matters.
pub fn civil_parts(ms: f64) -> CivilParts {
    let total_seconds = (ms / 1000.0).floor() as i64;
    let dt = time::OffsetDateTime::from_unix_timestamp(total_seconds)
        .unwrap_or(time::OffsetDateTime::UNIX_EPOCH);
    CivilParts {
        year: dt.year() as i64,
        month: dt.month() as u32,
        day: dt.day() as u32,
        hour: dt.hour() as u32,
        minute: dt.minute() as u32,
        second: dt.second() as u32,
    }
}

/// `new Date(y, m, d).getTime()`, for tests and callers holding parts.
pub fn ms_from_civil(year: i64, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> f64 {
    let date = time::Date::from_calendar_date(
        year as i32,
        time::Month::try_from(month as u8).unwrap_or(time::Month::January),
        day as u8,
    )
    .unwrap_or(time::Date::from_julian_day(0).unwrap());
    let time = time::Time::from_hms(hour as u8, minute as u8, second as u8)
        .unwrap_or(time::Time::MIDNIGHT);
    date.with_time(time).assume_utc().unix_timestamp() as f64 * 1000.0
}

// ── The patch parser (`lib/patch.ts`) ────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDiffCellType {
    Context,
    Removed,
    Added,
    Empty,
}

impl SplitDiffCellType {
    pub fn as_str(&self) -> &'static str {
        match self {
            SplitDiffCellType::Context => "context",
            SplitDiffCellType::Removed => "removed",
            SplitDiffCellType::Added => "added",
            SplitDiffCellType::Empty => "empty",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitDiffCell {
    pub line_no: Option<u32>,
    pub text: String,
    pub cell_type: SplitDiffCellType,
}

impl SplitDiffCell {
    fn empty() -> Self {
        SplitDiffCell {
            line_no: None,
            text: String::new(),
            cell_type: SplitDiffCellType::Empty,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitDiffRow {
    Hunk {
        text: String,
    },
    /// Unchanged lines a diff leaves out between two hunks; `None` when the
    /// diff carries no line numbers to compute it from.
    Gap {
        count: Option<u32>,
    },
    Line {
        left: SplitDiffCell,
        right: SplitDiffCell,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitDiffFile {
    pub old_path: Option<String>,
    pub new_path: Option<String>,
    pub rows: Vec<SplitDiffRow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PendingChangeLine {
    line_no: u32,
    text: String,
}

/// `/dev/null` has no file on that side; `gitPrefix` is git's `a/` or `b/`,
/// not part of the path.
pub fn clean_patch_path(path: &str, git_prefix: &str) -> Option<String> {
    let cleaned = path.split('\t').next().unwrap_or("").trim();
    if cleaned == "/dev/null" {
        return None;
    }
    Some(
        cleaned
            .strip_prefix(git_prefix)
            .unwrap_or(cleaned)
            .to_string(),
    )
}

/// `parseUnifiedPatch`: a unified diff as split rows, or `None` when it holds
/// no line rows.
pub fn parse_unified_patch(text: &str) -> Option<Vec<SplitDiffFile>> {
    let mut files: Vec<SplitDiffFile> = Vec::new();
    let mut current: Option<usize> = None;
    let mut pending_old_path: Option<String> = None;
    let mut old_line_no: u32 = 0;
    let mut new_line_no: u32 = 0;
    // Lines still expected in the current hunk body, from the @@ header counts.
    let mut hunk_old_remaining: u32 = 0;
    let mut hunk_new_remaining: u32 = 0;
    let mut prev_hunk_end: Option<(u32, u32)> = None;
    let mut removed: Vec<PendingChangeLine> = Vec::new();
    let mut added: Vec<PendingChangeLine> = Vec::new();
    let mut change_markers: Vec<String> = Vec::new();
    // Files that had an @@ header: lines before any carry no numbers of their own.
    let mut numbered: Vec<usize> = Vec::new();

    // `text.replace(/\r?\n$/, "")`: without the line break that ends the patch,
    // so the empty string after it is no line.
    let body = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(text);

    macro_rules! flush_changes {
        () => {
            if let Some(index) = current {
                let count = removed.len().max(added.len());
                for i in 0..count {
                    let left = match removed.get(i) {
                        Some(line) => SplitDiffCell {
                            line_no: Some(line.line_no),
                            text: line.text.clone(),
                            cell_type: SplitDiffCellType::Removed,
                        },
                        None => SplitDiffCell::empty(),
                    };
                    let right = match added.get(i) {
                        Some(line) => SplitDiffCell {
                            line_no: Some(line.line_no),
                            text: line.text.clone(),
                            cell_type: SplitDiffCellType::Added,
                        },
                        None => SplitDiffCell::empty(),
                    };
                    files[index].rows.push(SplitDiffRow::Line { left, right });
                }
                for marker in change_markers.drain(..) {
                    files[index].rows.push(SplitDiffRow::Hunk { text: marker });
                }
            }
            removed.clear();
            added.clear();
            change_markers.clear();
        };
    }

    for line in split_lines_crlf(body) {
        let inside_hunk = hunk_old_remaining > 0 || hunk_new_remaining > 0;

        // File headers only appear between hunks, never inside a hunk body.
        if !inside_hunk {
            if let Some(rest) = line.strip_prefix("--- ") {
                flush_changes!();
                pending_old_path = clean_patch_path(rest, "a/");
                continue;
            }
            if let Some(rest) = line.strip_prefix("+++ ") {
                flush_changes!();
                files.push(SplitDiffFile {
                    old_path: pending_old_path.clone(),
                    new_path: clean_patch_path(rest, "b/"),
                    rows: Vec::new(),
                });
                current = Some(files.len() - 1);
                prev_hunk_end = None;
                continue;
            }
        }

        if let Some(hunk) = parse_hunk_header(&line) {
            if current.is_none() {
                files.push(SplitDiffFile {
                    old_path: None,
                    new_path: None,
                    rows: Vec::new(),
                });
                current = Some(files.len() - 1);
            }
            flush_changes!();
            let index = current.expect("a current file");
            if !numbered.contains(&index) {
                numbered.push(index);
            }
            old_line_no = hunk.0;
            new_line_no = hunk.2;
            hunk_old_remaining = hunk.1.unwrap_or(1);
            hunk_new_remaining = hunk.3.unwrap_or(1);
            // A side with no lines in the hunk names the line before it ("-5,0").
            let old_start = if hunk_old_remaining == 0 {
                old_line_no + 1
            } else {
                old_line_no
            };
            let new_start = if hunk_new_remaining == 0 {
                new_line_no + 1
            } else {
                new_line_no
            };
            if let Some((prev_old, prev_new)) = prev_hunk_end {
                let old_gap = old_start.saturating_sub(prev_old);
                let new_gap = new_start.saturating_sub(prev_new);
                if old_gap > 0 || new_gap > 0 {
                    files[index].rows.push(SplitDiffRow::Gap {
                        count: if old_gap == new_gap {
                            Some(old_gap)
                        } else {
                            None
                        },
                    });
                }
            }
            prev_hunk_end = Some((
                old_start + hunk_old_remaining,
                new_start + hunk_new_remaining,
            ));
            files[index]
                .rows
                .push(SplitDiffRow::Hunk { text: line.clone() });
            continue;
        }

        let Some(index) = current else { continue };

        if line.starts_with("\\ ") {
            if !removed.is_empty() || !added.is_empty() {
                change_markers.push(line.clone());
            } else {
                files[index]
                    .rows
                    .push(SplitDiffRow::Hunk { text: line.clone() });
            }
            continue;
        }

        let prefix = line.chars().next().unwrap_or(' ');
        let content: String = line.chars().skip(1).collect();

        // A blank context line may come without its leading space: Git leaves it
        // out under `diff.suppressBlankEmpty`, as does anything that trims line ends.
        let blank_context = line.is_empty() && hunk_old_remaining > 0 && hunk_new_remaining > 0;

        if prefix == ' ' || blank_context {
            flush_changes!();
            files[index].rows.push(SplitDiffRow::Line {
                left: SplitDiffCell {
                    line_no: Some(old_line_no),
                    text: content.clone(),
                    cell_type: SplitDiffCellType::Context,
                },
                right: SplitDiffCell {
                    line_no: Some(new_line_no),
                    text: content,
                    cell_type: SplitDiffCellType::Context,
                },
            });
            old_line_no += 1;
            new_line_no += 1;
            if hunk_old_remaining > 0 {
                hunk_old_remaining -= 1;
            }
            if hunk_new_remaining > 0 {
                hunk_new_remaining -= 1;
            }
        } else if prefix == '-' {
            removed.push(PendingChangeLine {
                line_no: old_line_no,
                text: content,
            });
            old_line_no += 1;
            if hunk_old_remaining > 0 {
                hunk_old_remaining -= 1;
            }
        } else if prefix == '+' {
            added.push(PendingChangeLine {
                line_no: new_line_no,
                text: content,
            });
            new_line_no += 1;
            if hunk_new_remaining > 0 {
                hunk_new_remaining -= 1;
            }
        } else if !line.is_empty() {
            flush_changes!();
            files[index]
                .rows
                .push(SplitDiffRow::Hunk { text: line.clone() });
        }
    }

    flush_changes!();

    // A patch written without @@ headers ("--- a/x", "+++ b/x", then -/+ lines)
    // gives no line numbers; counting from 0 would show made-up ones.
    for (index, file) in files.iter_mut().enumerate() {
        if numbered.contains(&index) {
            continue;
        }
        for row in file.rows.iter_mut() {
            if let SplitDiffRow::Line { left, right } = row {
                left.line_no = None;
                right.line_no = None;
            }
        }
    }

    let parsed: Vec<SplitDiffFile> = files
        .into_iter()
        .filter(|file| {
            file.rows
                .iter()
                .any(|row| matches!(row, SplitDiffRow::Line { .. }))
        })
        .collect();
    if parsed.is_empty() {
        None
    } else {
        Some(parsed)
    }
}

/// `text.split(/\r?\n/)`.
fn split_lines_crlf(text: &str) -> Vec<String> {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_string())
        .collect()
}

/// `/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/`.
fn parse_hunk_header(line: &str) -> Option<(u32, Option<u32>, u32, Option<u32>)> {
    let rest = line.strip_prefix("@@ -")?;
    let digits = |text: &str| -> Option<(u32, usize)> {
        let count = text.chars().take_while(|ch| ch.is_ascii_digit()).count();
        if count == 0 {
            return None;
        }
        Some((text[..count].parse().ok()?, count))
    };
    let (old_start, used) = digits(rest)?;
    let mut rest = &rest[used..];
    let mut old_count = None;
    if let Some(after_comma) = rest.strip_prefix(',') {
        let (count, used) = digits(after_comma)?;
        old_count = Some(count);
        rest = &after_comma[used..];
    }
    let rest = rest.strip_prefix(" +")?;
    let (new_start, used) = digits(rest)?;
    let mut rest = &rest[used..];
    let mut new_count = None;
    if let Some(after_comma) = rest.strip_prefix(',') {
        let (count, used) = digits(after_comma)?;
        new_count = Some(count);
        rest = &after_comma[used..];
    }
    rest.strip_prefix(" @@")?;
    Some((old_start, old_count, new_start, new_count))
}

/// One line of a single-column diff: old and new numbering, whichever applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnifiedDiffLine {
    pub kind: SplitDiffCellType,
    pub text: String,
    pub old_line_no: Option<u32>,
    pub new_line_no: Option<u32>,
}

/// `unifiedDiffLines`: one file's rows as a single column.
pub fn unified_diff_lines(file: &SplitDiffFile) -> Vec<UnifiedDiffRow> {
    let mut lines: Vec<UnifiedDiffRow> = Vec::new();
    for row in &file.rows {
        match row {
            SplitDiffRow::Hunk { .. } => continue,
            SplitDiffRow::Gap { count } => lines.push(UnifiedDiffRow::Gap { count: *count }),
            SplitDiffRow::Line { left, right } => {
                if left.cell_type == SplitDiffCellType::Context
                    && right.cell_type == SplitDiffCellType::Context
                {
                    lines.push(UnifiedDiffRow::Line(UnifiedDiffLine {
                        kind: SplitDiffCellType::Context,
                        text: right.text.clone(),
                        old_line_no: left.line_no,
                        new_line_no: right.line_no,
                    }));
                    continue;
                }
                if left.cell_type != SplitDiffCellType::Empty {
                    lines.push(UnifiedDiffRow::Line(UnifiedDiffLine {
                        kind: SplitDiffCellType::Removed,
                        text: left.text.clone(),
                        old_line_no: left.line_no,
                        new_line_no: None,
                    }));
                }
                if right.cell_type != SplitDiffCellType::Empty {
                    lines.push(UnifiedDiffRow::Line(UnifiedDiffLine {
                        kind: SplitDiffCellType::Added,
                        text: right.text.clone(),
                        old_line_no: None,
                        new_line_no: right.line_no,
                    }));
                }
            }
        }
    }
    lines
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnifiedDiffRow {
    Line(UnifiedDiffLine),
    Gap { count: Option<u32> },
}

/// A gap row's known count as "N unchanged lines" in the UI language.
pub fn diff_gap_label(count: u32, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    if count == 1 {
        t("diff.unchangedLine", &[])
    } else {
        let count = count.to_string();
        t("diff.unchangedLines", &[("count", &count)])
    }
}

/// The fold marker's text: `⋯` alone for an unknown count, else with the label.
pub fn gap_marker_text(count: Option<u32>, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    match count {
        None => "\u{22ef}".to_string(),
        Some(count) => format!("\u{22ef} {}", diff_gap_label(count, t)),
    }
}

/// The file a stacked section is named for: the new path, the one that
/// survives, unless the file was deleted.
pub fn stacked_file_path(file: &SplitDiffFile) -> String {
    if let Some(new_path) = &file.new_path {
        if new_path != "/dev/null" {
            return new_path.clone();
        }
    }
    file.old_path
        .clone()
        .or_else(|| file.new_path.clone())
        .unwrap_or_default()
}

/// `PatchTextView`'s line kind: `@@` is a hunk header, a bare `+`/`-` a change,
/// a `+++`/`---` file header, everything else context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchTextLineKind {
    Hunk,
    Added,
    Removed,
    Context,
}

pub fn patch_text_line_kind(line: &str) -> PatchTextLineKind {
    if line.starts_with("@@") {
        PatchTextLineKind::Hunk
    } else if line.starts_with('+') && !line.starts_with("+++") {
        PatchTextLineKind::Added
    } else if line.starts_with('-') && !line.starts_with("---") {
        PatchTextLineKind::Removed
    } else {
        PatchTextLineKind::Context
    }
}

/// A patch line's background color.
pub fn patch_text_line_background(kind: PatchTextLineKind) -> &'static str {
    match kind {
        PatchTextLineKind::Added => "var(--diff-added-bg)",
        PatchTextLineKind::Removed => "var(--diff-removed-bg)",
        PatchTextLineKind::Hunk => "rgba(96,165,250,0.12)",
        PatchTextLineKind::Context => "transparent",
    }
}

/// A patch line's text color.
pub fn patch_text_line_color(kind: PatchTextLineKind) -> &'static str {
    match kind {
        PatchTextLineKind::Added => "var(--success)",
        PatchTextLineKind::Removed => "var(--danger)",
        PatchTextLineKind::Hunk => "var(--accent)",
        PatchTextLineKind::Context => "var(--text)",
    }
}

/// A patch line's left border.
pub fn patch_text_line_border(kind: PatchTextLineKind) -> &'static str {
    match kind {
        PatchTextLineKind::Added => "3px solid var(--success)",
        PatchTextLineKind::Removed => "3px solid var(--danger)",
        PatchTextLineKind::Hunk => "3px solid var(--accent)",
        PatchTextLineKind::Context => "3px solid transparent",
    }
}

/// A split cell's background.
pub fn split_cell_background(cell_type: SplitDiffCellType) -> &'static str {
    match cell_type {
        SplitDiffCellType::Added => "var(--diff-added-bg)",
        SplitDiffCellType::Removed => "var(--diff-removed-bg)",
        SplitDiffCellType::Empty => "var(--bg-subtle)",
        SplitDiffCellType::Context => "transparent",
    }
}

/// A split cell's marker.
pub fn split_cell_marker(cell_type: SplitDiffCellType) -> &'static str {
    match cell_type {
        SplitDiffCellType::Added => "+",
        SplitDiffCellType::Removed => "-",
        _ => " ",
    }
}

/// A split cell's marker color.
pub fn split_cell_marker_color(cell_type: SplitDiffCellType) -> &'static str {
    match cell_type {
        SplitDiffCellType::Added => "var(--success)",
        SplitDiffCellType::Removed => "var(--danger)",
        _ => "var(--text-dim)",
    }
}

/// A split cell's marker weight: context and empty cells stay regular.
pub fn split_cell_marker_weight(cell_type: SplitDiffCellType) -> u32 {
    match cell_type {
        SplitDiffCellType::Context | SplitDiffCellType::Empty => 400,
        _ => 700,
    }
}

/// The gutter width of a split cell's line number, and of its marker.
pub const SPLIT_CELL_LINE_NO_WIDTH: f64 = 42.0;
pub const SPLIT_CELL_MARKER_WIDTH: f64 = 18.0;
/// `PatchTextView`'s own gutter.
pub const PATCH_TEXT_GUTTER_WIDTH: f64 = 48.0;
/// The two diff panes' scroll boxes.
pub const SPLIT_DIFF_MAX_HEIGHT: f64 = 560.0;
pub const PATCH_TEXT_MAX_HEIGHT: f64 = 520.0;

/// The layout a patch is drawn in: two code columns, or one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchDiffLayout {
    Split,
    Stacked,
}

/// `useIsMobile() ? "stacked" : "split"`.
pub fn patch_diff_layout(is_mobile: bool) -> PatchDiffLayout {
    if is_mobile {
        PatchDiffLayout::Stacked
    } else {
        PatchDiffLayout::Split
    }
}

/// `showHeader`: a multi-file patch names each file; a single-file one only
/// when no tool header names it and the patch carries a path.
pub fn patch_shows_file_header(
    file_count: usize,
    no_tool_header: bool,
    file: &SplitDiffFile,
) -> bool {
    file_count > 1 || (no_tool_header && (file.old_path.is_some() || file.new_path.is_some()))
}

/// A split header's left title: the old path, else the new file's "new file" word.
pub fn split_header_left_title(file: &SplitDiffFile, t: &dyn Fn(&str) -> String) -> String {
    match &file.old_path {
        Some(path) => path.clone(),
        None => t(if file.new_path.is_some() {
            "i18n.newFile"
        } else {
            "i18n.before"
        }),
    }
}

/// A split header's right title: the new path, else the deleted file's word.
pub fn split_header_right_title(file: &SplitDiffFile, t: &dyn Fn(&str) -> String) -> String {
    match &file.new_path {
        Some(path) => path.clone(),
        None => t(if file.old_path.is_some() {
            "i18n.deletedFile"
        } else {
            "i18n.after"
        }),
    }
}

// ── The message text rules ───────────────────────────────────────────────────

/// `replaceUserMessageText`: the first text block carries the new text, an
/// absent one is added in front; images stay where they were.
pub fn replace_user_message_text(message: &UserMessage, text: &str) -> UserMessage {
    let content = match &message.content {
        MessageContent::Text(_) => MessageContent::Text(text.to_string()),
        MessageContent::Blocks(blocks) => {
            let mut next: Vec<AssistantContentBlock> = Vec::new();
            let mut replaced = false;
            for block in blocks {
                match block {
                    AssistantContentBlock::Text(existing) => {
                        if !replaced {
                            next.push(AssistantContentBlock::Text(TextContent {
                                text: text.to_string(),
                            }));
                            replaced = true;
                        } else {
                            let _ = existing;
                        }
                    }
                    other => next.push(other.clone()),
                }
            }
            if !replaced {
                next.insert(
                    0,
                    AssistantContentBlock::Text(TextContent {
                        text: text.to_string(),
                    }),
                );
            }
            MessageContent::Blocks(next)
        }
    };
    UserMessage {
        content,
        timestamp: message.timestamp,
    }
}

/// `haveSameRelevantToolEntries`: every tool call the message names has the
/// same entry in both maps.
pub fn have_same_relevant_tool_entries<T: PartialEq>(
    message: &AgentMessage,
    previous: Option<&std::collections::HashMap<String, T>>,
    next: Option<&std::collections::HashMap<String, T>>,
) -> bool {
    let AgentMessage::Assistant(assistant) = message else {
        return true;
    };
    for block in &assistant.content {
        if let AssistantContentBlock::ToolCall(call) = block {
            let before = previous.and_then(|map| map.get(&call.tool_call_id));
            let after = next.and_then(|map| map.get(&call.tool_call_id));
            if before != after {
                return false;
            }
        }
    }
    true
}

/// `isEmptyThinkingBlock`: a stored thought with no text and nothing deferred.
pub fn is_empty_thinking_block(block: &AssistantContentBlock, is_streaming: bool) -> bool {
    matches!(block, AssistantContentBlock::Thinking(thinking)
        if !thinking.deferred && !is_streaming && thinking.thinking.trim().is_empty())
}

/// `getDisplayableAssistantBlocks`.
pub fn get_displayable_assistant_blocks(
    message: &AssistantMessage,
    is_streaming: bool,
) -> Vec<AssistantContentBlock> {
    message
        .content
        .iter()
        .filter(|block| !is_empty_thinking_block(block, is_streaming))
        .cloned()
        .collect()
}

/// `hasAssistantAnswer`: text with words, an image, or a tool call.
pub fn has_assistant_answer(message: &AssistantMessage) -> bool {
    message.content.iter().any(|block| match block {
        AssistantContentBlock::Text(text) => !text.text.trim().is_empty(),
        AssistantContentBlock::Image(_) | AssistantContentBlock::ToolCall(_) => true,
        AssistantContentBlock::Thinking(_) => false,
    })
}

/// `splitFinalAssistantBlocks`: what the turn shows as its answer, and what it
/// did before it.
pub fn split_final_assistant_blocks(
    message: &AssistantMessage,
    is_streaming: bool,
) -> (Vec<AssistantContentBlock>, Vec<AssistantContentBlock>) {
    let blocks = get_displayable_assistant_blocks(message, is_streaming);
    let last_process_index = blocks.iter().rposition(|block| {
        !matches!(
            block,
            AssistantContentBlock::Text(_) | AssistantContentBlock::Image(_)
        )
    });
    match last_process_index {
        None => (blocks, Vec::new()),
        Some(index) => (blocks[index + 1..].to_vec(), blocks[..=index].to_vec()),
    }
}

/// `collapsesProcessDetails`: process details start collapsed only above a
/// real answer — text or an image in the answer the turn shows.
pub fn collapses_process_details(answer: Option<&AssistantMessage>) -> bool {
    answer.is_some_and(|answer| {
        answer.content.iter().any(|block| match block {
            AssistantContentBlock::Image(_) => true,
            AssistantContentBlock::Text(text) => !text.text.trim().is_empty(),
            _ => false,
        })
    })
}

/// `countToolCallBlocks`.
pub fn count_tool_call_blocks(blocks: &[AssistantContentBlock]) -> usize {
    blocks
        .iter()
        .filter(|block| matches!(block, AssistantContentBlock::ToolCall(_)))
        .count()
}

/// `getUserInputText`: a user message's text, trimmed, or `None` when blank.
pub fn get_user_input_text(message: &AgentMessage) -> Option<String> {
    let AgentMessage::User(user) = message else {
        return None;
    };
    let text = match &user.content {
        MessageContent::Text(text) => text.trim().to_string(),
        MessageContent::Blocks(blocks) => blocks
            .iter()
            .filter_map(|block| match block {
                AssistantContentBlock::Text(text) => Some(text.text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string(),
    };
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// `getMessageText`.
pub fn get_message_text(content: &MessageContent) -> String {
    match content {
        MessageContent::Text(text) => text.clone(),
        MessageContent::Blocks(blocks) => blocks
            .iter()
            .filter_map(|block| match block {
                AssistantContentBlock::Text(text) => Some(text.text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// `getMessageImages`.
pub fn get_message_images(content: &MessageContent) -> Vec<ImageBlock> {
    match content {
        MessageContent::Text(_) => Vec::new(),
        MessageContent::Blocks(blocks) => blocks
            .iter()
            .filter_map(|block| match block {
                AssistantContentBlock::Image(image) => Some(image.clone()),
                _ => None,
            })
            .collect(),
    }
}

/// `safeJson`: `JSON.stringify(value, null, 2)`.
pub fn safe_json(value: &Json) -> String {
    json_pretty(value)
}

/// `getToolCallInputText`.
pub fn get_tool_call_input_text(block: &ToolCallContent) -> String {
    match &block.raw_input {
        Some(raw) => raw.clone(),
        None => json_pretty(&block.input),
    }
}

/// The keys a write's file text may be the whole input of.
pub const WRITE_VIEW_KEYS: [&str; 3] = ["path", "file_path", "content"];

/// `getWrittenFileText`: a write's file text in place of its JSON.
pub fn get_written_file_text(block: &ToolCallContent) -> Option<String> {
    if block.raw_input.is_some() || !is_write_tool_name(&block.tool_name) {
        return None;
    }
    let Json::Object(entries) = &block.input else {
        return None;
    };
    let content = entries
        .iter()
        .find(|(key, _)| key == "content")
        .and_then(|(_, value)| match value {
            Json::Text(text) => Some(text),
            _ => None,
        })?;
    if content.is_empty() {
        return None;
    }
    if entries
        .iter()
        .all(|(key, _)| WRITE_VIEW_KEYS.contains(&key.as_str()))
    {
        Some(content.clone())
    } else {
        None
    }
}

/// `formatCustomType`: a custom message's type, or "extension" when empty.
pub fn format_custom_type(custom_type: &str) -> String {
    if custom_type.is_empty() {
        "extension".to_string()
    } else {
        custom_type.to_string()
    }
}

/// A collapsed custom message's one-line preview: its first 300 units, never
/// half an emoji, whitespace runs collapsed.
pub fn custom_message_preview(text: &str) -> String {
    let cut = slice_text(text, 0, Some(300));
    let collapsed = cut.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.trim().to_string()
}

/// `readImageUnsupportedModel`: the model a `read` result says saw a
/// placeholder instead of its image.
pub fn read_image_unsupported_model(tool_name: &str, details: &Json) -> Option<String> {
    if tool_name != "read" {
        return None;
    }
    let Json::Object(entries) = details else {
        return None;
    };
    let model = entries
        .iter()
        .find(|(key, _)| key == "imageUnsupportedByModel")
        .and_then(|(_, value)| match value {
            Json::Text(text) => Some(text),
            _ => None,
        })?;
    if model.is_empty() {
        None
    } else {
        Some(model.clone())
    }
}

// ── Tool results ─────────────────────────────────────────────────────────────

/// `ResultDiff`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultDiff {
    pub text: String,
}

/// `getResultDiff`: a result's applied patch, or its diff.
pub fn get_result_diff(result: &ToolResultMessage) -> Option<ResultDiff> {
    let Json::Object(entries) = &result.details else {
        return None;
    };
    let string_of = |key: &str| -> Option<String> {
        entries
            .iter()
            .find(|(held, _)| held == key)
            .and_then(|(_, value)| match value {
                Json::Text(text) => Some(text.clone()),
                _ => None,
            })
            .filter(|text| !text.is_empty())
    };
    if let Some(patch) = string_of("patch") {
        return Some(ResultDiff { text: patch });
    }
    if let Some(diff) = string_of("diff") {
        return Some(ResultDiff { text: diff });
    }
    None
}

/// The file a result's patch changed, when it changed exactly one.
pub fn single_patch_path(text: Option<&str>) -> Option<String> {
    let text = text?;
    let files = parse_unified_patch(text)?;
    if files.len() != 1 {
        return None;
    }
    let path = stacked_file_path(&files[0]);
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

/// `isSubagentToolDetails`: `kind: "pi-web-subagent"` and a session id.
pub fn subagent_session_id(details: &Json) -> Option<(String, String, String)> {
    let Json::Object(entries) = details else {
        return None;
    };
    let field = |key: &str| -> Option<String> {
        entries
            .iter()
            .find(|(held, _)| held == key)
            .and_then(|(_, value)| match value {
                Json::Text(text) => Some(text.clone()),
                _ => None,
            })
    };
    if field("kind").as_deref() != Some("pi-web-subagent") {
        return None;
    }
    let session_id = field("sessionId")?;
    Some((
        session_id,
        field("description").unwrap_or_default(),
        field("profile").unwrap_or_default(),
    ))
}

/// The label an opened sub-agent tab takes: its description, else its profile.
pub fn subagent_open_label(description: &str, profile: &str) -> String {
    if description.is_empty() {
        profile.to_string()
    } else {
        description.to_string()
    }
}

/// `applyPatchResultHasFailures`: per-file failures on a normal tool result.
pub fn apply_patch_result_has_failures(details: &Json) -> bool {
    let Json::Object(entries) = details else {
        return false;
    };
    let Some((_, Json::Object(result))) = entries.iter().find(|(key, _)| key == "result") else {
        return false;
    };
    match result
        .iter()
        .find(|(key, _)| key == "failures")
        .map(|(_, value)| value)
    {
        Some(Json::Array(failures)) => !failures.is_empty(),
        _ => false,
    }
}

/// `getApplyPatchInputText`: the patch document inside an apply_patch call.
pub fn get_apply_patch_input_text(input: &Json, raw_input: Option<&str>) -> String {
    if let Json::Object(entries) = input {
        if let Some((_, Json::Text(text))) = entries.iter().find(|(key, _)| key == "input") {
            if !text.is_empty() {
                return text.clone();
            }
        }
    }
    raw_input.unwrap_or("").to_string()
}

// ── The apply_patch diff sources (`lib/apply-patch.ts`) ──────────────────────

/// The row sink both patch sources build their rows through.
struct RowSink {
    rows: Vec<SplitDiffRow>,
    pending_removed: Vec<SplitDiffCell>,
    pending_added: Vec<SplitDiffCell>,
}

impl RowSink {
    fn new() -> Self {
        RowSink {
            rows: Vec::new(),
            pending_removed: Vec::new(),
            pending_added: Vec::new(),
        }
    }

    fn flush_changes(&mut self) {
        let count = self.pending_removed.len().max(self.pending_added.len());
        for i in 0..count {
            let left = self
                .pending_removed
                .get(i)
                .cloned()
                .unwrap_or_else(SplitDiffCell::empty);
            let right = self
                .pending_added
                .get(i)
                .cloned()
                .unwrap_or_else(SplitDiffCell::empty);
            self.rows.push(SplitDiffRow::Line { left, right });
        }
        self.pending_removed.clear();
        self.pending_added.clear();
    }

    fn context(&mut self, text: &str, line_no: Option<u32>) {
        self.flush_changes();
        let cell = SplitDiffCell {
            line_no,
            text: text.to_string(),
            cell_type: SplitDiffCellType::Context,
        };
        self.rows.push(SplitDiffRow::Line {
            left: cell.clone(),
            right: cell,
        });
    }

    fn removed(&mut self, text: &str, line_no: Option<u32>) {
        self.pending_removed.push(SplitDiffCell {
            line_no,
            text: text.to_string(),
            cell_type: SplitDiffCellType::Removed,
        });
    }

    fn added(&mut self, text: &str, line_no: Option<u32>) {
        self.pending_added.push(SplitDiffCell {
            line_no,
            text: text.to_string(),
            cell_type: SplitDiffCellType::Added,
        });
    }

    fn gap(&mut self) {
        self.flush_changes();
        // Only between lines: never before the first one or twice in a row.
        if !self.rows.is_empty() && !matches!(self.rows.last(), Some(SplitDiffRow::Gap { .. })) {
            self.rows.push(SplitDiffRow::Gap { count: None });
        }
    }

    fn finish(&mut self) {
        self.flush_changes();
        // A gap with no line after it (a trailing or still-streaming @@) marks
        // nothing.
        if matches!(self.rows.last(), Some(SplitDiffRow::Gap { .. })) {
            self.rows.pop();
        }
    }
}

/// `parseApplyPatchInput`: a V4A patch document as split diff files, tolerant
/// of truncated (streaming) input.
pub fn parse_apply_patch_input(patch_text: &str) -> Option<Vec<SplitDiffFile>> {
    if !patch_text.contains("*** Begin Patch")
        && !patch_text.contains("*** Add File: ")
        && !patch_text.contains("*** Delete File: ")
        && !patch_text.contains("*** Update File: ")
    {
        return None;
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Operation {
        Add,
        Delete,
        Update,
    }

    let mut files: Vec<SplitDiffFile> = Vec::new();
    let mut current: Option<usize> = None;
    let mut operation: Option<Operation> = None;
    // The sink of the file being read; its rows land in that file on `finish`.
    let mut sink = RowSink::new();

    for raw_line in split_lines_crlf(patch_text) {
        let header = ["Add", "Delete", "Update"].iter().find_map(|name| {
            raw_line
                .strip_prefix(&format!("*** {name} File: "))
                .map(|rest| (*name, rest))
        });
        if let Some((name, rest)) = header {
            let op = match name {
                "Add" => Operation::Add,
                "Delete" => Operation::Delete,
                _ => Operation::Update,
            };
            let file_path = rest.trim().to_string();
            sink.finish();
            if let Some(index) = current {
                files[index].rows = std::mem::take(&mut sink.rows);
            }
            operation = Some(op);
            sink = RowSink::new();
            files.push(SplitDiffFile {
                old_path: if op == Operation::Add {
                    None
                } else {
                    Some(file_path.clone())
                },
                new_path: if op == Operation::Delete {
                    None
                } else {
                    Some(file_path)
                },
                rows: Vec::new(),
            });
            current = Some(files.len() - 1);
            continue;
        }

        if let Some(move_path) = raw_line.strip_prefix("*** Move to: ") {
            let move_path = move_path.trim().to_string();
            if let (Some(index), Some(Operation::Update)) = (current, operation) {
                files[index].new_path = Some(move_path);
            }
            continue;
        }

        let Some(index) = current else { continue };
        if raw_line.starts_with("*** ") {
            continue; // Begin/End Patch markers
        }
        let current_operation = operation.unwrap_or(Operation::Update);
        // Each @@ starts a chunk at another place in the file. It carries no
        // line numbers, so the gap before a later chunk has no count.
        if current_operation == Operation::Update && raw_line.starts_with("@@") {
            sink.gap();
            continue;
        }

        match current_operation {
            Operation::Update => {
                let prefix = raw_line.chars().next().unwrap_or(' ');
                let content: String = raw_line.chars().skip(1).collect();
                match prefix {
                    '+' => sink.added(&content, None),
                    '-' => sink.removed(&content, None),
                    ' ' => sink.context(&content, None),
                    _ if !raw_line.is_empty() => sink.context(&raw_line, None),
                    _ => {}
                }
            }
            Operation::Add => {
                if raw_line.is_empty() {
                    continue;
                }
                let text = raw_line.strip_prefix('+').unwrap_or(&raw_line).to_string();
                sink.added(&text, None);
            }
            Operation::Delete => {
                if raw_line.is_empty() {
                    continue;
                }
                let text = raw_line.strip_prefix('-').unwrap_or(&raw_line).to_string();
                sink.removed(&text, None);
            }
        }
        let _ = index;
    }
    sink.finish();
    if let Some(index) = current {
        files[index].rows = std::mem::take(&mut sink.rows);
    }

    let parsed: Vec<SplitDiffFile> = files
        .into_iter()
        .filter(|file| !file.rows.is_empty())
        .collect();
    if parsed.is_empty() {
        None
    } else {
        Some(parsed)
    }
}

/// `applyPatchPreviewToFiles`: the extension's applied-result preview as split
/// diff files, keeping its real line numbers.
pub fn apply_patch_preview_to_files(preview: &Json) -> Option<Vec<SplitDiffFile>> {
    let Json::Object(entries) = preview else {
        return None;
    };
    let raw_files = entries
        .iter()
        .find(|(key, _)| key == "files")
        .map(|(_, value)| value)?;
    let Json::Array(raw_files) = raw_files else {
        return None;
    };

    let mut files: Vec<SplitDiffFile> = Vec::new();
    for raw_file in raw_files {
        let Json::Object(entry) = raw_file else {
            continue;
        };
        let field = |key: &str| -> Option<String> {
            entry
                .iter()
                .find(|(held, _)| held == key)
                .and_then(|(_, value)| match value {
                    Json::Text(text) => Some(text.clone()),
                    _ => None,
                })
        };
        let (Some(file_path), Some(diff)) = (field("filePath"), field("diff")) else {
            continue;
        };
        let mut sink = RowSink::new();
        for line in split_lines_crlf(&diff) {
            let Some((marker, line_no, text)) = parse_preview_line(&line) else {
                continue;
            };
            match marker {
                '+' => sink.added(&text, Some(line_no)),
                '-' => sink.removed(&text, Some(line_no)),
                _ => sink.context(&text, Some(line_no)),
            }
        }
        sink.finish();
        let operation = field("operation").unwrap_or_default();
        let is_add = operation == "add";
        let is_delete = operation == "delete";
        let move_path = field("movePath");
        files.push(SplitDiffFile {
            old_path: if is_add {
                None
            } else {
                Some(file_path.clone())
            },
            new_path: if is_delete {
                None
            } else {
                Some(move_path.unwrap_or_else(|| file_path.clone()))
            },
            rows: sink.rows,
        });
    }

    let parsed: Vec<SplitDiffFile> = files
        .into_iter()
        .filter(|file| !file.rows.is_empty())
        .collect();
    if parsed.is_empty() {
        None
    } else {
        Some(parsed)
    }
}

/// `/^([+\- ])\s*(\d+) (.*)$/`: the preview's `+12 text` / `-3 text` lines.
fn parse_preview_line(line: &str) -> Option<(char, u32, String)> {
    let marker = line.chars().next()?;
    if !matches!(marker, '+' | '-' | ' ') {
        return None;
    }
    let rest = line[marker.len_utf8()..].trim_start();
    let digits = rest.chars().take_while(|ch| ch.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let line_no: u32 = rest[..digits].parse().ok()?;
    let after = rest[digits..].strip_prefix(' ')?;
    Some((marker, line_no, after.to_string()))
}

// ── An edit's own diff, before its result (`lib/edit-preview.ts`) ────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditPair {
    pub old_text: String,
    pub new_text: String,
}

/// `editPreviewEdits`: `edits` as an array, a JSON string of one, or a single
/// edit object, plus the legacy top-level `oldText` / `newText`.
pub fn edit_preview_edits(input: &Json) -> Option<Vec<EditPair>> {
    let Json::Object(entries) = input else {
        return None;
    };
    let field = |key: &str| {
        entries
            .iter()
            .find(|(held, _)| held == key)
            .map(|(_, value)| value)
    };

    let is_pair = |value: &Json| -> bool {
        let Json::Object(fields) = value else {
            return false;
        };
        let is_text = |key: &str| {
            fields
                .iter()
                .any(|(held, field_value)| held == key && matches!(field_value, Json::Text(_)))
        };
        is_text("oldText") && is_text("newText")
    };
    let pair_of = |value: &Json| -> EditPair {
        let Json::Object(fields) = value else {
            return EditPair {
                old_text: String::new(),
                new_text: String::new(),
            };
        };
        let text_of = |key: &str| {
            fields
                .iter()
                .find(|(held, _)| held == key)
                .and_then(|(_, value)| match value {
                    Json::Text(text) => Some(text.clone()),
                    _ => None,
                })
                .unwrap_or_default()
        };
        EditPair {
            old_text: text_of("oldText"),
            new_text: text_of("newText"),
        }
    };

    let mut list: Vec<Json> = Vec::new();
    if let Some(edits) = field("edits") {
        match edits {
            Json::Text(raw) => {
                // `JSON.parse`; a failed parse leaves it as it was.
                if let Some(parsed) = parse_json_value(raw) {
                    if is_pair(&parsed) {
                        list.push(parsed);
                    } else if let Json::Array(items) = parsed {
                        list.extend(items);
                    } else {
                        list.push(parsed);
                    }
                }
            }
            Json::Array(items) => list.extend(items.clone()),
            other if is_pair(other) => list.push(other.clone()),
            _ => {}
        }
    }
    if field("oldText").is_some_and(|value| matches!(value, Json::Text(_)))
        && field("newText").is_some_and(|value| matches!(value, Json::Text(_)))
    {
        list.push(Json::Object(vec![
            (
                "oldText".to_string(),
                field("oldText").cloned().unwrap_or(Json::Null),
            ),
            (
                "newText".to_string(),
                field("newText").cloned().unwrap_or(Json::Null),
            ),
        ]));
    }
    if list.is_empty() || !list.iter().all(is_pair) {
        return None;
    }
    Some(list.iter().map(pair_of).collect())
}

/// `JSON.parse` for the edit arguments: a small reader for the value shapes
/// this file meets (objects, arrays, strings, numbers, booleans, null).
pub fn parse_json_value(text: &str) -> Option<Json> {
    struct Reader<'a> {
        bytes: &'a [u8],
        text: &'a str,
        at: usize,
    }
    impl<'a> Reader<'a> {
        fn skip_space(&mut self) {
            while self.at < self.bytes.len() && self.bytes[self.at].is_ascii_whitespace() {
                self.at += 1;
            }
        }
        fn value(&mut self) -> Option<Json> {
            self.skip_space();
            match self.bytes.get(self.at)? {
                b'{' => {
                    self.at += 1;
                    let mut entries = Vec::new();
                    self.skip_space();
                    if self.bytes.get(self.at) == Some(&b'}') {
                        self.at += 1;
                        return Some(Json::Object(entries));
                    }
                    loop {
                        self.skip_space();
                        let key = self.string()?;
                        self.skip_space();
                        if self.bytes.get(self.at) != Some(&b':') {
                            return None;
                        }
                        self.at += 1;
                        let value = self.value()?;
                        entries.push((key, value));
                        self.skip_space();
                        match self.bytes.get(self.at) {
                            Some(b',') => self.at += 1,
                            Some(b'}') => {
                                self.at += 1;
                                return Some(Json::Object(entries));
                            }
                            _ => return None,
                        }
                    }
                }
                b'[' => {
                    self.at += 1;
                    let mut items = Vec::new();
                    self.skip_space();
                    if self.bytes.get(self.at) == Some(&b']') {
                        self.at += 1;
                        return Some(Json::Array(items));
                    }
                    loop {
                        items.push(self.value()?);
                        self.skip_space();
                        match self.bytes.get(self.at) {
                            Some(b',') => self.at += 1,
                            Some(b']') => {
                                self.at += 1;
                                return Some(Json::Array(items));
                            }
                            _ => return None,
                        }
                    }
                }
                b'"' => Some(Json::Text(self.string()?)),
                b't' if self.text[self.at..].starts_with("true") => {
                    self.at += 4;
                    Some(Json::Bool(true))
                }
                b'f' if self.text[self.at..].starts_with("false") => {
                    self.at += 5;
                    Some(Json::Bool(false))
                }
                b'n' if self.text[self.at..].starts_with("null") => {
                    self.at += 4;
                    Some(Json::Null)
                }
                _ => {
                    let start = self.at;
                    while self.at < self.bytes.len()
                        && matches!(
                            self.bytes[self.at],
                            b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
                        )
                    {
                        self.at += 1;
                    }
                    let number: f64 = self.text[start..self.at].parse().ok()?;
                    Some(Json::Number(number))
                }
            }
        }
        fn string(&mut self) -> Option<String> {
            if self.bytes.get(self.at) != Some(&b'"') {
                return None;
            }
            self.at += 1;
            let mut out = String::new();
            loop {
                let byte = *self.bytes.get(self.at)?;
                match byte {
                    b'"' => {
                        self.at += 1;
                        return Some(out);
                    }
                    b'\\' => {
                        self.at += 1;
                        let escape = *self.bytes.get(self.at)?;
                        self.at += 1;
                        match escape {
                            b'"' => out.push('"'),
                            b'\\' => out.push('\\'),
                            b'/' => out.push('/'),
                            b'b' => out.push('\u{08}'),
                            b'f' => out.push('\u{0c}'),
                            b'n' => out.push('\n'),
                            b'r' => out.push('\r'),
                            b't' => out.push('\t'),
                            b'u' => {
                                let hex = self.text.get(self.at..self.at + 4)?;
                                let code = u32::from_str_radix(hex, 16).ok()?;
                                self.at += 4;
                                out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                            }
                            _ => return None,
                        }
                    }
                    _ => {
                        let ch = self.text[self.at..].chars().next()?;
                        self.at += ch.len_utf8();
                        out.push(ch);
                    }
                }
            }
        }
    }
    let mut reader = Reader {
        bytes: text.as_bytes(),
        text,
        at: 0,
    };
    let value = reader.value()?;
    reader.skip_space();
    if reader.at == reader.bytes.len() {
        Some(value)
    } else {
        None
    }
}

/// `editPreviewFile`: the diff an edit's arguments make, without line numbers.
pub fn edit_preview_file(input: &Json) -> Option<SplitDiffFile> {
    let edits = edit_preview_edits(input)?;
    let Json::Object(entries) = input else {
        return None;
    };
    let string_field = |key: &str| -> Option<String> {
        entries
            .iter()
            .find(|(held, _)| held == key)
            .and_then(|(_, value)| match value {
                Json::Text(text) => Some(text.clone()),
                _ => None,
            })
    };
    let path = string_field("path").or_else(|| string_field("file_path"));

    let mut rows: Vec<SplitDiffRow> = Vec::new();
    let mut line_rows = 0usize;
    let mut full = false;
    let push_gap = |rows: &mut Vec<SplitDiffRow>, count: Option<u32>| {
        if let Some(SplitDiffRow::Gap { count: held }) = rows.last_mut() {
            *held = match (*held, count) {
                (Some(held), Some(count)) => Some(held + count),
                _ => None,
            };
        } else {
            rows.push(SplitDiffRow::Gap { count });
        }
    };
    let push_line = |rows: &mut Vec<SplitDiffRow>,
                     line_rows: &mut usize,
                     full: &mut bool,
                     left: SplitDiffCell,
                     right: SplitDiffCell|
     -> bool {
        if *line_rows >= EDIT_PREVIEW_MAX_ROWS {
            if !*full {
                push_gap(rows, None);
            }
            *full = true;
            return false;
        }
        rows.push(SplitDiffRow::Line { left, right });
        *line_rows += 1;
        true
    };
    let push_context = |rows: &mut Vec<SplitDiffRow>,
                        line_rows: &mut usize,
                        full: &mut bool,
                        text: &str|
     -> bool {
        let cell = SplitDiffCell {
            line_no: None,
            text: clip_line(text),
            cell_type: SplitDiffCellType::Context,
        };
        push_line(rows, line_rows, full, cell.clone(), cell)
    };

    for (index, edit) in edits.iter().enumerate() {
        if full {
            break;
        }
        // Edits are separate places in the file, how far apart unknown.
        if index > 0 {
            push_gap(&mut rows, None);
        }
        let old_text: TextLines = text_lines(&edit.old_text);
        let new_text: TextLines = text_lines(&edit.new_text);
        let old_lines = &old_text.lines;
        let new_lines = &new_text.lines;
        let mut start = 0usize;
        while start < old_lines.len()
            && start < new_lines.len()
            && same_line(&old_text, start, &new_text, start)
        {
            start += 1;
        }
        let mut old_end = old_lines.len();
        let mut new_end = new_lines.len();
        while old_end > start
            && new_end > start
            && same_line(&old_text, old_end - 1, &new_text, new_end - 1)
        {
            old_end -= 1;
            new_end -= 1;
        }

        let leading_hidden = start.saturating_sub(EDIT_PREVIEW_CONTEXT_LINES);
        if leading_hidden > 0 {
            push_gap(&mut rows, Some(leading_hidden as u32));
        }
        let mut i = leading_hidden;
        while i < start {
            if !push_context(&mut rows, &mut line_rows, &mut full, &old_lines[i]) {
                break;
            }
            i += 1;
        }

        let changed = (old_end - start).max(new_end - start);
        for i in 0..changed {
            let removed = if start + i < old_end {
                Some(&old_lines[start + i])
            } else {
                None
            };
            let added = if start + i < new_end {
                Some(&new_lines[start + i])
            } else {
                None
            };
            let left = match removed {
                None => SplitDiffCell::empty(),
                Some(text) => SplitDiffCell {
                    line_no: None,
                    text: clip_line(text),
                    cell_type: SplitDiffCellType::Removed,
                },
            };
            let right = match added {
                None => SplitDiffCell::empty(),
                Some(text) => SplitDiffCell {
                    line_no: None,
                    text: clip_line(text),
                    cell_type: SplitDiffCellType::Added,
                },
            };
            if !push_line(&mut rows, &mut line_rows, &mut full, left, right) {
                break;
            }
        }

        let trailing = old_lines.len() - old_end;
        let trailing_shown = trailing.min(EDIT_PREVIEW_CONTEXT_LINES);
        let mut i = 0usize;
        while i < trailing_shown
            && push_context(
                &mut rows,
                &mut line_rows,
                &mut full,
                &old_lines[old_end + i],
            )
        {
            i += 1;
        }
        if !full && trailing > trailing_shown {
            push_gap(&mut rows, Some((trailing - trailing_shown) as u32));
        }
    }

    if !rows
        .iter()
        .any(|row| matches!(row, SplitDiffRow::Line { .. }))
    {
        return None;
    }
    Some(SplitDiffFile {
        old_path: path.clone(),
        new_path: path,
        rows,
    })
}

// ── Codemode cards (`lib/codemode-view.ts`) ─────────────────────────────────

pub const CODEMODE_TOOL_NAME: &str = "codemode";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodemodeCallStatus {
    Running,
    Ok,
    Error,
    Cancelled,
}

impl CodemodeCallStatus {
    /// `CodemodeCallStatus`'s own strings (`lib/codemode-view.ts` line 9).
    pub fn as_str(&self) -> &'static str {
        match self {
            CodemodeCallStatus::Running => "running",
            CodemodeCallStatus::Ok => "ok",
            CodemodeCallStatus::Error => "error",
            CodemodeCallStatus::Cancelled => "cancelled",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "running" => Some(CodemodeCallStatus::Running),
            "ok" => Some(CodemodeCallStatus::Ok),
            "error" => Some(CodemodeCallStatus::Error),
            "cancelled" => Some(CodemodeCallStatus::Cancelled),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodemodeCallView {
    pub id: String,
    pub name: String,
    /// Compact JSON of the arguments, already truncated by the SDK.
    pub args: String,
    pub status: CodemodeCallStatus,
    pub duration_ms: Option<f64>,
    pub error: Option<String>,
    /// Cost in USD of a `models.*` call.
    pub cost: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct CodemodeCalls {
    pub calls: Vec<CodemodeCallView>,
    /// Earlier calls a progress snapshot left out.
    pub omitted: usize,
}

/// `finiteNumber`: a finite number, else `None`.
fn finite_number(value: &Json) -> Option<f64> {
    match value {
        Json::Number(number) if number.is_finite() => Some(*number),
        _ => None,
    }
}

/// `codemodeScript`: the script of a codemode call, or `None`.
pub fn codemode_script(input: &Json) -> Option<String> {
    let Json::Object(entries) = input else {
        return None;
    };
    entries
        .iter()
        .find(|(key, _)| key == "code")
        .and_then(|(_, value)| match value {
            Json::Text(code) => Some(code.clone()),
            _ => None,
        })
}

/// `toCall`.
pub fn codemode_call_view(value: &Json) -> Option<CodemodeCallView> {
    let Json::Object(entries) = value else {
        return None;
    };
    let text = |key: &str| -> Option<&str> {
        entries
            .iter()
            .find(|(held, _)| held == key)
            .and_then(|(_, value)| match value {
                Json::Text(text) => Some(text.as_str()),
                _ => None,
            })
    };
    let name = text("name")?.to_string();
    let status = text("status")
        .and_then(CodemodeCallStatus::from_str)
        .unwrap_or(CodemodeCallStatus::Ok);
    let number = |key: &str| {
        entries
            .iter()
            .find(|(held, _)| held == key)
            .and_then(|(_, value)| finite_number(value))
    };
    let cost = number("cost").filter(|cost| *cost > 0.0);
    Some(CodemodeCallView {
        id: text("id").unwrap_or("").to_string(),
        name,
        args: text("args").unwrap_or("").to_string(),
        status,
        duration_ms: number("durationMs"),
        error: text("error")
            .filter(|error| !error.is_empty())
            .map(str::to_string),
        cost,
    })
}

/// `codemodeCalls`: the nested calls of a result's or snapshot's details.
pub fn codemode_calls(details: &Json) -> CodemodeCalls {
    let Json::Object(entries) = details else {
        return CodemodeCalls::default();
    };
    let Some((_, Json::Array(raw_calls))) = entries.iter().find(|(key, _)| key == "calls") else {
        return CodemodeCalls::default();
    };
    let calls: Vec<CodemodeCallView> = raw_calls.iter().filter_map(codemode_call_view).collect();
    let omitted = entries
        .iter()
        .find(|(key, _)| key == "omittedCalls")
        .and_then(|(_, value)| finite_number(value))
        .filter(|value| *value > 0.0)
        .map(|value| value.floor() as usize)
        .unwrap_or(0);
    CodemodeCalls { calls, omitted }
}

/// `SCRIPT_HEADER`: `Script completed|failed`, the wall time, `Output:`.
fn codemode_header_of(text: &str) -> bool {
    let mut lines = text.split('\n');
    let Some(first) = lines.next() else {
        return false;
    };
    if !(first.starts_with("Script completed") || first.starts_with("Script failed")) {
        return false;
    }
    let Some(second) = lines.next() else {
        return false;
    };
    let Some(wall_time) = second.strip_prefix("Wall time ") else {
        return false;
    };
    let Some(wall_time) = wall_time.strip_suffix(" seconds") else {
        return false;
    };
    if wall_time.is_empty() || !wall_time.chars().all(|ch| ch.is_ascii_digit() || ch == '.') {
        return false;
    }
    lines.next() == Some("Output:")
}

/// `stripCodemodeHeader`: a codemode result's content without its header.
pub fn strip_codemode_header(content: &[AssistantContentBlock]) -> Vec<AssistantContentBlock> {
    match content.split_first() {
        Some((AssistantContentBlock::Text(text), rest)) if codemode_header_of(&text.text) => {
            rest.to_vec()
        }
        _ => content.to_vec(),
    }
}

/// `formatCodemodeDuration`.
pub fn format_codemode_duration(ms: Option<f64>) -> String {
    match ms {
        None => String::new(),
        Some(ms) if ms < 1000.0 => format!("{}ms", ms.round() as i64),
        Some(ms) => format!("{:.1}s", ms / 1000.0),
    }
}

/// `formatCodemodeCost`: cents for larger amounts, two significant digits for
/// the fractions of a cent classifier calls cost.
pub fn format_codemode_cost(cost: f64) -> String {
    if cost >= 0.01 {
        format!("${cost:.2}")
    } else if cost > 0.0 {
        // JS toPrecision(2): two significant digits, plain notation here.
        let decimals = (1.0 - cost.log10().floor()) as usize;
        format!("${cost:.decimals$}")
    } else {
        "$0.00".to_string()
    }
}

/// `codemodeTotalCost`: the total of the script's priced model calls, when
/// more than one reported a cost.
pub fn codemode_total_cost(calls: &[CodemodeCallView]) -> Option<f64> {
    let priced: Vec<f64> = calls.iter().filter_map(|call| call.cost).collect();
    if priced.len() > 1 {
        Some(priced.iter().sum())
    } else {
        None
    }
}

/// `codemodeScriptPreview`: the script's first line that says what it does,
/// blank lines and the `// @options:` line skipped.
pub fn codemode_script_preview(code: &str) -> String {
    for line in split_lines_crlf(code) {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !trimmed.starts_with("// @options:") {
            return trimmed.to_string();
        }
    }
    String::new()
}

/// `PROGRESS_ARGS_LENGTH`: a running call's arguments stop here in the status line.
pub const CODEMODE_PROGRESS_ARGS_LENGTH: usize = 120;

/// `getCodemodeProgress`: the newest running call, else the newest one.
pub fn get_codemode_progress(partial_result: &Json) -> Option<String> {
    let Json::Object(entries) = partial_result else {
        return None;
    };
    let details = entries
        .iter()
        .find(|(key, _)| key == "details")
        .map(|(_, value)| value)
        .unwrap_or(partial_result);
    let CodemodeCalls { calls, .. } = codemode_calls(details);
    let call = calls
        .iter()
        .rev()
        .find(|call| call.status == CodemodeCallStatus::Running)
        .or_else(|| calls.last())?;
    let mut args = call.args.clone();
    let chars: Vec<char> = args.chars().collect();
    if chars.len() > CODEMODE_PROGRESS_ARGS_LENGTH {
        let mut end = CODEMODE_PROGRESS_ARGS_LENGTH - 3;
        // Do not cut a surrogate pair in half.
        if end >= 1 && is_high_surrogate(chars[end - 1] as u32 as u16) {
            end -= 1;
        }
        args = format!("{}...", chars[..end].iter().collect::<String>());
    }
    if args.is_empty() {
        Some(call.name.clone())
    } else {
        Some(format!("{} {}", call.name, args))
    }
}

/// `codemodeCallCount === 1 ? callCountOne : callCount(count)`.
pub fn codemode_call_count_key(count: usize) -> &'static str {
    if count == 1 {
        "codemode.callCountOne"
    } else {
        "codemode.callCount"
    }
}

// ── The stats line ───────────────────────────────────────────────────────────

/// One count of the stats line; `before`/`after` are copied and read aloud,
/// not shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatPart {
    pub text: String,
    pub icon: Option<StatIcon>,
    pub before: Option<String>,
    pub after: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatIcon {
    Up,
    Down,
    Clock,
}

impl StatIcon {
    pub fn path(&self) -> &'static str {
        match self {
            StatIcon::Up => "M6 10.5V1.5M2.5 5 6 1.5 9.5 5",
            StatIcon::Down => "M6 1.5v9M2.5 7 6 10.5 9.5 7",
            StatIcon::Clock => "M6 1.25a4.75 4.75 0 1 0 0 9.5 4.75 4.75 0 1 0 0-9.5M6 3.5V6l1.75 1",
        }
    }

    /// The icon's box: the clock is a pixel larger.
    pub fn size(&self) -> f64 {
        match self {
            StatIcon::Clock => 10.0,
            _ => 9.0,
        }
    }

    /// The icon's baseline shift.
    pub fn vertical_align(&self) -> &'static str {
        match self {
            StatIcon::Clock => "-0.1em",
            _ => "-0.05em",
        }
    }

    /// The room after the icon.
    pub fn margin_right(&self) -> f64 {
        match self {
            StatIcon::Clock => 3.0,
            _ => 1.0,
        }
    }
}

/// Unseen but still text: font-size 0 stays in a copied selection.
pub const HIDDEN_STAT_TEXT_FONT_SIZE: f64 = 0.0;

/// `formatUsage`: pi's TUI footer, `↑1.2k ↓567 R8.9k W12`, plus the cost.
pub fn format_usage(usage: &AgentUsage) -> Vec<StatPart> {
    let mut parts: Vec<StatPart> = Vec::new();
    if usage.input > 0 {
        parts.push(StatPart {
            text: format_notice_tokens(usage.input as f64),
            icon: Some(StatIcon::Up),
            before: Some("\u{2191}".to_string()),
            after: None,
        });
    }
    if usage.output > 0 {
        parts.push(StatPart {
            text: format_notice_tokens(usage.output as f64),
            icon: Some(StatIcon::Down),
            before: Some("\u{2193}".to_string()),
            after: None,
        });
    }
    if usage.cache_read > 0 {
        parts.push(StatPart {
            text: format!("R{}", format_notice_tokens(usage.cache_read as f64)),
            icon: None,
            before: None,
            after: None,
        });
    }
    if usage.cache_write > 0 {
        parts.push(StatPart {
            text: format!("W{}", format_notice_tokens(usage.cache_write as f64)),
            icon: None,
            before: None,
            after: None,
        });
    }
    if usage.cost_total > 0.0 {
        parts.push(StatPart {
            text: format!("${:.4}", usage.cost_total),
            icon: None,
            before: None,
            after: None,
        });
    }
    parts
}

/// `formatDurationPart`: "took 12s" as a clock and "12s", the words around the
/// time kept as hidden text wherever the language puts them.
pub fn format_duration_part(label: &str, time: &str) -> StatPart {
    match label.find(time) {
        None => StatPart {
            text: label.to_string(),
            icon: None,
            before: None,
            after: None,
        },
        Some(index) => StatPart {
            text: time.to_string(),
            icon: Some(StatIcon::Clock),
            before: Some(label[..index].to_string()),
            after: Some(label[index + time.len()..].to_string()),
        },
    }
}

/// The assistant's stats line: its usage, `·`, the turn's time; an abort leads.
pub fn assistant_stats(
    usage: Option<&AgentUsage>,
    aborted: bool,
    turn_duration_ms: Option<f64>,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Vec<StatPart> {
    let mut stats = match usage {
        Some(usage) => format_usage(usage),
        None => Vec::new(),
    };
    // A stop leads the line it ended on: "Stopped · ↑1.2k ↓567 · 12s". The
    // separator is decided before the unshift, as the source's argument list is
    // evaluated before `unshift` runs.
    if aborted {
        let had_parts = !stats.is_empty();
        stats.insert(
            0,
            StatPart {
                text: t("chat.operationAborted", &[]),
                icon: None,
                before: None,
                after: None,
            },
        );
        if had_parts {
            stats.insert(
                1,
                StatPart {
                    text: "\u{b7}".to_string(),
                    icon: None,
                    before: None,
                    after: None,
                },
            );
        }
    }
    if let Some(turn_duration_ms) = turn_duration_ms {
        if !stats.is_empty() {
            stats.push(StatPart {
                text: "\u{b7}".to_string(),
                icon: None,
                before: None,
                after: None,
            });
        }
        let time = format_turn_duration(turn_duration_ms);
        let label = t("chat.turnDuration", &[("time", &time)]);
        stats.push(format_duration_part(&label, &time));
    }
    stats
}

// ── Tool durations and step starts (`lib/step-start.ts`) ────────────────────

/// Below this a tool card shows no time: it would read 0.0s on every quick read.
pub const TOOL_DURATION_MIN_MS: f64 = 100.0;

/// A tool's run time as the pi CLI's "Took" writes it: 2.4s, then 3m 5s, then
/// 1h 2m 5s.
pub fn format_tool_duration(ms: f64) -> String {
    let seconds = ms / 1000.0;
    if seconds < 60.0 {
        return format!("{seconds:.1}s");
    }
    let total_seconds = seconds.floor() as i64;
    let minutes = total_seconds / 60;
    let remainder = total_seconds % 60;
    if minutes < 60 {
        format!("{minutes}m {remainder}s")
    } else {
        format!("{}h {}m {remainder}s", minutes / 60, minutes % 60)
    }
}

/// `toolCallStartTimes`: when each of a message's tool calls started, from the
/// results' timestamps and durations. Calls that ran in parallel share the
/// earliest start of their batch.
#[allow(unused_assignments)] // the last `close_batch!()` resets the batch it just drained
pub fn tool_call_start_times(
    message: &AssistantMessage,
    tool_results: Option<&std::collections::HashMap<String, ToolResultMessage>>,
) -> std::collections::HashMap<String, f64> {
    let mut starts: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
    let Some(tool_results) = tool_results else {
        return starts;
    };
    let message_start = recorded_ms(message.timestamp);
    let mut batch: Vec<String> = Vec::new();
    let mut batch_start = f64::INFINITY;
    let mut previous_end: Option<f64> = None;
    macro_rules! close_batch {
        () => {
            for id in batch.drain(..) {
                starts.insert(id, batch_start);
            }
            batch_start = f64::INFINITY;
        };
    }
    for block in &message.content {
        let AssistantContentBlock::ToolCall(call) = block else {
            continue;
        };
        let Some(result) = tool_results.get(&call.tool_call_id) else {
            continue;
        };
        let end = recorded_ms(result.timestamp);
        let duration = recorded_ms(result.duration_ms);
        let (Some(end), Some(duration)) = (end, duration) else {
            close_batch!();
            previous_end = None;
            if let Some(message_start) = message_start {
                starts.insert(call.tool_call_id.clone(), message_start);
            }
            continue;
        };
        if previous_end.is_none_or(|previous| end - previous >= duration) {
            close_batch!();
        }
        batch.push(call.tool_call_id.clone());
        batch_start = batch_start.min(end - duration);
        previous_end = Some(end);
    }
    close_batch!();
    starts
}

/// `formatStepStart`: a step's start to the second, with the date on another
/// day.
pub fn format_step_start(ms: f64, now_ms: f64, locale: &str) -> String {
    let then = civil_parts(ms);
    let now = civil_parts(now_ms);
    let time = format!("{:02}:{:02}:{:02}", then.hour, then.minute, then.second);
    if (then.year, then.month, then.day) == (now.year, now.month, now.day) {
        return time;
    }
    let month = month_short(locale, then.month);
    let date = if then.year != now.year {
        match locale {
            "zh-CN" | "zh-TW" | "ko" => format!("{}{}日 {}", then.year, month, then.day),
            _ => format!("{month} {}, {}", then.day, then.year),
        }
    } else {
        match locale {
            "zh-CN" | "zh-TW" | "ko" => format!("{}{}日", month, then.day),
            "ru" => format!("{} {}", then.day, month),
            _ => format!("{month} {}", then.day),
        }
    };
    format!("{date} {time}")
}

/// The title a step's duration carries: its start time.
pub fn step_started_title(
    started_at: Option<f64>,
    now_ms: f64,
    locale: &str,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Option<String> {
    let started_at = started_at?;
    let time = format_step_start(started_at, now_ms, locale);
    Some(t("chat.stepStarted", &[("time", &time)]))
}

/// `ToolClockTime`: a running call's time, redrawn each second, `None` below
/// the minimum.
pub fn tool_clock_time(clock: &ToolClock, now_ms: f64) -> Option<String> {
    let ms = tool_clock_ms(*clock, now_ms);
    if ms < TOOL_DURATION_MIN_MS {
        return None;
    }
    Some(format_tool_duration(ms))
}

/// The clock's interval, in ms.
pub const TOOL_CLOCK_TICK_MS: u64 = 1000;

// ── Session reference blocks (`lib/session-reference-block.ts`) ─────────────

pub const SESSION_REFERENCE_TAG: &str = "session-reference";

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SessionReferenceView {
    pub title: String,
    pub id: String,
    pub path: String,
    pub cwd: String,
    pub modified: String,
    /// Messages on the referenced branch; `None` when the block records no count.
    pub messages: Option<u32>,
    /// Messages the transcript left out of its middle; 0 when it kept them all.
    pub omitted: u32,
    /// What the model read: the text between the tags, minus its outer newlines.
    pub body: String,
    /// The tag pair as stored, for a copy that keeps the message whole.
    pub raw: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageSegment {
    Text(String),
    Reference(SessionReferenceView),
}

fn unescape_attribute(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn attributes_of(source: &str) -> Vec<(String, String)> {
    let mut attributes: Vec<(String, String)> = Vec::new();
    let mut rest = source;
    while let Some(equals) = rest.find("=\"") {
        // The name is the run of `[a-zA-Z-]` right before the equals.
        let before = &rest[..equals];
        let name: String = before
            .chars()
            .rev()
            .take_while(|ch| ch.is_ascii_alphabetic() || *ch == '-')
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let after = &rest[equals + 2..];
        let Some(close) = after.find('"') else { break };
        if !name.is_empty() {
            attributes.push((name, unescape_attribute(&after[..close])));
        }
        rest = &after[close + 1..];
    }
    attributes
}

/// `OPEN_TAG_RE`: a tag with attributes opens a block; a bare name in prose does not.
fn open_tag_at(text: &str, from: usize) -> Option<(usize, usize)> {
    let open = format!("<{SESSION_REFERENCE_TAG}");
    let mut search = from;
    while let Some(found) = text[search..].find(&open) {
        let start = search + found;
        let mut at = start + open.len();
        let bytes = text.as_bytes();
        let mut attributes = 0usize;
        loop {
            // `(?:\s+[a-zA-Z-]+="[^"]*")+`
            let space_start = at;
            while at < bytes.len() && bytes[at].is_ascii_whitespace() {
                at += 1;
            }
            if at == space_start {
                break;
            }
            let name_start = at;
            while at < bytes.len() && (bytes[at].is_ascii_alphabetic() || bytes[at] == b'-') {
                at += 1;
            }
            if at == name_start || bytes.get(at) != Some(&b'=') || bytes.get(at + 1) != Some(&b'"')
            {
                at = name_start;
                break;
            }
            at += 2;
            let value_start = at;
            while at < bytes.len() && bytes[at] != b'"' {
                at += 1;
            }
            if at >= bytes.len() {
                at = name_start;
                break;
            }
            at += 1;
            let _ = value_start;
            attributes += 1;
        }
        if attributes > 0 {
            let space_start = at;
            while at < bytes.len() && bytes[at].is_ascii_whitespace() {
                at += 1;
            }
            let _ = space_start;
            if bytes.get(at) == Some(&b'>') {
                return Some((start, at + 1));
            }
        }
        search = start + open.len();
    }
    None
}

/// `closingTagIndex`: the closing tag of the block opened before `from`,
/// counting the blocks nested inside it.
fn closing_tag_index(text: &str, from: usize) -> Option<usize> {
    let close = format!("</{SESSION_REFERENCE_TAG}>");
    let mut depth = 1i32;
    let mut first_close: Option<usize> = None;
    let mut at = from;
    loop {
        let next_open = open_tag_at(text, at).map(|(start, end)| (start, end, false));
        let next_close = text[at..]
            .find(&close)
            .map(|found| (at + found, at + found + close.len(), true));
        let next = match (next_open, next_close) {
            (Some(open), Some(shut)) => {
                if open.0 <= shut.0 {
                    Some(open)
                } else {
                    Some(shut)
                }
            }
            (Some(open), None) => Some(open),
            (None, Some(shut)) => Some(shut),
            (None, None) => None,
        };
        let Some((start, end, is_close)) = next else {
            break;
        };
        if is_close {
            if first_close.is_none() {
                first_close = Some(start);
            }
            depth -= 1;
            if depth == 0 {
                return Some(start);
            }
        } else {
            depth += 1;
        }
        at = end;
    }
    first_close
}

/// `splitSessionReferences`: what the user typed around the reference blocks,
/// and one segment per block, in order. An unclosed tag stays text.
pub fn split_session_references(text: &str) -> Vec<MessageSegment> {
    let mut segments: Vec<MessageSegment> = Vec::new();
    let push_text = |segments: &mut Vec<MessageSegment>, value: &str| {
        let trimmed = value.trim_start_matches('\n').trim_end();
        if !trimmed.is_empty() {
            segments.push(MessageSegment::Text(trimmed.to_string()));
        }
    };
    let close = format!("</{SESSION_REFERENCE_TAG}>");
    let mut cursor = 0usize;
    let mut search = 0usize;
    while let Some((open_start, open_end)) = open_tag_at(text, search) {
        if open_start < cursor {
            search = open_start + 1;
            continue;
        }
        let body_start = open_end;
        let Some(close_at) = closing_tag_index(text, body_start) else {
            break;
        };
        let attributes = attributes_of(&text[open_start..open_end]);
        let get = |key: &str| -> String {
            attributes
                .iter()
                .find(|(held, _)| held == key)
                .map(|(_, value)| value.clone())
                .unwrap_or_default()
        };
        let count = get("messages").parse::<u32>().ok();
        let omitted = get("omitted").parse::<u32>().unwrap_or(0);
        push_text(&mut segments, &text[cursor..open_start]);
        let body = text[body_start..close_at]
            .trim_start_matches('\n')
            .trim_end_matches('\n')
            .to_string();
        let end = close_at + close.len();
        segments.push(MessageSegment::Reference(SessionReferenceView {
            title: get("title"),
            id: get("id"),
            path: get("path"),
            cwd: get("cwd"),
            modified: get("modified"),
            messages: count,
            omitted: if omitted > 0 { omitted } else { 0 },
            body,
            raw: text[open_start..end].to_string(),
        }));
        cursor = end;
        search = cursor;
    }
    push_text(&mut segments, &text[cursor..]);
    segments
}

/// `sessionReferencesAsMentions`: each quoted session as `#title`.
pub fn session_references_as_mentions(text: &str) -> String {
    if !text.contains(&format!("<{SESSION_REFERENCE_TAG} ")) {
        return text.to_string();
    }
    let segments = split_session_references(text);
    if !segments
        .iter()
        .any(|segment| matches!(segment, MessageSegment::Reference(_)))
    {
        return text.to_string();
    }
    segments
        .iter()
        .map(|segment| match segment {
            MessageSegment::Text(text) => text.clone(),
            MessageSegment::Reference(reference) => {
                let title = reference.title.trim();
                if title.is_empty() {
                    format!("#{}", reference.id.chars().take(8).collect::<String>())
                } else {
                    format!("#{title}")
                }
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

// ── The view ────────────────────────────────────────────────────────────────

/// The assistant header's throughput badge: `99.9 t/s`, colored by rate.
#[derive(Clone, Debug, PartialEq)]
pub struct TpsBadge {
    pub text: String,
    pub background: &'static str,
}

/// The badge's thresholds: 50+, 30+, 15+ tokens a second, then the slowest.
pub fn tps_badge(tps: f64) -> TpsBadge {
    let background = if tps >= 50.0 {
        "#53b3cb"
    } else if tps >= 30.0 {
        "#9bc53d"
    } else if tps >= 15.0 {
        "#f9c22e"
    } else {
        "#e01a4f"
    };
    TpsBadge {
        text: format!("{tps:.1} t/s"),
        background,
    }
}

/// The badge's room: `calc(8ch + 1px)`, wide enough for `99.9 t/s`.
pub const TPS_BADGE_MIN_WIDTH: &str = "calc(8ch + 1px)";

/// The header's own line height, `calc(1.5em + 2px)`.
pub const HEADER_MIN_HEIGHT: &str = "calc(1.5em + 2px)";

/// The stream-rate tick: the badge and the estimate redraw each 300ms.
pub const STREAM_RATE_TICK_MS: u64 = 300;

/// `AssistantMessageView`'s estimate over its blocks: the previous entries for
/// the same block indices, and the new total.
pub fn estimate_streamed_tokens(
    previous: &std::collections::HashMap<usize, TokenEstimateCacheEntry>,
    blocks: &[(usize, AssistantContentBlock)],
) -> (
    std::collections::HashMap<usize, TokenEstimateCacheEntry>,
    f64,
) {
    let mut next: std::collections::HashMap<usize, TokenEstimateCacheEntry> =
        std::collections::HashMap::new();
    let mut total = 0.0;
    for (index, block) in blocks {
        let Some(text) = get_token_estimate_text(block) else {
            continue;
        };
        let tokens = estimate_updated_tokens(previous.get(index), &text);
        next.insert(*index, TokenEstimateCacheEntry { text, tokens });
        total += tokens;
    }
    (next, total)
}

/// A thinking block's duration in whole seconds, from the response's recorded
/// time (or the time since the previous message), `None` at zero.
pub fn thinking_duration_from_file(
    message_duration_ms: Option<f64>,
    timestamp: Option<f64>,
    prev_timestamp: Option<f64>,
) -> Option<u32> {
    let ms = message_duration_ms.or_else(|| {
        let timestamp = timestamp?;
        let prev = prev_timestamp?;
        Some(timestamp - prev)
    })?;
    let secs = (ms / 1000.0).round() as i64;
    if secs > 0 {
        Some(secs as u32)
    } else {
        None
    }
}

/// The durations each tool call's result recorded, keeping only those at or
/// above `TOOL_DURATION_MIN_MS`.
pub fn tool_call_durations(
    message: &AssistantMessage,
    tool_results: Option<&std::collections::HashMap<String, ToolResultMessage>>,
) -> std::collections::HashMap<String, f64> {
    let mut durations: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
    let Some(tool_results) = tool_results else {
        return durations;
    };
    for (call_id, result) in tool_results {
        let ms = recorded_ms(result.duration_ms).or_else(|| {
            let timestamp = result.timestamp?;
            let start = message.timestamp?;
            Some(timestamp - start)
        });
        if let Some(ms) = ms {
            if ms >= TOOL_DURATION_MIN_MS {
                durations.insert(call_id.clone(), ms);
            }
        }
    }
    durations
}

/// The thinking block's load key: what was loaded for another entry goes.
pub fn thinking_load_key(
    session_id: Option<&str>,
    entry_id: Option<&str>,
    block_index: usize,
) -> String {
    format!(
        "{}:{}:{}",
        session_id.unwrap_or("undefined"),
        entry_id.unwrap_or("undefined"),
        block_index
    )
}

/// The aria label of a thinking block's toggle: its word, plus the preview.
pub fn thinking_aria_label(preview: &str, t: &dyn Fn(&str) -> String) -> String {
    let word = t("i18n.thinking");
    if preview.is_empty() {
        word
    } else {
        format!("{word}: {preview}")
    }
}

/// The collapsed thinking block's line: its preview, or the ellipsis.
pub fn thinking_collapsed_text(preview: &str) -> String {
    if preview.is_empty() {
        "...".to_string()
    } else {
        preview.to_string()
    }
}

/// The thinking block's text node count: one piece is one text node.
pub fn thinking_piece_count(thinking: &str) -> usize {
    split_thinking_pieces(&strip_ansi(thinking)).len()
}

/// A thinking block's pieces, as the divs the source draws.
pub fn thinking_pieces(thinking: &str) -> Vec<String> {
    split_thinking_pieces(&strip_ansi(thinking))
        .into_iter()
        .map(|piece| piece.text)
        .collect()
}

/// `TextBlock`'s content: the text without terminal escapes.
pub fn text_block_content(text: &str) -> String {
    // ansi_text split_reverse_video runs, joined plain.
    super::ansi_text::split_reverse_video(&strip_ansi(text))
        .into_iter().map(|r| r.text).collect()
}

/// A user message's content: its text, `\r\n`/`\r` line endings normalized.
pub fn user_message_content(content: &MessageContent) -> String {
    let text = get_message_text(content);
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    normalized
}

/// The tool card's state, `data-tool-state`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolState {
    Error,
    Pending,
    Done,
}

impl ToolState {
    pub fn as_str(&self) -> &'static str {
        match self {
            ToolState::Error => "error",
            ToolState::Pending => "pending",
            ToolState::Done => "done",
        }
    }
}

/// `pending`: no error, and the call still runs — no result yet, or a live
/// clock still running.
pub fn tool_state(
    is_error: bool,
    not_run: bool,
    has_result: bool,
    clock_running: bool,
) -> ToolState {
    if is_error {
        return ToolState::Error;
    }
    if not_run {
        return ToolState::Done;
    }
    if !has_result || clock_running {
        ToolState::Pending
    } else {
        ToolState::Done
    }
}

/// The card's border: red on error, neutral while pending, green when done.
pub fn tool_card_border(state: ToolState) -> &'static str {
    match state {
        ToolState::Error => "1px solid rgba(248,113,113,0.45)",
        ToolState::Pending => "1px solid var(--border)",
        ToolState::Done => "1px solid rgba(34,197,94,0.25)",
    }
}

/// The card's background.
pub fn tool_card_background(state: ToolState) -> &'static str {
    match state {
        ToolState::Error => "rgba(248,113,113,0.05)",
        ToolState::Pending => "var(--bg-subtle)",
        ToolState::Done => "rgba(34,197,94,0.04)",
    }
}

/// The rule between the card's sections.
pub fn tool_card_divider(state: ToolState) -> &'static str {
    match state {
        ToolState::Error => "1px solid rgba(248,113,113,0.25)",
        ToolState::Pending => "1px solid var(--border)",
        ToolState::Done => "1px solid rgba(34,197,94,0.2)",
    }
}

/// The tool name's color.
pub fn tool_name_color(state: ToolState) -> &'static str {
    match state {
        ToolState::Error => "var(--danger)",
        ToolState::Pending => "var(--text-muted)",
        ToolState::Done => "var(--success)",
    }
}

/// The web plugin card's status, from the call's own state.
pub fn web_card_status(has_result: bool, is_error: bool, not_run: bool) -> &'static str {
    if has_result {
        if is_error {
            "error"
        } else {
            "done"
        }
    } else if not_run {
        "error"
    } else {
        "running"
    }
}

/// The result's empty test: no text, `(no output)`, or nothing at all.
pub fn result_is_empty(text: Option<&str>) -> bool {
    match text {
        None => false,
        Some(text) => text.trim() == "(no output)" || text.trim().is_empty(),
    }
}

/// The MCP label the card shows, from a result's details.
pub fn mcp_label(tool_name: &str, details: &Json) -> Option<McpToolLabel> {
    let Json::Object(entries) = details else {
        return None;
    };
    let field = |key: &str| -> Option<String> {
        entries
            .iter()
            .find(|(held, _)| held == key)
            .and_then(|(_, value)| match value {
                Json::Text(text) => Some(text.clone()),
                _ => None,
            })
    };
    if !tool_name.starts_with("mcp__") {
        return None;
    }
    let server = field("server")?;
    let tool = field("tool")?;
    if server.is_empty() || tool.is_empty() {
        return None;
    }
    Some(McpToolLabel { server, tool })
}

/// `prettyMcpResultText`: an MCP server's one JSON document, indented; anything
/// else as sent.
pub fn pretty_mcp_result_text(text: &str) -> String {
    let trimmed = text.trim();
    if !pretty_json_candidate(trimmed) {
        return text.to_string();
    }
    match parse_json_value(trimmed) {
        Some(value) => json_pretty(&value),
        None => text.to_string(),
    }
}

/// The tool card's one-line input preview: the patch label, the script's first
/// line, or the input's own preview.
pub fn tool_card_preview(
    is_streaming_input: bool,
    patch_label: Option<&str>,
    codemode: Option<&CodemodeCalls>,
    script_preview: &str,
    block: &ToolCallContent,
    result_patch_path: Option<&str>,
    t: &dyn Fn(&str) -> String,
) -> String {
    if is_streaming_input {
        return t("chat.generatingToolInput");
    }
    if let Some(label) = patch_label {
        return label.to_string();
    }
    if codemode.is_some() {
        return script_preview.to_string();
    }
    tool_input_preview(
        &block.input.to_tool_fields(),
        result_patch_path,
        Some(block.tool_name.as_str()),
    )
}

/// `summarizeApplyPatchInput`: the files an apply_patch call targets, joined and
/// cut at 120 chars; `None` when it targets none.
pub fn summarize_apply_patch_input(block: &ToolCallContent) -> Option<String> {
    let patch_text = get_apply_patch_input_text(&block.input, block.raw_input.as_deref());
    let paths = extract_apply_patch_paths(&patch_text);
    if paths.is_empty() {
        return None;
    }
    Some(slice_text(&paths.join(", "), 0, Some(120)))
}

/// `getApplyPatchFiles`: the split diff of an apply_patch call, from its input
/// first and its result's preview second.
pub fn get_apply_patch_files(
    block: &ToolCallContent,
    result: Option<&ToolResultMessage>,
) -> Option<Vec<SplitDiffFile>> {
    if !is_apply_patch_tool_name(&block.tool_name) {
        return None;
    }
    let patch_text = get_apply_patch_input_text(&block.input, block.raw_input.as_deref());
    if let Some(files) = parse_apply_patch_input(&patch_text) {
        return Some(files);
    }
    let result = result.filter(|result| !result.is_error)?;
    let Json::Object(entries) = &result.details else {
        return None;
    };
    let preview = entries
        .iter()
        .find(|(key, _)| key == "preview")
        .map(|(_, value)| value)?;
    apply_patch_preview_to_files(preview)
}

/// The turn's written files, for the list under the final answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenFile {
    pub file_path: String,
}

/// `keepWrittenFiles`: the previous list while the turn wrote the same files.
pub fn keep_written_files<'a>(
    previous: Option<&'a Vec<WrittenFile>>,
    next: Vec<WrittenFile>,
) -> Vec<WrittenFile> {
    match previous {
        Some(previous)
            if previous.len() == next.len()
                && previous
                    .iter()
                    .zip(next.iter())
                    .all(|(a, b)| a.file_path == b.file_path) =>
        {
            previous.clone()
        }
        _ => next,
    }
}

/// The bash card's pending test: no output, no exit code, not cancelled.
pub fn bash_is_pending(message: &BashExecutionMessage) -> bool {
    message.output.is_empty() && message.exit_code.is_none() && !message.cancelled
}

/// The bash card's error test: cancelled, or a non-zero exit code.
pub fn bash_is_error(message: &BashExecutionMessage) -> bool {
    message.cancelled || message.exit_code.is_some_and(|code| code != 0)
}

/// The full output's URL, when the session and the path are known.
pub fn bash_full_output_url(
    session_id: Option<&str>,
    full_output_path: Option<&str>,
) -> Option<String> {
    let session_id = session_id?;
    let full_output_path = full_output_path?;
    Some(format!(
        "/api/agent/{}/bash-output?path={}",
        encode_uri_component(session_id),
        encode_uri_component(full_output_path)
    ))
}

/// The bash card's tool name: a `!` command outside the context says so.
pub fn bash_tool_name(exclude_from_context: bool) -> &'static str {
    if exclude_from_context {
        "bash (local)"
    } else {
        "bash"
    }
}

/// The bash card's synthesized tool call id: `bash-<timestamp>`.
pub fn bash_tool_call_id(timestamp: Option<f64>) -> String {
    match timestamp {
        None => "bash-".to_string(),
        Some(timestamp) => format!("bash-{}", json_number_text(timestamp)),
    }
}

/// A number as `String(timestamp)` writes it: no trailing `.0`.
fn json_number_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// The line under a truncated bash result: what the card says about the rest.
pub fn bash_truncation_note(
    full_error: Option<&str>,
    full_shown: bool,
    has_url: bool,
    full_output_error: Option<&str>,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    if let Some(error) = full_error {
        return error.to_string();
    }
    if full_shown {
        return t("chat.fullOutputShown", &[]);
    }
    if !has_url {
        if let Some(error) = full_output_error {
            return t("chat.fullOutputNotSaved", &[("error", error)]);
        }
    }
    t("chat.outputTruncated", &[])
}

/// The bash footer's link label: loading, viewing, or downloading.
pub fn bash_footer_action_key(
    loading: bool,
    full_shown: bool,
    has_url: bool,
) -> Option<&'static str> {
    if !has_url || full_shown {
        return None;
    }
    Some(if loading {
        "chat.loadingFullOutput"
    } else {
        "chat.viewFullOutput"
    })
}

/// The load's error key: a 413 means the output is past the inline limit.
pub fn bash_full_output_error_key(status: u16) -> &'static str {
    if status == 413 {
        "chat.fullToolOutputTooLarge"
    } else {
        "chat.fullOutputUnavailable"
    }
}

/// `PairedResult`'s rule above the text.
pub fn paired_result_border(is_error: bool, pending: bool) -> &'static str {
    if is_error {
        "1px solid rgba(248,113,113,0.3)"
    } else if pending {
        "1px solid var(--border)"
    } else {
        "1px solid rgba(34,197,94,0.15)"
    }
}

/// `PairedResult`'s background.
pub fn paired_result_background(is_error: bool) -> &'static str {
    if is_error {
        "rgba(248,113,113,0.04)"
    } else {
        "var(--bg-subtle)"
    }
}

/// `PairedResult`'s text color.
pub fn paired_result_color(is_error: bool, is_empty: bool) -> &'static str {
    if is_error {
        "var(--danger)"
    } else if is_empty {
        "var(--text-dim)"
    } else {
        "var(--text-muted)"
    }
}

/// `ResultImages`' rule above the images.
pub fn result_images_border(is_error: bool) -> &'static str {
    if is_error {
        "1px solid rgba(248,113,113,0.3)"
    } else {
        "1px solid rgba(34,197,94,0.15)"
    }
}

/// The image block's own bounds.
pub const RESULT_IMAGE_MAX_WIDTH: &str = "min(100%, 720px)";
pub const RESULT_IMAGE_MAX_HEIGHT: f64 = 520.0;
pub const USER_IMAGE_MAX_WIDTH: f64 = 240.0;
pub const USER_IMAGE_MAX_HEIGHT: f64 = 240.0;

/// A compaction card's `tokensBefore`: a finite number, else `None`.
pub fn compaction_tokens_before(details: &Json) -> Option<f64> {
    let Json::Object(entries) = details else {
        return None;
    };
    entries
        .iter()
        .find(|(key, _)| key == "tokensBefore")
        .and_then(|(_, value)| finite_number(value))
}

/// The compaction card's "compacted from N tokens" text, when it knows N.
pub fn compacted_from_tokens_text(
    details: &Json,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Option<String> {
    let tokens = compaction_tokens_before(details)?;
    let text = group_thousands(tokens as i64);
    Some(t("i18n.compactedFromTokens", &[("tokens", &text)]))
}

/// `tokensBefore.toLocaleString()` in the chat's languages: thousands grouped.
pub fn group_thousands(value: i64) -> String {
    let negative = value < 0;
    let digits = value.abs().to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if negative {
        format!("-{out}")
    } else {
        out
    }
}

/// The compaction card's parsed summary, as its details show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactionSummaryView {
    pub body: String,
    pub read_files: Vec<String>,
    pub modified_files: Vec<String>,
}

pub fn compaction_summary_view(summary: &str) -> CompactionSummaryView {
    let parsed = parse_compaction_summary(summary);
    CompactionSummaryView {
        body: parsed.body,
        read_files: parsed.read_files,
        modified_files: parsed.modified_files,
    }
}

/// The file-context line's parts: "3 read, 2 modified".
pub fn compaction_file_parts(read_count: usize, modified_count: usize) -> Vec<String> {
    let mut parts = Vec::new();
    if read_count > 0 {
        parts.push(format!("{read_count} read"));
    }
    if modified_count > 0 {
        parts.push(format!("{modified_count} modified"));
    }
    parts
}

/// The file-context line's text, or `None` when the summary names no file.
pub fn compaction_file_context_text(
    read_count: usize,
    modified_count: usize,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Option<String> {
    if read_count + modified_count == 0 {
        return None;
    }
    let details = compaction_file_parts(read_count, modified_count).join(", ");
    Some(t("i18n.fileContext", &[("details", &details)]))
}

/// The custom message's copy target: its text.
pub fn custom_message_copy_target(message: &CustomMessage) -> String {
    get_message_text(&message.content)
}

/// The custom message's preview key: the message's `customType`, formatted.
pub fn custom_message_label(message: &CustomMessage) -> String {
    format_custom_type(&message.custom_type)
}

/// A user message's actions: copy, edit-from-here, cancel, new session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserMessageActions {
    pub copy: bool,
    pub edit: bool,
    pub cancel_edit: bool,
    pub fork: bool,
}

/// `canFork` / `canEdit` / `canCancelEdit`.
pub fn user_message_actions(
    has_fork_entry: bool,
    has_on_fork: bool,
    has_entry_id: bool,
    has_on_edit: bool,
    is_editing: bool,
    has_on_cancel_edit: bool,
) -> UserMessageActions {
    UserMessageActions {
        copy: true,
        edit: has_entry_id && has_on_edit && !(is_editing && has_on_cancel_edit),
        cancel_edit: is_editing && has_on_cancel_edit,
        fork: has_fork_entry && has_on_fork,
    }
}

/// Whether an edit or a fork must first restore the message's uploads: an
/// image that came from one.
pub fn needs_upload_restore(images: &[ImageBlock]) -> bool {
    images.iter().any(|image| image.upload_bytes.is_some())
}

/// The user message's copy target: the command text when a skill was invoked.
pub fn user_message_copy_target(content: &str, command_text: Option<&str>) -> String {
    command_text.unwrap_or(content).to_string()
}

/// The user message's bubble colors: an editing bubble takes the accent.
pub fn user_bubble_background(is_editing: bool) -> &'static str {
    if is_editing {
        "color-mix(in srgb, var(--accent) 14%, var(--user-bg))"
    } else {
        "var(--user-bg)"
    }
}

pub fn user_bubble_border(is_editing: bool) -> &'static str {
    if is_editing {
        "1px solid color-mix(in srgb, var(--accent) 62%, var(--user-bg))"
    } else {
        "1px solid var(--user-border, rgba(59,130,246,0.2))"
    }
}

pub fn user_bubble_shadow(is_editing: bool) -> Option<&'static str> {
    if is_editing {
        Some("0 0 0 2px color-mix(in srgb, var(--accent) 16%, transparent)")
    } else {
        None
    }
}

/// The message bubble's padding and radius, and the action row's gap.
pub const MESSAGE_BUBBLE_RADIUS: f64 = 12.0;
pub const MESSAGE_BUBBLE_PADDING: &str = "8px 12px";
pub const MESSAGE_BUBBLE_LINE_HEIGHT: f64 = 1.6;
pub const MESSAGE_MAX_WIDTH: &str = "85%";
pub const MESSAGE_ACTION_HEIGHT: f64 = 22.0;
pub const MESSAGE_ACTION_PADDING: &str = "3px 8px";
pub const MESSAGE_ACTION_GAP: f64 = 4.0;
pub const MESSAGE_ACTION_RADIUS: f64 = 5.0;
pub const MESSAGE_ACTION_FONT_SIZE: f64 = 11.0;
pub const MESSAGE_ROW_MARGIN_BOTTOM: f64 = 16.0;
pub const COPY_RESET_MS: u64 = super::markdown_body::MARKDOWN_COPY_RESET_MS;
pub const MESSAGE_COPY_ICON_SIZE: f64 = 11.0;

/// `MESSAGE_ACTION_STYLE`'s copy color, by copied state.
pub fn copy_button_color(copied: bool) -> &'static str {
    if copied {
        "var(--accent)"
    } else {
        "var(--text-dim)"
    }
}

/// The copy button's word: `i18n.copy` or `i18n.copied`.
pub fn copy_button_key(copied: bool) -> &'static str {
    if copied {
        "i18n.copied"
    } else {
        "i18n.copy"
    }
}

/// A `SafeMarkdownBody`'s guard: past `MAX_MARKDOWN_CHARS` the text is revealed
/// as plain text, not parsed.
pub fn markdown_is_oversized(text: &str) -> bool {
    text.chars().count() > MAX_MARKDOWN_CHARS
}

/// The reveal's label: "show raw text (1.2 MB)".
pub fn markdown_reveal_key(oversized: bool) -> &'static str {
    if oversized {
        "i18n.showRawText"
    } else {
        "i18n.showMarkdown"
    }
}

/// The raw text's `<pre>` cap: the caller's own `maxHeight`, else none.
pub fn safe_markdown_max_height(max_height: Option<f64>) -> Option<f64> {
    max_height
}

// ── A JSON value with the equality and default this file's shapes need ──────

/// The message shapes compare and default their JSON, which
/// `lib::tool_fields::JsonValue` does not; this is that value with both.
/// Integration should move the derives onto `lib/tool_fields.rs`'s type and
/// drop this one.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Default for Json {
    fn default() -> Self {
        Json::Null
    }
}

impl Json {
    /// The same value as `lib::tool_fields::JsonValue`, for the tool fields'
    /// helpers.
    pub fn to_tool_fields(&self) -> crate::lib::tool_fields::JsonValue {
        use crate::lib::tool_fields::JsonValue as T;
        match self {
            Json::Null => T::Null,
            Json::Bool(value) => T::Bool(*value),
            Json::Number(value) => T::Number(*value),
            Json::Text(value) => T::Text(value.clone()),
            Json::Array(items) => T::Array(items.iter().map(Json::to_tool_fields).collect()),
            Json::Object(entries) => T::Object(
                entries
                    .iter()
                    .map(|(key, value)| (key.clone(), value.to_tool_fields()))
                    .collect(),
            ),
        }
    }
}

// ── The CPUI view ───────────────────────────────────────────────────────────

/// One message row: the user's bubble, the assistant's header and blocks, a
/// tool card. Returns whether the tool card was clicked to expand.
static THINKING_DEFAULT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Settings 「默认展开思考块」: synced from cfg by the shell each frame.
pub fn set_thinking_default_expanded(on: bool) {
    THINKING_DEFAULT.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn thinking_default_expanded() -> bool {
    THINKING_DEFAULT.load(std::sync::atomic::Ordering::Relaxed)
}

/// The compaction card's cost line comes from the server transcript notice
/// (`getTranscriptNotices(message).find(summary_cost && source === "compaction")`),
/// like CompactionMessageView; no notice means the setting is off (or usage
/// did not record a cost), so no line is drawn.
fn compaction_cost_notice_text(
    notices: &[crate::lib::transcript_notices::TranscriptNotice],
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Option<String> {
    use crate::lib::transcript_notices::TranscriptNotice as L;
    use crate::components::transcript_notices_comp::TranscriptNotice as C;
    let notice = notices.iter().find_map(|notice| match notice {
        L::SummaryCost { source, tokens, cost } if source == "compaction" => {
            Some(C::SummaryCost { source: "compaction", tokens: *tokens as u64, cost: *cost })
        }
        _ => None,
    })?;
    Some(crate::components::transcript_notices_comp::transcript_notice_text(t, &notice))
}

pub fn message(ui: &mut Ui<'_>, role: Role, text: &str, expanded: bool, model_label: &str, input_tokens: u64, output_tokens: u64, cache_read: u64, timestamp_ms: u64, tool_output: &str, thinking: &str, process_label: &str, content_w: i32, image_b64: &str, written_files: &[String], args_text: &str, diff_text: &str, tokens_before: u64, body_text: &str, duration_ms: u64, details_text: &str, _cost_text: &str, stop_reason: &str, error_message: &str, notices: &[crate::lib::transcript_notices::TranscriptNotice]) -> (bool, Option<String>) {
    let result = match role {
        Role::User => {
            user_bubble(ui, text, false, timestamp_ms, content_w, image_b64);
            (false, None)
        }
        Role::Assistant => {
            let open = assistant_bubble(ui, text, model_label, input_tokens, output_tokens, cache_read, timestamp_ms, thinking, process_label, written_files, content_w, duration_ms, stop_reason, error_message);
            (false, open)
        }
        Role::Custom => {
            // CustomMessageView: expanded by default, chevron collapses;
            // details JSON behind 显示详情, copy + time on the row below.
            let title = if model_label.is_empty() { "extension".to_string() } else { model_label.to_string() };
            thread_local! {
                static COLLAPSED: std::cell::RefCell<std::collections::HashSet<u64>> =
                    std::cell::RefCell::new(std::collections::HashSet::new());
                static DETAILS_OPEN: std::cell::RefCell<std::collections::HashSet<u64>> =
                    std::cell::RefCell::new(std::collections::HashSet::new());
                static CUSTOM_HOVER: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
            }
            let key = timestamp_ms ^ (title.len() as u64).wrapping_mul(0x9e3779b9) ^ (text.len() as u64).wrapping_mul(0x85ebca6b);
            let open = !COLLAPSED.with(|set| set.borrow().contains(&key));
            let details_open = DETAILS_OPEN.with(|set| set.borrow().contains(&key));
            let hovered = CUSTOM_HOVER.with(|h| h.get()) == key;
            let copy_target = if !text.is_empty() { text.to_string() } else { details_text.to_string() };
            let mut header_clicked = false;
            let mut copy_clicked = false;
            let mut details_clicked = false;
            let (_, card_resp) = ui.column().w_fill().children_with_response(|ui| {
                ui.column().w_fill().border(1, c(theme::BORDER())).rounded(super::expandable_block::EXPANDABLE_RADIUS as i32)
                    .bg(c(theme::BG())).children(|ui| {
                        let (_, hr) = ui.row().w_fill().px(10).py(7).gap(8).items_center()
                            .border_b(if open { 1 } else { 0 }, c(theme::BORDER())).bg(c(theme::PANEL()))
                            .children_with_response(|ui| {
                                ui.text(title.clone()).mono().text_size(11).font_bold()
                                    .text_color(c(theme::MUTED()));
                                if !open && !text.is_empty() {
                                    ui.column().w_fill().children(|ui| {
                                        ui.text(custom_message_preview(text)).text_size(11)
                                            .truncate().text_color(c(theme::DIM()));
                                    });
                                } else {
                                    ui.spacer();
                                }
                                crate::icons::draw(ui, if open { crate::icons::WebIcon::ChevronDown } else { crate::icons::WebIcon::ChevronRight }, 10.0, c(theme::DIM()));
                            });
                        if hr.clicked() { header_clicked = true; }
                        if open {
                            ui.column().w_fill().px(9).py(6).children(|ui| {
                                if text.is_empty() {
                                    ui.text("无消息").text_size(12).text_color(c(theme::DIM()));
                                } else {
                                    markdown::render(ui, text);
                                }
                            });
                            if !details_text.is_empty() && details_open {
                                crate::ui::pre_scroll(ui, 360, details_text, theme::MUTED());
                            }
                        }
                    });
                // Row below: copy on hover, details toggle, time at the end
                // (gap 8, marginTop 4; actions h22 padding 3px 8px, 11px dim).
                ui.row().w_fill().mt(4).h(22).gap(8).items_center().children(|ui| {
                    if !copy_target.is_empty() {
                        let (_, r) = ui.row().px(8).h(22).items_center().children_with_response(|ui| {
                            ui.text("复制").text_size(11)
                                .text_color(c(theme::DIM()).alpha(if hovered { 1.0 } else { 0.0 }));
                        });
                        if r.clicked() && hovered { copy_clicked = true; }
                    }
                    if !details_text.is_empty() && open {
                        let (_, r) = ui.row().px(8).h(22).items_center().children_with_response(|ui| {
                            ui.text(if details_open { "隐藏详情" } else { "显示详情" }).text_size(11)
                                .text_color(c(theme::DIM()));
                        });
                        if r.clicked() { details_clicked = true; }
                    }
                    ui.spacer();
                    if timestamp_ms > 0 {
                        ui.text(format_message_time(timestamp_ms)).text_size(10)
                            .text_color(c(theme::DIM()));
                    }
                });
            });
            CUSTOM_HOVER.with(|h| {
                if card_resp.hovered() { h.set(key); } else if h.get() == key { h.set(0); }
            });
            if header_clicked {
                COLLAPSED.with(|set| {
                    let mut set = set.borrow_mut();
                    if !set.remove(&key) { set.insert(key); }
                });
            }
            if details_clicked {
                DETAILS_OPEN.with(|set| {
                    let mut set = set.borrow_mut();
                    if !set.remove(&key) { set.insert(key); }
                });
            }
            if copy_clicked { copy_to_clipboard(copy_target); }
            (false, None)
        }
        Role::Compaction => {
            // CompactionMessageView: card, header compaction + time,
            // chevron + title + tokensBefore + cost notice; parsed summary
            // and file metadata when expanded.
            let t: crate::components::transcript_notices_comp::Translate<'_> = &|key, params| {
                let msg = crate::lib::lib_i18n_messages_zh_cn::message(key).unwrap_or(key);
                crate::lib::lib_i18n_format::interpolate_message(msg, params)
            };
            let parsed = compaction_summary_view(text);
            let cost_notice = compaction_cost_notice_text(notices, &t);
            thread_local! {
                static FILES_OPEN: std::cell::RefCell<std::collections::HashSet<(u64, usize)>> =
                    std::cell::RefCell::new(std::collections::HashSet::new());
            }
            let files_key = (timestamp_ms, text.len());
            let files_open = FILES_OPEN.with(|set| set.borrow().contains(&files_key));
            let mut toggled = false;
            let mut files_toggled = false;
            // Web CompactionMessageView card: overflow: clip so the rounded
            // border clips the panel header fill and any wide body content.
            // CPUI's overflow_hidden stops growth along its main axis, so use
            // a horizontal row with a fixed fill width; height still fits the
            // child column, and the clip follows the 8px radius.
            ui.row().w_fill().overflow_hidden()
                .border(1, c(theme::BORDER())).rounded(8)
                .bg(c(theme::BG())).children(|ui| {
                    ui.column().w_fill().children(|ui| {
                    let (_, header_resp) = ui.row().w_fill().px(10).py(7).gap(8).items_center()
                        .border_b(1, c(theme::BORDER())).bg(c(theme::PANEL()))
                        .children_with_response(|ui| {
                            ui.text("compaction").mono().text_size(11).font_bold()
                                .text_color(c(theme::MUTED()));
                            ui.spacer();
                            if timestamp_ms > 0 {
                                ui.text(format_message_time(timestamp_ms)).text_size(10)
                                    .text_color(c(theme::DIM()));
                            }
                        });
                    if header_resp.clicked() {
                        toggled = true;
                    }
                    ui.column().w_fill().px(13).pt(11).pb(12).children(|ui| {
                        ui.row().w_fill().gap(8).items_start().children(|ui| {
                            ui.column().pt(4).children(|ui| {
                                crate::icons::draw(ui, if expanded { crate::icons::WebIcon::ChevronDown } else { crate::icons::WebIcon::ChevronRight }, 12.0, c(theme::MUTED()));
                            });
                            ui.column().children(|ui| {
                                ui.text("会话已压缩").text_size(15).font_bold()
                                    .text_color(c(theme::TEXT()));
                                if tokens_before > 0 {
                                    ui.column().pt(3).children(|ui| {
                                        ui.text(t("i18n.compactedFromTokens", &[("tokens", &group_thousands(tokens_before as i64))]))
                                            .text_size(13).text_color(c(theme::MUTED()));
                                    });
                                }
                                if let Some(cost_text) = &cost_notice {
                                    ui.column().pt(2).children(|ui| {
                                        ui.text(cost_text.clone())
                                            .text_size(12).text_color(c(theme::AMBER()));
                                    });
                                }
                            });
                        });
                        if expanded {
                            ui.column().pt(6).children(|ui| {
                                if parsed.body.trim().is_empty() {
                                    ui.text(t("i18n.noSummary", &[]))
                                        .text_size(12).text_color(c(theme::DIM()));
                                } else {
                                    markdown::render_compaction(ui, &parsed.body);
                                }
                                if !parsed.read_files.is_empty() || !parsed.modified_files.is_empty() {
                                    let parts = compaction_file_parts(
                                        parsed.read_files.len(),
                                        parsed.modified_files.len(),
                                    );
                                    let context_text = compaction_file_context_text(
                                        parsed.read_files.len(),
                                        parsed.modified_files.len(),
                                        &t,
                                    )
                                    .unwrap_or_else(|| parts.join(", "));
                                    ui.column().w_fill().mt(10).pt(8)
                                        .border_t(1, c(theme::BORDER())).children(|ui| {
                                            let (_, summary_resp) = ui.row().w_fill().gap(3).items_center()
                                                .children_with_response(|ui| {
                                                    crate::icons::draw(ui, if files_open { crate::icons::WebIcon::ChevronDown } else { crate::icons::WebIcon::ChevronRight }, 10.0, c(theme::MUTED()));
                                                    ui.text(context_text.clone()).text_size(12)
                                                        .font_semibold().text_color(c(theme::MUTED()));
                                                });
                                            if summary_resp.clicked() {
                                                files_toggled = true;
                                            }
                                            if files_open {
                                                for (title, files) in [
                                                    (t("i18n.modifiedFiles", &[]), &parsed.modified_files),
                                                    (t("i18n.readFiles", &[]), &parsed.read_files),
                                                ] {
                                                    if files.is_empty() { continue; }
                                                    ui.column().w_fill().mt(8).children(|ui| {
                                                        ui.column().mb(4).children(|ui| {
                                                            ui.text(title).text_size(11)
                                                                .font_semibold().text_color(c(theme::TEXT()));
                                                        });
                                                        ui.column().w_fill().rounded(6)
                                                            .border(1, c(theme::BORDER()))
                                                            .bg(c(theme::PANEL())).children(|ui| {
                                                                ui.scroll().w_fill().max_h(180).children(|ui| {
                                                                    ui.column().w_fill().px(8).py(7).gap(3).children(|ui| {
                                                                        for file in files {
                                                                            ui.text(file.clone()).text_size(11).mono()
                                                                                .text_color(c(theme::MUTED()));
                                                                        }
                                                                    });
                                                                });
                                                            });
                                                    });
                                                }
                                            }
                                        });
                                }
                            });
                        }
                    });
                    });
                });
            if files_toggled {
                FILES_OPEN.with(|set| {
                    let mut set = set.borrow_mut();
                    if !set.remove(&files_key) { set.insert(files_key); }
                });
            }
            (toggled, None)
        }
        Role::Tool => {
            // The toolcall lives inside an assistant entry in pi-web,
            // so the group carries the model header above its first card.
            let mut toggled = false;
            ui.column().w_fill().gap(4).children(|ui| {
                if !model_label.is_empty() {
                    let display = match model_label.split('/').collect::<Vec<_>>().as_slice() {
                        [_, provider, model, ..] => format!("{provider}/{model}"),
                        _ => model_label.to_string(),
                    };
                    ui.row().h(18).mb(4).items_center().children(|ui| {
                        ui.text(display).text_size(11).text_color(c(theme::DIM()));
                    });
                }
                toggled = tool_card(ui, text, expanded, tool_output, args_text, diff_text, body_text);
                // Stats line under the owning message's last block.
                let mut parts: Vec<(Option<crate::icons::WebIcon>, String)> = Vec::new();
                if input_tokens > 0 { parts.push((Some(crate::icons::WebIcon::StatUp), format_notice_tokens(input_tokens as f64))); }
                if output_tokens > 0 { parts.push((Some(crate::icons::WebIcon::StatDown), format_notice_tokens(output_tokens as f64))); }
                if cache_read > 0 { parts.push((None, format!("R{}", format_notice_tokens(cache_read as f64)))); }
                if duration_ms > 0 { parts.push((None, format!("\u{b7} {}", format_turn_duration(duration_ms as f64)))); }
                if !parts.is_empty() {
                    ui.row().w_fill().mt(4).gap(7).items_center().children(|ui| {
                        for (icon, part) in &parts {
                            ui.row().gap(1).items_center().children(|ui| {
                                if let Some(icon) = icon {
                                    crate::icons::draw(ui, *icon, 9.0, c(theme::DIM()));
                                }
                                ui.text(part).text_size(11).text_color(c(theme::DIM()));
                            });
                        }
                    });
                }
                for img in image_b64.split('\n').filter(|i| !i.is_empty()) {
                    if let Some(bmp) = decode_image_cached(img) {
                        let (bw, bh) = (bmp.size().0 as i32, bmp.size().1 as i32);
                        let w = bw.min(content_w);
                        let h = if bw > 0 { bh * w / bw } else { 0 };
                        ui.image(bmp).size(w, h).response();
                    }
                }
            });
            (toggled, None)
        }
    };
    // TranscriptNotices (components/TranscriptNotices.tsx): one line per
    // notice under the message, 12px, warning icon 13px; only cache warming
    // is dim, the others warn. A compaction summary cost is drawn in its card.
    if !notices.is_empty() {
        let t: crate::components::transcript_notices_comp::Translate<'_> = &|key, params| {
            let msg = crate::lib::lib_i18n_messages_zh_cn::message(key).unwrap_or(key);
            crate::lib::lib_i18n_format::interpolate_message(msg, params)
        };
        let comp_notices: Vec<crate::components::transcript_notices_comp::TranscriptNotice> = notices.iter().map(|n| {
            use crate::lib::transcript_notices::TranscriptNotice as L;
            use crate::components::transcript_notices_comp::TranscriptNotice as C;
            match n {
                L::CacheMiss { missed_tokens, missed_cost, idle_minutes, model_changed } => C::CacheMiss {
                    missed_tokens: *missed_tokens as u64,
                    missed_cost: *missed_cost,
                    idle_minutes: idle_minutes.map(|m| m as u64),
                    model_changed: model_changed.unwrap_or(false),
                },
                L::CacheWarm { cost, note } => C::CacheWarm { cost: *cost, note: note.clone() },
                L::SummaryCost { source, tokens, cost } => C::SummaryCost {
                    source: if source == "branch_summary" { "branch_summary" } else { "compaction" },
                    tokens: *tokens as u64,
                    cost: *cost,
                },
                L::ReasoningDropped { provider, count, reasons } => C::ReasoningDropped {
                    provider: if provider == "openai" { "openai" } else { "anthropic" },
                    count: *count as u64,
                    reasons: reasons.clone(),
                },
            }
        }).collect();
        let lines = crate::components::transcript_notices_comp::transcript_notice_lines(t, &comp_notices);
        if !lines.is_empty() {
            ui.column().w_fill().mt(-6.0 as i32).mb(12).gap(2).children(|ui| {
                for line in &lines {
                    let color = if line.warning { c(theme::AMBER()) } else { c(theme::MUTED()) };
                    ui.row().w_fill().gap(6).items_start().children(|ui| {
                        if line.warning {
                            crate::icons::draw(ui, crate::icons::WebIcon::Warning, 13.0, color);
                        }
                        ui.text(&line.text).text_size(12).line_height(18.0).text_color(color);
                    });
                }
            });
        }
    }
    result
}


fn decode_image_cached(b64: &str) -> Option<&'static cpui::Bitmap> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<u64, &'static cpui::Bitmap>>> = OnceLock::new();
    // Cheap key: hashing the whole base64 every frame cost ~9ms.
    let mut hash: u64 = (b64.len() as u64).wrapping_mul(1099511628211);
    for b in b64.bytes().take(64) { hash ^= b as u64; hash = hash.wrapping_mul(1099511628211); }
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(bmp) = cache.lock().unwrap().get(&hash) { return Some(bmp); }
    let bytes = base64_decode(b64)?;
    let bmp = cpui::Bitmap::from_jpeg(&bytes).or_else(|_| cpui::Bitmap::from_png(&bytes)).ok()?;
    let leaked: &'static cpui::Bitmap = Box::leak(Box::new(bmp));
    cache.lock().unwrap().insert(hash, leaked);
    Some(leaked)
}

fn base64_decode(s: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let mut cleaned: String = s.chars().filter(|c| !matches!(c, '\n' | '\r')).collect();
    while cleaned.len() % 4 != 0 { cleaned.push('='); }
    base64::engine::general_purpose::STANDARD.decode(cleaned).ok()
}


fn copy_to_clipboard(text: String) {
    crate::clipboard::copy_text(text);
}

/// The user's bubble: its text, `\r\n` normalized, in the user's own box.
fn user_bubble(ui: &mut Ui<'_>, text: &str, is_editing: bool, timestamp_ms: u64, content_w: i32, image_b64: &str) {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let (_, hover_resp) = ui.column().w_fill().children_with_response(|ui| {
    ui.row().w_fill().children(|ui| {
        ui.spacer();
        ui.column()
            .px(12)
            .py(8)
            .min_h(42)
            // MessageView.tsx:524: 1px solid var(--user-border, rgba(59,130,246,0.2))
            // over #1a1a1a = rgb(44,58,81).
            .border(1, c(theme::BORDER()))
            .rounded(MESSAGE_BUBBLE_RADIUS as i32)
            .bg(c(if is_editing {
                theme::HOVER()
            } else {
                theme::USER_BG()
            }))
            .max_w(content_w * 85 / 100) // maxWidth 85%
            .children(|ui| {
                // imageBlocks: flex wrap gap 6, each max 240x240 contain,
                // radius 6, border rgba(59,130,246,0.15); gap 8 to text.
                let imgs: Vec<&str> = image_b64.split('\n').filter(|i| !i.is_empty()).collect();
                if !imgs.is_empty() {
                    let avail = (content_w * 85 / 100 - 24).max(60);
                    let mut row_w = 0i32;
                    let mut rows: Vec<Vec<(&'static cpui::Bitmap, i32, i32)>> = vec![Vec::new()];
                    for img in imgs {
                        if let Some(bmp) = decode_image_cached(img) {
                            let (bw, bh) = (bmp.size().0 as i32, bmp.size().1 as i32);
                            if bw <= 0 || bh <= 0 { continue; }
                            let scale = (240.0 / bw as f32).min(240.0 / bh as f32).min(1.0);
                            let w = ((bw as f32 * scale) as i32).min(avail).max(1);
                            let h = (bh * w / bw).max(1);
                            if row_w > 0 && row_w + 6 + w > avail {
                                rows.push(Vec::new());
                                row_w = 0;
                            }
                            if row_w > 0 { row_w += 6; }
                            row_w += w;
                            rows.last_mut().unwrap().push((bmp, w, h));
                        }
                    }
                    ui.column().gap(6).mb(if normalized.trim().is_empty() { 0 } else { 8 }).children(|ui| {
                        for row in rows {
                            if row.is_empty() { continue; }
                            ui.row().gap(6).items_start().children(|ui| {
                                for (bmp, w, h) in row {
                                    ui.column().border(1, c(theme::BORDER())).rounded(6).children(|ui| {
                                        ui.image(bmp).size(w, h).response();
                                    });
                                }
                            });
                        }
                    });
                }
                if !normalized.trim().is_empty() {
                    markdown::render(ui, &normalized);
                }
            });
    });
    // Bottom row: the actions row's height (22, web y94.8..116.8),
    // timestamp right 10px dim, marginTop 3.
    // Hover actions (MessageView.tsx:560): copy / edit-from-here /
    // new-session, 11px dim, h22, gap 6, opacity on hover; time always.
    {
        let hovered = HOVER.with(|h| *h.borrow() == timestamp_ms && timestamp_ms > 0);
        ui.row().w_fill().mt(3).h(22).gap(6).items_center().children(|ui| {
            ui.spacer();
            if hovered {
                for label in ["\u{590d}\u{5236}", "\u{21a9} \u{4ece}\u{6b64}\u{5904}\u{7f16}\u{8f91}", "\u{2387} \u{65b0}\u{4f1a}\u{8bdd}"] {
                    let (_, r) = ui.row().px(super::entry_label::ENTRY_LABEL_PADDING_X as i32).h(22).items_center().children_with_response(|ui| {
                        ui.text(label).text_size(super::entry_label::ENTRY_LABEL_FONT_SIZE as i32).text_color(c(theme::DIM()));
                    });
                    if r.clicked() && label.starts_with('\u{590d}') {
                        let text = normalized.clone();
                        std::thread::spawn(move || {
                            use std::io::Write;
                            crate::clipboard::copy_text(text.to_string());
                        });
                    }
                }
            }
            if timestamp_ms > 0 {
                ui.text(&format_message_time(timestamp_ms)).text_size(10).text_color(c(theme::DIM()));
            }
        });
    }
    });
    HOVER.with(|h| { let mut h = h.borrow_mut(); if hover_resp.hovered() { *h = timestamp_ms; } else if *h == timestamp_ms { *h = 0; } });
}

thread_local! {
    static HOVER: std::cell::RefCell<u64> = const { std::cell::RefCell::new(0) };
}

/// The assistant's bubble: its header line, its markdown, its stats line.
fn assistant_bubble(ui: &mut Ui<'_>, text: &str, model_label: &str, input_tokens: u64, output_tokens: u64, cache_read: u64, timestamp_ms: u64, thinking: &str, process_label: &str, written_files: &[String], content_w: i32, duration_ms: u64, stop_reason: &str, error_message: &str) -> Option<String> {
    thread_local! {
        static COPIED: std::cell::RefCell<(String, std::time::Instant)> =
            std::cell::RefCell::new((String::new(), std::time::Instant::now()));
    }
    let mut open_file: Option<String> = None;
    thread_local! {
        static HOVERED_TS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    let bubble_hovered = HOVERED_TS.with(|h| h.get()) == timestamp_ms && timestamp_ms > 0;
    let (_, bubble_resp) = ui.column().w_fill().gap(4).children_with_response(|ui| {
        // AssistantMessageHeader: 11px dim, min-height 1.5em+2, mb 4.
        // Display name is provider/model (drop a routing prefix).
        let display = match model_label.split('/').collect::<Vec<_>>().as_slice() {
            [_, provider, model, ..] => format!("{provider}/{model}"),
            _ => model_label.to_string(),
        };
        if !process_label.is_empty() {
            // ProcessDetailsGroup header (ChatWindow:262): chevron 12,
            // gap 8, min-h 24, padding 2px 0, 12px muted, marginBottom 14;
            // parts "N 条消息" (+ tool calls / duration when known).
            ui.row().h(24).mb(14).gap(8).items_center().children(|ui| {
                crate::icons::draw(ui, crate::icons::WebIcon::ChevronRight, 12.0, c(theme::MUTED()));
                ui.text(process_label).text_size(12).text_color(c(theme::MUTED()));
            });
        }
        if !display.is_empty() {
            ui.row().h(18).mb(4).items_center().children(|ui| {
                ui.text(display).text_size(11).text_color(c(theme::DIM()));
            });
        }
        // ThinkingBlock (MessageView.tsx:976): border 1, radius 7,
        // padding 6px 10px, mono 11px muted, preview one line ellipsis,
        // click toggles expanded full text.
        if !thinking.trim().is_empty() {
            thread_local! {
                static OPEN: std::cell::RefCell<std::collections::HashSet<u64>> =
                    std::cell::RefCell::new(std::collections::HashSet::new());
            }
            let key = {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                thinking.hash(&mut h); timestamp_ms.hash(&mut h); h.finish()
            };
            let open = thinking_default_expanded() ^ OPEN.with(|o| o.borrow().contains(&key));
            let preview = thinking_preview(thinking);
            // ThinkingIcon: 14px, gold #d4a017 when expanded, muted
            // otherwise; button min-height 1.5em centres it on the
            // first line, container align-items flex-start.
            let (_, resp) = ui.row().w_fill().px(10).py(6).gap(6).items_start()
                .border(1, c(theme::BORDER())).rounded(7)
                .children_with_response(|ui| {
                    ui.column().w(14).h(17).justify_center().items_center().children(|ui| {
                        let col = if open {
                            cpui::Color::hex(0xd4a017)
                        } else {
                            c(theme::MUTED())
                        };
                        crate::icons::draw(ui, crate::icons::WebIcon::Lightbulb, super::thinking_icon::THINKING_ICON_SIZE as f32, col);
                    });
                    if open {
                        ui.text(thinking.to_string()).text_size(11).mono().text_color(c(theme::MUTED()));
                    } else {
                        ui.column().w_fill().children(|ui| {
                            ui.text(if preview.is_empty() { "...".to_string() } else { preview })
                                .text_size(11).mono().truncate().text_color(c(theme::MUTED()));
                        });
                    }
                    if duration_ms > 0 {
                        ui.text(format!("{}s", (duration_ms + 500) / 1000))
                            .text_size(11).mono().text_color(c(theme::DIM()));
                    }
                });
            if resp.clicked() {
                OPEN.with(|o| { let mut o = o.borrow_mut(); if !o.remove(&key) { o.insert(key); } });
            }
        }
        markdown::render(ui, &text_block_content(text));
        // TurnWrittenFiles (TurnWrittenFiles.tsx): chips of the files this
        // turn wrote, flex-wrap gap 6 marginTop 6; chip mono 12 on
        // --bg-subtle, border, radius 6; open button padding 2 6 2 8 gap 4
        // with a 12px file icon; copy button w22 with a left border.
        if !written_files.is_empty() {
            let subtle = if theme::is_dark() {
                cpui::Color::hex(0xffffff).alpha(0.04)
            } else {
                cpui::Color::hex(0x000000).alpha(0.03)
            };
            let chip_w = |path: &str| -> i32 {
                let name = path.rsplit('/').next().unwrap_or(path);
                8 + 12 + 4 + name.chars().map(|ch| if (ch as u32) > 0x2e7f { 12 } else { 7 }).sum::<i32>() + 6 + 22 + 2
            };
            let mut rows: Vec<Vec<&String>> = vec![Vec::new()];
            let mut row_w = 0;
            for path in written_files {
                let w = chip_w(path);
                if row_w > 0 && row_w + 6 + w > content_w {
                    rows.push(Vec::new());
                    row_w = 0;
                }
                if row_w > 0 { row_w += 6; }
                row_w += w;
                rows.last_mut().unwrap().push(path);
            }
            ui.column().mt(6).gap(6).children(|ui| {
                for row in rows {
                    ui.row().gap(6).items_center().children(|ui| {
                        for path in row {
                            let name = path.rsplit('/').next().unwrap_or(path).to_string();
                            ui.row().items_center().rounded(6)
                                .border(1, c(theme::BORDER())).bg(subtle)
                                .children(|ui| {
                                    let (_, open_resp) = ui.row().pl(8).pr(6).py(2)
                                        .gap(4).items_center()
                                        .children_with_response(|ui| {
                                            crate::components::file_icons::draw_file_icon(ui, &name, 12.0);
                                            ui.text(name.clone()).text_size(12).mono()
                                                .text_color(c(theme::TEXT()));
                                        });
                                    crate::ui::ptr(ui, &open_resp);
                                    crate::ui::tooltip(ui, &open_resp, path.clone());
                                    if open_resp.clicked() {
                                        open_file = Some(path.clone());
                                    }
                                    let copied = COPIED.with(|cell| {
                                        let (p, at) = &*cell.borrow();
                                        p == path && at.elapsed().as_millis() < 1500
                                    });
                                    let (_, copy_resp) = ui.row().w(22).py(2)
                                        .justify_center().items_center()
                                        .border_l(1, c(theme::BORDER()))
                                        .children_with_response(|ui| {
                                            if copied {
                                                crate::icons::draw(ui, crate::icons::WebIcon::Check, 11.0, c(theme::ACCENT()));
                                            } else {
                                                crate::icons::draw(ui, crate::icons::WebIcon::Copy, 11.0, c(theme::DIM()));
                                            }
                                        });
                                    crate::ui::ptr(ui, &copy_resp);
                                    crate::ui::tooltip(ui, &copy_resp, if copied { "已复制路径" } else { "复制路径" });
                                    if copy_resp.clicked() {
                                        COPIED.with(|cell| *cell.borrow_mut() =
                                            (path.clone(), std::time::Instant::now()));
                                        let text = path.clone();
                                        std::thread::spawn(move || {
                                            use std::io::Write;
                                            crate::clipboard::copy_text(text.to_string());
                                        });
                                    }
                                });
                        }
                    });
                }
            });
        }
        // Provider error block (MessageView.tsx: error alert box):
        // danger-tinted box under the reply when stopReason=error. The
        // wording rule is assistant_error_message (empty message falls back
        // to "Unknown provider error"); a non-error stop shows nothing.
        if let Some(provider_error) = assistant_error_message(
            false,
            if stop_reason.is_empty() { None } else { Some(stop_reason) },
            if error_message.is_empty() { None } else { Some(error_message) },
        ) {
            let danger = c(theme::DANGER());
            let (_, _) = ui.column().w_fill().mt(8).px(10).py(7).rounded(6)
                .border(1, danger.alpha(0.3)).bg(danger.alpha(0.07))
                .children_with_response(|ui| {
                    ui.text(format!("Error: {}", provider_error)).mono().text_size(12)
                        .line_height(18.0).text_color(danger);
                });
        }
        // Truncated notice (MessageView.tsx): warning box when the reply hit
        // the output limit. Unanswered truncation (no answer text) names the
        // other message; an answered one points at the output limit.
        let truncated = stop_reason == "length";
        if truncated {
            let unanswered = text.trim().is_empty();
            let msg = if unanswered {
                "输出在生成正文前就达到了上限：额度被思考或接近占满的上下文耗尽。再发消息很可能再次截断。请先压缩上下文，或降低思考档位。"
            } else {
                "回复因达到模型输出长度上限而被截断。发送一条后续消息以继续。"
            };
            let warning = c(theme::AMBER());
            let (_, _) = ui.column().w_fill().mt(8).px(10).py(7).rounded(6)
                .border(1, warning.alpha(0.3)).bg(warning.alpha(0.07))
                .children_with_response(|ui| {
                    ui.text(msg).mono().text_size(12)
                        .line_height(18.0).text_color(warning);
                });
        }
        // Stats line (MessageView formatUsage): up/down/R counts at
        // 11px dim, the timestamp right at 10px.
        let mut parts: Vec<(Option<crate::icons::WebIcon>, String)> = Vec::new();
        if stop_reason == "aborted" {
            parts.push((None, "已中止".to_string()));
        }
        if input_tokens > 0 {
            parts.push((Some(crate::icons::WebIcon::StatUp), format_notice_tokens(input_tokens as f64)));
        }
        if output_tokens > 0 {
            parts.push((Some(crate::icons::WebIcon::StatDown), format_notice_tokens(output_tokens as f64)));
        }
        if cache_read > 0 {
            parts.push((None, format!("R{}", format_notice_tokens(cache_read as f64))));
        }
        if duration_ms > 0 {
            parts.push((None, format!("\u{b7} {}", format_turn_duration(duration_ms as f64))));
        }
        ui.row().w_fill().h(22).mt(4).gap(8).items_center().children(|ui| {
            if !parts.is_empty() {
                ui.row().gap(7).items_center().children(|ui| {
                    for (icon, part) in &parts {
                        ui.row().gap(1).items_center().children(|ui| {
                            if let Some(icon) = icon {
                                crate::icons::draw(ui, *icon, 9.0, c(theme::DIM()));
                            }
                            ui.text(part).text_size(11).text_color(c(theme::DIM()));
                        });
                    }
                });
            }
            if !text.trim().is_empty() {
                // MessageCopyButton: icon 11 + label, h22 px8 gap4 r5,
                // dim, accent on hover/copied (1500ms).
                thread_local! {
                    static COPIED_AT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
                }
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                let copied = COPIED_AT.with(|t| now.saturating_sub(t.get()) < 1500 && t.get() > 0);
                let (_, resp) = ui.row().h(22).px(8).gap(4).items_center().rounded(5)
                    .hover(|st| st.bg(c(theme::HOVER())))
                    .children_with_response(|ui| {
                        let fg = if !bubble_hovered { cpui::Color::hex(0).alpha(0.0) }
                            else { c(if copied { theme::ACCENT() } else { theme::DIM() }) };
                        crate::icons::draw(ui, if copied { crate::icons::WebIcon::Check } else { crate::icons::WebIcon::Copy }, 11.0, fg);
                        ui.text(if copied { "已复制" } else { "复制" }).text_size(11).text_color(fg);
                    });
                if bubble_hovered {
                    crate::ui::ptr(ui, &resp);
                    crate::ui::tooltip(ui, &resp, "复制消息".to_string());
                }
                if bubble_hovered && resp.clicked() {
                    use std::io::Write;
                    crate::clipboard::copy_text(text.to_string());
                    COPIED_AT.with(|t| t.set(now));
                }
            }
            ui.spacer();
            ui.text(&format_message_time(timestamp_ms)).text_size(10).text_color(c(theme::DIM()));
        });
    });
    if bubble_resp.hovered() {
        HOVERED_TS.with(|h| h.set(timestamp_ms));
    } else if bubble_hovered {
        HOVERED_TS.with(|h| h.set(0));
    }
    open_file
}

/// pi-web formatTime: today HH:MM, else "M月D日 HH:MM" (zh short date).
fn format_message_time(timestamp_ms: u64) -> String {
    if timestamp_ms == 0 {
        return String::new();
    }
    let offset_min: i64 = std::env::var("PI_CPUI_TZ_OFFSET_MIN")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or_else(|| time::UtcOffset::local_offset_at(time::OffsetDateTime::from_unix_timestamp((timestamp_ms/1000) as i64).unwrap_or(time::OffsetDateTime::UNIX_EPOCH)).map(|o| (o.whole_minutes()) as i64).unwrap_or(480));
    let local = |ms: i64| {
        let days = (ms + offset_min * 60_000).div_euclid(86_400_000);
        // civil-from-days (Howard Hinnant's algorithm)
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (if m <= 2 { y + 1 } else { y }, m, d)
    };
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let (y, m, d) = local(timestamp_ms as i64);
    let today = local(now_ms);
    let hhmm = format_hhmm(timestamp_ms);
    if (y, m, d) == today {
        hhmm
    } else if y == today.0 {
        format!("{m}月{d}日 {hhmm}")
    } else {
        format!("{y}年{m}月{d}日 {hhmm}")
    }
}

/// The tool card: `name|detail|duration`, its detail under it when expanded.
fn tool_card(ui: &mut Ui<'_>, text: &str, expanded: bool, tool_output: &str, args_text: &str, diff_text: &str, body_text: &str) -> bool {
    let mut parts = text.split('|');
    let name = parts.next().unwrap_or("tool").to_owned();
    let detail = parts.next().unwrap_or("").to_owned();
    let duration = parts.next().unwrap_or("").to_owned();
    let is_error = parts.next() == Some("1");
    let state = if is_error || detail.starts_with("error:") {
        ToolState::Error
    } else if detail.is_empty() {
        ToolState::Pending
    } else {
        ToolState::Done
    };
    let (_, response) = ui
        .column()
        .w_fill()
        .border(
            1,
            c(if state == ToolState::Error {
                theme::DANGER()
            } else {
                theme::TOOL_BORDER()
            }),
        )
        .rounded(7)
        .bg(c(theme::TOOL_BG()))
        .children_with_response(|ui| {
            ui.row().w_fill().px(10).py(6).gap(7).items_center().children(|ui| {
                ui.text(name.clone())
                    .mono()
                    .text_size(11)
                    .font_bold()
                    .text_color(c(match state {
                        ToolState::Error => theme::DANGER(),
                        ToolState::Pending => theme::MUTED(),
                        ToolState::Done => theme::SUCCESS(),
                    }));
                ui.column().w_fill().children(|ui| {
                    ui.text(detail.clone())
                        .mono()
                        .truncate()
                        .text_size(11)
                        .text_color(c(theme::DIM()));
                });
                if name == "codemode" && !args_text.is_empty() {
                    let omitted: usize = args_text.lines()
                        .find_map(|l| l.strip_prefix("\u{1}omitted\t"))
                        .and_then(|n| n.parse().ok()).unwrap_or(0);
                    let calls = args_text.lines().filter(|l| !l.starts_with('\u{1}')).count();
                    ui.text(format!("{} 次调用", calls + omitted))
                        .text_size(11).text_color(c(theme::DIM()));
                }
                if !duration.is_empty() {
                    // MessageView time span: fontSize 10, marginLeft
                    // auto, whiteSpace nowrap — never wraps.
                    let w = duration.chars().count() as i32 * 6 + 4;
                    ui.column().w(w).items_end().children(|ui| {
                        ui.text(duration)
                            .text_size(11)
                            .truncate()
                            .text_color(c(theme::DIM()));
                    });
                }
                crate::icons::draw(
                    ui,
                    if expanded { crate::icons::WebIcon::ChevronDown } else { crate::icons::WebIcon::ChevronRight },
                    14.0,
                    c(theme::DIM()),
                );
            });
            if expanded {
                if !body_text.is_empty() {
                    // write file text / codemode script / apply_patch files.
                    if let Some(files) = parse_apply_patch_input(body_text) {
                        ui.scroll().w_fill().max_h(560).children(|ui| {
                            ui.column().w_fill().border_t(1, c(theme::TOOL_BORDER()))
                                .bg(c(theme::BG())).children(|ui| {
                                    for file in &files {
                                        render_split_rows(ui, file, PatchDiffLayout::Split);
                                    }
                                });
                        });
                    } else {
                        ui.column().w_fill().px(10).py(8).border_t(1, c(theme::TOOL_BORDER()))
                            .bg(c(theme::PANEL())).children(|ui| {
                                for line in body_text.lines() {
                                    ui.text(if line.is_empty() { " ".to_string() } else { line.to_string() })
                                        .mono().text_size(12).text_color(c(theme::MUTED()));
                                }
                            });
                    }
                }
                if name == "codemode" && !args_text.is_empty() {
                    // CodemodeCallList: 工具调用 title, omitted line, newest
                    // 20 calls (earlier behind 显示更早的 N 次调用), status
                    // icon/name/args/duration/cost rows, error under its
                    // call, model-cost total last. mono 11.5, gap 3,
                    // padding 6px 10px on bg-subtle.
                    thread_local! {
                        static SHOW_ALL: std::cell::RefCell<std::collections::HashSet<u64>> =
                            std::cell::RefCell::new(std::collections::HashSet::new());
                    }
                    let list_key = {
                        use std::hash::{Hash, Hasher};
                        let mut h = std::collections::hash_map::DefaultHasher::new();
                        args_text.hash(&mut h); h.finish()
                    };
                    let show_all = SHOW_ALL.with(|s| s.borrow().contains(&list_key));
                    let omitted: usize = args_text.lines()
                        .find_map(|l| l.strip_prefix("\u{1}omitted\t"))
                        .and_then(|n| n.parse().ok()).unwrap_or(0);
                    let total_cost: Option<f64> = args_text.lines()
                        .find_map(|l| l.strip_prefix("\u{1}total\t"))
                        .and_then(|n| n.parse().ok());
                    let call_lines: Vec<&str> = args_text.lines()
                        .filter(|l| !l.starts_with('\u{1}')).collect();
                    let hidden = if show_all { 0 } else { call_lines.len().saturating_sub(super::codemode_tool_view::CODEMODE_VISIBLE_CALLS) };
                    let mut show_clicked = false;
                    ui.column().w_fill().px(10).py(6).gap(super::codemode_tool_view::CODEMODE_TOOL_VIEW_GAP as i32).border_t(1, c(theme::TOOL_BORDER()))
                        .bg(c(theme::PANEL())).children(|ui| {
                            ui.text("工具调用").mono().text_size(11).text_color(c(theme::DIM()));
                            if omitted > 0 {
                                ui.text(format!("更早的 {omitted} 次调用未显示")).mono().text_size(11)
                                    .text_color(c(theme::DIM()));
                            }
                            if hidden > 0 {
                                let (_, r) = ui.row().items_center().children_with_response(|ui| {
                                    ui.text(format!("显示更早的 {hidden} 次调用")).mono().text_size(11)
                                        .text_color(c(theme::ACCENT()));
                                });
                                if r.clicked() { show_clicked = true; }
                            }
                            for row in &call_lines[hidden..] {
                                let f: Vec<&str> = row.split('\t').collect();
                                let get = |i: usize| f.get(i).copied().unwrap_or("");
                                let (icon, color) = match get(2) {
                                    "running" => ("…", theme::AMBER()),
                                    "error" => ("✗", theme::DANGER()),
                                    "cancelled" => ("⊘", theme::DIM()),
                                    _ => ("✓", theme::SUCCESS()),
                                };
                                ui.row().w_fill().gap(6).items_start().children(|ui| {
                                    ui.column().w(12).items_center().children(|ui| {
                                        ui.text(icon).mono().text_size(11).text_color(c(color));
                                    });
                                    ui.text(get(0).to_string()).mono().text_size(11).font_semibold()
                                        .text_color(c(theme::MUTED()));
                                    if !get(1).is_empty() {
                                        ui.column().w_fill().children(|ui| {
                                            ui.text(get(1).to_string()).mono().text_size(11)
                                                .truncate().text_color(c(theme::DIM()));
                                        });
                                    } else {
                                        ui.spacer();
                                    }
                                    let dur = get(3).parse::<f64>().ok()
                                        .map(|ms| format_codemode_duration(Some(ms))).unwrap_or_default();
                                    if !dur.is_empty() {
                                        ui.text(dur).mono().text_size(11).text_color(c(theme::DIM()));
                                    }
                                    if let Ok(cost) = get(4).parse::<f64>() {
                                        if cost > 0.0 {
                                            ui.text(format_codemode_cost(cost)).mono().text_size(11)
                                                .text_color(c(theme::DIM()));
                                        }
                                    }
                                });
                                if !get(5).is_empty() {
                                    ui.row().w_fill().children(|ui| {
                                        ui.column().w(18).children(|_| {});
                                        ui.column().w_fill().children(|ui| {
                                            ui.text(get(5).to_string()).mono().text_size(11)
                                                .text_color(c(theme::DANGER()));
                                        });
                                    });
                                }
                            }
                            if let Some(total) = total_cost {
                                ui.text(format!("模型调用：{}", format_codemode_cost(total)))
                                    .mono().text_size(11).text_color(c(theme::DIM()));
                            }
                        });
                    if show_clicked {
                        SHOW_ALL.with(|s| { s.borrow_mut().insert(list_key); });
                    }
                }
                if !diff_text.is_empty() {
                    // PairedDiffResult: split diff, no args/result text.
                    ui.scroll().w_fill().max_h(560).children(|ui| {
                    ui.column().w_fill().border_t(1, c(theme::TOOL_BORDER()))
                        .bg(c(theme::BG())).children(|ui| {
                            match parse_unified_patch(diff_text) {
                                Some(files) => {
                                    for file in &files {
                                        render_split_rows(ui, file, PatchDiffLayout::Split);
                                    }
                                }
                                None => render_patch_text(ui, diff_text),
                            }
                        });
                    });
                } else {
                    // ToolFieldRows: flat args table on bg-subtle.
                    if body_text.is_empty() && !args_text.is_empty() {
                        ui.column().w_fill().px(10).py(6).border_t(1, c(theme::TOOL_BORDER()))
                            .bg(c(theme::PANEL())).children(|ui| {
                                let label_w = args_text.lines()
                                    .map(|r| r.split('\t').next().unwrap_or("").chars().count())
                                    .max().unwrap_or(0) as i32 * 7;
                                for row in args_text.lines() {
                                    let mut it = row.splitn(2, '\t');
                                    let key = it.next().unwrap_or("").to_string();
                                    let value = it.next().unwrap_or("").to_string();
                                    ui.row().w_fill().py(4).gap(12).items_start().children(|ui| {
                                        ui.column().w(label_w).children(|ui| {
                                            ui.text(key).text_size(11).text_color(c(theme::DIM()));
                                        });
                                        if value.contains('\n') {
                                            // TOOL_FIELD_BLOCK: bordered pre, maxHeight 260.
                                            ui.scroll().w_fill().max_h(260).children(|ui| {
                                                ui.column().w_fill().px(10).py(8)
                                                    .border(1, c(theme::BORDER())).rounded(6)
                                                    .bg(c(theme::BG())).children(|ui| {
                                                        for line in value.lines() {
                                                            ui.text(line.to_string()).mono().text_size(12)
                                                                .text_color(c(theme::MUTED()));
                                                        }
                                                    });
                                            });
                                        } else {
                                            ui.column().w_fill().children(|ui| {
                                                ui.text(value).mono().text_size(12)
                                                    .text_color(c(theme::MUTED()));
                                            });
                                        }
                                    });
                                }
                            });
                    }
                    // PairedResult: output pre on bg, divider above.
                    let empty = tool_output.trim().is_empty() || tool_output.trim() == "(no output)";
                    // PairedResult: divider + bg-subtle frame, pre bg maxH
                    // 400 overflow auto — the scroll box keeps its own
                    // border so the output area reads as a box.
                    ui.column().w_fill().border_t(1, c(theme::TOOL_BORDER()))
                        .bg(c(theme::PANEL())).px(8).py(8).children(|ui| {
                    if empty {
                        crate::ui::pre_scroll(ui, 400, "(无输出)", theme::DIM());
                    } else {
                        crate::ui::pre_scroll(ui, 400, tool_output,
                            if state == ToolState::Error { theme::DANGER() } else { theme::MUTED() });
                    }
                    });
                }
            }
        });
    response.clicked()
}

/// A diff's rows as the card draws them: the marker, the number, the line.
pub fn render_split_rows(ui: &mut Ui<'_>, file: &SplitDiffFile, layout: PatchDiffLayout) {
    ui.column().w_fill().children(|ui| match layout {
        PatchDiffLayout::Split => {
            for row in &file.rows {
                match row {
                    SplitDiffRow::Hunk { .. } => {}
                    SplitDiffRow::Gap { count } => {
                        ui.text(gap_marker_text(*count, &|key, _| key.to_string()))
                            .text_size(11)
                            .text_color(c(theme::DIM()));
                    }
                    SplitDiffRow::Line { left, right } => {
                        ui.row().w_fill().gap(8).children(|ui| {
                            split_cell(ui, left);
                            split_cell(ui, right);
                        });
                    }
                }
            }
        }
        PatchDiffLayout::Stacked => {
            for row in unified_diff_lines(file) {
                match row {
                    UnifiedDiffRow::Gap { count } => {
                        ui.text(gap_marker_text(count, &|key, _| key.to_string()))
                            .text_size(11)
                            .text_color(c(theme::DIM()));
                    }
                    UnifiedDiffRow::Line(line) => {
                        let line_no = if line.kind == SplitDiffCellType::Removed {
                            line.old_line_no
                        } else {
                            line.new_line_no
                        };
                        split_cell(
                            ui,
                            &SplitDiffCell {
                                line_no,
                                text: line.text,
                                cell_type: line.kind,
                            },
                        );
                    }
                }
            }
        }
    });
}

fn split_cell(ui: &mut Ui<'_>, cell: &SplitDiffCell) {
    ui.row().w_fill().children(|ui| {
        ui.text(match cell.line_no {
            Some(number) => number.to_string(),
            None => String::new(),
        })
        .mono()
        .text_size(11)
        .text_color(c(theme::DIM()));
        ui.text(split_cell_marker(cell.cell_type))
            .mono()
            .text_size(11)
            .text_color(c(match cell.cell_type {
                SplitDiffCellType::Added => theme::SUCCESS(),
                SplitDiffCellType::Removed => theme::DANGER(),
                _ => theme::DIM(),
            }));
        ui.text(if cell.text.is_empty() {
            "\u{a0}".to_string()
        } else {
            cell.text.clone()
        })
        .mono()
        .text_size(11)
        .text_color(c(if cell.cell_type == SplitDiffCellType::Empty {
            theme::DIM()
        } else {
            theme::TEXT()
        }));
    });
}

/// A patch shown as one column of lines, its gutter numbered from 1.
pub fn render_patch_text(ui: &mut Ui<'_>, text: &str) {
    ui.column().w_fill().children(|ui| {
        for (index, line) in split_lines_crlf(text).iter().enumerate() {
            let kind = patch_text_line_kind(line);
            ui.row().w_fill().gap(8).children(|ui| {
                ui.text(format!("{}", index + 1))
                    .mono()
                    .text_size(11)
                    .text_color(c(theme::DIM()));
                ui.text(if line.is_empty() {
                    "\u{a0}".to_string()
                } else {
                    line.clone()
                })
                .mono()
                .text_size(11)
                .text_color(c(match kind {
                    PatchTextLineKind::Added => theme::SUCCESS(),
                    PatchTextLineKind::Removed => theme::DANGER(),
                    PatchTextLineKind::Hunk => theme::ACCENT(),
                    PatchTextLineKind::Context => theme::TEXT(),
                }));
            });
        }
    });
}

// ── The card's richer views ─────────────────────────────────────────────────

/// The flat argument rows a card shows in place of its JSON, unless the card
/// has a view of its own: a write's file text, a codemode script, or an applied
/// patch. Streaming input goes through pi's own partial parse.
pub fn card_tool_fields(
    expanded: bool,
    written_file_text: Option<&str>,
    codemode: Option<&CodemodeCalls>,
    patch_files: Option<&Vec<SplitDiffFile>>,
    is_streaming_input: bool,
    input: &Json,
) -> Option<Vec<ToolField>> {
    if !expanded || written_file_text.is_some() || codemode.is_some() || patch_files.is_some() {
        return None;
    }
    let parsed;
    let value = if is_streaming_input {
        parsed = Json::Null;
        &parsed
    } else {
        input
    };
    tool_fields_of_input(&value.to_tool_fields())
}

/// Whether the expanded card shows its arguments: no richer view, and no
/// pending edit preview.
pub fn shows_input_block(
    is_streaming_input: bool,
    is_edit_tool: bool,
    has_result: bool,
    not_run: bool,
    has_edit_preview: bool,
    patch_files: Option<&Vec<SplitDiffFile>>,
) -> bool {
    if patch_files.is_some() {
        return false;
    }
    is_streaming_input || !is_edit_tool || (!has_result && !not_run && !has_edit_preview)
}

/// The pending edit's diff input: only while expanded, not streaming, with no
/// result, and never for a call that will not run.
pub fn edit_preview_input<'a>(
    expanded: bool,
    is_edit_tool: bool,
    is_streaming_input: bool,
    has_result: bool,
    not_run: bool,
    input: &'a Json,
) -> Option<&'a Json> {
    if expanded && is_edit_tool && !is_streaming_input && !has_result && !not_run {
        Some(input)
    } else {
        None
    }
}

/// The codemode card: the script and the calls it made, `None` while the input
/// still streams.
pub fn codemode_card(
    tool_name: &str,
    is_streaming_input: bool,
    input: &Json,
    result: Option<&ToolResultMessage>,
) -> Option<(String, CodemodeCalls)> {
    if tool_name != CODEMODE_TOOL_NAME || is_streaming_input {
        return None;
    }
    let code = codemode_script(input)?;
    let calls = match result {
        Some(result) => codemode_calls(&result.details),
        None => CodemodeCalls::default(),
    };
    Some((code, calls))
}

/// A running script's progress snapshot has calls but no content yet.
pub fn codemode_running(
    codemode: Option<&(String, CodemodeCalls)>,
    result: Option<&ToolResultMessage>,
) -> bool {
    codemode.is_some() && result.is_some_and(|result| result.content.is_empty())
}

/// The card's call count: the calls it lists plus those the snapshot left out.
pub fn codemode_call_count(codemode: Option<&(String, CodemodeCalls)>) -> usize {
    match codemode {
        None => 0,
        Some((_, calls)) => calls.calls.len() + calls.omitted,
    }
}

/// The result's text after a codemode header strip, and whether it is empty.
pub fn result_text_of(result: Option<&ToolResultMessage>, codemode: bool) -> Option<String> {
    let result = result?;
    let content = if codemode {
        strip_codemode_header(&result.content)
    } else {
        result.content.clone()
    };
    Some(AssistantContentBlock::text_of(&content))
}

/// `isError`: the result's own flag, or an apply_patch result with per-file
/// failures.
pub fn tool_card_is_error(result: Option<&ToolResultMessage>, tool_name: &str) -> bool {
    match result {
        None => false,
        Some(result) => {
            result.is_error
                || (is_apply_patch_tool_name(tool_name)
                    && apply_patch_result_has_failures(&result.details))
        }
    }
}

/// The sub-agent card's open button: the session to open and its label.
pub fn subagent_open_target(result: Option<&ToolResultMessage>) -> Option<(String, String)> {
    let result = result?;
    let (session_id, description, profile) = subagent_session_id(&result.details)?;
    Some((session_id, subagent_open_label(&description, &profile)))
}

/// The assistant message's error, abort and truncation flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssistantMessageState {
    pub provider_error: Option<String>,
    pub aborted: bool,
    pub truncated: bool,
    pub unanswered_truncation: bool,
}

pub fn assistant_message_state(
    message: &AssistantMessage,
    is_streaming: bool,
) -> AssistantMessageState {
    let provider_error = assistant_error_message(
        is_streaming,
        message.stop_reason.as_deref(),
        message.error_message.as_deref(),
    );
    let aborted = !is_streaming && message.stop_reason.as_deref() == Some("aborted");
    let truncated = !is_streaming && message.stop_reason.as_deref() == Some("length");
    AssistantMessageState {
        provider_error,
        aborted,
        truncated,
        unanswered_truncation: truncated && !has_assistant_answer(message),
    }
}

/// Whether the assistant view draws nothing: no blocks, not streaming, no
/// error, no truncation, no abort.
pub fn assistant_message_is_empty(
    block_count: usize,
    is_streaming: bool,
    state: &AssistantMessageState,
) -> bool {
    block_count == 0
        && !is_streaming
        && state.provider_error.is_none()
        && !state.truncated
        && !state.aborted
}

/// The truncation notice's word: an unanswered truncation offers the compaction.
pub fn truncation_notice_key(unanswered_truncation: bool) -> &'static str {
    if unanswered_truncation {
        "chat.truncatedWithoutAnswer"
    } else {
        "chat.truncatedByOutputLimit"
    }
}

/// The compact button's word while compacting.
pub fn compact_button_key(is_compacting: bool) -> &'static str {
    if is_compacting {
        "chat.compacting"
    } else {
        "chat.compactContext"
    }
}

/// The thinking block's preview line, from the block's own thought.
pub fn thinking_block_preview(thinking: &ThinkingContent) -> String {
    thinking_preview(&thinking.thinking)
}

/// The thinking block's text: the loaded content for a deferred block, the
/// block's own thought otherwise.
pub fn thinking_block_text(block: &ThinkingContent, loaded: Option<&str>) -> String {
    if block.deferred {
        loaded.unwrap_or("").to_string()
    } else {
        block.thinking.clone()
    }
}

/// The thinking block's expanded body: loading, the error, or its text.
pub fn thinking_body_text(
    loading: bool,
    error: Option<&str>,
    text: &str,
    t: &dyn Fn(&str) -> String,
) -> String {
    if loading {
        t("i18n.loadingThinking")
    } else if let Some(error) = error {
        error.to_string()
    } else {
        text.to_string()
    }
}

/// The thinking block's own box.
pub const THINKING_BLOCK_RADIUS: f64 = 7.0;
pub const THINKING_BLOCK_PADDING: &str = "6px 10px";
pub const THINKING_TOGGLE_EXPANDED_WIDTH: f64 = 14.0;
pub const THINKING_ICON_SIZE: f64 = 11.0;

/// `clipLine`: a line longer than `EDIT_PREVIEW_MAX_LINE_CHARS` units ends in
/// an ellipsis; the preview's own cap.
pub fn clip_preview_line(text: &str) -> String {
    if text.chars().count() <= EDIT_PREVIEW_MAX_LINE_CHARS {
        text.to_string()
    } else {
        format!(
            "{}\u{2026}",
            slice_text(text, 0, Some(EDIT_PREVIEW_MAX_LINE_CHARS as i64))
        )
    }
}

/// Whether a card's tool is an edit, which previews its own diff.
pub fn card_is_edit_tool(tool_name: &str) -> bool {
    is_edit_tool_name(tool_name)
}

/// The card's label for an apply_patch call, else `None`.
pub fn card_patch_label(block: &ToolCallContent) -> Option<String> {
    if is_apply_patch_tool_name(&block.tool_name) {
        summarize_apply_patch_input(block)
    } else {
        None
    }
}

// AssistantMessageView, AssistantMessageHeader, BlockView, TextBlock,
// ThinkingBlock, ToolCallBlock, ToolClockTime, SplitDiffCellView,
// SplitDiffHeader, PatchTextView, DiffGapRow, StackedDiffLineView,
// PatchDiffFiles, SplitFilesView, SplitPatchView, PairedDiffResult,
// PairedResult, ResultImages, MessageCopyButton, SafeMarkdownBody,
// CompactionMessageView, CompactionSummaryDetails, CompactionFileMetadata,
// CompactionFileList, CustomMessageView, ToolFieldRows, UsagePart,
// BashExecutionView — markup with no body of its own; every value they show is
// one of the functions above. The `memo()` comparator is
// `have_same_relevant_tool_entries` plus the source's own prop comparisons.
// and the response check are translated; the request itself needs a client.
// a network call; `needs_upload_restore` says when it is needed.
// Done: load_full_output fetch. BashExecutionView's loadFullOutput — the URL, the error
// keys and the truncation note are translated; the request is not.
// copied-state timer is `COPY_RESET_MS`.
// message's reveal — the guard and its labels are translated; the MarkdownBody
// itself lives in markdown_body.rs.
// Done(interaction-depth): useWebCardForCall and PluginToolCard — another file's
// components; `web_card_status` is this card's own contribution.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::lib_i18n_format::interpolate_message;
    use crate::lib::lib_i18n_messages_en::message as en_message;

    fn en(key: &str) -> String {
        en_message(key)
            .unwrap_or_else(|| panic!("missing i18n key {key}"))
            .to_string()
    }

    fn en_params(key: &str, params: &[(&str, &str)]) -> String {
        interpolate_message(&en(key), params)
    }

    fn json(text: &str) -> Json {
        parse_json_value(text).expect("valid json")
    }

    fn text_block(text: &str) -> AssistantContentBlock {
        AssistantContentBlock::Text(TextContent {
            text: text.to_string(),
        })
    }

    fn assistant(content: Vec<AssistantContentBlock>) -> AssistantMessage {
        AssistantMessage {
            content,
            model: "muse-spark-1.3".into(),
            provider: "agentline".into(),
            ..Default::default()
        }
    }

    fn user_text(text: &str) -> AgentMessage {
        AgentMessage::User(UserMessage {
            content: MessageContent::Text(text.to_string()),
            timestamp: None,
        })
    }

    #[test]
    fn the_token_estimate_counts_cjk_one_and_others_quarters() {
        assert_eq!(estimate_tokens(""), 0.0);
        assert_eq!(estimate_tokens("abcd"), 1.0);
        assert_eq!(estimate_tokens("\u{4f60}\u{597d}"), 2.0);
        assert_eq!(estimate_tokens("a\u{4f60}"), 1.25);
        // The pattern's ranges: Hangul, CJK, and the ideographic plane.
        assert!(is_cjk('\u{ac00}'));
        assert!(is_cjk('\u{3000}'));
        assert!(is_cjk('\u{9fff}'));
        assert!(is_cjk('\u{20000}'));
        assert!(!is_cjk('a'));
        assert!(!is_cjk('\u{1f600}'));
    }

    #[test]
    fn the_estimate_cache_reuses_an_appended_prefix() {
        let previous = TokenEstimateCacheEntry {
            text: "abcd".into(),
            tokens: 1.0,
        };
        // An appended delta adds only its own count.
        assert_eq!(estimate_updated_tokens(Some(&previous), "abcdefgh"), 2.0);
        // A rewrite counts the whole text.
        assert_eq!(estimate_updated_tokens(Some(&previous), "xy"), 0.5);
        assert_eq!(estimate_updated_tokens(None, "abcd"), 1.0);
        // A delta completing a surrogate pair drops the quarter it was counted as.
        let previous = TokenEstimateCacheEntry {
            text: "a\u{1f600}".chars().take(2).collect(),
            tokens: 0.5,
        };
        // "a" plus a lone high surrogate, which Rust cannot hold: the cache's
        // own text is "a" and a code point.
        let _ = previous;
        let previous = TokenEstimateCacheEntry {
            text: "a".into(),
            tokens: 0.25,
        };
        // Rust cannot hold a lone surrogate, so the pair never splits here.
        assert_eq!(estimate_updated_tokens(Some(&previous), "a\u{1f600}"), 0.5);
    }

    #[test]
    fn the_token_estimate_text_picks_the_blocks_own_text() {
        assert_eq!(
            get_token_estimate_text(&text_block("hi")).as_deref(),
            Some("hi")
        );
        let thinking = AssistantContentBlock::Thinking(ThinkingContent {
            thinking: "hm".into(),
            deferred: false,
        });
        assert_eq!(get_token_estimate_text(&thinking).as_deref(), Some("hm"));
        let call = AssistantContentBlock::ToolCall(ToolCallContent {
            tool_call_id: "t1".into(),
            tool_name: "read".into(),
            input: json(r#"{"path":"a.ts"}"#),
            raw_input: None,
        });
        assert_eq!(
            get_token_estimate_text(&call).as_deref(),
            Some(r#"{"path":"a.ts"}"#)
        );
        let streaming = AssistantContentBlock::ToolCall(ToolCallContent {
            tool_call_id: "t1".into(),
            tool_name: "read".into(),
            input: json("{}"),
            raw_input: Some(r#"{"path":"#.into()),
        });
        assert_eq!(
            get_token_estimate_text(&streaming).as_deref(),
            Some(r#"{"path":"#)
        );
        assert_eq!(
            get_token_estimate_text(&AssistantContentBlock::Image(ImageBlock::default())),
            None
        );
    }

    #[test]
    fn surrogates_match_their_ranges() {
        assert!(is_high_surrogate(0xd800));
        assert!(is_high_surrogate(0xdbff));
        assert!(!is_high_surrogate(0xdc00));
        assert!(is_low_surrogate(0xdc00));
        assert!(is_low_surrogate(0xdfff));
        assert!(!is_low_surrogate(0xe000));
    }

    #[test]
    fn json_text_matches_the_browsers_forms() {
        assert_eq!(json_compact(&json("{}")), "{}");
        assert_eq!(json_pretty(&json("{}")), "{}");
        assert_eq!(json_pretty(&json("[]")), "[]");
        assert_eq!(
            json_compact(&json(r#"{"a":1,"b":[true,null,"x"]}"#)),
            r#"{"a":1,"b":[true,null,"x"]}"#
        );
        assert_eq!(json_pretty(&json(r#"{"a":1}"#)), "{\n  \"a\": 1\n}");
        assert_eq!(json_quote("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
        assert_eq!(json_quote("\u{1}"), "\"\\u0001\"");
    }

    #[test]
    fn the_thinking_cache_moves_a_hit_and_drops_the_oldest() {
        let mut cache = ThinkingContentCache::new();
        assert!(cache.is_empty());
        cache.set("a".into(), "1".into());
        cache.set("b".into(), "2".into());
        // A hit moves to the end.
        assert_eq!(cache.get("a").as_deref(), Some("1"));
        cache.set("c".into(), "3".into());
        for index in 0..(MAX_THINKING_CACHE_ENTRIES - 2) {
            cache.set(format!("k{index}"), index.to_string());
        }
        assert_eq!(cache.len(), MAX_THINKING_CACHE_ENTRIES);
        // "b" was the oldest after "a" moved up, so it is gone.
        assert_eq!(cache.get("b"), None);
        assert_eq!(cache.get("a").as_deref(), Some("1"));
        cache.remove("a");
        assert_eq!(cache.get("a"), None);
        assert_eq!(ThinkingContentCache::key("s", "e", 2), "s:e:2");
        assert_eq!(
            thinking_content_url("a b", "e/1", 0),
            "/api/sessions/a%20b/entries/e%2F1/thinking?blockIndex=0"
        );
        assert_eq!(
            encode_uri_component("a-b_c.d!e~f*g'h(i)"),
            "a-b_c.d!e~f*g'h(i)"
        );
        assert_eq!(thinking_from_response(Some("t")), Ok("t".to_string()));
        assert_eq!(
            thinking_from_response(None),
            Err("Invalid thinking response")
        );
    }

    #[test]
    fn message_bytes_match_the_source() {
        assert_eq!(format_message_bytes(999), "999 B");
        assert_eq!(format_message_bytes(1_000), "1 KB");
        assert_eq!(format_message_bytes(1_500), "2 KB");
        assert_eq!(format_message_bytes(1_000_000), "1.0 MB");
        assert_eq!(format_message_bytes(1_234_567), "1.2 MB");
    }

    #[test]
    fn the_model_display_name_follows_the_configured_names() {
        let names = vec![
            (
                "agentline:muse-spark-1.3".to_string(),
                "Muse Spark".to_string(),
            ),
            ("other:sonnet".to_string(), "Sonnet".to_string()),
            ("agentline/opus".to_string(), "Opus".to_string()),
        ];
        assert_eq!(
            get_model_display_name("AgentLine", "muse-spark-1.3", &names),
            "Muse Spark"
        );
        // A response model with a provider prefix matches the configured id's tail.
        assert_eq!(
            get_model_display_name("other", "vendor/sonnet", &names),
            "Sonnet"
        );
        // A bare key matches the whole response model.
        assert_eq!(
            get_model_display_name("x", "agentline/opus", &names),
            "Opus"
        );
        assert_eq!(
            get_model_display_name("agentline", "unknown", &names),
            "agentline/unknown"
        );
        assert_eq!(get_model_display_name("p", "m", &[]), "p/m");
    }

    #[test]
    fn times_and_dates_follow_the_languages() {
        let now = ms_from_civil(2024, 5, 20, 15, 30, 0);
        let today = ms_from_civil(2024, 5, 20, 3, 5, 0);
        assert_eq!(
            format_time(Some(today), now, "en").as_deref(),
            Some("3:05 AM")
        );
        assert_eq!(
            format_time(Some(today), now, "zh-CN").as_deref(),
            Some("03:05")
        );
        let older = ms_from_civil(2024, 5, 18, 15, 5, 0);
        assert_eq!(
            format_time(Some(older), now, "en").as_deref(),
            Some("May 18 3:05 PM")
        );
        assert_eq!(
            format_time(Some(older), now, "zh-CN").as_deref(),
            Some("5月18日 15:05")
        );
        let last_year = ms_from_civil(2023, 5, 18, 15, 5, 0);
        assert_eq!(
            format_time(Some(last_year), now, "en").as_deref(),
            Some("May 18, 2023 3:05 PM")
        );
        assert_eq!(format_time(None, now, "en"), None);
        assert_eq!(format_clock("en", 0, 7), "12:07 AM");
        assert_eq!(format_clock("en", 12, 7), "12:07 PM");
        assert_eq!(format_clock("ko", 13, 7), "13:07");
        // The step's start keeps seconds, and adds the date on another day.
        assert_eq!(format_step_start(today, now, "en"), "03:05:00");
        assert_eq!(format_step_start(older, now, "en"), "May 18 15:05:00");
        assert_eq!(
            step_started_title(Some(today), now, "en", &|key, params| en_params(
                key, params
            ))
            .as_deref(),
            Some("Started 03:05:00")
        );
        assert_eq!(
            step_started_title(None, now, "en", &|key, params| en_params(key, params)),
            None
        );
        // `ms_from_civil` and `civil_parts` round-trip.
        assert_eq!(
            civil_parts(now),
            CivilParts {
                year: 2024,
                month: 5,
                day: 20,
                hour: 15,
                minute: 30,
                second: 0
            }
        );
    }

    #[test]
    fn the_message_text_rules_keep_images_in_place() {
        let message = UserMessage {
            content: MessageContent::Blocks(vec![
                AssistantContentBlock::Image(ImageBlock::default()),
                text_block("old"),
                text_block("second"),
            ]),
            timestamp: Some(5.0),
        };
        let replaced = replace_user_message_text(&message, "new");
        let MessageContent::Blocks(blocks) = &replaced.content else {
            panic!("blocks")
        };
        // Only the first text block survives: the source pushes the new text
        // once and skips every later one.
        assert_eq!(blocks.len(), 2);
        assert!(matches!(blocks[0], AssistantContentBlock::Image(_)));
        assert_eq!(AssistantContentBlock::text_of(blocks), "new");
        assert_eq!(replaced.timestamp, Some(5.0));
        // A message with no text block gets the new text in front.
        let message = UserMessage {
            content: MessageContent::Blocks(vec![AssistantContentBlock::Image(
                ImageBlock::default(),
            )]),
            timestamp: None,
        };
        let replaced = replace_user_message_text(&message, "new");
        let MessageContent::Blocks(blocks) = &replaced.content else {
            panic!("blocks")
        };
        assert!(matches!(blocks[0], AssistantContentBlock::Text(_)));
        // A string message replaces its content outright.
        let message = UserMessage {
            content: MessageContent::Text("old".into()),
            timestamp: None,
        };
        assert_eq!(
            replace_user_message_text(&message, "new").content,
            MessageContent::Text("new".into())
        );
    }

    #[test]
    fn tool_entry_comparison_reads_only_the_calls() {
        let message = assistant(vec![
            text_block("hi"),
            AssistantContentBlock::ToolCall(ToolCallContent {
                tool_call_id: "t1".into(),
                tool_name: "read".into(),
                input: Json::Null,
                raw_input: None,
            }),
        ]);
        let mut before: std::collections::HashMap<String, u8> = std::collections::HashMap::new();
        before.insert("t1".into(), 1);
        let mut after = before.clone();
        let agent = AgentMessage::Assistant(message.clone());
        assert!(have_same_relevant_tool_entries(
            &agent,
            Some(&before),
            Some(&after)
        ));
        after.insert("t1".into(), 2);
        assert!(!have_same_relevant_tool_entries(
            &agent,
            Some(&before),
            Some(&after)
        ));
        // A user message has no calls to compare.
        assert!(have_same_relevant_tool_entries(
            &user_text("hi"),
            Some(&before),
            None
        ));
    }

    #[test]
    fn the_assistant_blocks_split_at_their_last_process_block() {
        let message = assistant(vec![
            AssistantContentBlock::Thinking(ThinkingContent {
                thinking: "hm".into(),
                deferred: false,
            }),
            text_block("answer"),
            text_block("more"),
        ]);
        assert!(!is_empty_thinking_block(&message.content[0], false));
        assert!(is_empty_thinking_block(
            &AssistantContentBlock::Thinking(ThinkingContent::default()),
            false
        ));
        // A streaming block is never empty.
        assert!(!is_empty_thinking_block(
            &AssistantContentBlock::Thinking(ThinkingContent::default()),
            true
        ));
        assert_eq!(get_displayable_assistant_blocks(&message, false).len(), 3);
        let (answer, process) = split_final_assistant_blocks(&message, false);
        assert_eq!(answer.len(), 2);
        assert_eq!(process.len(), 1);
        assert!(has_assistant_answer(&message));
        // Only a tool call is an answer too.
        assert!(has_assistant_answer(&assistant(vec![
            AssistantContentBlock::ToolCall(ToolCallContent {
                tool_call_id: "t".into(),
                tool_name: "read".into(),
                input: Json::Null,
                raw_input: None,
            })
        ])));
        assert!(!has_assistant_answer(&assistant(vec![text_block("  ")])));
        assert!(collapses_process_details(Some(&message)));
        assert!(!collapses_process_details(None));
        assert!(!collapses_process_details(Some(&assistant(vec![
            text_block(" ")
        ]))));
        assert_eq!(count_tool_call_blocks(&message.content), 0);
    }

    #[test]
    fn user_input_text_trims_and_joins() {
        assert_eq!(
            get_user_input_text(&user_text("  hi  ")).as_deref(),
            Some("hi")
        );
        assert_eq!(get_user_input_text(&user_text("   ")), None);
        let blocks = AgentMessage::User(UserMessage {
            content: MessageContent::Blocks(vec![text_block(" a "), text_block(" b ")]),
            timestamp: None,
        });
        assert_eq!(get_user_input_text(&blocks).as_deref(), Some("a \n b"));
        assert_eq!(
            get_user_input_text(&AgentMessage::Assistant(assistant(vec![]))),
            None
        );
    }

    #[test]
    fn message_text_and_images_come_from_the_blocks() {
        let content = MessageContent::Blocks(vec![
            text_block("one"),
            AssistantContentBlock::Image(ImageBlock::default()),
            text_block("two"),
        ]);
        assert_eq!(get_message_text(&content), "one\ntwo");
        assert_eq!(get_message_images(&content).len(), 1);
        assert!(get_message_images(&MessageContent::Text("x".into())).is_empty());
        assert_eq!(safe_json(&json(r#"{"a":1}"#)), "{\n  \"a\": 1\n}");
        assert_eq!(format_custom_type(""), "extension");
        assert_eq!(format_custom_type("compaction"), "compaction");
        assert_eq!(custom_message_preview("  a \n\n b  "), "a b");
        let long = "x".repeat(400);
        assert_eq!(custom_message_preview(&long).chars().count(), 300);
    }

    #[test]
    fn the_tool_call_input_and_written_file_text() {
        let call = ToolCallContent {
            tool_call_id: "t".into(),
            tool_name: "write".into(),
            input: json(r#"{"path":"a.ts","content":"hi"}"#),
            raw_input: None,
        };
        assert_eq!(
            get_tool_call_input_text(&call),
            "{\n  \"path\": \"a.ts\",\n  \"content\": \"hi\"\n}"
        );
        assert_eq!(get_written_file_text(&call).as_deref(), Some("hi"));
        // Another key keeps the JSON view.
        let call = ToolCallContent {
            tool_call_id: "t".into(),
            tool_name: "write".into(),
            input: json(r#"{"path":"a.ts","content":"hi","mode":"append"}"#),
            raw_input: None,
        };
        assert_eq!(get_written_file_text(&call), None);
        // Streaming input keeps it too, and an empty file does as well.
        let call = ToolCallContent {
            tool_call_id: "t".into(),
            tool_name: "write".into(),
            input: json(r#"{"path":"a.ts","content":""}"#),
            raw_input: None,
        };
        assert_eq!(get_written_file_text(&call), None);
        let call = ToolCallContent {
            tool_call_id: "t".into(),
            tool_name: "write".into(),
            input: json(r#"{"path":"a.ts","content":"hi"}"#),
            raw_input: Some("{\"path\"".into()),
        };
        assert_eq!(get_written_file_text(&call), None);
        // A read is no write.
        let call = ToolCallContent {
            tool_call_id: "t".into(),
            tool_name: "read".into(),
            input: json(r#"{"path":"a.ts","content":"hi"}"#),
            raw_input: None,
        };
        assert_eq!(get_written_file_text(&call), None);
    }

    #[test]
    fn the_image_unsupported_notice_needs_a_read_and_a_model() {
        let details = json(r#"{"imageUnsupportedByModel":"gpt-4o"}"#);
        assert_eq!(
            read_image_unsupported_model("read", &details).as_deref(),
            Some("gpt-4o")
        );
        assert_eq!(read_image_unsupported_model("grep", &details), None);
        assert_eq!(
            read_image_unsupported_model("read", &json(r#"{"imageUnsupportedByModel":""}"#)),
            None
        );
        assert_eq!(read_image_unsupported_model("read", &json("{}")), None);
    }

    #[test]
    fn the_result_diff_prefers_the_patch() {
        let result = ToolResultMessage {
            tool_call_id: "t".into(),
            tool_name: Some("edit".into()),
            content: vec![],
            is_error: false,
            details: json(r#"{"patch":"P","diff":"D"}"#),
            timestamp: None,
            duration_ms: None,
        };
        assert_eq!(
            get_result_diff(&result),
            Some(ResultDiff { text: "P".into() })
        );
        let result = ToolResultMessage {
            details: json(r#"{"diff":"D"}"#),
            ..result
        };
        assert_eq!(
            get_result_diff(&result),
            Some(ResultDiff { text: "D".into() })
        );
        let result = ToolResultMessage {
            details: json(r#"{"other":1}"#),
            ..result
        };
        assert_eq!(get_result_diff(&result), None);
    }

    #[test]
    fn apply_patch_results_report_failures() {
        assert!(!apply_patch_result_has_failures(&json("{}")));
        assert!(!apply_patch_result_has_failures(&json(r#"{"result":{}}"#)));
        assert!(!apply_patch_result_has_failures(&json(
            r#"{"result":{"failures":[]}}"#
        )));
        assert!(apply_patch_result_has_failures(&json(
            r#"{"result":{"failures":[{"path":"a"}]}}"#
        )));
    }

    #[test]
    fn the_unified_patch_parser_builds_the_split_rows() {
        let patch = "--- a/x.rs\n+++ b/x.rs\n@@ -1,3 +1,3 @@\n one\n-two\n+TWO\n three\n";
        let files = parse_unified_patch(patch).expect("parsed");
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].old_path.as_deref(), Some("x.rs"));
        assert_eq!(files[0].new_path.as_deref(), Some("x.rs"));
        // hunk, context, change pair, context
        assert_eq!(files[0].rows.len(), 4);
        assert!(
            matches!(&files[0].rows[0], SplitDiffRow::Hunk { text } if text.starts_with("@@ -1,3"))
        );
        match &files[0].rows[1] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.cell_type, SplitDiffCellType::Context);
                assert_eq!(left.line_no, Some(1));
                assert_eq!(right.line_no, Some(1));
                assert_eq!(left.text, "one");
            }
            other => panic!("expected a line row, got {other:?}"),
        }
        match &files[0].rows[2] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.cell_type, SplitDiffCellType::Removed);
                assert_eq!(left.line_no, Some(2));
                assert_eq!(right.cell_type, SplitDiffCellType::Added);
                assert_eq!(right.line_no, Some(2));
                assert_eq!(right.text, "TWO");
            }
            other => panic!("expected a change row, got {other:?}"),
        }
        assert!(parse_unified_patch("not a patch").is_none());
        // A patch with no @@ header keeps no line numbers.
        let bare = parse_unified_patch("--- a/y\n+++ b/y\n-old\n+new\n").expect("parsed");
        match &bare[0].rows[0] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.line_no, None);
                assert_eq!(right.line_no, None);
            }
            other => panic!("expected a line row, got {other:?}"),
        }
        // /dev/null has no file on that side.
        assert_eq!(clean_patch_path("/dev/null", "a/"), None);
        assert_eq!(clean_patch_path("a/x.rs\t2024", "a/"), Some("x.rs".into()));
        assert_eq!(clean_patch_path("x.rs", "b/"), Some("x.rs".into()));
    }

    #[test]
    fn a_gap_between_hunks_counts_its_unchanged_lines() {
        let patch = "--- a/x\n+++ b/x\n@@ -1,1 +1,1 @@\n one\n@@ -10,1 +10,1 @@\n two\n";
        let files = parse_unified_patch(patch).expect("parsed");
        let gap = files[0]
            .rows
            .iter()
            .find(|row| matches!(row, SplitDiffRow::Gap { .. }))
            .expect("a gap");
        // The second hunk starts at 2 old and 2 new after the first.
        assert_eq!(*gap, SplitDiffRow::Gap { count: Some(8) });
        let rows = unified_diff_lines(&files[0]);
        assert!(rows
            .iter()
            .any(|row| matches!(row, UnifiedDiffRow::Gap { count: Some(8) })));
        assert_eq!(
            rows.iter()
                .filter(|row| matches!(row, UnifiedDiffRow::Line(_)))
                .count(),
            2
        );
        assert_eq!(
            gap_marker_text(Some(8), &|key, params| en_params(key, params)),
            "\u{22ef} 8 unchanged lines"
        );
        assert_eq!(
            gap_marker_text(Some(1), &|key, params| en_params(key, params)),
            "\u{22ef} 1 unchanged line"
        );
        assert_eq!(
            gap_marker_text(None, &|key, params| en_params(key, params)),
            "\u{22ef}"
        );
    }

    #[test]
    fn the_single_patch_path_needs_exactly_one_file() {
        let one = "--- a/only.rs\n+++ b/only.rs\n@@ -1,1 +1,1 @@\n-a\n+b\n";
        assert_eq!(single_patch_path(Some(one)).as_deref(), Some("only.rs"));
        let two = "--- a/a.rs\n+++ b/a.rs\n@@ -1,1 +1,1 @@\n-a\n+b\n--- a/b.rs\n+++ b/b.rs\n@@ -1,1 +1,1 @@\n-c\n+d\n";
        assert_eq!(single_patch_path(Some(two)), None);
        assert_eq!(single_patch_path(None), None);
        assert_eq!(single_patch_path(Some("nothing")), None);
    }

    #[test]
    fn a_stacked_file_names_the_path_that_survives() {
        let file = SplitDiffFile {
            old_path: Some("old.rs".into()),
            new_path: Some("new.rs".into()),
            rows: vec![],
        };
        assert_eq!(stacked_file_path(&file), "new.rs");
        let deleted = SplitDiffFile {
            old_path: Some("gone.rs".into()),
            new_path: None,
            rows: vec![],
        };
        assert_eq!(stacked_file_path(&deleted), "gone.rs");
        let added = SplitDiffFile {
            old_path: None,
            new_path: Some("added.rs".into()),
            rows: vec![],
        };
        assert_eq!(stacked_file_path(&added), "added.rs");
        let nothing = SplitDiffFile {
            old_path: None,
            new_path: None,
            rows: vec![],
        };
        assert_eq!(stacked_file_path(&nothing), "");
    }

    #[test]
    fn the_patch_text_kinds_and_colors_match_the_source() {
        assert_eq!(patch_text_line_kind("@@ -1 +1 @@"), PatchTextLineKind::Hunk);
        assert_eq!(patch_text_line_kind("+++ b/x"), PatchTextLineKind::Context);
        assert_eq!(patch_text_line_kind("--- a/x"), PatchTextLineKind::Context);
        assert_eq!(patch_text_line_kind("+x"), PatchTextLineKind::Added);
        assert_eq!(patch_text_line_kind("-x"), PatchTextLineKind::Removed);
        assert_eq!(patch_text_line_kind(" x"), PatchTextLineKind::Context);
        assert_eq!(
            patch_text_line_background(PatchTextLineKind::Added),
            "var(--diff-added-bg)"
        );
        assert_eq!(
            patch_text_line_color(PatchTextLineKind::Hunk),
            "var(--accent)"
        );
        assert_eq!(
            patch_text_line_border(PatchTextLineKind::Context),
            "3px solid transparent"
        );
        // Split cells.
        assert_eq!(
            split_cell_background(SplitDiffCellType::Empty),
            "var(--bg-subtle)"
        );
        assert_eq!(split_cell_marker(SplitDiffCellType::Added), "+");
        assert_eq!(split_cell_marker(SplitDiffCellType::Context), " ");
        assert_eq!(
            split_cell_marker_color(SplitDiffCellType::Removed),
            "var(--danger)"
        );
        assert_eq!(split_cell_marker_weight(SplitDiffCellType::Empty), 400);
        assert_eq!(split_cell_marker_weight(SplitDiffCellType::Added), 700);
        assert_eq!(patch_diff_layout(true), PatchDiffLayout::Stacked);
        assert_eq!(patch_diff_layout(false), PatchDiffLayout::Split);
    }

    #[test]
    fn a_file_header_shows_for_many_files_or_a_bare_patch() {
        let file = SplitDiffFile {
            old_path: Some("a".into()),
            new_path: Some("b".into()),
            rows: vec![],
        };
        assert!(patch_shows_file_header(2, false, &file));
        assert!(patch_shows_file_header(1, true, &file));
        assert!(!patch_shows_file_header(1, false, &file));
        let nameless = SplitDiffFile {
            old_path: None,
            new_path: None,
            rows: vec![],
        };
        assert!(!patch_shows_file_header(1, true, &nameless));
        let t = |key: &str| en(key);
        assert_eq!(split_header_left_title(&file, &t), "a");
        assert_eq!(split_header_right_title(&file, &t), "b");
        let added = SplitDiffFile {
            old_path: None,
            new_path: Some("b".into()),
            rows: vec![],
        };
        assert_eq!(split_header_left_title(&added, &t), "New file");
        let deleted = SplitDiffFile {
            old_path: Some("a".into()),
            new_path: None,
            rows: vec![],
        };
        assert_eq!(split_header_right_title(&deleted, &t), "Deleted file");
        let neither = SplitDiffFile {
            old_path: None,
            new_path: None,
            rows: vec![],
        };
        assert_eq!(split_header_left_title(&neither, &t), "Before");
        assert_eq!(split_header_right_title(&neither, &t), "After");
    }

    #[test]
    fn an_apply_patch_document_becomes_split_files() {
        let patch = "*** Begin Patch\n*** Update File: a.rs\n@@\n one\n-two\n+TWO\n*** Add File: b.rs\n+new line\n*** Delete File: c.rs\n-gone\n*** End Patch";
        let files = parse_apply_patch_input(patch).expect("parsed");
        assert_eq!(files.len(), 3);
        assert_eq!(files[0].old_path.as_deref(), Some("a.rs"));
        assert_eq!(files[0].new_path.as_deref(), Some("a.rs"));
        assert!(files[0]
            .rows
            .iter()
            .any(|row| matches!(row, SplitDiffRow::Line { right, .. } if right.text == "TWO")));
        assert_eq!(files[1].old_path, None);
        assert_eq!(files[1].new_path.as_deref(), Some("b.rs"));
        // An added file's body lands on the right, as the source's `sink.added` does.
        assert!(files[1].rows.iter().any(
            |row| matches!(row, SplitDiffRow::Line { right, .. } if right.text == "new line")
        ));
        assert_eq!(files[2].old_path.as_deref(), Some("c.rs"));
        assert_eq!(files[2].new_path, None);
        assert!(parse_apply_patch_input("nothing here").is_none());
        // A moved file takes the new path.
        let moved = parse_apply_patch_input(
            "*** Begin Patch\n*** Update File: a.rs\n*** Move to: b.rs\n@@\n-x\n+y\n*** End Patch",
        )
        .expect("parsed");
        assert_eq!(moved[0].new_path.as_deref(), Some("b.rs"));
        assert_eq!(moved[0].old_path.as_deref(), Some("a.rs"));
    }

    #[test]
    fn the_applied_preview_keeps_its_line_numbers() {
        let preview = json(
            r#"{"files":[{"filePath":"a.rs","diff":"+1 added\n-2 removed\n 3 kept","operation":"update"}]}"#,
        );
        let files = apply_patch_preview_to_files(&preview).expect("parsed");
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].old_path.as_deref(), Some("a.rs"));
        assert_eq!(files[0].new_path.as_deref(), Some("a.rs"));
        let rows: Vec<&SplitDiffRow> = files[0].rows.iter().collect();
        // The removed and added lines pair up into one row, then the context.
        assert_eq!(rows.len(), 2);
        match rows[0] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.cell_type, SplitDiffCellType::Removed);
                assert_eq!(left.line_no, Some(2));
                assert_eq!(left.text, "removed");
                assert_eq!(right.cell_type, SplitDiffCellType::Added);
                assert_eq!(right.line_no, Some(1));
                assert_eq!(right.text, "added");
            }
            other => panic!("expected a line row, got {other:?}"),
        }
        match rows[1] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.cell_type, SplitDiffCellType::Context);
                assert_eq!(left.line_no, Some(3));
                assert_eq!(right.line_no, Some(3));
            }
            other => panic!("expected a context row, got {other:?}"),
        }
        // An added file has no old side, a deleted one no new side.
        let added = apply_patch_preview_to_files(&json(
            r#"{"files":[{"filePath":"n.rs","diff":"+1 x","operation":"add"}]}"#,
        ))
        .expect("parsed");
        assert_eq!(added[0].old_path, None);
        let deleted = apply_patch_preview_to_files(&json(
            r#"{"files":[{"filePath":"d.rs","diff":"-1 x","operation":"delete"}]}"#,
        ))
        .expect("parsed");
        assert_eq!(deleted[0].new_path, None);
        // A move takes the new path.
        let moved = apply_patch_preview_to_files(&json(r#"{"files":[{"filePath":"a.rs","diff":"+1 x","operation":"update","movePath":"b.rs"}]}"#)).expect("parsed");
        assert_eq!(moved[0].new_path.as_deref(), Some("b.rs"));
        assert!(apply_patch_preview_to_files(&Json::Null).is_none());
        assert!(apply_patch_preview_to_files(&json(r#"{"files":[]}"#)).is_none());
    }

    #[test]
    fn an_edits_arguments_make_a_diff_of_their_own() {
        let input =
            json(r#"{"path":"a.rs","edits":[{"oldText":"one\ntwo","newText":"one\nTWO"}]}"#);
        let edits = edit_preview_edits(&input).expect("edits");
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].old_text, "one\ntwo");
        let file = edit_preview_file(&input).expect("file");
        assert_eq!(file.old_path.as_deref(), Some("a.rs"));
        assert_eq!(file.new_path.as_deref(), Some("a.rs"));
        assert!(file
            .rows
            .iter()
            .any(|row| matches!(row, SplitDiffRow::Line { left, .. } if left.text == "one")));
        assert!(file.rows.iter().any(|row| matches!(row, SplitDiffRow::Line { left, right } if left.cell_type == SplitDiffCellType::Removed && right.cell_type == SplitDiffCellType::Added)));
        // The legacy top-level pair is read too.
        let legacy = edit_preview_edits(&json(r#"{"oldText":"a","newText":"b"}"#)).expect("edits");
        assert_eq!(legacy[0].new_text, "b");
        // A JSON string of an edit parses.
        let stringed = edit_preview_edits(&json(
            r#"{"edits":"{\"oldText\":\"a\",\"newText\":\"b\"}"}"#,
        ))
        .expect("edits");
        assert_eq!(stringed.len(), 1);
        // Nothing to preview.
        assert!(edit_preview_edits(&json(r#"{"path":"a.rs"}"#)).is_none());
        assert!(edit_preview_edits(&json(r#"{"edits":[{"oldText":"a"}]}"#)).is_none());
        assert!(edit_preview_edits(&Json::Null).is_none());
    }

    #[test]
    fn a_long_preview_line_ends_in_an_ellipsis() {
        assert_eq!(clip_preview_line("short"), "short");
        let long = "x".repeat(EDIT_PREVIEW_MAX_LINE_CHARS + 10);
        let clipped = clip_preview_line(&long);
        assert_eq!(clipped.chars().count(), EDIT_PREVIEW_MAX_LINE_CHARS + 1);
        assert!(clipped.ends_with('\u{2026}'));
        assert!(card_is_edit_tool("edit"));
        assert!(!card_is_edit_tool("read"));
    }

    #[test]
    fn codemode_scripts_and_calls_are_read_defensively() {
        assert_eq!(
            codemode_script(&json(r#"{"code":"x"}"#)).as_deref(),
            Some("x")
        );
        assert_eq!(codemode_script(&json(r#"{"path":"x"}"#)), None);
        assert_eq!(codemode_script(&Json::Null), None);
        let details = json(
            r#"{"calls":[{"id":"1","name":"read","args":"{}","status":"running","durationMs":1500.5,"cost":0.02},{"name":"grep","status":"weird","cost":0}],"omittedCalls":2}"#,
        );
        let calls = codemode_calls(&details);
        assert_eq!(calls.calls.len(), 2);
        assert_eq!(calls.omitted, 2);
        assert_eq!(calls.calls[0].status, CodemodeCallStatus::Running);
        assert_eq!(calls.calls[0].duration_ms, Some(1500.5));
        assert_eq!(calls.calls[0].cost, Some(0.02));
        // An unknown status reads as ok, and a zero cost is left out.
        assert_eq!(calls.calls[1].status, CodemodeCallStatus::Ok);
        assert_eq!(calls.calls[1].cost, None);
        assert!(codemode_calls(&json("{}")).calls.is_empty());
        assert_eq!(
            codemode_calls(&json(r#"{"calls":[],"omittedCalls":-1}"#)).omitted,
            0
        );
        assert_eq!(
            codemode_calls(&json(r#"{"calls":[],"omittedCalls":2.7}"#)).omitted,
            2
        );
        assert_eq!(codemode_call_count(Some(&("x".into(), calls.clone()))), 4);
        assert_eq!(codemode_call_count(None), 0);
        assert_eq!(codemode_total_cost(&calls.calls), None);
        let mut priced = calls.calls.clone();
        priced[1].cost = Some(0.03);
        assert_eq!(codemode_total_cost(&priced), Some(0.05));
        assert_eq!(format_codemode_duration(None), "");
        assert_eq!(format_codemode_duration(Some(999.0)), "999ms");
        assert_eq!(format_codemode_duration(Some(1500.0)), "1.5s");
        assert_eq!(format_codemode_cost(0.02), "$0.02");
        assert_eq!(format_codemode_cost(0.0001), "$0.00010");
        assert_eq!(format_codemode_cost(0.000123), "$0.00012");
        assert_eq!(
            codemode_script_preview("\n// @options: x\n  read(1)\nmore"),
            "read(1)"
        );
        assert_eq!(codemode_script_preview("  "), "");
    }

    #[test]
    fn the_codemode_header_is_stripped_only_when_complete() {
        let content = vec![
            text_block("Script completed\nWall time 1.5 seconds\nOutput:\n"),
            text_block("done"),
        ];
        assert!(codemode_header_of(
            "Script completed\nWall time 1.5 seconds\nOutput:\n"
        ));
        assert!(codemode_header_of(
            "Script failed\nWall time 0 seconds\nOutput:\n"
        ));
        assert!(!codemode_header_of("Script completed\nOutput:\n"));
        assert!(!codemode_header_of(
            "Script completed\nWall time abc seconds\nOutput:\n"
        ));
        assert!(!codemode_header_of(
            "Script completed\nWall time 1 seconds\n"
        ));
        let stripped = strip_codemode_header(&content);
        assert_eq!(stripped.len(), 1);
        assert_eq!(AssistantContentBlock::text_of(&stripped), "done");
        // Rejected input has no header and is kept whole.
        let kept = strip_codemode_header(&vec![text_block("invalid options")]);
        assert_eq!(kept.len(), 1);
    }

    #[test]
    fn the_codemode_status_strings_match_the_source() {
        for (status, text) in [
            (CodemodeCallStatus::Running, "running"),
            (CodemodeCallStatus::Ok, "ok"),
            (CodemodeCallStatus::Error, "error"),
            (CodemodeCallStatus::Cancelled, "cancelled"),
        ] {
            assert_eq!(status.as_str(), text);
            assert_eq!(CodemodeCallStatus::from_str(text), Some(status));
        }
        assert_eq!(CodemodeCallStatus::from_str("done"), None);
    }

    #[test]
    fn the_codemode_progress_names_the_newest_call() {
        let partial = json(
            r#"{"details":{"calls":[{"name":"read","args":"{\"path\":\"a\"}","status":"ok"},{"name":"grep","args":"x","status":"running"}]}}"#,
        );
        assert_eq!(get_codemode_progress(&partial).as_deref(), Some("grep x"));
        let done = json(r#"{"calls":[{"name":"read","args":"{}","status":"ok"}]}"#);
        assert_eq!(get_codemode_progress(&done).as_deref(), Some("read {}"));
        let long_args = format!("\"{}\"", "a".repeat(200));
        let partial = json(&format!(
            r#"{{"calls":[{{"name":"n","args":{long_args},"status":"ok"}}]}}"#
        ));
        let progress = get_codemode_progress(&partial).unwrap();
        assert!(progress.ends_with("..."));
        assert!(progress.chars().count() <= 4 + 120);
        assert_eq!(get_codemode_progress(&json("{}")), None);
        assert_eq!(get_codemode_progress(&Json::Null), None);
        assert_eq!(codemode_call_count_key(1), "codemode.callCountOne");
        assert_eq!(codemode_call_count_key(2), "codemode.callCount");
    }

    #[test]
    fn the_stats_line_reads_as_pis_footer() {
        let usage = AgentUsage {
            input: 1200,
            output: 567,
            cache_read: 8900,
            cache_write: 12,
            cost_total: 0.1234,
        };
        let parts = format_usage(&usage);
        assert_eq!(parts.len(), 5);
        assert_eq!(parts[0].text, "1.2k");
        assert_eq!(parts[0].icon, Some(StatIcon::Up));
        assert_eq!(parts[0].before.as_deref(), Some("\u{2191}"));
        assert_eq!(parts[1].text, "567");
        assert_eq!(parts[2].text, "R8.9k");
        assert_eq!(parts[3].text, "W12");
        assert_eq!(parts[4].text, "$0.1234");
        // A zero count is left out.
        let empty = AgentUsage::default();
        assert!(format_usage(&empty).is_empty());
        // The duration part keeps the words around the time.
        let part = format_duration_part("took 12s", "12s");
        assert_eq!(part.icon, Some(StatIcon::Clock));
        assert_eq!(part.text, "12s");
        assert_eq!(part.before.as_deref(), Some("took "));
        assert_eq!(part.after.as_deref(), Some(""));
        let part = format_duration_part("12s total", "12s");
        assert_eq!(part.after.as_deref(), Some(" total"));
        let part = format_duration_part("no time", "12s");
        assert_eq!(part.icon, None);
        assert_eq!(part.text, "no time");
        assert_eq!(StatIcon::Up.path(), "M6 10.5V1.5M2.5 5 6 1.5 9.5 5");
        assert_eq!(StatIcon::Clock.size(), 10.0);
        assert_eq!(StatIcon::Up.size(), 9.0);
        assert_eq!(StatIcon::Clock.vertical_align(), "-0.1em");
        assert_eq!(StatIcon::Clock.margin_right(), 3.0);
        assert_eq!(HIDDEN_STAT_TEXT_FONT_SIZE, 0.0);
    }

    #[test]
    fn the_assistant_stats_line_leads_with_an_abort() {
        let usage = AgentUsage {
            input: 10,
            output: 20,
            ..Default::default()
        };
        let t = |key: &str, params: &[(&str, &str)]| en_params(key, params);
        let stats = assistant_stats(Some(&usage), false, None, &t);
        assert_eq!(stats.len(), 2);
        let aborted = assistant_stats(Some(&usage), true, None, &t);
        assert_eq!(aborted[0].text, "Stopped");
        assert_eq!(aborted[1].text, "\u{b7}");
        assert_eq!(aborted.len(), 4);
        // A turn's time joins after a separator.
        let timed = assistant_stats(Some(&usage), false, Some(65_000.0), &t);
        assert_eq!(timed.last().unwrap().text, "1m 5s");
        assert_eq!(timed[timed.len() - 2].text, "\u{b7}");
        // With nothing else the abort stands alone, without a separator.
        let lone = assistant_stats(None, true, None, &t);
        assert_eq!(lone.len(), 1);
        assert_eq!(lone[0].text, "Stopped");
        let lone = assistant_stats(None, false, Some(5_000.0), &t);
        assert_eq!(lone.len(), 1);
        assert_eq!(lone[0].icon, Some(StatIcon::Clock));
    }

    #[test]
    fn tool_durations_match_the_clis_took() {
        assert_eq!(format_tool_duration(2_400.0), "2.4s");
        assert_eq!(format_tool_duration(59_900.0), "59.9s");
        assert_eq!(format_tool_duration(60_000.0), "1m 0s");
        assert_eq!(format_tool_duration(185_000.0), "3m 5s");
        assert_eq!(format_tool_duration(3_725_000.0), "1h 2m 5s");
        assert_eq!(TOOL_DURATION_MIN_MS, 100.0);
        // A card shows no time below the minimum.
        assert_eq!(tool_clock_time(&ToolClock::DurationMs(99.0), 0.0), None);
        assert_eq!(
            tool_clock_time(&ToolClock::DurationMs(2_400.0), 0.0).as_deref(),
            Some("2.4s")
        );
        assert_eq!(
            tool_clock_time(&ToolClock::StartedAt(1_000.0), 3_400.0).as_deref(),
            Some("2.4s")
        );
        assert_eq!(TOOL_CLOCK_TICK_MS, 1000);
    }

    #[test]
    fn tool_call_starts_share_a_batch() {
        let message = assistant(vec![
            AssistantContentBlock::ToolCall(ToolCallContent {
                tool_call_id: "a".into(),
                tool_name: "read".into(),
                input: Json::Null,
                raw_input: None,
            }),
            AssistantContentBlock::ToolCall(ToolCallContent {
                tool_call_id: "b".into(),
                tool_name: "read".into(),
                input: Json::Null,
                raw_input: None,
            }),
        ]);
        let mut results: std::collections::HashMap<String, ToolResultMessage> =
            std::collections::HashMap::new();
        results.insert(
            "a".into(),
            ToolResultMessage {
                tool_call_id: "a".into(),
                timestamp: Some(10_000.0),
                duration_ms: Some(1_000.0),
                ..Default::default()
            },
        );
        results.insert(
            "b".into(),
            ToolResultMessage {
                tool_call_id: "b".into(),
                timestamp: Some(10_000.0),
                duration_ms: Some(3_000.0),
                ..Default::default()
            },
        );
        let starts = tool_call_start_times(&message, Some(&results));
        // Both start at the earliest start of their batch.
        assert_eq!(starts.get("a"), Some(&7_000.0));
        assert_eq!(starts.get("b"), Some(&7_000.0));
        assert!(tool_call_start_times(&message, None).is_empty());
        // A result without a duration falls back to the message's timestamp.
        let mut message = message.clone();
        message.timestamp = Some(1_000.0);
        let mut older: std::collections::HashMap<String, ToolResultMessage> =
            std::collections::HashMap::new();
        older.insert(
            "a".into(),
            ToolResultMessage {
                tool_call_id: "a".into(),
                timestamp: Some(5_000.0),
                duration_ms: None,
                ..Default::default()
            },
        );
        let starts = tool_call_start_times(&message, Some(&older));
        assert_eq!(starts.get("a"), Some(&1_000.0));
    }

    #[test]
    fn tool_durations_keep_their_recorded_time() {
        let message = assistant(vec![]);
        let mut results: std::collections::HashMap<String, ToolResultMessage> =
            std::collections::HashMap::new();
        results.insert(
            "a".into(),
            ToolResultMessage {
                tool_call_id: "a".into(),
                duration_ms: Some(2_400.0),
                ..Default::default()
            },
        );
        results.insert(
            "b".into(),
            ToolResultMessage {
                tool_call_id: "b".into(),
                duration_ms: Some(50.0),
                ..Default::default()
            },
        );
        let durations = tool_call_durations(&message, Some(&results));
        assert_eq!(durations.get("a"), Some(&2_400.0));
        assert_eq!(durations.get("b"), None);
        assert!(tool_call_durations(&message, None).is_empty());
    }

    #[test]
    fn thinking_blocks_keep_their_own_state() {
        let block = ThinkingContent {
            thinking: "  \u{1b}[31mfirst\u{1b}[0m\nsecond".into(),
            deferred: false,
        };
        assert_eq!(thinking_block_preview(&block), "first");
        assert_eq!(thinking_block_text(&block, None), block.thinking);
        let deferred = ThinkingContent {
            thinking: String::new(),
            deferred: true,
        };
        assert_eq!(thinking_block_text(&deferred, Some("loaded")), "loaded");
        assert_eq!(thinking_block_text(&deferred, None), "");
        let t = |key: &str| en(key);
        assert_eq!(
            thinking_body_text(true, None, "x", &t),
            "Loading thinking..."
        );
        assert_eq!(thinking_body_text(false, Some("bad"), "x", &t), "bad");
        assert_eq!(thinking_body_text(false, None, "x", &t), "x");
        assert_eq!(thinking_aria_label("preview", &t), "Thinking: preview");
        assert_eq!(thinking_aria_label("", &t), "Thinking");
        assert_eq!(thinking_collapsed_text(""), "...");
        assert_eq!(thinking_collapsed_text("p"), "p");
        assert_eq!(thinking_load_key(Some("s"), Some("e"), 3), "s:e:3");
        assert_eq!(thinking_load_key(None, None, 0), "undefined:undefined:0");
        assert_eq!(
            thinking_duration_from_file(Some(2_400.0), None, None),
            Some(2)
        );
        assert_eq!(
            thinking_duration_from_file(None, Some(5_000.0), Some(3_000.0)),
            Some(2)
        );
        assert_eq!(thinking_duration_from_file(Some(200.0), None, None), None);
        assert_eq!(thinking_duration_from_file(None, None, None), None);
        assert_eq!(thinking_piece_count("short"), 1);
        assert_eq!(thinking_pieces("short"), vec!["short".to_string()]);
        let long = "a".repeat(9000) + "\n" + &"b".repeat(100);
        assert_eq!(thinking_piece_count(&long), 2);
    }

    #[test]
    fn the_tool_card_state_and_colors_follow_the_call() {
        assert_eq!(tool_state(true, false, true, false), ToolState::Error);
        assert_eq!(tool_state(false, true, false, false), ToolState::Done);
        assert_eq!(tool_state(false, false, false, false), ToolState::Pending);
        assert_eq!(tool_state(false, false, true, true), ToolState::Pending);
        assert_eq!(tool_state(false, false, true, false), ToolState::Done);
        assert_eq!(tool_state(false, false, true, false).as_str(), "done");
        assert_eq!(
            tool_card_border(ToolState::Error),
            "1px solid rgba(248,113,113,0.45)"
        );
        assert_eq!(tool_card_background(ToolState::Pending), "var(--bg-subtle)");
        assert_eq!(
            tool_card_divider(ToolState::Done),
            "1px solid rgba(34,197,94,0.2)"
        );
        assert_eq!(tool_name_color(ToolState::Done), "var(--success)");
        assert_eq!(web_card_status(true, true, false), "error");
        assert_eq!(web_card_status(true, false, false), "done");
        assert_eq!(web_card_status(false, false, true), "error");
        assert_eq!(web_card_status(false, false, false), "running");
        assert!(!result_is_empty(None));
        assert!(result_is_empty(Some("(no output)")));
        assert!(result_is_empty(Some("   ")));
        assert!(!result_is_empty(Some("x")));
        assert_eq!(paired_result_border(false, true), "1px solid var(--border)");
        assert_eq!(paired_result_background(true), "rgba(248,113,113,0.04)");
        assert_eq!(paired_result_color(false, true), "var(--text-dim)");
        assert_eq!(
            result_images_border(true),
            "1px solid rgba(248,113,113,0.3)"
        );
    }

    #[test]
    fn mcp_labels_come_from_a_results_details() {
        let details = json(r#"{"server":"docs.v2","tool":"search.pages"}"#);
        let label = mcp_label("mcp__docs_v2__search_pages", &details).expect("label");
        assert_eq!(label.server, "docs.v2");
        assert_eq!(label.tool, "search.pages");
        // Without the prefix or the details there is no label.
        assert_eq!(mcp_label("read", &details), None);
        assert_eq!(mcp_label("mcp__a__b", &json("{}")), None);
        assert_eq!(mcp_label("mcp__a__b", &Json::Null), None);
        assert_eq!(
            pretty_mcp_result_text(r#"{"a":1}"#),
            "{
  \"a\": 1
}"
        );
        assert_eq!(pretty_mcp_result_text("plain text"), "plain text");
        assert_eq!(pretty_mcp_result_text("{not json}"), "{not json}");
    }

    #[test]
    fn the_tool_card_preview_picks_its_own_view() {
        let block = ToolCallContent {
            tool_call_id: "t".into(),
            tool_name: "read".into(),
            input: json(r#"{"path":"src/a.rs"}"#),
            raw_input: None,
        };
        let t = |key: &str| en(key);
        assert_eq!(
            tool_card_preview(true, None, None, "", &block, None, &t),
            "Generating parameters..."
        );
        assert_eq!(
            tool_card_preview(false, Some("a.rs, b.rs"), None, "", &block, None, &t),
            "a.rs, b.rs"
        );
        let calls = CodemodeCalls::default();
        assert_eq!(
            tool_card_preview(false, None, Some(&calls), "read(1)", &block, None, &t),
            "read(1)"
        );
        assert_eq!(
            tool_card_preview(false, None, None, "", &block, None, &t),
            "src/a.rs"
        );
    }

    #[test]
    fn an_apply_patch_card_lists_and_draws_its_files() {
        let block = ToolCallContent {
            tool_call_id: "t".into(),
            tool_name: "apply_patch".into(),
            input: json(
                r#"{"input":"*** Begin Patch\n*** Update File: a.rs\n@@\n-x\n+y\n*** End Patch"}"#,
            ),
            raw_input: None,
        };
        assert_eq!(summarize_apply_patch_input(&block).as_deref(), Some("a.rs"));
        assert_eq!(card_patch_label(&block).as_deref(), Some("a.rs"));
        let files = get_apply_patch_files(&block, None).expect("files");
        assert_eq!(files.len(), 1);
        // A non-apply_patch tool has none.
        let other = ToolCallContent {
            tool_name: "read".into(),
            ..block.clone()
        };
        assert_eq!(get_apply_patch_files(&other, None), None);
        // The summarizer itself does not check the tool name; the card calls it
        // only for an apply_patch call.
        assert_eq!(summarize_apply_patch_input(&other).as_deref(), Some("a.rs"));
        // A long list is cut at 120 chars.
        let many = format!(
            "*** Begin Patch\n{}*** End Patch",
            (0..20)
                .map(|index| format!("*** Update File: file-{index}.rs\n@@\n-x\n+y\n"))
                .collect::<String>()
        );
        let block = ToolCallContent {
            input: json(&format!("{{\"input\":{}}}", json_quote(&many))),
            ..block
        };
        let label = summarize_apply_patch_input(&block).unwrap();
        assert_eq!(label.chars().count(), 120);
    }

    #[test]
    fn the_apply_patch_files_fall_back_to_the_preview() {
        let block = ToolCallContent {
            tool_call_id: "t".into(),
            tool_name: "apply_patch".into(),
            input: json("{}"),
            raw_input: None,
        };
        let result = ToolResultMessage {
            details: json(r#"{"preview":{"files":[{"filePath":"a.rs","diff":"+1 x"}]}}"#),
            ..Default::default()
        };
        let files = get_apply_patch_files(&block, Some(&result)).expect("files");
        assert_eq!(files[0].new_path.as_deref(), Some("a.rs"));
        // An error result's preview is not used.
        let failed = ToolResultMessage {
            is_error: true,
            ..result
        };
        assert_eq!(get_apply_patch_files(&block, Some(&failed)), None);
    }

    #[test]
    fn the_turn_keeps_its_written_file_list_while_it_is_the_same() {
        let first = vec![WrittenFile {
            file_path: "a.rs".into(),
        }];
        let same = vec![WrittenFile {
            file_path: "a.rs".into(),
        }];
        assert_eq!(keep_written_files(Some(&first), same), first);
        let other = vec![WrittenFile {
            file_path: "b.rs".into(),
        }];
        assert_eq!(keep_written_files(Some(&first), other.clone()), other);
        assert_eq!(keep_written_files(None, other.clone()), other);
        assert_eq!(
            keep_written_files(Some(&first), vec![]),
            Vec::<WrittenFile>::new()
        );
    }

    #[test]
    fn the_bash_card_decides_its_own_state() {
        let message = BashExecutionMessage {
            command: "ls".into(),
            output: String::new(),
            exit_code: None,
            ..Default::default()
        };
        assert!(bash_is_pending(&message));
        assert!(!bash_is_error(&message));
        let done = BashExecutionMessage {
            output: "x".into(),
            exit_code: Some(0),
            ..message.clone()
        };
        assert!(!bash_is_pending(&done));
        assert!(!bash_is_error(&done));
        let failed = BashExecutionMessage {
            exit_code: Some(1),
            ..done.clone()
        };
        assert!(bash_is_error(&failed));
        let cancelled = BashExecutionMessage {
            cancelled: true,
            ..message
        };
        assert!(bash_is_error(&cancelled));
        assert_eq!(bash_tool_name(true), "bash (local)");
        assert_eq!(bash_tool_name(false), "bash");
        assert_eq!(bash_tool_call_id(None), "bash-");
        assert_eq!(
            bash_tool_call_id(Some(1_700_000_000_000.0)),
            "bash-1700000000000"
        );
        assert_eq!(
            bash_full_output_url(Some("s"), Some("a b")).as_deref(),
            Some("/api/agent/s/bash-output?path=a%20b")
        );
        assert_eq!(bash_full_output_url(None, Some("p")), None);
        assert_eq!(bash_full_output_url(Some("s"), None), None);
        assert_eq!(
            bash_full_output_error_key(413),
            "chat.fullToolOutputTooLarge"
        );
        assert_eq!(
            bash_full_output_error_key(500),
            "chat.fullOutputUnavailable"
        );
        let t = |key: &str, params: &[(&str, &str)]| en_params(key, params);
        assert_eq!(
            bash_truncation_note(Some("boom"), false, true, None, &t),
            "boom"
        );
        assert_eq!(
            bash_truncation_note(None, true, true, None, &t),
            en("chat.fullOutputShown")
        );
        assert_eq!(
            bash_truncation_note(None, false, false, Some("disk"), &t),
            en_params("chat.fullOutputNotSaved", &[("error", "disk")])
        );
        assert_eq!(
            bash_truncation_note(None, false, true, None, &t),
            en("chat.outputTruncated")
        );
        assert_eq!(
            bash_footer_action_key(false, false, true),
            Some("chat.viewFullOutput")
        );
        assert_eq!(
            bash_footer_action_key(true, false, true),
            Some("chat.loadingFullOutput")
        );
        assert_eq!(bash_footer_action_key(false, true, true), None);
        assert_eq!(bash_footer_action_key(false, false, false), None);
    }

    #[test]
    fn compaction_card_cost_comes_from_its_transcript_notice() {
        use crate::lib::transcript_notices::TranscriptNotice as L;
        let t = |key: &str, params: &[(&str, &str)]| {
            let msg = crate::lib::lib_i18n_messages_zh_cn::message(key).unwrap_or(key);
            crate::lib::lib_i18n_format::interpolate_message(msg, params)
        };
        let notice = L::SummaryCost {
            source: "compaction".to_string(),
            tokens: 178_782.0,
            cost: 0.0,
        };
        assert_eq!(
            compaction_cost_notice_text(&[notice.clone()], &t).as_deref(),
            Some("本次压缩计费 179k Token")
        );
        assert_eq!(compaction_cost_notice_text(&[], &t), None);
        let branch = L::SummaryCost {
            source: "branch_summary".to_string(),
            tokens: 12_000.0,
            cost: 0.0,
        };
        assert_eq!(compaction_cost_notice_text(&[branch], &t), None);
    }

    #[test]
    fn a_compaction_card_reads_its_tokens() {
        assert_eq!(
            compaction_tokens_before(&json(r#"{"tokensBefore":12345}"#)),
            Some(12_345.0)
        );
        assert_eq!(
            compaction_tokens_before(&json(r#"{"tokensBefore":"x"}"#)),
            None
        );
        assert_eq!(compaction_tokens_before(&Json::Null), None);
        let t = |key: &str, params: &[(&str, &str)]| en_params(key, params);
        assert_eq!(
            compacted_from_tokens_text(&json(r#"{"tokensBefore":12345}"#), &t).as_deref(),
            Some("Compacted from 12,345 tokens")
        );
        assert_eq!(compacted_from_tokens_text(&Json::Null, &t), None);
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1000), "1,000");
        assert_eq!(group_thousands(1_234_567), "1,234,567");
        assert_eq!(group_thousands(-1000), "-1,000");
        let summary = "**Goal**\nDo the thing\n\n<read-files>\na.rs\n</read-files>\n<modified-files>\nb.rs\n</modified-files>";
        let view = compaction_summary_view(summary);
        assert!(view.body.contains("Do the thing"));
        assert_eq!(view.read_files, vec!["a.rs".to_string()]);
        assert_eq!(view.modified_files, vec!["b.rs".to_string()]);
        assert_eq!(
            compaction_file_parts(3, 2),
            vec!["3 read".to_string(), "2 modified".to_string()]
        );
        assert_eq!(compaction_file_parts(0, 2), vec!["2 modified".to_string()]);
        assert!(compaction_file_parts(0, 0).is_empty());
        assert_eq!(
            compaction_file_context_text(3, 2, &t).as_deref(),
            Some("File context: 3 read, 2 modified")
        );
        assert_eq!(compaction_file_context_text(0, 0, &t), None);
    }

    #[test]
    fn the_user_message_actions_follow_the_entry() {
        let actions = user_message_actions(true, true, true, true, false, true);
        assert_eq!(
            actions,
            UserMessageActions {
                copy: true,
                edit: true,
                cancel_edit: false,
                fork: true
            }
        );
        let editing = user_message_actions(true, true, true, true, true, true);
        assert!(!editing.edit);
        assert!(editing.cancel_edit);
        let no_entry = user_message_actions(false, false, false, false, false, false);
        assert_eq!(
            no_entry,
            UserMessageActions {
                copy: true,
                edit: false,
                cancel_edit: false,
                fork: false
            }
        );
        // Editing without a cancel handler keeps the edit button.
        let locked = user_message_actions(false, false, true, true, true, false);
        assert!(locked.edit);
        assert!(!locked.cancel_edit);
        let image = ImageBlock {
            upload_bytes: Some(10),
            ..Default::default()
        };
        assert!(needs_upload_restore(&[image]));
        assert!(!needs_upload_restore(&[ImageBlock::default()]));
        assert!(!needs_upload_restore(&[]));
        assert_eq!(
            user_message_copy_target("text", Some("/skill a")),
            "/skill a"
        );
        assert_eq!(user_message_copy_target("text", None), "text");
        assert_eq!(
            user_bubble_background(true),
            "color-mix(in srgb, var(--accent) 14%, var(--user-bg))"
        );
        assert_eq!(
            user_bubble_border(false),
            "1px solid var(--user-border, rgba(59,130,246,0.2))"
        );
        assert_eq!(
            user_bubble_shadow(true),
            Some("0 0 0 2px color-mix(in srgb, var(--accent) 16%, transparent)")
        );
        assert_eq!(user_bubble_shadow(false), None);
        assert_eq!(
            user_message_content(&MessageContent::Text("a\r\nb\rc".into())),
            "a\nb\nc"
        );
    }

    #[test]
    fn the_copy_button_reads_its_own_state() {
        assert_eq!(copy_button_color(true), "var(--accent)");
        assert_eq!(copy_button_color(false), "var(--text-dim)");
        assert_eq!(copy_button_key(true), "i18n.copied");
        assert_eq!(copy_button_key(false), "i18n.copy");
        assert_eq!(COPY_RESET_MS, 1500);
        assert_eq!(MESSAGE_ACTION_HEIGHT, 22.0);
        assert_eq!(MESSAGE_ACTION_GAP, 4.0);
        assert!(!markdown_is_oversized("short"));
        assert!(markdown_is_oversized(&"x".repeat(MAX_MARKDOWN_CHARS + 1)));
        assert_eq!(markdown_reveal_key(true), "i18n.showRawText");
        assert_eq!(markdown_reveal_key(false), "i18n.showMarkdown");
        assert_eq!(safe_markdown_max_height(Some(300.0)), Some(300.0));
        assert_eq!(safe_markdown_max_height(None), None);
    }

    #[test]
    fn the_tps_badge_colors_by_rate() {
        assert_eq!(tps_badge(99.9).text, "99.9 t/s");
        assert_eq!(tps_badge(99.9).background, "#53b3cb");
        assert_eq!(tps_badge(50.0).background, "#53b3cb");
        assert_eq!(tps_badge(49.9).background, "#9bc53d");
        assert_eq!(tps_badge(30.0).background, "#9bc53d");
        assert_eq!(tps_badge(29.9).background, "#f9c22e");
        assert_eq!(tps_badge(15.0).background, "#f9c22e");
        assert_eq!(tps_badge(14.9).background, "#e01a4f");
        assert_eq!(TPS_BADGE_MIN_WIDTH, "calc(8ch + 1px)");
        assert_eq!(STREAM_RATE_TICK_MS, 300);
    }

    #[test]
    fn the_streamed_estimate_reuses_its_block_cache() {
        let blocks = vec![
            (0usize, text_block("abcd")),
            (
                1usize,
                AssistantContentBlock::Thinking(ThinkingContent {
                    thinking: "xy".into(),
                    deferred: false,
                }),
            ),
            (2usize, AssistantContentBlock::Image(ImageBlock::default())),
        ];
        let (cache, total) = estimate_streamed_tokens(&std::collections::HashMap::new(), &blocks);
        assert_eq!(total, 1.5);
        assert_eq!(cache.len(), 2);
        let grown = vec![(0usize, text_block("abcdefgh"))];
        let (_, total) = estimate_streamed_tokens(&cache, &grown);
        assert_eq!(total, 2.0);
    }

    #[test]
    fn the_assistant_view_states_its_own_flags() {
        let message = AssistantMessage {
            stop_reason: Some("error".into()),
            error_message: Some(" boom ".into()),
            ..assistant(vec![])
        };
        let state = assistant_message_state(&message, false);
        assert_eq!(state.provider_error.as_deref(), Some("boom"));
        assert!(!state.aborted);
        assert!(!state.truncated);
        // Streaming hides the error.
        assert_eq!(assistant_message_state(&message, true).provider_error, None);
        let aborted = AssistantMessage {
            stop_reason: Some("aborted".into()),
            ..assistant(vec![])
        };
        assert!(assistant_message_state(&aborted, false).aborted);
        let truncated = AssistantMessage {
            stop_reason: Some("length".into()),
            ..assistant(vec![text_block("partial")])
        };
        let state = assistant_message_state(&truncated, false);
        assert!(state.truncated);
        assert!(!state.unanswered_truncation);
        let unanswered = AssistantMessage {
            stop_reason: Some("length".into()),
            ..assistant(vec![])
        };
        assert!(assistant_message_state(&unanswered, false).unanswered_truncation);
        let empty = AssistantMessageState {
            provider_error: None,
            aborted: false,
            truncated: false,
            unanswered_truncation: false,
        };
        assert!(assistant_message_is_empty(0, false, &empty));
        assert!(!assistant_message_is_empty(0, true, &empty));
        assert!(!assistant_message_is_empty(1, false, &empty));
        let with_error = AssistantMessageState {
            provider_error: Some("e".into()),
            ..empty
        };
        assert!(!assistant_message_is_empty(0, false, &with_error));
        assert_eq!(truncation_notice_key(true), "chat.truncatedWithoutAnswer");
        assert_eq!(truncation_notice_key(false), "chat.truncatedByOutputLimit");
        assert_eq!(compact_button_key(true), "chat.compacting");
        assert_eq!(compact_button_key(false), "chat.compactContext");
    }

    #[test]
    fn the_card_chooses_its_richer_views() {
        let input = json(r#"{"path":"a.rs","content":"hi"}"#);
        let call = ToolCallContent {
            tool_call_id: "t".into(),
            tool_name: "write".into(),
            input: input.clone(),
            raw_input: None,
        };
        let written = get_written_file_text(&call);
        // A write with a file text shows no argument rows.
        assert_eq!(
            card_tool_fields(true, written.as_deref(), None, None, false, &input),
            None
        );
        assert!(card_tool_fields(true, None, None, None, false, &input).is_some());
        assert!(card_tool_fields(false, None, None, None, false, &input).is_none());
        assert!(card_tool_fields(true, None, None, Some(&vec![]), false, &input).is_none());
        // Streaming input parses to nothing, so no rows.
        assert!(card_tool_fields(true, None, None, None, true, &input).is_none());
        assert!(shows_input_block(true, false, false, false, false, None));
        // A non-edit tool always shows its arguments.
        assert!(shows_input_block(false, false, false, false, false, None));
        assert!(!shows_input_block(false, true, false, false, true, None));
        assert!(!shows_input_block(false, true, false, true, false, None));
        assert!(!shows_input_block(
            true,
            true,
            false,
            false,
            false,
            Some(&vec![])
        ));
        assert_eq!(
            edit_preview_input(true, true, false, false, false, &input),
            Some(&input)
        );
        assert_eq!(
            edit_preview_input(true, true, false, true, false, &input),
            None
        );
        assert_eq!(
            edit_preview_input(false, true, false, false, false, &input),
            None
        );
        // The codemode card.
        let code_input = json(r#"{"code":"read(1)"}"#);
        let (code, calls) = codemode_card("codemode", false, &code_input, None).expect("card");
        assert_eq!(code, "read(1)");
        assert!(calls.calls.is_empty());
        assert_eq!(codemode_card("codemode", true, &code_input, None), None);
        assert_eq!(codemode_card("read", false, &code_input, None), None);
        let running = ToolResultMessage {
            details: json(r#"{"calls":[{"name":"read","args":"{}","status":"running"}]}"#),
            ..Default::default()
        };
        let card = codemode_card("codemode", false, &code_input, Some(&running));
        assert!(codemode_running(card.as_ref(), Some(&running)));
        assert_eq!(codemode_call_count(card.as_ref()), 1);
        let done = ToolResultMessage {
            content: vec![text_block("out")],
            ..running
        };
        assert!(!codemode_running(card.as_ref(), Some(&done)));
        assert_eq!(codemode_running(None, Some(&done)), false);
        assert_eq!(result_text_of(Some(&done), false).as_deref(), Some("out"));
        assert_eq!(result_text_of(None, false), None);
        assert!(tool_card_is_error(
            Some(&ToolResultMessage {
                is_error: true,
                ..Default::default()
            }),
            "read"
        ));
        assert!(!tool_card_is_error(None, "read"));
        assert!(tool_card_is_error(
            Some(&ToolResultMessage {
                details: json(r#"{"result":{"failures":[{"path":"a"}]}}"#),
                ..Default::default()
            }),
            "apply_patch"
        ));
    }

    #[test]
    fn a_subagent_result_names_the_tab_it_opens() {
        let result = ToolResultMessage {
            details: json(
                r#"{"kind":"pi-web-subagent","sessionId":"s1","description":"audit","profile":"p"}"#,
            ),
            ..Default::default()
        };
        assert_eq!(
            subagent_open_target(Some(&result)),
            Some(("s1".to_string(), "audit".to_string()))
        );
        let profiled = ToolResultMessage {
            details: json(r#"{"kind":"pi-web-subagent","sessionId":"s1","profile":"audit"}"#),
            ..Default::default()
        };
        assert_eq!(
            subagent_open_target(Some(&profiled)),
            Some(("s1".to_string(), "audit".to_string()))
        );
        assert_eq!(
            subagent_open_target(Some(&ToolResultMessage::default())),
            None
        );
        assert_eq!(subagent_open_target(None), None);
        assert_eq!(subagent_open_label("", "p"), "p");
        assert_eq!(subagent_open_label("d", "p"), "d");
    }

    #[test]
    fn the_session_reference_split_reads_its_blocks_back() {
        let text = format!(
            "look at this\n<{tag} title=\"Audit\" id=\"abc\" path=\"/p\" messages=\"4\" omitted=\"1\">\nbody line\n</{tag}>\nthanks",
            tag = SESSION_REFERENCE_TAG
        );
        let segments = split_session_references(&text);
        assert_eq!(segments.len(), 3);
        match &segments[1] {
            MessageSegment::Reference(reference) => {
                assert_eq!(reference.title, "Audit");
                assert_eq!(reference.id, "abc");
                assert_eq!(reference.path, "/p");
                assert_eq!(reference.messages, Some(4));
                assert_eq!(reference.omitted, 1);
                assert_eq!(reference.body, "body line");
                assert!(reference.raw.starts_with("<session-reference"));
            }
            other => panic!("expected a reference, got {other:?}"),
        }
        assert_eq!(
            session_references_as_mentions(&text),
            "look at this\n\n#Audit\n\nthanks"
        );
        // A bare name in prose is text, not a block.
        let prose = "use <session-reference> in prose";
        assert_eq!(split_session_references(prose).len(), 1);
        assert_eq!(session_references_as_mentions(prose), prose);
        // An unclosed tag stays text.
        let unclosed = format!("<{} title=\"a\" id=\"b\">\ntail", SESSION_REFERENCE_TAG);
        assert_eq!(split_session_references(&unclosed).len(), 1);
        // An untitled block takes its id's first eight characters.
        let untitled = format!(
            "<{tag} title=\"\" id=\"123456789\" path=\"/p\">\nbody\n</{tag}>",
            tag = SESSION_REFERENCE_TAG
        );
        assert_eq!(session_references_as_mentions(&untitled), "#12345678");
        // Nested blocks are counted.
        let nested = format!(
            "<{tag} title=\"outer\" id=\"o\">\n<{tag} title=\"inner\" id=\"i\">\nbody\n</{tag}>\n</{tag}>",
            tag = SESSION_REFERENCE_TAG
        );
        let segments = split_session_references(&nested);
        assert_eq!(segments.len(), 1);
        match &segments[0] {
            MessageSegment::Reference(reference) => assert_eq!(reference.title, "outer"),
            other => panic!("expected a reference, got {other:?}"),
        }
    }

    #[test]
    fn attributes_unescape_the_tags_values() {
        let attributes = attributes_of(r#"title="a &amp; b" id="x&quot;y""#);
        assert_eq!(attributes[0], ("title".to_string(), "a & b".to_string()));
        assert_eq!(attributes[1], ("id".to_string(), "x\"y".to_string()));
        assert!(attributes_of("none").is_empty());
    }

    #[test]
    fn the_apply_patch_input_text_prefers_the_document() {
        assert_eq!(
            get_apply_patch_input_text(&json(r#"{"input":"*** Begin Patch"}"#), Some("raw")),
            "*** Begin Patch"
        );
        assert_eq!(
            get_apply_patch_input_text(&json(r#"{"input":""}"#), Some("raw")),
            "raw"
        );
        assert_eq!(get_apply_patch_input_text(&Json::Null, Some("raw")), "raw");
        assert_eq!(get_apply_patch_input_text(&Json::Null, None), "");
    }
}

#[cfg(test)]
mod message_view_depth_tests {
    use super::*;

    #[test]
    fn result_card_colors_and_sizes() {
        assert_eq!(paired_result_background(true), "rgba(248,113,113,0.04)");
        assert_eq!(paired_result_background(false), "var(--bg-subtle)");
        assert_eq!(paired_result_color(true, false), "var(--danger)");
        assert_eq!(paired_result_color(false, true), "var(--text-dim)");
        assert_eq!(paired_result_color(false, false), "var(--text-muted)");
        assert_eq!(result_images_border(true), "1px solid rgba(248,113,113,0.3)");
        assert_eq!(result_images_border(false), "1px solid rgba(34,197,94,0.15)");
        assert_eq!(RESULT_IMAGE_MAX_WIDTH, "min(100%, 720px)");
        assert_eq!(RESULT_IMAGE_MAX_HEIGHT, 520.0);
        assert_eq!(USER_IMAGE_MAX_WIDTH, 240.0);
        assert_eq!(USER_IMAGE_MAX_HEIGHT, 240.0);
    }

    #[test]
    fn thousands_grouping_and_compaction_parts() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1000), "1,000");
        assert_eq!(group_thousands(1234567), "1,234,567");
        assert_eq!(group_thousands(-1234), "-1,234");
        assert_eq!(compaction_file_parts(0, 0), Vec::<String>::new());
        assert_eq!(compaction_file_parts(3, 2), vec!["3 read".to_string(), "2 modified".to_string()]);
        assert_eq!(compaction_file_parts(0, 1), vec!["1 modified".to_string()]);
        assert_eq!(compaction_tokens_before(&Json::Null), None);
        let details = Json::Object(vec![("tokensBefore".into(), Json::Number(1200.0))]);
        assert_eq!(compaction_tokens_before(&details), Some(1200.0));
    }

    #[test]
    fn copy_markdown_and_message_constants() {
        assert_eq!(copy_button_color(true), "var(--accent)");
        assert_eq!(copy_button_color(false), "var(--text-dim)");
        assert_eq!(copy_button_key(true), "i18n.copied");
        assert_eq!(copy_button_key(false), "i18n.copy");
        assert_eq!(COPY_RESET_MS, 1500);
        assert_eq!(MESSAGE_BUBBLE_RADIUS, 12.0);
        assert_eq!(MESSAGE_BUBBLE_PADDING, "8px 12px");
        assert_eq!(MESSAGE_BUBBLE_LINE_HEIGHT, 1.6);
        assert_eq!(MESSAGE_MAX_WIDTH, "85%");
        assert_eq!(MESSAGE_ACTION_HEIGHT, 22.0);
        assert_eq!(MESSAGE_ACTION_PADDING, "3px 8px");
        assert_eq!(MESSAGE_ACTION_GAP, 4.0);
        assert_eq!(MESSAGE_ACTION_RADIUS, 5.0);
        assert_eq!(MESSAGE_ACTION_FONT_SIZE, 11.0);
        assert_eq!(MESSAGE_ROW_MARGIN_BOTTOM, 16.0);
        assert_eq!(MESSAGE_COPY_ICON_SIZE, 11.0);
        assert_eq!(user_bubble_shadow(true), Some("0 0 0 2px color-mix(in srgb, var(--accent) 16%, transparent)"));
        assert_eq!(user_bubble_shadow(false), None);
        assert!(!markdown_is_oversized("hello"));
        assert!(markdown_is_oversized(&"x".repeat(MAX_MARKDOWN_CHARS + 1)));
        assert_eq!(markdown_reveal_key(true), "i18n.showRawText");
        assert_eq!(markdown_reveal_key(false), "i18n.showMarkdown");
        assert_eq!(safe_markdown_max_height(Some(120.0)), Some(120.0));
        assert_eq!(safe_markdown_max_height(None), None);
    }

    #[test]
    fn thinking_and_assistant_helpers() {
        assert_eq!(truncation_notice_key(true), "chat.truncatedWithoutAnswer");
        assert_eq!(truncation_notice_key(false), "chat.truncatedByOutputLimit");
        assert_eq!(compact_button_key(true), "chat.compacting");
        assert_eq!(compact_button_key(false), "chat.compactContext");
        assert_eq!(THINKING_BLOCK_RADIUS, 7.0);
        assert_eq!(THINKING_BLOCK_PADDING, "6px 10px");
        assert_eq!(THINKING_TOGGLE_EXPANDED_WIDTH, 14.0);
        assert_eq!(THINKING_ICON_SIZE, 11.0);
        let t = |key: &str| format!("[{key}]");
        assert_eq!(
            thinking_body_text(true, Some("err"), "body", &t),
            "[i18n.loadingThinking]"
        );
        assert_eq!(thinking_body_text(false, Some("err"), "body", &t), "err");
        assert_eq!(thinking_body_text(false, None, "body", &t), "body");
        assert_eq!(clip_preview_line("short"), "short");
        let long = "x".repeat(EDIT_PREVIEW_MAX_LINE_CHARS + 5);
        let clipped = clip_preview_line(&long);
        assert!(clipped.ends_with('\u{2026}'));
        assert_eq!(clipped.chars().count(), EDIT_PREVIEW_MAX_LINE_CHARS + 1);
    }
}

/// Local HH:MM from epoch ms (system timezone offset via libc-free
/// approximation: read /etc/localtime is overkill; use UTC+8 default
/// overridden by TZ offset env minutes when set).
fn format_hhmm(timestamp_ms: u64) -> String {
    if timestamp_ms == 0 {
        return String::new();
    }
    let offset_min: i64 = std::env::var("PI_CPUI_TZ_OFFSET_MIN")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or_else(|| time::UtcOffset::local_offset_at(time::OffsetDateTime::from_unix_timestamp((timestamp_ms/1000) as i64).unwrap_or(time::OffsetDateTime::UNIX_EPOCH)).map(|o| (o.whole_minutes()) as i64).unwrap_or(480));
    let local_ms = timestamp_ms as i64 + offset_min * 60_000;
    let minutes = local_ms.div_euclid(60_000);
    format!("{:02}:{:02}", (minutes.div_euclid(60)).rem_euclid(24), minutes.rem_euclid(60))
}

/// Load full bash output from pi-web (BashExecutionView loadFullOutput).
pub fn load_full_output(url: &str) -> Result<String, String> {
    let a: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(10))).build().into();
    a.get(url).call().map_err(|e| e.to_string())?.body_mut().read_to_string().map_err(|e| e.to_string())
}
