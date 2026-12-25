//! Translated from pi-web lib/session-reader.ts, function by function, as far as it is not
//! the file system.
//!
//! Reading a session file: its header, its entries, and the context a chat page shows —
//! the active branch back from a leaf, the settings that branch carries, and the catalogue
//! rows the list is built from.
//!
//! The turn-grouping helpers `getBlankExchanges()`/`getTurnAnchors()` and their predicates
//! live in pi-web's lib/message-display.ts, not in the reader; they are mirrored here (JSON
//! shape, for these entries) until that module's own line translates them.
//!
//! Entries are kept as the JSON lines pi writes (`SessionEntry` holds the parsed object with
//! its id and parent); a typed union can replace it once session entries have a module of
//! their own.

use crate::lib::image_content::base64_decoded_bytes;
use crate::lib::session_family::SessionInfo;
use crate::lib::session_reference_block::session_references_as_mentions;
use crate::lib::session_timing::parse_timestamp;
use crate::lib::sidebar_actions::encode_uri_component;
use crate::lib::slash_display::skill_expansion_to_command;
use crate::lib::tool_fields::JsonValue;
use crate::lib::tool_result_images::{MAX_TOOL_RESULT_IMAGE_BYTES, TOOL_RESULT_IMAGE_MIMES};

pub const SESSION_HEADER_MAX_BYTES: usize = 64 * 1024;
pub const SESSION_RELATION_MAX_BYTES: usize = 256 * 1024;
pub const SESSION_RELATION_MAX_LINES: usize = 2;
pub const SESSION_RESULT_MAX_BYTES: usize = 256 * 1024;
pub const SESSION_TAIL_PROBE_MAX_BYTES: usize = 64 * 1024;
pub const SESSION_LIST_CACHE_TTL_MS: u64 = 30_000;
pub const SESSION_ENTRY_SCAN_CHUNK_BYTES: usize = 1024 * 1024;

/// The list's first message is for the row title and the subagent filter, never the whole
/// prompt: a pasted document or an expanded skill made one row 300 KB and the list several
/// MB, fetched again by every open tab after each run.
pub const CATALOG_FIRST_MESSAGE_MAX: usize = 500;

/// `SM_CACHE_LIMITS`: the cache budget. Exported so tests can shrink it to values they can
/// actually produce on disk; production never reassigns these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmCacheLimits {
    /// Most sessions held at once.
    pub max_entries: usize,
    /// Summed on-disk size of cached sessions.
    pub max_total_bytes: usize,
    /// A session larger than this is never cached — it would evict everything else.
    pub max_file_bytes: usize,
}

pub const SM_CACHE_LIMITS: SmCacheLimits = SmCacheLimits {
    max_entries: 12,
    max_total_bytes: 256 * 1024 * 1024,
    max_file_bytes: 64 * 1024 * 1024,
};

/// `SmCacheEntry`: one cached session manager and what it was read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmCacheEntry {
    /// `${size}:${mtimeMs}` — an external append (a TUI write) changes it.
    pub fingerprint: String,
    /// On-disk size, the proxy for this entry's retained heap.
    pub bytes: u64,
}

/// `sessionFileStats()`'s fingerprint: `${size}:${mtimeMs}`.
pub fn session_file_fingerprint(size: u64, mtime_ms: f64) -> String {
    format!("{}:{}", size, mtime_ms)
}

/// `evictSmCache()`: evict least-recently-used entries until both the count and byte caps
/// hold. `entries` is the cache in its own order (oldest first).
pub fn evict_sm_cache(
    entries: Vec<(String, SmCacheEntry)>,
    limits: SmCacheLimits,
) -> Vec<(String, SmCacheEntry)> {
    let mut kept = entries;
    let mut total: u64 = kept.iter().map(|(_, entry)| entry.bytes).sum();
    while kept.len() > limits.max_entries || total > limits.max_total_bytes as u64 {
        if kept.is_empty() {
            break;
        }
        let (_, oldest) = kept.remove(0);
        total = total.saturating_sub(oldest.bytes);
    }
    kept
}

/// `path.resolve()` for absolute paths: `.` and `..` segments folded, a trailing slash
/// dropped. Windows paths (drive/UNC) resolve through `path.win32`.
pub fn resolve_path(path: &str) -> String {
    if crate::lib::paths::is_windows_path_syntax(path) {
        return crate::lib::paths::win32_resolve(path, None);
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => continue,
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", parts.join("/"))
    }
}

/// `resolvePathWithinDefaultSessions()`: the resolved path, or `None` when it is not inside
/// `sessions_dir` (the route only ever reads session files).
pub fn resolve_path_within_default_sessions(file_path: &str, sessions_dir: &str) -> Option<String> {
    let candidate = resolve_path(file_path);
    let root = resolve_path(sessions_dir);
    if candidate == root {
        return None;
    }
    let prefix = if root == "/" {
        "/".to_string()
    } else {
        format!("{}/", root)
    };
    let relative = candidate.strip_prefix(&prefix)?;
    if relative.is_empty() || relative == ".." || relative.starts_with("../") || relative.starts_with('/')
    {
        return None;
    }
    Some(candidate)
}

/// `catalogFirstMessage()`: a skill expansion goes as the `/skill:` command its row shows, a
/// quoted session (`#` reference) as `#title` in place of its transcript; any other text is
/// cut to `CATALOG_FIRST_MESSAGE_MAX` code units, never splitting a surrogate pair.
pub fn catalog_first_message(text: &str) -> String {
    let display = skill_expansion_to_command(text).unwrap_or_else(|| session_references_as_mentions(text));
    let mut units = 0usize;
    let mut cut = String::new();
    for ch in display.chars() {
        let width = ch.len_utf16();
        if units + width > CATALOG_FIRST_MESSAGE_MAX {
            break;
        }
        units += width;
        cut.push(ch);
    }
    cut
}

/// `mergeSessionLists()`: supplemental rows first, the disk scan's over them (a disk scan is
/// authoritative once the JSONL exists), newest `modified` first.
pub fn merge_session_lists(
    persisted: Vec<SessionInfo>,
    supplemental: Vec<SessionInfo>,
) -> Vec<SessionInfo> {
    let mut by_id: Vec<SessionInfo> = Vec::new();
    for session in supplemental.into_iter().chain(persisted) {
        match by_id.iter_mut().find(|existing| existing.id == session.id) {
            Some(existing) => *existing = session,
            None => by_id.push(session),
        }
    }
    by_id.sort_by(|a, b| b.modified.cmp(&a.modified));
    by_id
}

/// `SessionEntry`: one line of a session file — its `id`, its `parentId`, and the entry as
/// written.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionEntry {
    pub id: String,
    pub parent_id: Option<String>,
    pub entry: JsonValue,
}

fn json_field<'a>(value: &'a JsonValue, key: &str) -> Option<&'a JsonValue> {
    match value {
        JsonValue::Object(entries) => entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value),
        _ => None,
    }
}

fn json_text<'a>(value: &'a JsonValue, key: &str) -> Option<&'a str> {
    match json_field(value, key) {
        Some(JsonValue::Text(text)) => Some(text.as_str()),
        _ => None,
    }
}

impl SessionEntry {
    /// An entry from its parsed line; `None` when it carries no string id (pi always writes
    /// one).
    pub fn from_json(entry: &JsonValue) -> Option<Self> {
        Some(Self {
            id: json_text(entry, "id")?.to_string(),
            parent_id: json_text(entry, "parentId").map(|parent| parent.to_string()),
            entry: entry.clone(),
        })
    }

    pub fn kind(&self) -> Option<&str> {
        json_text(&self.entry, "type")
    }

    pub fn message(&self) -> Option<&JsonValue> {
        json_field(&self.entry, "message")
    }

    fn message_role(&self) -> Option<&str> {
        self.message().and_then(|message| json_text(message, "role"))
    }
}

/// `MIN_RAW_WINDOW_ENTRIES`: raw-entry ceiling for one page, so a span of tool traffic with
/// few visible anchors cannot balloon the payload.
pub const MIN_RAW_WINDOW_ENTRIES: usize = 200;

/// `rawWindowCap()`: the ceiling, scaled with `tail`; older history still pages in.
pub fn raw_window_cap(tail: usize) -> usize {
    MIN_RAW_WINDOW_ENTRIES.max(tail * 6)
}

/// `countsTowardTail()`: the entries that render as a standalone visible message — user and
/// assistant messages plus the compaction divider. toolResult entries, hidden custom
/// messages and session meta render as attachments or nothing, so they must not consume the
/// `tail` budget.
pub fn counts_toward_tail(entry: &SessionEntry) -> bool {
    if entry.kind() == Some("compaction") {
        return true;
    }
    if entry.kind() != Some("message") {
        return false;
    }
    matches!(entry.message_role(), Some("user") | Some("assistant"))
}

/// `sliceActiveBranch()`: the ancestor chain from `leaf_id` back toward the root, capped at
/// `tail` visible entries (most-recent first after the final reverse). The result is still a
/// valid prefix of the active branch — older history is loaded on demand via pagination.
pub fn slice_active_branch(
    entries: &[SessionEntry],
    leaf_id: Option<&str>,
    tail: usize,
    exclude_leaf: bool,
) -> Vec<SessionEntry> {
    if tail == 0 {
        return entries.to_vec();
    }
    let find = |id: &str| entries.iter().find(|entry| entry.id == id);
    let mut leaf = match leaf_id {
        Some(id) => find(id),
        None => entries.last(),
    };
    // Pagination: `before` is the oldest entry already loaded, so the next page must start at
    // its parent to avoid duplicating `before` when prepended.
    if exclude_leaf {
        leaf = leaf.and_then(|entry| entry.parent_id.as_deref()).and_then(find);
    }
    let Some(leaf) = leaf else {
        return Vec::new();
    };
    let mut chain: Vec<SessionEntry> = Vec::new();
    let mut current: Option<&SessionEntry> = Some(leaf);
    let mut visible = 0usize;
    let raw_cap = raw_window_cap(tail);
    while let Some(entry) = current {
        chain.push(entry.clone());
        if counts_toward_tail(entry) {
            visible += 1;
        }
        // Never between an empty reply and what it answers: `getBlankExchanges()` reads the
        // two together.
        let splits_exchange = entry.kind() == Some("message")
            && entry.message().is_some_and(|message| {
                json_text(message, "role").unwrap_or("") == "assistant"
                    && json_text(message, "stopReason") == Some("stop")
                    && match json_field(message, "content") {
                        Some(JsonValue::Array(blocks)) => blocks.is_empty(),
                        Some(JsonValue::Text(text)) => text.is_empty(),
                        _ => true,
                    }
            });
        if (visible >= tail || chain.len() >= raw_cap) && !splits_exchange {
            break;
        }
        current = entry.parent_id.as_deref().and_then(find);
    }
    chain.reverse();
    chain
}

/// `parseEntryTimestamp()`: the entry's timestamp in milliseconds.
pub fn parse_entry_timestamp(timestamp: &str) -> Option<f64> {
    parse_timestamp(timestamp)
}

/// `SessionContext["model"]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextModel {
    pub provider: String,
    pub model_id: String,
}

/// `getLatestModelChange()`: the newest `model_change` on the branch.
pub fn get_latest_model_change(entries: &[SessionEntry]) -> Option<ContextModel> {
    for entry in entries.iter().rev() {
        if entry.kind() != Some("model_change") {
            continue;
        }
        let provider = json_text(&entry.entry, "provider")?;
        let model_id = json_text(&entry.entry, "modelId")?;
        return Some(ContextModel {
            provider: provider.to_string(),
            model_id: model_id.to_string(),
        });
    }
    None
}

/// `Pick<SessionContext, "thinkingLevel" | "model">`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionSettings {
    pub thinking_level: String,
    pub model: Option<ContextModel>,
}

