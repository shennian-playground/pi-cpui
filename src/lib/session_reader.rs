//! Translated from pi-web lib/session-reader.ts, function by function, as far as it is not
//! the file system.
//!
//! Reading a session file: its header, its entries, and the context a chat page shows —
//! the active branch back from a leaf, the settings that branch carries, and the catalogue
//! rows the list is built from.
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

/// `path.resolve()` for absolute `/` paths: `.` and `..` segments folded, a trailing slash
/// dropped.
// TODO(untranslated): Windows paths — `path.resolve`/`path.relative` and `win32.sep` are the
// host's; this reads `/` paths only.
pub fn resolve_path(path: &str) -> String {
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
                crate::lib::message_display::is_empty_reply(
                    json_text(message, "role").unwrap_or(""),
                    json_text(message, "stopReason"),
                    match json_field(message, "content") {
                        Some(JsonValue::Array(blocks)) => blocks.len(),
                        Some(JsonValue::Text(text)) => text.chars().count(),
                        _ => 0,
                    },
                )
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

/// A message with its `content` replaced.
fn with_content(message: &JsonValue, content: JsonValue) -> JsonValue {
    let mut fields = match message {
        JsonValue::Object(fields) => fields.clone(),
        other => return other.clone(),
    };
    match fields.iter_mut().find(|(key, _)| key == "content") {
        Some((_, existing)) => *existing = content,
        None => fields.push(("content".to_string(), content)),
    }
    JsonValue::Object(fields)
}

// TODO(untranslated): the file system — `readBoundedLines()`/`readBoundedTailLines()`,
// `openSessionManager()` and the `SM_CACHE`/path caches, `readSessionHeader()`,
// `getSessionEntries()`, `scanSessionEntry()` (the 1 MB window), `listSessionSummaries()` /
// `listAllSessions()`, `findSessionPathById()`, `resolveSessionPath()`/`cacheSessionPath()`.
// Also `buildSessionContext()`'s message conversion: `entryToUiMessage()`,
// `withoutMessageSignatures()`, `withoutRepeatedToolDetails()`, `normalizeToolCalls()`,
// `getThinkingPreview()`, `getBlankExchanges()`, `getTurnAnchors()` and `countTurnsBefore()`
// need the typed message model and the chat's grouping rules; the branch walk, the settings
// and the image deferral they build on are above.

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