/// `getSessionSettings()`: the thinking level and model the branch ends with. `leaf_id` is
/// the source's `leafId`: `None` for "not given" (the newest entry), `Some(None)` for an
/// explicit null (a session with no branch at all).
pub fn get_session_settings(
    entries: &[SessionEntry],
    leaf_id: Option<Option<&str>>,
) -> SessionSettings {
    if matches!(leaf_id, Some(None)) {
        return SessionSettings {
            thinking_level: "off".to_string(),
            model: None,
        };
    }
    let leaf = match leaf_id {
        Some(Some(id)) => Some(id),
        _ => None,
    };
    let branch = slice_active_branch(entries, leaf, entries.len(), false);
    let mut thinking_level: Option<String> = None;
    let mut response_model: Option<ContextModel> = None;
    for entry in branch.iter().rev() {
        if thinking_level.is_some() && response_model.is_some() {
            break;
        }
        if thinking_level.is_none() && entry.kind() == Some("thinking_level_change") {
            thinking_level = json_text(&entry.entry, "thinkingLevel").map(|level| level.to_string());
        }
        if response_model.is_none() && entry.kind() == Some("message") {
            if let Some(message) = entry.message() {
                if json_text(message, "role") == Some("assistant") {
                    if let (Some(provider), Some(model)) =
                        (json_text(message, "provider"), json_text(message, "model"))
                    {
                        response_model = Some(ContextModel {
                            provider: provider.to_string(),
                            model_id: model.to_string(),
                        });
                    }
                }
            }
        }
    }
    SessionSettings {
        thinking_level: thinking_level.unwrap_or_else(|| "off".to_string()),
        model: get_latest_model_change(&branch).or(response_model),
    }
}

/// `base64ImageInfo()`: an image block's decoded size and media type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base64ImageInfo {
    pub bytes: usize,
    pub mime: Option<String>,
}

/// `base64ImageInfo()`: `{ bytes, mime? }` for a base64 image block (either the block's own
/// `data`/`mimeType`, or its `source`).
pub fn base64_image_info(block: &JsonValue) -> Option<Base64ImageInfo> {
    if json_text(block, "type") != Some("image") {
        return None;
    }
    let (data, mime) = match json_field(block, "data") {
        Some(JsonValue::Text(data)) => (
            data.as_str(),
            json_text(block, "mimeType").map(|mime| mime.to_string()),
        ),
        _ => {
            let source = json_field(block, "source")?;
            if json_text(source, "type") != Some("base64") {
                return None;
            }
            let Some(JsonValue::Text(data)) = json_field(source, "data") else {
                return None;
            };
            (
                data.as_str(),
                json_text(source, "media_type").map(|mime| mime.to_string()),
            )
        }
    };
    Some(Base64ImageInfo {
        bytes: base64_decoded_bytes(data),
        mime,
    })
}

/// `deferHistoryImages()`: a historical image becomes a URL the page fetches when it renders
/// it, while the block's index stays the raw entry's. A tool result's image that cannot be
/// served that way is dropped and counted in one note at the end.
pub fn defer_history_images(
    message: &JsonValue,
    session_id: Option<&str>,
    entry_id: &str,
) -> JsonValue {
    let role = json_text(message, "role").unwrap_or("");
    if role != "toolResult" && role != "user" {
        return message.clone();
    }
    let Some(JsonValue::Array(content)) = json_field(message, "content") else {
        return message.clone();
    };
    let endpoint = if role == "user" {
        "user-image"
    } else {
        "tool-result-image"
    };
    let mut omitted = 0usize;
    let mut bytes = 0usize;
    let mut mimes: Vec<String> = Vec::new();
    let mut blocks: Vec<JsonValue> = Vec::new();
    for (block_index, block) in content.iter().enumerate() {
        let Some(image) = base64_image_info(block) else {
            blocks.push(block.clone());
            continue;
        };
        let servable = session_id.is_some()
            && image
                .mime
                .as_deref()
                .is_some_and(|mime| TOOL_RESULT_IMAGE_MIMES.contains(&mime))
            && image.bytes > 0
            && image.bytes <= MAX_TOOL_RESULT_IMAGE_BYTES;
        if servable {
            let session_id = session_id.unwrap_or_default();
            let mut source: Vec<(String, JsonValue)> = vec![
                (
                    "type".to_string(),
                    JsonValue::Text("url".to_string()),
                ),
                (
                    "media_type".to_string(),
                    JsonValue::Text(image.mime.clone().unwrap_or_default()),
                ),
            ];
            if role == "user" {
                source.push((
                    "uploadBytes".to_string(),
                    JsonValue::Number(image.bytes as f64),
                ));
            }
            source.push((
                "url".to_string(),
                JsonValue::Text(format!(
                    "/api/sessions/{}/entries/{}/{endpoint}?blockIndex={}",
                    encode_uri_component(&session_id),
                    encode_uri_component(entry_id),
                    block_index
                )),
            ));
            blocks.push(JsonValue::Object(vec![
                ("type".to_string(), JsonValue::Text("image".to_string())),
                ("source".to_string(), JsonValue::Object(source)),
            ]));
            continue;
        }
        if role == "user" {
            blocks.push(block.clone());
            continue;
        }
        // Retain the old bounded fallback for callers that do not have a session id.
        omitted += 1;
        bytes += image.bytes;
        if let Some(mime) = &image.mime {
            if !mimes.iter().any(|seen| seen == mime) {
                mimes.push(mime.clone());
            }
        }
    }
    if omitted == 0 {
        return with_content(message, JsonValue::Array(blocks));
    }
    let mime_text = if mimes.is_empty() {
        String::new()
    } else {
        format!(": {}", mimes.join(", "))
    };
    blocks.push(JsonValue::Object(vec![
        ("type".to_string(), JsonValue::Text("text".to_string())),
        (
            "text".to_string(),
            JsonValue::Text(format!(
                "[{} tool result image{} omitted from initial history payload{}, ~{} bytes]",
                omitted,
                if omitted == 1 { "" } else { "s" },
                mime_text,
                bytes
            )),
        ),
    ]));
    with_content(message, JsonValue::Array(blocks))
}

/// `value` with one field set (a missing field is added at the end).
fn with_field(value: &JsonValue, key: &str, replacement: JsonValue) -> JsonValue {
    let mut fields = match value {
        JsonValue::Object(fields) => fields.clone(),
        other => return other.clone(),
    };
    match fields.iter_mut().find(|(name, _)| name == key) {
        Some((_, existing)) => *existing = replacement,
        None => fields.push((key.to_string(), replacement)),
    }
    JsonValue::Object(fields)
}

/// A message with its `content` replaced.
fn with_content(message: &JsonValue, content: JsonValue) -> JsonValue {
    with_field(message, "content", content)
}

/// `withoutContentSignatures()`: a provider signature belongs to the model's context, not a
/// browser display copy.
pub fn without_content_signatures(block: &JsonValue) -> JsonValue {
    const SIGNATURE_FIELDS: [&str; 3] = ["thinkingSignature", "textSignature", "thoughtSignature"];
    let JsonValue::Object(fields) = block else {
        return block.clone();
    };
    if !fields.iter().any(|(key, _)| SIGNATURE_FIELDS.contains(&key.as_str())) {
        return block.clone();
    }
    JsonValue::Object(
        fields
            .iter()
            .filter(|(key, _)| !SIGNATURE_FIELDS.contains(&key.as_str()))
            .cloned()
            .collect(),
    )
}

/// `withoutMessageSignatures()`: an assistant reply's blocks without the provider signatures.
pub fn without_message_signatures(message: &JsonValue) -> JsonValue {
    if json_text(message, "role") != Some("assistant") {
        return message.clone();
    }
    let Some(JsonValue::Array(content)) = json_field(message, "content") else {
        return message.clone();
    };
    let blocks: Vec<JsonValue> = content.iter().map(without_content_signatures).collect();
    with_content(message, JsonValue::Array(blocks))
}

/// `withoutRepeatedToolDetails()`: a tool result's `details` without what its own text already
/// says (browser copies only — the session file, the model and exports keep pi's object).
pub fn without_repeated_tool_details(message: &JsonValue) -> JsonValue {
    if json_text(message, "role") != Some("toolResult") {
        return message.clone();
    }
    let tool_name = json_text(message, "toolName").unwrap_or("");
    let content = json_field(message, "content").cloned().unwrap_or(JsonValue::Null);
    let details = json_field(message, "details").cloned().unwrap_or(JsonValue::Null);
    let projected = crate::lib::tool_result_display::without_repeated_details(tool_name, &content, details);
    if json_field(message, "details") == Some(&projected) {
        return message.clone();
    }
    with_field(message, "details", projected)
}

/// `BuildSessionContextOptions`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuildSessionContextOptions {
    pub defer_thinking: bool,
    pub defer_tool_result_images: bool,
    pub defer_uploads: bool,
    /// `tail`: the visible entries one page keeps.
    pub tail: Option<usize>,
    pub exclude_leaf: bool,
    /// Session id used to build lazy URLs for historical images.
    pub session_id: Option<String>,
}

/// `SessionContext`: one page of the chat, and what the page needs to page in older history.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionContext {
    pub messages: Vec<JsonValue>,
    pub entry_ids: Vec<String>,
    pub oldest_entry_id: Option<String>,
    pub has_more: bool,
    pub turns_before: usize,
    pub thinking_level: String,
    pub model: Option<ContextModel>,
}

/// `normalizeToolCallBlock()` (lib/normalize.ts): pi's stored tool call (`id`, `name`,
/// `arguments`) as the display call (`toolCallId`, `toolName`, `input`). A block that is
/// not a `toolCall` object is left for the caller to keep unchanged.
fn normalize_session_tool_call_block(block: &JsonValue) -> Option<JsonValue> {
    let JsonValue::Object(entries) = block else {
        return None;
    };
    if json_text(block, "type") != Some("toolCall") {
        return None;
    }
    let field = |key: &str| {
        entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    };
    let string_or = |first: &str, second: &str| match field(first) {
        Some(JsonValue::Text(value)) => value.clone(),
        _ => match field(second) {
            Some(JsonValue::Text(value)) => value.clone(),
            _ => String::new(),
        },
    };
    let object_or = |first: &str, second: &str| match field(first) {
        Some(JsonValue::Object(_)) => field(first).cloned().unwrap_or_else(|| JsonValue::Object(Vec::new())),
        _ => match field(second) {
            Some(JsonValue::Object(_)) => {
                field(second).cloned().unwrap_or_else(|| JsonValue::Object(Vec::new()))
            }
            _ => JsonValue::Object(Vec::new()),
        },
    };
    Some(JsonValue::Object(vec![
        ("type".to_string(), JsonValue::Text("toolCall".to_string())),
        (
            "toolCallId".to_string(),
            JsonValue::Text(string_or("toolCallId", "id")),
        ),
        (
            "toolName".to_string(),
            JsonValue::Text(string_or("toolName", "name")),
        ),
        ("input".to_string(), object_or("input", "arguments")),
    ]))
}

/// `normalizeToolCalls()`: only an assistant message's content array is rewritten; every
/// other role and a legacy string content pass through unchanged.
fn normalize_session_tool_calls(message: &JsonValue) -> JsonValue {
    if json_text(message, "role") != Some("assistant") {
        return message.clone();
    }
    let Some(JsonValue::Array(blocks)) = json_field(message, "content") else {
        return message.clone();
    };
    let normalized: Vec<JsonValue> = blocks
        .iter()
        .map(|block| normalize_session_tool_call_block(block).unwrap_or_else(|| block.clone()))
        .collect();
    let mut entries = match message {
        JsonValue::Object(entries) => entries.clone(),
        _ => return message.clone(),
    };
    match entries.iter_mut().find(|(name, _)| name == "content") {
        Some((_, value)) => *value = JsonValue::Array(normalized),
        None => entries.push(("content".to_string(), JsonValue::Array(normalized))),
    }
    JsonValue::Object(entries)
}

/// `entryToUiMessage()`: a session entry on the active branch as a UI message, or `None` for
/// the entries that do not map to chat history (metadata, non-message types, and the
/// transcript's own system/summary messages).
pub fn entry_to_ui_message(
    entry: &SessionEntry,
    options: &BuildSessionContextOptions,
) -> Option<JsonValue> {
    match entry.kind()? {
        "message" => {
            let message = entry.message()?;
            let role = json_text(message, "role").unwrap_or("");
            // Transcript system messages carry the prompt and tool loadout (Pi >= 0.86): they
            // are provider input, not conversation, so they never render. pi stores summaries
            // as entries of their own, so a summary message never renders either.
            if role == "system" || role == "branchSummary" || role == "compactionSummary" {
                return None;
            }
            let mut message = normalize_session_tool_calls(&without_repeated_tool_details(
                &without_message_signatures(message),
            ));
            if (role == "user" && options.defer_uploads)
                || (role == "toolResult" && options.defer_tool_result_images)
            {
                message = defer_history_images(&message, options.session_id.as_deref(), &entry.id);
            }
            if role == "assistant" {
                if let Some(JsonValue::Text(text)) = json_field(&message, "content").cloned() {
                    message = with_content(
                        &message,
                        JsonValue::Array(vec![JsonValue::Object(vec![
                            ("type".to_string(), JsonValue::Text("text".to_string())),
                            ("text".to_string(), JsonValue::Text(text)),
                        ])]),
                    );
                }
            }
            if !options.defer_thinking || role != "assistant" {
                return Some(message);
            }
            let Some(JsonValue::Array(blocks)) = json_field(&message, "content") else {
                return Some(message);
            };
            let deferred: Vec<JsonValue> = blocks
                .iter()
                .map(|block| {
                    if json_text(block, "type") != Some("thinking") {
                        return block.clone();
                    }
                    let thinking = json_text(block, "thinking").unwrap_or("");
                    if thinking.trim().is_empty() {
                        return block.clone();
                    }
                    let preview = crate::lib::message_display::thinking_preview(thinking);
                    with_field(
                        &with_field(block, "thinking", JsonValue::Text(preview)),
                        "deferred",
                        JsonValue::Bool(true),
                    )
                })
                .collect();
            Some(with_content(&message, JsonValue::Array(deferred)))
        }
        "compaction" => {
            let mut fields: Vec<(String, JsonValue)> = vec![
                ("role".to_string(), JsonValue::Text("custom".to_string())),
                ("customType".to_string(), JsonValue::Text("compaction".to_string())),
                (
                    "content".to_string(),
                    JsonValue::Text(json_text(&entry.entry, "summary").unwrap_or("").to_string()),
                ),
                ("display".to_string(), JsonValue::Bool(true)),
            ];
            let mut details: Vec<(String, JsonValue)> = Vec::new();
            if let Some(tokens_before) = json_field(&entry.entry, "tokensBefore") {
                details.push(("tokensBefore".to_string(), tokens_before.clone()));
            }
            if let Some(first_kept) = json_field(&entry.entry, "firstKeptEntryId") {
                details.push(("firstKeptEntryId".to_string(), first_kept.clone()));
            }
            fields.push(("details".to_string(), JsonValue::Object(details)));
            push_timestamp(&mut fields, json_text(&entry.entry, "timestamp"));
            Some(JsonValue::Object(fields))
        }
        "branch_summary" => {
            let summary = json_text(&entry.entry, "summary").unwrap_or("");
            if summary.is_empty() {
                return None;
            }
            let mut fields: Vec<(String, JsonValue)> = vec![
                ("role".to_string(), JsonValue::Text("user".to_string())),
                (
                    "content".to_string(),
                    JsonValue::Text(format!(
                        "*The conversation briefly explored another branch and returned with this summary:*\n\n{}",
                        summary
                    )),
                ),
            ];
            push_timestamp(&mut fields, json_text(&entry.entry, "timestamp"));
            Some(JsonValue::Object(fields))
        }
        "custom_message" => {
            let mut fields: Vec<(String, JsonValue)> = vec![
                ("role".to_string(), JsonValue::Text("custom".to_string())),
                (
                    "customType".to_string(),
                    JsonValue::Text(json_text(&entry.entry, "customType").unwrap_or("").to_string()),
                ),
                (
                    "content".to_string(),
                    json_field(&entry.entry, "content").cloned().unwrap_or(JsonValue::Null),
                ),
                (
                    "display".to_string(),
                    JsonValue::Bool(matches!(json_field(&entry.entry, "display"), Some(JsonValue::Bool(true)))),
                ),
            ];
            if let Some(details) = json_field(&entry.entry, "details") {
                fields.push(("details".to_string(), details.clone()));
            }
            push_timestamp(&mut fields, json_text(&entry.entry, "timestamp"));
            Some(JsonValue::Object(fields))
        }
        _ => None,
    }
}

/// `timestamp: parseEntryTimestamp(entry.timestamp)` — left out when the entry has none, as
/// `undefined` would be.
fn push_timestamp(fields: &mut Vec<(String, JsonValue)>, timestamp: Option<&str>) {
    if let Some(timestamp) = timestamp {
        if let Some(parsed) = parse_entry_timestamp(timestamp) {
            fields.push(("timestamp".to_string(), JsonValue::Number(parsed)));
        }
    }
}

/// `turnAnchorShape()`: the fields of `entry_to_ui_message()`'s result that turn grouping
/// reads, without converting the entry's body.
pub fn turn_anchor_shape(entry: &SessionEntry) -> Option<JsonValue> {
    match entry.kind()? {
        "message" => {
            let message = entry.message()?;
            if json_text(message, "role") == Some("system") {
                return None;
            }
            Some(message.clone())
        }
        "compaction" => Some(JsonValue::Object(vec![
            ("role".to_string(), JsonValue::Text("custom".to_string())),
            ("customType".to_string(), JsonValue::Text("compaction".to_string())),
            ("display".to_string(), JsonValue::Bool(true)),
        ])),
        "branch_summary" => match json_field(&entry.entry, "summary") {
            Some(JsonValue::Text(summary)) if !summary.is_empty() => Some(JsonValue::Object(vec![(
                "role".to_string(),
                JsonValue::Text("user".to_string()),
            )])),
            _ => None,
        },
        "custom_message" => Some(JsonValue::Object(vec![
            ("role".to_string(), JsonValue::Text("custom".to_string())),
            (
                "customType".to_string(),
                JsonValue::Text(json_text(&entry.entry, "customType").unwrap_or("").to_string()),
            ),
            (
                "display".to_string(),
                JsonValue::Bool(matches!(json_field(&entry.entry, "display"), Some(JsonValue::Bool(true)))),
            ),
        ])),
        _ => None,
    }
}

/// `isHiddenCustomMessage()` for a turn anchor: pi's TUI renders a custom message only when
/// `display` is set; `display: false` is how an extension keeps a message for the model alone.
pub fn is_hidden_anchor(message: &JsonValue) -> bool {
    json_text(message, "role") == Some("custom")
        && !matches!(json_field(message, "display"), Some(JsonValue::Bool(true)))
}

/// `isBlankUserMessage()`: a user message with no text and no image, which pi's TUI draws
/// nothing for.
pub fn is_blank_user_anchor(message: &JsonValue) -> bool {
    if json_text(message, "role") != Some("user") {
        return false;
    }
    match json_field(message, "content") {
        Some(JsonValue::Text(text)) => text.trim().is_empty(),
        Some(JsonValue::Array(blocks)) => blocks.iter().all(|block| {
            json_text(block, "type") == Some("text")
                && json_text(block, "text").unwrap_or("").trim().is_empty()
        }),
        _ => false,
    }
}

/// `isEmptyReply()`: a reply that ended normally with nothing in it.
pub fn is_empty_reply_anchor(message: &JsonValue) -> bool {
    json_text(message, "role") == Some("assistant")
        && json_text(message, "stopReason") == Some("stop")
        && matches!(json_field(message, "content"), Some(JsonValue::Array(blocks)) if blocks.is_empty())
}

/// `isHiddenMessage()`: a message the chat renders nothing for, though it may open a turn.
pub fn is_hidden_anchor_message(message: &JsonValue) -> bool {
    is_hidden_anchor(message) || is_blank_user_anchor(message)
}

/// `getBlankExchanges()`: which of `messages` are a blank user message and the empty reply
/// right after it — a run that said nothing on either side. The chat leaves both out, so they
/// take no turn, no minimap row and no turn number. A blank message the model did answer
/// stays: it opens the answer's turn, hidden.
pub fn get_blank_exchanges(messages: &[JsonValue]) -> Vec<bool> {
    let mut blank = vec![false; messages.len()];
    for index in 1..messages.len() {
        if is_empty_reply_anchor(&messages[index]) && is_blank_user_anchor(&messages[index - 1]) {
            blank[index - 1] = true;
            blank[index] = true;
        }
    }
    blank
}

/// `isMessageGroupAnchor()`: the turn anchors that need no context — a user message, the
/// compaction summary, and a background subagent completion.
pub fn is_message_group_anchor(message: &JsonValue) -> bool {
    let role = json_text(message, "role").unwrap_or("");
    if role == "user" {
        return true;
    }
    if role != "custom" || is_hidden_anchor(message) {
        return false;
    }
    matches!(
        json_text(message, "customType"),
        Some("compaction") | Some("pi-web:subagent-notification") | Some("subagent-notification")
    )
}

/// A reply its run ended on: a later reply came from a new run.
fn ends_run(message: &JsonValue) -> bool {
    json_text(message, "role") == Some("assistant")
        && matches!(json_text(message, "stopReason"), Some("stop") | Some("aborted"))
}

fn is_conversation_message(message: &JsonValue) -> bool {
    matches!(
        json_text(message, "role"),
        Some("user") | Some("assistant") | Some("toolResult")
    )
}

/// `getTurnAnchors()`: which of `messages` start a displayed turn — `is_message_group_anchor()`'s,
/// plus an extension message that started a run after the previous one had ended
/// (`sendMessage(…, { triggerTurn: true })` while idle, or a follow-up).
///
/// pi records no trigger flag, so the order tells it: a stretch of other messages (custom
/// messages, `!` commands) after a reply that ended its run (stop, or Stop) and before the
/// next reply. A reply cut at the output limit is continued in the same run, and so is one an
/// error ended, so their stretches stay inside the turn. The stretch's last shown custom
/// message is the anchor; without one its last custom message, which shows nothing
/// (`display: false`), so the turn starts at its process details or answer. A `!` command after
/// the last shown message stays above the anchor, which is then the hidden message after it.
/// A stretch holding an anchor of its own is left as it is.
///
/// `open_tail`: a run is under way, so a stretch at the end opens the turn it answers.
/// `count_turns_before()` counts turns with the same function.
pub fn get_turn_anchors(messages: &[JsonValue], open_tail: bool) -> Vec<bool> {
    let mut anchors: Vec<bool> = messages.iter().map(is_message_group_anchor).collect();
    let mut start = 0usize;
    while start < messages.len() {
        if is_conversation_message(&messages[start]) {
            start += 1;
            continue;
        }
        let mut end = start + 1;
        while end < messages.len() && !is_conversation_message(&messages[end]) {
            end += 1;
        }
        let answered = match messages.get(end) {
            Some(next) => json_text(next, "role") == Some("assistant"),
            None => open_tail,
        };
        let previous_ended_run = start > 0 && ends_run(&messages[start - 1]);
        if answered && previous_ended_run && !anchors[start..end].iter().any(|anchor| *anchor) {
            let mut anchor: Option<usize> = None;
            let mut index = end;
            while index > start {
                index -= 1;
                if json_text(&messages[index], "role") != Some("custom") {
                    // A `!` command: a hidden message below it opens the turn, so its card
                    // stays shown.
                    if anchor.is_some() {
                        break;
                    }
                    continue;
                }
                anchor = Some(index);
                if !is_hidden_anchor(&messages[index]) {
                    break;
                }
            }
            if let Some(index) = anchor {
                anchors[index] = true;
            }
        }
        start = end;
    }
    anchors
}

/// `hasTurnRef()`: whether the chat gives the message a scroll ref, which the minimap reads in
/// the same order — assistant replies and the anchors that show.
pub fn has_turn_ref(message: &JsonValue, is_anchor: bool) -> bool {
    json_text(message, "role") == Some("assistant") || (is_anchor && !is_hidden_anchor_message(message))
}

/// `countTurnsBefore()`: turns on the branch above a page (`page[0]` is its oldest entry) — the
/// anchors the chat would group by, from `get_turn_anchors()` over the branch down to the page's
/// end. An anchor at the page's start that only the reply above it makes one (an extension's
/// message that opened a run) counts too: the chat has no reply above its first message, so it
/// shows that turn as the page's leading segment.
pub fn count_turns_before(entries: &[SessionEntry], page: &[SessionEntry]) -> usize {
    let find = |id: &str| entries.iter().find(|entry| entry.id == id);
    let mut above: Vec<JsonValue> = Vec::new();
    let mut current = page
        .first()
        .and_then(|entry| entry.parent_id.as_deref())
        .and_then(find);
    while let Some(entry) = current {
        if let Some(shape) = turn_anchor_shape(entry) {
            above.push(shape);
        }
        current = entry.parent_id.as_deref().and_then(find);
    }
    above.reverse();
    let shown: Vec<JsonValue> = page.iter().filter_map(turn_anchor_shape).collect();
    // Left out as build_session_context() leaves them out of the pages.
    let mut all = above.clone();
    all.extend(shown.iter().cloned());
    let blank = get_blank_exchanges(&all);
    let above_shown: Vec<JsonValue> = above
        .iter()
        .enumerate()
        .filter(|(index, _)| !blank[*index])
        .map(|(_, shape)| shape.clone())
        .collect();
    let page_shown: Vec<JsonValue> = shown
        .iter()
        .enumerate()
        .filter(|(index, _)| !blank[above.len() + index])
        .map(|(_, shape)| shape.clone())
        .collect();
    let mut branch: Vec<JsonValue> = above_shown.clone();
    branch.extend(page_shown.iter().cloned());
    let on_branch = get_turn_anchors(&branch, false);
    let on_page = get_turn_anchors(&page_shown, false);
    let mut turns = 0usize;
    for index in 0..on_branch.len() {
        if on_branch[index] && (index < above_shown.len() || !on_page[index - above_shown.len()]) {
            turns += 1;
        }
    }
    turns
}

/// `buildSessionContext()`: one page of the chat, with the ids of the entries it came from
/// (kept beside the messages so fork and navigation targets stay aligned), and the branch's
/// settings.
pub fn build_session_context(
    entries: &[SessionEntry],
    leaf_id: Option<Option<&str>>,
    options: &BuildSessionContextOptions,
) -> SessionContext {
    // History pages retain the original branch order, including compacted messages.
    let sliced = if matches!(leaf_id, Some(None)) {
        Vec::new()
    } else {
        let leaf = match leaf_id {
            Some(Some(id)) => Some(id),
            _ => None,
        };
        let tail = match options.tail {
            Some(tail) if tail > 0 => tail,
            _ => entries.len(),
        };
        slice_active_branch(entries, leaf, tail, options.exclude_leaf)
    };
    let has_more = options.tail.is_some_and(|tail| tail > 0)
        && sliced.first().is_some_and(|entry| entry.parent_id.is_some());
    let turns_before = if has_more {
        count_turns_before(entries, &sliced)
    } else {
        0
    };
    // Messages and their ids are converted together.
    let mut converted: Vec<(JsonValue, String)> = Vec::new();
    for entry in &sliced {
        if let Some(message) = entry_to_ui_message(entry, options) {
            converted.push((message, entry.id.clone()));
        }
    }
    let shapes: Vec<JsonValue> = converted.iter().map(|(message, _)| message.clone()).collect();
    let blank = get_blank_exchanges(&shapes);
    let shown: Vec<(JsonValue, String)> = converted
        .into_iter()
        .enumerate()
        .filter(|(index, _)| !blank[*index])
        .map(|(_, pair)| pair)
        .collect();
    let settings = get_session_settings(entries, leaf_id);
    SessionContext {
        messages: shown.iter().map(|(message, _)| message.clone()).collect(),
        entry_ids: shown.iter().map(|(_, id)| id.clone()).collect(),
        oldest_entry_id: sliced.first().map(|entry| entry.id.clone()),
        has_more,
        turns_before,
        thinking_level: settings.thinking_level,
        model: settings.model,
    }
}

/// `readEntryId()`: an entry line's id, or none — a `session` header line, a torn line and a
/// line without an id all read as none.
pub fn read_entry_id(line: &str, parse: &dyn Fn(&str) -> Option<JsonValue>) -> Option<String> {
    let entry = crate::lib::session_list_scanner::parse_line(line, parse)?;
    if json_text(&entry, "type") == Some("session") {
        return None;
    }
    json_text(&entry, "id")
        .filter(|id| !id.is_empty())
        .map(|id| id.to_string())
}

/// `readLatestSessionEntryId()` over the tail's lines: the newest entry id recorded on disk.
/// Walked backwards so a torn trailing line falls back to the previous entry.
pub fn read_latest_session_entry_id(
    lines: &[String],
    parse: &dyn Fn(&str) -> Option<JsonValue>,
) -> Option<String> {
    for line in lines.iter().rev() {
        if let Some(entry_id) = read_entry_id(line, parse) {
            return Some(entry_id);
        }
    }
    None
}

// TODO(untranslated): the file system — `readBoundedLines()`/`readBoundedTailLines()`,
// `openSessionManager()` and the `SM_CACHE`/path caches, `readSessionHeader()`,
// `getSessionEntries()`, `scanSessionEntry()` (the 1 MB window), `listSessionSummaries()` /
// `listAllSessions()`, `findSessionPathById()`, `resolveSessionPath()`/`cacheSessionPath()`,
// and `attachSessionProjectInfo()` (`resolveProject()`, which needs the git/worktree layer).

#[cfg(test)]
mod tests {
    use super::*;

    fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn text(value: &str) -> JsonValue {
        JsonValue::Text(value.to_string())
    }

    fn entry(id: &str, parent: Option<&str>, pairs: Vec<(&str, JsonValue)>) -> SessionEntry {
        let mut fields = pairs;
        fields.push(("id", text(id)));
        if let Some(parent) = parent {
            fields.push(("parentId", text(parent)));
        }
        SessionEntry::from_json(&object(fields)).unwrap()
    }

    /// A one-level JSON object of string fields, enough for the entry lines below.
    fn parse_fields(line: &str) -> Option<JsonValue> {
        let trimmed = line.trim();
        let body = trimmed.strip_prefix('{')?.strip_suffix('}')?;
        let mut fields: Vec<(String, JsonValue)> = Vec::new();
        for part in body.split(',') {
            let (key, value) = part.split_once(':')?;
            let value = value.trim().trim_matches('"');
            if value.is_empty() {
                return None;
            }
            fields.push((key.trim().trim_matches('"').to_string(), text(value)));
        }
        Some(JsonValue::Object(fields))
    }

    fn user_message(id: &str, parent: Option<&str>) -> SessionEntry {
        entry(
            id,
            parent,
            vec![
                ("type", text("message")),
                ("message", object(vec![("role", text("user"))])),
            ],
        )
    }

    fn session(id: &str, modified: &str) -> SessionInfo {
        SessionInfo {
            id: id.to_string(),
            modified: modified.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn a_row_title_is_cut_to_five_hundred_code_units() {
        let short = "a short prompt";
        assert_eq!(catalog_first_message(short), short);
        // A long text is cut, and a cut never splits a surrogate pair.
        let long = "x".repeat(600);
        assert_eq!(catalog_first_message(&long).len(), 500);
        let units = |text: &str| catalog_first_message(text).chars().map(char::len_utf16).sum::<usize>();
        let astral = format!("{}{}", "x".repeat(499), "😀");
        // The emoji is two code units: it would cross the limit, so it is left out.
        assert_eq!(units(&astral), 499);
        let fitting = format!("{}{}", "x".repeat(498), "😀");
        assert_eq!(units(&fitting), 500);
    }

    #[test]
    fn a_scan_replaces_the_rows_it_reads() {
        let persisted = vec![session("a", "2026-01-02"), session("b", "2026-01-01")];
        let supplemental = vec![session("a", "2026-01-03"), session("c", "2026-01-04")];
        let merged = merge_session_lists(persisted, supplemental);
        assert_eq!(
            merged.iter().map(|session| session.id.clone()).collect::<Vec<_>>(),
            vec!["c".to_string(), "a".to_string(), "b".to_string()]
        );
        // The disk scan's row is the one that stays for "a".
        assert_eq!(merged[1].modified, "2026-01-02");
    }

    #[test]
    fn an_entry_needs_an_id() {
        let parsed = SessionEntry::from_json(&object(vec![("id", text("e1")), ("type", text("message"))]))
            .unwrap();
        assert_eq!(parsed.id, "e1");
        assert_eq!(parsed.parent_id, None);
        assert_eq!(parsed.kind(), Some("message"));
        assert_eq!(
            SessionEntry::from_json(&object(vec![("type", text("message"))])),
            None
        );
    }

    #[test]
    fn only_visible_messages_use_up_a_window_slot() {
        assert!(counts_toward_tail(&user_message("a", None)));
        assert!(counts_toward_tail(&entry("c", None, vec![("type", text("compaction"))])));
        // Tool results, hidden custom messages and metadata do not.
        let tool_result = entry(
            "t",
            None,
            vec![
                ("type", text("message")),
                ("message", object(vec![("role", text("toolResult"))])),
            ],
        );
        assert!(!counts_toward_tail(&tool_result));
        assert!(!counts_toward_tail(&entry("m", None, vec![("type", text("model_change"))])));
        assert_eq!(raw_window_cap(10), 200);
        assert_eq!(raw_window_cap(50), 300);
        assert_eq!(raw_window_cap(100), 600);
    }

    #[test]
    fn the_branch_walks_back_from_its_leaf() {
        let entries = vec![
            user_message("a", None),
            user_message("b", Some("a")),
            user_message("c", Some("b")),
            // A branch that was abandoned: not on b's chain.
            user_message("other", Some("a")),
        ];
        let branch = slice_active_branch(&entries, Some("b"), 10, false);
        assert_eq!(
            branch.iter().map(|entry| entry.id.clone()).collect::<Vec<_>>(),
            vec!["a".to_string(), "b".to_string()]
        );
        // No leaf: the newest entry.
        let branch = slice_active_branch(&entries, None, 10, false);
        assert_eq!(
            branch.iter().map(|entry| entry.id.clone()).collect::<Vec<_>>(),
            vec!["a".to_string(), "other".to_string()]
        );
        // The tail keeps the newest ones.
        let branch = slice_active_branch(&entries, Some("c"), 2, false);
        assert_eq!(
            branch.iter().map(|entry| entry.id.clone()).collect::<Vec<_>>(),
            vec!["b".to_string(), "c".to_string()]
        );
        // Pagination starts at the loaded leaf's parent.
        let branch = slice_active_branch(&entries, Some("c"), 10, true);
        assert_eq!(
            branch.iter().map(|entry| entry.id.clone()).collect::<Vec<_>>(),
            vec!["a".to_string(), "b".to_string()]
        );
        // A tail of 0 keeps everything; an unknown leaf has nothing.
        assert_eq!(slice_active_branch(&entries, Some("c"), 0, false).len(), 4);
        assert!(slice_active_branch(&entries, Some("nope"), 10, false).is_empty());
        // The raw ceiling keeps a page of tool traffic from ballooning.
        let mut many: Vec<SessionEntry> = Vec::new();
        let mut parent: Option<String> = None;
        for index in 0..300 {
            let id = format!("t{}", index);
            many.push(entry(
                &id,
                parent.as_deref(),
                vec![
                    ("type", text("message")),
                    ("message", object(vec![("role", text("toolResult"))])),
                ],
            ));
            parent = Some(id);
        }
        assert_eq!(slice_active_branch(&many, None, 10, false).len(), 200);
    }

    #[test]
    fn the_settings_are_the_last_change_and_the_last_model() {
        let entries = vec![
            entry(
                "a",
                None,
                vec![
                    ("type", text("model_change")),
                    ("provider", text("anthropic")),
                    ("modelId", text("sonnet")),
                ],
            ),
            entry(
                "b",
                Some("a"),
                vec![
                    ("type", text("thinking_level_change")),
                    ("thinkingLevel", text("high")),
                ],
            ),
            entry(
                "c",
                Some("b"),
                vec![
                    ("type", text("message")),
                    (
                        "message",
                        object(vec![
                            ("role", text("assistant")),
                            ("provider", text("openai")),
                            ("model", text("gpt")),
                        ]),
                    ),
                ],
            ),
        ];
        let settings = get_session_settings(&entries, None);
        assert_eq!(settings.thinking_level, "high");
        // The explicit model change beats the reply's own model.
        assert_eq!(
            settings.model,
            Some(ContextModel {
                provider: "anthropic".to_string(),
                model_id: "sonnet".to_string()
            })
        );
        assert_eq!(
            get_latest_model_change(&entries),
            Some(ContextModel {
                provider: "anthropic".to_string(),
                model_id: "sonnet".to_string()
            })
        );
        // Without a change, the reply's model stands.
        let reply_only = vec![entries[2].clone()];
        let settings = get_session_settings(&reply_only, None);
        assert_eq!(settings.thinking_level, "off");
        assert_eq!(
            settings.model,
            Some(ContextModel {
                provider: "openai".to_string(),
                model_id: "gpt".to_string()
            })
        );
        // An explicit null leaf is no branch at all.
        let settings = get_session_settings(&entries, Some(None));
        assert_eq!(settings.thinking_level, "off");
        assert_eq!(settings.model, None);
        // A named leaf stops the walk there, keeping what that branch carried.
        let settings = get_session_settings(&entries, Some(Some("b")));
        assert_eq!(settings.thinking_level, "high");
        assert_eq!(
            settings.model,
            Some(ContextModel {
                provider: "anthropic".to_string(),
                model_id: "sonnet".to_string()
            })
        );
        // A leaf before the change has nothing yet.
        let settings = get_session_settings(&entries, Some(Some("a")));
        assert_eq!(settings.thinking_level, "off");
    }

    #[test]
    fn an_image_block_reports_its_size_and_type() {
        let inline = object(vec![
            ("type", text("image")),
            ("data", text("AAAA")),
            ("mimeType", text("image/png")),
        ]);
        assert_eq!(
            base64_image_info(&inline),
            Some(Base64ImageInfo {
                bytes: 3,
                mime: Some("image/png".to_string())
            })
        );
        let sourced = object(vec![
            ("type", text("image")),
            (
                "source",
                object(vec![
                    ("type", text("base64")),
                    ("data", text("AAAA")),
                    ("media_type", text("image/jpeg")),
                ]),
            ),
        ]);
        assert_eq!(
            base64_image_info(&sourced),
            Some(Base64ImageInfo {
                bytes: 3,
                mime: Some("image/jpeg".to_string())
            })
        );
        // Not an image, or no data.
        assert_eq!(base64_image_info(&object(vec![("type", text("text"))])), None);
        assert_eq!(
            base64_image_info(&object(vec![("type", text("image"))])),
            None
        );
    }

    #[test]
    fn a_historical_image_becomes_a_url() {
        let image = object(vec![
            ("type", text("image")),
            ("data", text("AAAA")),
            ("mimeType", text("image/png")),
        ]);
        let message = object(vec![
            ("role", text("toolResult")),
            ("content", JsonValue::Array(vec![text("before"), image])),
        ]);
        let deferred = defer_history_images(&message, Some("s1"), "e1");
        let content = match json_field(&deferred, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            _ => panic!("expected content blocks"),
        };
        assert_eq!(content[0], text("before"));
        let source = json_field(&content[1], "source").unwrap();
        assert_eq!(
            json_text(source, "url"),
            Some("/api/sessions/s1/entries/e1/tool-result-image?blockIndex=1")
        );
        assert_eq!(json_text(source, "media_type"), Some("image/png"));
        // A user upload also carries its size.
        let upload = object(vec![
            ("role", text("user")),
            (
                "content",
                JsonValue::Array(vec![object(vec![
                    ("type", text("image")),
                    ("data", text("AAAA")),
                    ("mimeType", text("image/png")),
                ])]),
            ),
        ]);
        let deferred = defer_history_images(&upload, Some("s1"), "e1");
        let content = match json_field(&deferred, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            _ => panic!("expected content blocks"),
        };
        let source = json_field(&content[0], "source").unwrap();
        assert_eq!(
            json_text(source, "url"),
            Some("/api/sessions/s1/entries/e1/user-image?blockIndex=0")
        );
        assert_eq!(json_field(source, "uploadBytes"), Some(&JsonValue::Number(3.0)));
    }

    #[test]
    fn an_unservable_tool_image_is_noted_once() {
        // No session id: the tool result's image is dropped and counted.
        let message = object(vec![
            ("role", text("toolResult")),
            (
                "content",
                JsonValue::Array(vec![
                    object(vec![
                        ("type", text("image")),
                        ("data", text("AAAA")),
                        ("mimeType", text("image/png")),
                    ]),
                    object(vec![
                        ("type", text("image")),
                        ("data", text("BBBBBB")),
                        ("mimeType", text("image/jpeg")),
                    ]),
                ]),
            ),
        ]);
        let deferred = defer_history_images(&message, None, "e1");
        let content = match json_field(&deferred, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            _ => panic!("expected content blocks"),
        };
        assert_eq!(content.len(), 1);
        assert_eq!(
            json_text(&content[0], "text"),
            Some("[2 tool result images omitted from initial history payload: image/png, image/jpeg, ~7 bytes]")
        );
        // One image: the singular note.
        let single = object(vec![
            ("role", text("toolResult")),
            (
                "content",
                JsonValue::Array(vec![object(vec![
                    ("type", text("image")),
                    ("data", text("AAAA")),
                    ("mimeType", text("image/png")),
                ])]),
            ),
        ]);
        let deferred = defer_history_images(&single, None, "e1");
        let content = match json_field(&deferred, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            _ => panic!("expected content blocks"),
        };
        assert_eq!(
            json_text(&content[0], "text"),
            Some("[1 tool result image omitted from initial history payload: image/png, ~3 bytes]")
        );
        // An assistant message is never touched, nor a string content.
        let assistant = object(vec![("role", text("assistant"))]);
        assert_eq!(defer_history_images(&assistant, None, "e1"), assistant);
        let stringy = object(vec![("role", text("user")), ("content", text("hi"))]);
        assert_eq!(defer_history_images(&stringy, None, "e1"), stringy);
        // A user image is kept as it is when it cannot be served.
        let user = object(vec![
            ("role", text("user")),
            (
                "content",
                JsonValue::Array(vec![object(vec![
                    ("type", text("image")),
                    ("data", text("AAAA")),
                    ("mimeType", text("image/tiff")),
                ])]),
            ),
        ]);
        let deferred = defer_history_images(&user, Some("s1"), "e1");
        let content = match json_field(&deferred, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            _ => panic!("expected content blocks"),
        };
        assert_eq!(json_text(&content[0], "type"), Some("image"));
        assert!(json_field(&content[0], "source").is_none());
    }

    #[test]
    fn the_cache_is_bounded_by_count_and_bytes() {
        let entry = |bytes: u64| SmCacheEntry {
            fingerprint: session_file_fingerprint(bytes, 1_000.0),
            bytes,
        };
        assert_eq!(session_file_fingerprint(10, 1_000.0), "10:1000");
        let limits = SmCacheLimits {
            max_entries: 2,
            max_total_bytes: 100,
            max_file_bytes: 50,
        };
        // Three entries: the oldest goes.
        let kept = evict_sm_cache(
            vec![
                ("a".to_string(), entry(10)),
                ("b".to_string(), entry(10)),
                ("c".to_string(), entry(10)),
            ],
            limits,
        );
        assert_eq!(
            kept.iter().map(|(key, _)| key.clone()).collect::<Vec<_>>(),
            vec!["b".to_string(), "c".to_string()]
        );
        // Over the byte cap: the oldest goes until it holds.
        let kept = evict_sm_cache(
            vec![
                ("a".to_string(), entry(60)),
                ("b".to_string(), entry(60)),
            ],
            limits,
        );
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].0, "b");
        // The production limits are the source's.
        assert_eq!(SM_CACHE_LIMITS.max_entries, 12);
        assert_eq!(SM_CACHE_LIMITS.max_total_bytes, 256 * 1024 * 1024);
        assert_eq!(SM_CACHE_LIMITS.max_file_bytes, 64 * 1024 * 1024);
    }

    #[test]
    fn only_paths_inside_the_sessions_directory_are_read() {
        assert_eq!(
            resolve_path_within_default_sessions("/agent/sessions/p/a.jsonl", "/agent/sessions"),
            Some("/agent/sessions/p/a.jsonl".to_string())
        );
        assert_eq!(
            resolve_path_within_default_sessions("/agent/sessions/p/../q/a.jsonl", "/agent/sessions/"),
            Some("/agent/sessions/q/a.jsonl".to_string())
        );
        // The directory itself, or anything outside it.
        assert_eq!(
            resolve_path_within_default_sessions("/agent/sessions", "/agent/sessions"),
            None
        );
        assert_eq!(
            resolve_path_within_default_sessions("/agent/sessions/../other/a.jsonl", "/agent/sessions"),
            None
        );
        assert_eq!(
            resolve_path_within_default_sessions("/etc/passwd", "/agent/sessions"),
            None
        );
        assert_eq!(resolve_path("/a//b/./c/"), "/a/b/c");
        assert_eq!(resolve_path("/"), "/");
    }


    fn assistant_message(stop_reason: Option<&str>, content: Vec<JsonValue>) -> JsonValue {
        let mut fields = vec![
            ("role", text("assistant")),
            ("content", JsonValue::Array(content)),
        ];
        if let Some(stop_reason) = stop_reason {
            fields.push(("stopReason", text(stop_reason)));
        }
        object(fields)
    }

    fn message_entry(id: &str, parent: Option<&str>, message: JsonValue) -> SessionEntry {
        entry(id, parent, vec![("type", text("message")), ("message", message)])
    }

    #[test]
    fn a_message_entry_becomes_a_chat_message() {
        let user = message_entry(
            "u",
            None,
            object(vec![("role", text("user")), ("content", text("hi"))]),
        );
        let message = entry_to_ui_message(&user, &BuildSessionContextOptions::default()).unwrap();
        assert_eq!(json_text(&message, "role"), Some("user"));
        // Transcript system messages and summaries never render.
        for role in ["system", "branchSummary", "compactionSummary"] {
            let skipped = message_entry("s", None, object(vec![("role", text(role))]));
            assert_eq!(entry_to_ui_message(&skipped, &BuildSessionContextOptions::default()), None);
        }
        // Metadata is not a chat message.
        let model_change = entry("m", None, vec![("type", text("model_change"))]);
        assert_eq!(entry_to_ui_message(&model_change, &BuildSessionContextOptions::default()), None);
    }

    #[test]
    fn provider_signatures_and_repeated_details_are_dropped() {
        let reply = message_entry(
            "a",
            None,
            object(vec![
                ("role", text("assistant")),
                (
                    "content",
                    JsonValue::Array(vec![object(vec![
                        ("type", text("thinking")),
                        ("thinking", text("hmm")),
                        ("thinkingSignature", text("sig")),
                    ])]),
                ),
            ]),
        );
        let message = entry_to_ui_message(&reply, &BuildSessionContextOptions::default()).unwrap();
        let content = match json_field(&message, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            _ => panic!("expected content blocks"),
        };
        assert!(json_field(&content[0], "thinkingSignature").is_none());
        assert_eq!(json_text(&content[0], "thinking"), Some("hmm"));

        // A tool result's details lose the cut output its text already carries.
        let kept = "line1\nline2";
        let result = message_entry(
            "t",
            None,
            object(vec![
                ("role", text("toolResult")),
                ("toolName", text("bash")),
                (
                    "content",
                    JsonValue::Array(vec![object(vec![
                        ("type", text("text")),
                        ("text", text(kept)),
                    ])]),
                ),
                (
                    "details",
                    object(vec![
                        ("exitCode", JsonValue::Number(0.0)),
                        (
                            "truncation",
                            object(vec![
                                ("content", text(kept)),
                                ("lines", JsonValue::Number(2.0)),
                            ]),
                        ),
                    ]),
                ),
            ]),
        );
        let message = entry_to_ui_message(&result, &BuildSessionContextOptions::default()).unwrap();
        let details = json_field(&message, "details").unwrap();
        let truncation = json_field(details, "truncation").unwrap();
        assert!(json_field(truncation, "content").is_none());
        assert_eq!(json_field(truncation, "lines"), Some(&JsonValue::Number(2.0)));
        assert_eq!(json_field(details, "exitCode"), Some(&JsonValue::Number(0.0)));
    }

    #[test]
    fn thinking_is_deferred_to_its_first_line() {
        let reply = message_entry(
            "a",
            None,
            object(vec![
                ("role", text("assistant")),
                (
                    "content",
                    JsonValue::Array(vec![
                        object(vec![
                            ("type", text("thinking")),
                            ("thinking", text("first line\nsecond line")),
                        ]),
                        object(vec![("type", text("text")), ("text", text("answer"))]),
                    ]),
                ),
            ]),
        );
        let options = BuildSessionContextOptions {
            defer_thinking: true,
            ..Default::default()
        };
        let message = entry_to_ui_message(&reply, &options).unwrap();
        let content = match json_field(&message, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            _ => panic!("expected content blocks"),
        };
        assert_eq!(json_text(&content[0], "thinking"), Some("first line"));
        assert_eq!(json_field(&content[0], "deferred"), Some(&JsonValue::Bool(true)));
        // A text block is untouched.
        assert_eq!(json_field(&content[1], "deferred"), None);
        // Without the option the whole thinking stays.
        let message = entry_to_ui_message(&reply, &BuildSessionContextOptions::default()).unwrap();
        let content = match json_field(&message, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            _ => panic!("expected content blocks"),
        };
        assert_eq!(json_text(&content[0], "thinking"), Some("first line\nsecond line"));
    }

    #[test]
    fn a_legacy_string_reply_becomes_one_text_block() {
        let reply = message_entry(
            "a",
            None,
            object(vec![("role", text("assistant")), ("content", text("old"))]),
        );
        let message = entry_to_ui_message(&reply, &BuildSessionContextOptions::default()).unwrap();
        let content = match json_field(&message, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            _ => panic!("expected content blocks"),
        };
        assert_eq!(json_text(&content[0], "type"), Some("text"));
        assert_eq!(json_text(&content[0], "text"), Some("old"));
    }

    #[test]
    fn the_other_entry_types_become_their_messages() {
        let compaction = entry(
            "c",
            None,
            vec![
                ("type", text("compaction")),
                ("summary", text("so far")),
                ("tokensBefore", JsonValue::Number(1200.0)),
                ("firstKeptEntryId", text("e7")),
                ("timestamp", text("2026-01-01T00:00:00.000Z")),
            ],
        );
        let message = entry_to_ui_message(&compaction, &BuildSessionContextOptions::default()).unwrap();
        assert_eq!(json_text(&message, "role"), Some("custom"));
        assert_eq!(json_text(&message, "customType"), Some("compaction"));
        assert_eq!(json_text(&message, "content"), Some("so far"));
        assert_eq!(json_field(&message, "display"), Some(&JsonValue::Bool(true)));
        let details = json_field(&message, "details").unwrap();
        assert_eq!(json_field(details, "tokensBefore"), Some(&JsonValue::Number(1200.0)));
        assert_eq!(json_text(details, "firstKeptEntryId"), Some("e7"));
        assert_eq!(
            json_field(&message, "timestamp"),
            Some(&JsonValue::Number(1_767_225_600_000.0))
        );

        let branch_summary = entry(
            "b",
            None,
            vec![
                ("type", text("branch_summary")),
                ("summary", text("explored")),
            ],
        );
        let message = entry_to_ui_message(&branch_summary, &BuildSessionContextOptions::default()).unwrap();
        assert_eq!(json_text(&message, "role"), Some("user"));
        assert_eq!(
            json_text(&message, "content"),
            Some("*The conversation briefly explored another branch and returned with this summary:*\n\nexplored")
        );
        // No summary, no message.
        let empty = entry("b2", None, vec![("type", text("branch_summary"))]);
        assert_eq!(entry_to_ui_message(&empty, &BuildSessionContextOptions::default()), None);

        let custom = entry(
            "x",
            None,
            vec![
                ("type", text("custom_message")),
                ("customType", text("pi-web:note")),
                ("content", JsonValue::Array(vec![object(vec![("type", text("text")), ("text", text("note"))])])),
                ("display", JsonValue::Bool(false)),
                ("details", object(vec![("k", text("v"))])),
            ],
        );
        let message = entry_to_ui_message(&custom, &BuildSessionContextOptions::default()).unwrap();
        assert_eq!(json_text(&message, "role"), Some("custom"));
        assert_eq!(json_text(&message, "customType"), Some("pi-web:note"));
        assert_eq!(json_field(&message, "display"), Some(&JsonValue::Bool(false)));
        assert_eq!(json_field(&message, "details"), Some(&object(vec![("k", text("v"))])));
    }

    #[test]
    fn a_silent_exchange_leaves_the_page() {
        let silent_user = object(vec![("role", text("user")), ("content", text("  "))]);
        let silent_reply = assistant_message(Some("stop"), vec![]);
        let answered_user = object(vec![("role", text("user")), ("content", text("question"))]);
        let reply = assistant_message(Some("stop"), vec![object(vec![("type", text("text")), ("text", text("answer"))])]);
        let messages = vec![silent_user, silent_reply, answered_user, reply];
        assert_eq!(get_blank_exchanges(&messages), vec![true, true, false, false]);
        // A blank message the model answered stays: it opens the answer's turn, hidden.
        let blank_but_answered = vec![
            object(vec![("role", text("user")), ("content", text(""))]),
            assistant_message(Some("stop"), vec![object(vec![("type", text("text")), ("text", text("ok"))])]),
        ];
        assert_eq!(get_blank_exchanges(&blank_but_answered), vec![false, false]);
        assert!(is_blank_user_anchor(&object(vec![
            ("role", text("user")),
            ("content", JsonValue::Array(vec![object(vec![("type", text("text")), ("text", text(" "))])]))
        ])));
        assert!(!is_blank_user_anchor(&object(vec![
            ("role", text("user")),
            ("content", JsonValue::Array(vec![object(vec![("type", text("image"))])]))
        ])));
    }

    #[test]
    fn an_extension_message_after_a_finished_run_opens_a_turn() {
        let user = object(vec![("role", text("user")), ("content", text("q"))]);
        let reply = assistant_message(Some("stop"), vec![object(vec![("type", text("text")), ("text", text("a"))])]);
        let shown = object(vec![
            ("role", text("custom")),
            ("customType", text("extension")),
            ("display", JsonValue::Bool(true)),
        ]);
        let hidden = object(vec![
            ("role", text("custom")),
            ("customType", text("extension")),
            ("display", JsonValue::Bool(false)),
        ]);
        let next = assistant_message(Some("stop"), vec![object(vec![("type", text("text")), ("text", text("b"))])]);
        // A shown custom message after a finished run is the turn's anchor.
        let anchors = get_turn_anchors(&[user.clone(), reply.clone(), shown.clone(), next.clone()], false);
        assert_eq!(anchors, vec![true, false, true, false]);
        // Without a shown one, the hidden message after the `!` command anchors it.
        let command = object(vec![
            ("role", text("bashExecution")),
            ("command", text("ls")),
        ]);
        let anchors = get_turn_anchors(&[user.clone(), reply.clone(), command, hidden.clone(), next.clone()], false);
        assert_eq!(anchors, vec![true, false, false, true, false]);
        // An open tail answers the last stretch.
        let anchors = get_turn_anchors(&[user.clone(), reply.clone(), shown.clone()], true);
        assert_eq!(anchors, vec![true, false, true]);
        // Without it the stretch stays inside the turn.
        let anchors = get_turn_anchors(&[user.clone(), reply.clone(), shown.clone()], false);
        assert_eq!(anchors, vec![true, false, false]);
        // A reply that did not end its run keeps the stretch inside the turn.
        let cut = assistant_message(Some("length"), vec![]);
        let anchors = get_turn_anchors(&[user, cut, shown, next], false);
        assert_eq!(anchors, vec![true, false, false, false]);
    }

    #[test]
    fn only_shown_anchors_and_replies_take_a_scroll_ref() {
        let reply = assistant_message(Some("stop"), vec![]);
        assert!(has_turn_ref(&reply, false));
        let shown = object(vec![("role", text("custom")), ("display", JsonValue::Bool(true))]);
        assert!(has_turn_ref(&shown, true));
        // A hidden anchor renders nothing.
        assert!(!has_turn_ref(&shown, false));
        let hidden = object(vec![("role", text("custom")), ("display", JsonValue::Bool(false))]);
        assert!(!has_turn_ref(&hidden, true));
        assert!(is_hidden_anchor_message(&hidden));
        // The subagent notification anchors a turn.
        let notification = object(vec![
            ("role", text("custom")),
            ("customType", text("pi-web:subagent-notification")),
            ("display", JsonValue::Bool(true)),
        ]);
        assert!(is_message_group_anchor(&notification));
        assert!(!is_message_group_anchor(&object(vec![
            ("role", text("custom")),
            ("customType", text("pi-web:subagent-notification")),
            ("display", JsonValue::Bool(false)),
        ])));
    }

    #[test]
    fn a_page_counts_the_turns_above_it() {
        let entries = vec![
            message_entry("u1", None, object(vec![("role", text("user")), ("content", text("q1"))])),
            message_entry("a1", Some("u1"), assistant_message(Some("stop"), vec![])),
            message_entry("u2", Some("a1"), object(vec![("role", text("user")), ("content", text("q2"))])),
            message_entry("a2", Some("u2"), assistant_message(Some("stop"), vec![])),
            message_entry("u3", Some("a2"), object(vec![("role", text("user")), ("content", text("q3"))])),
        ];
        // A page from u2 on: u2 opens a turn of its own on the page, so only u1's is above.
        assert_eq!(count_turns_before(&entries, &entries[2..]), 1);
        // A page that starts mid-turn counts the turn it cut in two as well.
        assert_eq!(count_turns_before(&entries, &entries[3..]), 2);
        // The first page has none above.
        assert_eq!(count_turns_before(&entries, &entries), 0);
        // A blank exchange above takes no turn.
        let mut silent = entries.clone();
        silent.insert(0, message_entry("s1", None, object(vec![("role", text("user")), ("content", text(""))])));
        silent.insert(1, message_entry("s2", Some("s1"), assistant_message(Some("stop"), vec![])));
        assert_eq!(count_turns_before(&silent, &silent[2..]), 0);
    }

    #[test]
    fn a_page_carries_its_messages_ids_and_settings() {
        let entries = vec![
            entry(
                "m",
                None,
                vec![
                    ("type", text("model_change")),
                    ("provider", text("anthropic")),
                    ("modelId", text("sonnet")),
                ],
            ),
            message_entry("u1", Some("m"), object(vec![("role", text("user")), ("content", text("q1"))])),
            message_entry("a1", Some("u1"), assistant_message(Some("stop"), vec![])),
            message_entry("u2", Some("a1"), object(vec![("role", text("user")), ("content", text("q2"))])),
        ];
        let context = build_session_context(&entries, None, &BuildSessionContextOptions::default());
        assert_eq!(context.entry_ids, vec!["u1".to_string(), "a1".to_string(), "u2".to_string()]);
        assert_eq!(context.oldest_entry_id, Some("m".to_string()));
        assert!(!context.has_more);
        assert_eq!(context.turns_before, 0);
        assert_eq!(context.thinking_level, "off");
        assert_eq!(
            context.model,
            Some(ContextModel {
                provider: "anthropic".to_string(),
                model_id: "sonnet".to_string()
            })
        );

        // A tail keeps the newest entries and reports that older ones remain. The empty reply
        // holds its exchange together, so its question comes with it.
        let options = BuildSessionContextOptions {
            tail: Some(2),
            ..Default::default()
        };
        let context = build_session_context(&entries, None, &options);
        assert_eq!(
            context.entry_ids,
            vec!["u1".to_string(), "a1".to_string(), "u2".to_string()]
        );
        assert!(context.has_more);
        // The page's own first anchor is not a turn above it.
        assert_eq!(context.turns_before, 0);
        // A reply with text does not, so the tail cuts there.
        let mut answered = entries.clone();
        answered[2] = message_entry(
            "a1",
            Some("u1"),
            assistant_message(
                Some("stop"),
                vec![object(vec![("type", text("text")), ("text", text("a"))])],
            ),
        );
        let context = build_session_context(&answered, None, &options);
        assert_eq!(context.entry_ids, vec!["a1".to_string(), "u2".to_string()]);
        // Cut mid-turn: the turn above the page is counted.
        assert_eq!(context.turns_before, 1);
        // Pagination starts at the loaded leaf's parent.
        let options = BuildSessionContextOptions {
            tail: Some(2),
            exclude_leaf: true,
            ..Default::default()
        };
        let context = build_session_context(&entries, Some(Some("u2")), &options);
        assert_eq!(context.entry_ids, vec!["u1".to_string(), "a1".to_string()]);
        // An explicit null leaf is no page at all.
        let context = build_session_context(&entries, Some(None), &BuildSessionContextOptions::default());
        assert!(context.messages.is_empty());
        assert_eq!(context.oldest_entry_id, None);
        assert_eq!(context.thinking_level, "off");
    }

    #[test]
    fn the_newest_entry_id_comes_from_the_tail() {
        let parse = parse_fields;
        let lines = vec![
            "{\"type\":\"session\",\"id\":\"header\"}".to_string(),
            "{\"type\":\"message\",\"id\":\"e1\"}".to_string(),
            "{\"type\":\"message\",\"id\":\"e2\"}".to_string(),
            // A torn line falls back to the previous entry.
            "{\"type\":\"message\",\"id\":\"e3\"".to_string(),
        ];
        assert_eq!(read_latest_session_entry_id(&lines, &parse).as_deref(), Some("e2"));
        // The header alone names no entry, and so does an empty file.
        assert_eq!(
            read_latest_session_entry_id(&lines[..1], &parse),
            None
        );
        assert_eq!(read_latest_session_entry_id(&[], &parse), None);
        // An entry without an id names none.
        assert_eq!(
            read_entry_id("{\"type\":\"message\"}", &parse),
            None
        );
        assert_eq!(read_entry_id("{}", &parse), None);
    }

    #[test]
    fn the_limits_match_the_source() {
        assert_eq!(SESSION_HEADER_MAX_BYTES, 64 * 1024);
        assert_eq!(SESSION_RELATION_MAX_BYTES, 256 * 1024);
        assert_eq!(SESSION_RELATION_MAX_LINES, 2);
        assert_eq!(SESSION_RESULT_MAX_BYTES, 256 * 1024);
        assert_eq!(SESSION_TAIL_PROBE_MAX_BYTES, 64 * 1024);
        assert_eq!(SESSION_LIST_CACHE_TTL_MS, 30_000);
        assert_eq!(SESSION_ENTRY_SCAN_CHUNK_BYTES, 1024 * 1024);
        assert_eq!(CATALOG_FIRST_MESSAGE_MAX, 500);
        assert_eq!(MIN_RAW_WINDOW_ENTRIES, 200);
        assert_eq!(parse_entry_timestamp("2026-01-01T00:00:00.000Z"), Some(1_767_225_600_000.0));
        assert_eq!(parse_entry_timestamp("not a date"), None);
    }
}

#[cfg(test)]
mod session_reader_depth_tests {
    use super::*;

    fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn text(value: &str) -> JsonValue {
        JsonValue::Text(value.to_string())
    }

    #[test]
    fn a_tool_call_gets_the_display_shape_and_prefers_the_display_names() {
        let block = object(vec![
            ("type", text("toolCall")),
            ("id", text("old")),
            ("name", text("oldName")),
            ("arguments", object(vec![("x", JsonValue::Number(1.0))])),
            ("toolCallId", text("new")),
            ("toolName", text("newName")),
            ("input", object(vec![("y", JsonValue::Number(2.0))])),
            ("extra", text("dropped")),
        ]);
        let normalized = normalize_session_tool_call_block(&block).unwrap();
        assert_eq!(
            normalized,
            object(vec![
                ("type", text("toolCall")),
                ("toolCallId", text("new")),
                ("toolName", text("newName")),
                ("input", object(vec![("y", JsonValue::Number(2.0))])),
            ])
        );
        // The stored names fill in when the display ones are absent.
        let block = object(vec![
            ("type", text("toolCall")),
            ("id", text("i")),
            ("name", text("n")),
            ("arguments", object(Vec::new())),
        ]);
        let normalized = normalize_session_tool_call_block(&block).unwrap();
        assert_eq!(normalized, object(vec![
            ("type", text("toolCall")),
            ("toolCallId", text("i")),
            ("toolName", text("n")),
            ("input", object(Vec::new())),
        ]));
        // A non-object input falls back to an object input, else `{}`.
        let block = object(vec![
            ("type", text("toolCall")),
            ("input", JsonValue::Array(Vec::new())),
            ("arguments", JsonValue::Number(1.0)),
        ]);
        assert_eq!(
            normalize_session_tool_call_block(&block).unwrap(),
            object(vec![
                ("type", text("toolCall")),
                ("toolCallId", text("")),
                ("toolName", text("")),
                ("input", object(Vec::new())),
            ])
        );
        assert!(normalize_session_tool_call_block(&object(vec![("type", text("text"))])).is_none());
        assert!(normalize_session_tool_call_block(&JsonValue::Null).is_none());
    }

    #[test]
    fn only_an_assistant_content_array_is_normalized() {
        let user = object(vec![
            ("role", text("user")),
            (
                "content",
                JsonValue::Array(vec![object(vec![
                    ("type", text("toolCall")),
                    ("toolCallId", text("keep")),
                ])]),
            ),
        ]);
        assert_eq!(normalize_session_tool_calls(&user), user);
        let assistant_string = object(vec![("role", text("assistant")), ("content", text("legacy"))]);
        assert_eq!(normalize_session_tool_calls(&assistant_string), assistant_string);
        let assistant = object(vec![
            ("role", text("assistant")),
            (
                "content",
                JsonValue::Array(vec![
                    object(vec![("type", text("text")), ("text", text("hi"))]),
                    object(vec![
                        ("type", text("toolCall")),
                        ("id", text("i")),
                        ("name", text("n")),
                        ("arguments", object(Vec::new())),
                    ]),
                ]),
            ),
        ]);
        let normalized = normalize_session_tool_calls(&assistant);
        let blocks = match json_field(&normalized, "content") {
            Some(JsonValue::Array(blocks)) => blocks.clone(),
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(blocks[0], object(vec![("type", text("text")), ("text", text("hi"))]));
        assert_eq!(json_text(&blocks[1], "toolCallId"), Some("i"));
        assert_eq!(json_text(&blocks[1], "toolName"), Some("n"));
    }
}

/// `listAllSessions`' cache decision: fresh hit, stale hit (rebuild in the
/// background), join the in-flight scan, or start one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionListDecision {
    Fresh,
    Stale,
    JoinInFlight,
    Load,
}

/// The session-list cache: one scan's data, its generation and time, and the
/// generation of the scan in flight. Invalidation bumps the generation and
/// keeps the previous scan for `allowStale` callers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionListCache {
    pub generation: u64,
    pub data: Option<Vec<SessionInfo>>,
    pub cached_at: u64,
    pub cached_generation: u64,
    pub in_flight_generation: Option<u64>,
}

impl SessionListCache {
    /// `invalidateSessionListCache`: bump the generation; the previous scan
    /// is kept, no longer fresh but still complete.
    pub fn invalidate_session_list_cache(&mut self) {
        self.generation += 1;
    }

    /// `getSessionListVersion`: the generation (the membership check it may
    /// start is the caller's).
    pub fn get_session_list_version(&self) -> u64 {
        self.generation
    }

    /// `listAllSessions(options)` up to the load itself.
    pub fn decide(&mut self, force: bool, allow_stale: bool, now: u64) -> SessionListDecision {
        if force {
            self.invalidate_session_list_cache();
        }
        if self.data.is_some()
            && self.cached_generation == self.generation
            && now.saturating_sub(self.cached_at) < SESSION_LIST_CACHE_TTL_MS
        {
            return SessionListDecision::Fresh;
        }
        if allow_stale && self.data.is_some() {
            return SessionListDecision::Stale;
        }
        if self.in_flight_generation == Some(self.generation) {
            return SessionListDecision::JoinInFlight;
        }
        self.in_flight_generation = Some(self.generation);
        SessionListDecision::Load
    }

    /// A finished scan: stored only when no mutation invalidated it while it
    /// ran; otherwise the caller joins (or starts) a current-generation scan.
    /// Returns whether the data was cached.
    pub fn finish_load(&mut self, generation: u64, data: Vec<SessionInfo>, now: u64) -> bool {
        if self.in_flight_generation == Some(generation) {
            self.in_flight_generation = None;
        }
        if generation != self.generation {
            return false;
        }
        self.data = Some(data);
        self.cached_at = now;
        self.cached_generation = generation;
        true
    }
}

/// The two path caches, kept in step: session id → path and path key → id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionPathCaches {
    pub by_id: Vec<(String, String)>,
    pub by_path: Vec<(String, String)>,
}

fn session_path_key(path: &str) -> String {
    resolve_path(path)
}

impl SessionPathCaches {
    pub fn path_for(&self, session_id: &str) -> Option<&str> {
        self.by_id
            .iter()
            .find(|(id, _)| id == session_id)
            .map(|(_, path)| path.as_str())
    }

    pub fn id_for_path(&self, file_path: &str) -> Option<&str> {
        let key = session_path_key(file_path);
        self.by_path
            .iter()
            .find(|(held, _)| *held == key)
            .map(|(_, id)| id.as_str())
    }

    /// `cacheSessionPath`: both directions, dropping the stale halves of a
    /// moved session or a path taken over by another session.
    pub fn cache_session_path(&mut self, session_id: &str, file_path: &str) {
        let normalized = resolve_path(file_path);
        let path_key = session_path_key(&normalized);
        let previous_path = self.path_for(session_id).map(|path| path.to_string());
        let previous_id = self.id_for_path(&path_key).map(|id| id.to_string());
        if let Some(previous_path) = &previous_path {
            let previous_key = session_path_key(previous_path);
            if previous_key != path_key {
                self.by_path
                    .retain(|(key, id)| !(key == &previous_key && id == session_id));
            }
        }
        if let Some(previous_id) = &previous_id {
            if previous_id != session_id {
                let owner_path = self.path_for(previous_id).map(|path| path.to_string());
                if owner_path.as_deref().map(session_path_key).as_deref() == Some(path_key.as_str())
                {
                    self.by_id.retain(|(id, _)| id != previous_id);
                }
            }
        }
        self.by_id.retain(|(id, _)| id != session_id);
        self.by_id.push((session_id.to_string(), normalized));
        self.by_path.retain(|(key, _)| key != &path_key);
        self.by_path.push((path_key, session_id.to_string()));
    }

    /// `invalidateSessionPathCache`: both directions, the reverse only while
    /// it still names this session.
    pub fn invalidate_session_path_cache(&mut self, session_id: &str) {
        let file_path = self.path_for(session_id).map(|path| path.to_string());
        self.by_id.retain(|(id, _)| id != session_id);
        if let Some(file_path) = file_path {
            let path_key = session_path_key(&file_path);
            self.by_path
                .retain(|(key, id)| !(key == &path_key && id == session_id));
        }
    }
}

/// `openSessionManager`'s decision for one path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmOpenDecision {
    /// Mutable open: always fresh, cache untouched.
    FreshMutable,
    /// No stats: drop any entry, open fresh.
    FreshNoStats,
    /// Fingerprint unchanged: reuse (and LRU-touch) the cached manager.
    Cached,
    /// Open fresh and cache it.
    OpenAndCache,
    /// Too large to hold: drop any stale entry, serve fresh.
    FreshOversize,
}

/// The read-only SessionManager cache, entries oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SmCache {
    pub entries: Vec<(String, SmCacheEntry)>,
}

impl SmCache {
    /// `invalidateSessionManagerCache`: one path, or all of them.
    pub fn invalidate_session_manager_cache(&mut self, file_path: Option<&str>) {
        match file_path {
            None => self.entries.clear(),
            Some(file_path) => {
                let key = session_path_key(file_path);
                self.entries.retain(|(held, _)| held != &key);
            }
        }
    }

    /// `openSessionManager` up to the open itself; `stats` is
    /// `(fingerprint, bytes)`. Cache bookkeeping for the decision is done
    /// here except inserting a freshly opened manager (`insert`).
    pub fn decide_open(
        &mut self,
        file_path: &str,
        mutable: bool,
        stats: Option<(&str, u64)>,
        limits: SmCacheLimits,
    ) -> SmOpenDecision {
        if mutable {
            return SmOpenDecision::FreshMutable;
        }
        let key = session_path_key(file_path);
        let Some((fingerprint, bytes)) = stats else {
            self.entries.retain(|(held, _)| held != &key);
            return SmOpenDecision::FreshNoStats;
        };
        if let Some(position) = self
            .entries
            .iter()
            .position(|(held, entry)| held == &key && entry.fingerprint == fingerprint)
        {
            // LRU touch.
            let entry = self.entries.remove(position);
            self.entries.push(entry);
            return SmOpenDecision::Cached;
        }
        if bytes > limits.max_file_bytes as u64 {
            self.entries.retain(|(held, _)| held != &key);
            return SmOpenDecision::FreshOversize;
        }
        SmOpenDecision::OpenAndCache
    }

    /// Cache a freshly opened manager and evict to the budget.
    pub fn insert(&mut self, file_path: &str, fingerprint: &str, bytes: u64, limits: SmCacheLimits) {
        let key = session_path_key(file_path);
        self.entries.retain(|(held, _)| held != &key);
        self.entries.push((
            key,
            SmCacheEntry {
                fingerprint: fingerprint.to_string(),
                bytes,
            },
        ));
        self.entries = evict_sm_cache(std::mem::take(&mut self.entries), limits);
    }
}

/// `readSessionEntry`'s route: through the manager cache, or a line scan of
/// a file too large to cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionEntryRoute {
    /// Empty id: nothing to read.
    None,
    Manager,
    Scan,
}

pub fn read_session_entry_route(
    entry_id: &str,
    file_bytes: Option<u64>,
    header_version: Option<u64>,
    current_version: u64,
    limits: SmCacheLimits,
) -> SessionEntryRoute {
    if entry_id.is_empty() {
        return SessionEntryRoute::None;
    }
    match file_bytes {
        None => SessionEntryRoute::Manager,
        Some(bytes) if bytes <= limits.max_file_bytes as u64 => SessionEntryRoute::Manager,
        Some(_) => match header_version {
            // No header, or a legacy file the manager must migrate.
            None => SessionEntryRoute::Manager,
            Some(version) if version < current_version => SessionEntryRoute::Manager,
            Some(_) => SessionEntryRoute::Scan,
        },
    }
}

/// `matchSessionEntryLine`: only a line holding the id as a JSON string is
/// parsed; malformed lines are skipped; the header is not an entry.
pub fn match_session_entry_line(
    line: &str,
    entry_id: &str,
    parse: &dyn Fn(&str) -> Option<JsonValue>,
) -> Option<JsonValue> {
    let needle = format!("\"{}\"", entry_id.replace('\\', "\\\\").replace('"', "\\\""));
    if !line.contains(&needle) {
        return None;
    }
    let entry = parse(line)?;
    let JsonValue::Object(fields) = &entry else {
        return None;
    };
    let field = |name: &str| {
        fields.iter().find(|(key, _)| key == name).map(|(_, value)| value)
    };
    if field("type") == Some(&JsonValue::Text("session".to_string())) {
        return None;
    }
    if field("id") == Some(&JsonValue::Text(entry_id.to_string())) {
        Some(entry)
    } else {
        None
    }
}

#[cfg(test)]
mod session_reader_depth2_tests {
    use super::*;

    fn info(id: &str) -> SessionInfo {
        SessionInfo {
            id: id.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn list_cache_fresh_stale_and_generation_rules() {
        let mut cache = SessionListCache::default();
        assert_eq!(cache.decide(false, false, 0), SessionListDecision::Load);
        assert_eq!(cache.decide(false, false, 0), SessionListDecision::JoinInFlight);
        assert!(cache.finish_load(0, vec![info("a")], 1000));
        assert_eq!(cache.decide(false, false, 2000), SessionListDecision::Fresh);
        // Past the TTL it loads again; allowStale takes the old scan.
        assert_eq!(
            cache.decide(false, true, 1000 + SESSION_LIST_CACHE_TTL_MS),
            SessionListDecision::Stale
        );
        cache.invalidate_session_list_cache();
        assert_eq!(cache.get_session_list_version(), 1);
        assert_eq!(cache.decide(false, true, 2000), SessionListDecision::Stale);
        assert_eq!(cache.decide(false, false, 2000), SessionListDecision::Load);
        // A scan invalidated mid-flight is not cached.
        cache.invalidate_session_list_cache();
        assert!(!cache.finish_load(1, vec![info("b")], 3000));
        // Force invalidates first, so even a fresh cache reloads.
        let mut cache = SessionListCache::default();
        cache.decide(false, false, 0);
        cache.finish_load(0, vec![info("a")], 0);
        assert_eq!(cache.decide(true, false, 10), SessionListDecision::Load);
    }

    #[test]
    fn path_caches_stay_in_step_through_moves_and_takeovers() {
        let mut caches = SessionPathCaches::default();
        caches.cache_session_path("s1", "/sessions/a/s1.jsonl");
        caches.cache_session_path("s2", "/sessions/b/s2.jsonl");
        assert_eq!(caches.path_for("s1"), Some("/sessions/a/s1.jsonl"));
        assert_eq!(caches.id_for_path("/sessions/a/s1.jsonl"), Some("s1"));
        // s1 moves: the old reverse entry goes.
        caches.cache_session_path("s1", "/sessions/c/s1.jsonl");
        assert_eq!(caches.id_for_path("/sessions/a/s1.jsonl"), None);
        // s3 takes over s2's path: s2 loses its forward entry.
        caches.cache_session_path("s3", "/sessions/b/s2.jsonl");
        assert_eq!(caches.path_for("s2"), None);
        assert_eq!(caches.id_for_path("/sessions/b/s2.jsonl"), Some("s3"));
        caches.invalidate_session_path_cache("s1");
        assert_eq!(caches.path_for("s1"), None);
        assert_eq!(caches.id_for_path("/sessions/c/s1.jsonl"), None);
    }

    #[test]
    fn manager_cache_decisions_and_entry_routes() {
        let limits = SmCacheLimits {
            max_entries: 2,
            max_total_bytes: 1000,
            max_file_bytes: 100,
        };
        let mut cache = SmCache::default();
        assert_eq!(
            cache.decide_open("/s/a.jsonl", true, Some(("1:1", 10)), limits),
            SmOpenDecision::FreshMutable
        );
        assert_eq!(
            cache.decide_open("/s/a.jsonl", false, None, limits),
            SmOpenDecision::FreshNoStats
        );
        assert_eq!(
            cache.decide_open("/s/a.jsonl", false, Some(("1:1", 10)), limits),
            SmOpenDecision::OpenAndCache
        );
        cache.insert("/s/a.jsonl", "1:1", 10, limits);
        assert_eq!(
            cache.decide_open("/s/a.jsonl", false, Some(("1:1", 10)), limits),
            SmOpenDecision::Cached
        );
        assert_eq!(
            cache.decide_open("/s/big.jsonl", false, Some(("9:9", 101)), limits),
            SmOpenDecision::FreshOversize
        );
        cache.invalidate_session_manager_cache(Some("/s/a.jsonl"));
        assert!(cache.entries.is_empty());

        assert_eq!(read_session_entry_route("", Some(1), Some(3), 3, limits), SessionEntryRoute::None);
        assert_eq!(read_session_entry_route("e", None, None, 3, limits), SessionEntryRoute::Manager);
        assert_eq!(read_session_entry_route("e", Some(100), Some(3), 3, limits), SessionEntryRoute::Manager);
        assert_eq!(read_session_entry_route("e", Some(101), Some(2), 3, limits), SessionEntryRoute::Manager);
        assert_eq!(read_session_entry_route("e", Some(101), Some(3), 3, limits), SessionEntryRoute::Scan);
    }
}

/// `readSessionInfo`: scan one file, build the one-row list (project info
/// and modified-as-last-message match `listAllSessions`), answer its row.
pub fn read_session_info<T>(
    scanned: Option<T>,
    build_list: impl FnOnce(Vec<T>) -> Vec<SessionInfo>,
) -> Option<SessionInfo> {
    build_list(scanned.into_iter().collect()).into_iter().next()
}

/// `resolveSessionIdByPath`: reverse cache first, then the targeted header
/// read (caching the path), then the authoritative list scan's reverse
/// cache. No negative caching.
pub fn resolve_session_id_by_path(
    caches: &mut SessionPathCaches,
    file_path: &str,
    targeted: impl FnOnce(&str) -> Option<String>,
    list_scan: impl FnOnce(&mut SessionPathCaches),
) -> Option<String> {
    if let Some(id) = caches.id_for_path(file_path) {
        return Some(id.to_string());
    }
    if let Some(id) = targeted(file_path) {
        caches.cache_session_path(&id, file_path);
        return Some(id);
    }
    list_scan(caches);
    caches.id_for_path(file_path).map(|id| id.to_string())
}

#[cfg(test)]
mod session_reader_depth3_tests {
    use super::*;

    #[test]
    fn resolve_id_by_path_order() {
        let mut caches = SessionPathCaches::default();
        caches.cache_session_path("s1", "/s/a.jsonl");
        // Reverse cache wins without the targeted read.
        assert_eq!(
            resolve_session_id_by_path(&mut caches, "/s/a.jsonl", |_| panic!("no"), |_| panic!("no")),
            Some("s1".into())
        );
        // Targeted header read caches the path.
        assert_eq!(
            resolve_session_id_by_path(&mut caches, "/s/b.jsonl", |_| Some("s2".into()), |_| panic!("no")),
            Some("s2".into())
        );
        assert_eq!(caches.path_for("s2"), Some("/s/b.jsonl"));
        // Otherwise the list scan fills the reverse cache.
        assert_eq!(
            resolve_session_id_by_path(&mut caches, "/s/c.jsonl", |_| None, |c| c.cache_session_path("s3", "/s/c.jsonl")),
            Some("s3".into())
        );
        assert_eq!(read_session_info::<i32>(None, |rows| rows.into_iter().map(|_| SessionInfo::default()).collect()), None);
    }
}


/// `readBoundedLines`: at most `max_bytes` from the head, at most
/// `max_lines` lines; a torn final line (no newline, not EOF) is dropped.
pub fn read_bounded_lines_std(
    path: &str,
    max_bytes: usize,
    max_lines: usize,
) -> std::io::Result<Vec<String>> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut bytes = Vec::new();
    let mut reached_eof = false;
    while bytes.len() < max_bytes {
        let want = (max_bytes - bytes.len()).min(4096);
        let mut buffer = vec![0u8; want];
        let read = file.read(&mut buffer)?;
        if read == 0 {
            reached_eof = true;
            break;
        }
        buffer.truncate(read);
        bytes.extend(buffer);
        if bytes.iter().filter(|byte| **byte == b'\n').count() >= max_lines {
            break;
        }
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let mut lines: Vec<String> = text.split('\n').map(|line| line.to_string()).collect();
    if !reached_eof && lines.last().is_some_and(|line| !line.is_empty()) {
        lines.pop();
    }
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines.truncate(max_lines);
    Ok(lines)
}

/// `readBoundedTailLines`: the last `max_bytes`; a partial first line is
/// dropped unless the window starts right after a newline.
pub fn read_bounded_tail_lines_std(path: &str, max_bytes: u64) -> std::io::Result<Vec<String>> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path)?;
    let size = file.metadata()?.len();
    let start = size.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let mut lines: Vec<String> = text.split('\n').map(|line| line.to_string()).collect();
    if start > 0 {
        let mut previous = [0u8; 1];
        file.seek(SeekFrom::Start(start - 1))?;
        file.read_exact(&mut previous)?;
        if previous[0] != b'\n' && !lines.is_empty() {
            lines.remove(0);
        }
    }
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    Ok(lines)
}

#[cfg(test)]
mod session_reader_host_tests {
    use super::*;

    #[test]
    fn bounded_head_and_tail_reads() {
        let path = std::env::temp_dir().join(format!("pi-cpui-bounded-{}.jsonl", std::process::id()));
        std::fs::write(&path, "one\ntwo\nthree\nfour\n").unwrap();
        let path = path.to_string_lossy().into_owned();
        assert_eq!(read_bounded_lines_std(&path, 1024, 2).unwrap(), vec!["one", "two"]);
        assert_eq!(read_bounded_lines_std(&path, 6, 10).unwrap(), vec!["one"]);
        assert_eq!(read_bounded_tail_lines_std(&path, 1024).unwrap().len(), 4);
        assert_eq!(read_bounded_tail_lines_std(&path, 5).unwrap(), vec!["four"]);
        std::fs::remove_file(&path).unwrap();
    }
}
