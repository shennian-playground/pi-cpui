//! Translated from pi-web lib/session-ui-state-shared.ts, function by function.
//!
//! The sidebar's own UI state for sessions and projects: which session families are
//! pinned or archived, which projects are pinned, the order of the project groups, the
//! names the user gave projects, and when sessions were last read (each browser's unread
//! markers clear against it). It is pi-web's state, never written into a session's
//! `.jsonl`, so the pi CLI does not see it. The server keeps it in
//! `pi-web-session-state.json` in the agent dir (`lib/session-ui-state.ts`); this module
//! holds the types and the pure rules both sides apply, so the client can apply a change
//! optimistically exactly as the server will. Client-safe: no Node imports.
//!
//! A record (`Record<string, T>`) is an ordered list of pairs here: `Object.entries()`
//! order is the order the file and the requests keep.

use crate::lib::tool_fields::{json_stringify, JsonValue};

/// `SESSION_UI_STATE_VERSION`.
pub const SESSION_UI_STATE_VERSION: u32 = 1;
/// `MAX_SESSION_UI_IDS_PER_REQUEST`.
pub const MAX_SESSION_UI_IDS_PER_REQUEST: usize = 500;
/// Longest `projectKey` or project root a request or the file may carry.
pub const MAX_PROJECT_STRING_LENGTH: usize = 4096;
/// Most `projectKey`s `projectOrder` holds.
pub const MAX_PROJECT_ORDER_KEYS: usize = 1000;
/// Most UTF-8 bytes `projectOrder` takes as JSON. Keys may be 4096 characters, a CJK
/// character is 3 bytes and a Windows `\` doubles in JSON: the count alone would let the
/// list outgrow the file's own size limit, and a file over it can no longer be read or
/// written (pins and archive included).
pub const PROJECT_ORDER_MAX_BYTES: usize = 256 * 1024;
/// Most characters (code points) a project's display name may have.
pub const MAX_PROJECT_NAME_LENGTH: usize = 80;
/// Most display names `projectNames` holds.
pub const MAX_PROJECT_NAMES: usize = 1000;
/// Most UTF-8 bytes `projectNames` takes as JSON.
pub const PROJECT_NAMES_MAX_BYTES: usize = 256 * 1024;
/// Most sessions `readAt` holds; the oldest reads go first. A read only matters against
/// a marker set after an earlier read, so old ones are cheap to lose.
pub const MAX_READ_AT_ENTRIES: usize = 2000;

/// `SESSION_ID_PATTERN`: the session ids pi writes (UUIDs).
pub fn is_session_id(value: &str) -> bool {
    let characters: Vec<char> = value.chars().collect();
    let is_alnum = |ch: char| ch.is_ascii_alphanumeric();
    match characters.len() {
        0 => false,
        1 => is_alnum(characters[0]),
        _ => {
            is_alnum(characters[0])
                && is_alnum(characters[characters.len() - 1])
                && characters[1..characters.len() - 1]
                    .iter()
                    .all(|ch| is_alnum(*ch) || matches!(ch, '.' | '_' | '-'))
        }
    }
}

/// `SessionUiFamilyState`: epoch ms, keyed by the FAMILY ROOT session id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionUiFamilyState {
    pub pinned_at: Option<f64>,
    pub archived_at: Option<f64>,
}

/// `SessionUiProjectState`: keyed by projectKey (`workspaceKeyOf`).
#[derive(Clone, Debug, PartialEq)]
pub struct SessionUiProjectState {
    pub pinned_at: f64,
    pub root: String,
}

/// `SessionUiState`.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionUiState {
    pub version: u32,
    /// Monotonic, bumped by the server on every changing write.
    pub revision: u64,
    pub sessions: Vec<(String, SessionUiFamilyState)>,
    pub projects: Vec<(String, SessionUiProjectState)>,
    /// projectKeys of the sidebar's groups, top first. Absent while empty.
    pub project_order: Option<Vec<String>>,
    /// Display names by projectKey. Absent while empty.
    pub project_names: Option<Vec<(String, String)>>,
    /// When the session was last seen by someone actually looking at a page. Absent
    /// while empty.
    pub read_at: Option<Vec<(String, f64)>>,
}

/// `ProjectMovePosition`: where a moved project goes, next to its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectMovePosition {
    Before,
    After,
}

/// `SessionUiFlagsSnapshot`: one family's flags before a change, for undo; `None` =
/// absent.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionUiFlagsSnapshot {
    pub id: String,
    pub pinned_at: Option<f64>,
    pub archived_at: Option<f64>,
}

/// `SessionUiStateRequest`.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionUiStateRequest {
    SetPinned {
        ids: Vec<String>,
        pinned: bool,
    },
    SetArchived {
        ids: Vec<String>,
        archived: bool,
    },
    /// Undo: writes back exact prior values (`None` = absent).
    Restore {
        entries: Vec<SessionUiFlagsSnapshot>,
    },
    PinProject {
        project_key: String,
        root: String,
        pinned: bool,
    },
    /// New projects, top first: the ones `projectOrder` lacks go in front of it. Never
    /// pushes a key out.
    AddProjects {
        keys: Vec<String>,
    },
    /// A drag or Move up/down: `projectKey` goes right before or after `anchorKey`.
    /// `add` is added first, so the move lands where the user saw it.
    MoveProject {
        project_key: String,
        anchor_key: String,
        position: ProjectMovePosition,
        add: Vec<String>,
    },
    /// A project's display name; `None` (or an empty name) removes it, and the folder
    /// name shows again.
    RenameProject {
        project_key: String,
        name: Option<String>,
    },
    /// Someone looking at a page has seen these sessions: their `readAt` becomes the
    /// time of the request.
    Read {
        ids: Vec<String>,
    },
}

/// `SessionUiStateRefusalReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionUiStateRefusalReason {
    RequestDenied,
    ContentType,
    InvalidRequest,
    Full,
    Locked,
    Internal,
}

impl SessionUiStateRefusalReason {
    pub fn as_str(self) -> &'static str {
        match self {
            SessionUiStateRefusalReason::RequestDenied => "request-denied",
            SessionUiStateRefusalReason::ContentType => "content-type",
            SessionUiStateRefusalReason::InvalidRequest => "invalid-request",
            SessionUiStateRefusalReason::Full => "full",
            SessionUiStateRefusalReason::Locked => "locked",
            SessionUiStateRefusalReason::Internal => "internal",
        }
    }
}

/// `projectDisplayName()`: a project display name as it is stored — trimmed, one line,
/// at most `MAX_PROJECT_NAME_LENGTH` characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectDisplayName {
    /// `undefined`: `value` is no name, which a request is refused for and the file
    /// drops.
    Undefined,
    /// `null`: none (null, or nothing but spaces), so the folder name shows.
    None,
    Name(String),
}

fn entries(value: &JsonValue) -> Option<&[(String, JsonValue)]> {
    match value {
        JsonValue::Object(entries) => Some(entries),
        _ => None,
    }
}

/// `isPlainObject()`.
pub fn is_plain_object(value: &JsonValue) -> bool {
    matches!(value, JsonValue::Object(_))
}

/// `hasOwn()`.
pub fn has_own(entries: &[(String, JsonValue)], key: &str) -> bool {
    entries.iter().any(|(name, _)| name == key)
}

fn field<'a>(entries: &'a [(String, JsonValue)], key: &str) -> Option<&'a JsonValue> {
    entries
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn text_field(entries: &[(String, JsonValue)], key: &str) -> Option<String> {
    match field(entries, key) {
        Some(JsonValue::Text(text)) => Some(text.clone()),
        _ => None,
    }
}

/// `isTimestamp()`: epoch ms as the file and requests carry them.
pub fn is_timestamp(value: &JsonValue) -> bool {
    matches!(value, JsonValue::Number(number) if number.is_finite() && *number >= 0.0)
}

/// `isProjectString()`: `__proto__` would set the record's prototype instead of adding
/// a key.
pub fn is_project_string(value: &str) -> bool {
    !value.is_empty() && value.chars().count() <= MAX_PROJECT_STRING_LENGTH && value != "__proto__"
}

/// C0 and C1 controls (tab and line breaks among them) and the Unicode line and
/// paragraph separators: a display name is one line of text.
pub fn is_not_one_line(text: &str) -> bool {
    text.chars().any(|ch| {
        let code = ch as u32;
        code <= 0x1f || (0x7f..=0x9f).contains(&code) || code == 0x2028 || code == 0x2029
    })
}

/// `projectDisplayName()`.
pub fn project_display_name(value: Option<&JsonValue>) -> ProjectDisplayName {
    match value {
        None | Some(JsonValue::Null) => ProjectDisplayName::None,
        Some(JsonValue::Text(text)) => {
            let name = text.trim();
            if name.is_empty() {
                return ProjectDisplayName::None;
            }
            if is_not_one_line(name) || name.chars().count() > MAX_PROJECT_NAME_LENGTH {
                return ProjectDisplayName::Undefined;
            }
            ProjectDisplayName::Name(name.to_string())
        }
        Some(_) => ProjectDisplayName::Undefined,
    }
}

/// `storedProjectName()`: the display name `state` holds for `project_key`, if any.
pub fn stored_project_name(state: &SessionUiState, project_key: &str) -> Option<String> {
    state
        .project_names
        .as_ref()
        .and_then(|names| names.iter().find(|(key, _)| key == project_key))
        .map(|(_, name)| name.clone())
}

/// `orderEntryBytes()`: what one key adds to `projectOrder` as JSON — the quoted,
/// escaped key and its comma.
fn order_entry_bytes(key: &str) -> usize {
    json_stringify(&JsonValue::Text(key.to_string())).len() + 1
}

/// `orderBytes()`: `projectOrder` as JSON — its brackets and entries, one comma fewer
/// than entries.
fn order_bytes(order: &[String]) -> usize {
    let mut bytes = 1;
    for key in order {
        bytes += order_entry_bytes(key);
    }
    bytes
}

fn order_fits(count: usize, bytes: usize) -> bool {
    count <= MAX_PROJECT_ORDER_KEYS && bytes <= PROJECT_ORDER_MAX_BYTES
}

/// `fitProjectOrder()`: the first of `keys` that fit both limits; a key too long for the
/// bytes left is skipped.
fn fit_project_order(keys: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    let mut bytes = 1;
    for key in keys {
        if kept.len() >= MAX_PROJECT_ORDER_KEYS {
            break;
        }
        let size = order_entry_bytes(key);
        if bytes + size > PROJECT_ORDER_MAX_BYTES {
            continue;
        }
        kept.push(key.clone());
        bytes += size;
    }
    kept
}

/// `nameEntryBytes()`: what one name adds to `projectNames` as JSON — the quoted key,
/// its colon, the quoted name and a comma.
fn name_entry_bytes(key: &str, name: &str) -> usize {
    json_stringify(&JsonValue::Text(key.to_string())).len()
        + json_stringify(&JsonValue::Text(name.to_string())).len()
        + 2
}

/// `namesBytes()`: `projectNames` as JSON — its braces and entries, one comma fewer than
/// entries.
fn names_bytes(names: &[(String, String)]) -> usize {
    let mut bytes = 1;
    for (key, name) in names {
        bytes += name_entry_bytes(key, name);
    }
    bytes
}

fn names_fit(count: usize, bytes: usize) -> bool {
    count <= MAX_PROJECT_NAMES && bytes <= PROJECT_NAMES_MAX_BYTES
}

/// `emptySessionUiState()`.
pub fn empty_session_ui_state() -> SessionUiState {
    SessionUiState {
        version: SESSION_UI_STATE_VERSION,
        revision: 0,
        sessions: Vec::new(),
        projects: Vec::new(),
        project_order: None,
        project_names: None,
        read_at: None,
    }
}

fn normalize_family(value: &JsonValue) -> Option<SessionUiFamilyState> {
    let entries = entries(value)?;
    let mut family = SessionUiFamilyState::default();
    if let Some(pinned_at) = field(entries, "pinnedAt").filter(|value| is_timestamp(value)) {
        family.pinned_at = match pinned_at {
            JsonValue::Number(number) => Some(*number),
            _ => None,
        };
    }
    if let Some(archived_at) = field(entries, "archivedAt").filter(|value| is_timestamp(value)) {
        family.archived_at = match archived_at {
            JsonValue::Number(number) => Some(*number),
            _ => None,
        };
    }
    if family.pinned_at.is_none() && family.archived_at.is_none() {
        return None;
    }
    Some(family)
}

fn normalize_project(value: &JsonValue) -> Option<SessionUiProjectState> {
    let entries = entries(value)?;
    let pinned_at = match field(entries, "pinnedAt") {
        Some(JsonValue::Number(number)) if is_timestamp(&JsonValue::Number(*number)) => *number,
        _ => return None,
    };
    let root = text_field(entries, "root")?;
    if !is_project_string(&root) {
        return None;
    }
    Some(SessionUiProjectState { pinned_at, root })
}

/// `capReadAt()`: `reads` with at most `MAX_READ_AT_ENTRIES` entries, the newest kept.
pub fn cap_read_at(reads: Vec<(String, f64)>) -> Vec<(String, f64)> {
    if reads.len() <= MAX_READ_AT_ENTRIES {
        return reads;
    }
    let mut sorted = reads;
    sorted.sort_by(|left, right| right.1.partial_cmp(&left.1).unwrap_or(std::cmp::Ordering::Equal));
    sorted.truncate(MAX_READ_AT_ENTRIES);
    sorted
}

/// `normalizeSessionUiState()`: tolerant — returns a clean state from unknown JSON,
/// dropping malformed entries; `None` if the root shape is unusable.
pub fn normalize_session_ui_state(value: &JsonValue) -> Option<SessionUiState> {
    let root = entries(value)?;
    // Another version may mean other rules; it is not read as this one.
    if let Some(version) = field(root, "version") {
        if !matches!(version, JsonValue::Number(number) if *number == SESSION_UI_STATE_VERSION as f64) {
            return None;
        }
    }
    for key in ["sessions", "projects"] {
        if let Some(section) = field(root, key) {
            if !is_plain_object(section) {
                return None;
            }
        }
    }
    let mut state = empty_session_ui_state();
    if let Some(JsonValue::Number(revision)) = field(root, "revision") {
        if revision.is_finite() && revision.fract() == 0.0 && *revision >= 0.0 {
            state.revision = *revision as u64;
        }
    }
    if let Some(sessions) = field(root, "sessions").and_then(entries) {
        for (id, entry) in sessions {
            if !is_session_id(id) {
                continue;
            }
            if let Some(family) = normalize_family(entry) {
                state.sessions.push((id.clone(), family));
            }
        }
    }
    if let Some(projects) = field(root, "projects").and_then(entries) {
        for (key, entry) in projects {
            if !is_project_string(key) {
                continue;
            }
            if let Some(project) = normalize_project(entry) {
                state.projects.push((key.clone(), project));
            }
        }
    }
    // Anything but an array reads as no order: it is cheap to rebuild, and no reason to
    // set pins and archive aside with a file taken for corrupt.
    if let Some(JsonValue::Array(order)) = field(root, "projectOrder") {
        let mut seen: Vec<String> = Vec::new();
        let keys: Vec<String> = order
            .iter()
            .filter_map(|key| match key {
                JsonValue::Text(key) if is_project_string(key) && !seen.contains(key) => {
                    seen.push(key.clone());
                    Some(key.clone())
                }
                _ => None,
            })
            .collect();
        let order = fit_project_order(&keys);
        if !order.is_empty() {
            state.project_order = Some(order);
        }
    }
    // Like the order: anything but an object reads as no names, and the first ones that
    // fit both limits are kept.
    if let Some(names_entries) = field(root, "projectNames").and_then(entries) {
        let mut names: Vec<(String, String)> = Vec::new();
        let mut count = 0usize;
        let mut bytes = 1usize;
        for (key, entry) in names_entries {
            let name = match project_display_name(Some(entry)) {
                ProjectDisplayName::Name(name) => name,
                _ => continue,
            };
            if !is_project_string(key) {
                continue;
            }
            let size = name_entry_bytes(key, &name);
            if !names_fit(count + 1, bytes + size) {
                continue;
            }
            names.push((key.clone(), name));
            count += 1;
            bytes += size;
        }
        if count > 0 {
            state.project_names = Some(names);
        }
    }
    // Like the order: anything but an object reads as no reads.
    if let Some(reads_entries) = field(root, "readAt").and_then(entries) {
        let mut reads: Vec<(String, f64)> = Vec::new();
        for (id, at) in reads_entries {
            if let JsonValue::Number(at) = at {
                if is_session_id(id) && at.is_finite() && *at >= 0.0 {
                    reads.push((id.clone(), *at));
                }
            }
        }
        let capped = cap_read_at(reads);
        if !capped.is_empty() {
            state.read_at = Some(capped);
        }
    }
    Some(state)
}

/// `parseIds()`: a non-empty array of session ids, deduped keeping the first.
pub fn parse_ids(value: Option<&JsonValue>) -> Result<Vec<String>, String> {
    let Some(JsonValue::Array(values)) = value else {
        return Err("ids must be a non-empty array".to_string());
    };
    if values.is_empty() {
        return Err("ids must be a non-empty array".to_string());
    }
    if values.len() > MAX_SESSION_UI_IDS_PER_REQUEST {
        return Err(format!(
            "ids may hold at most {} session ids",
            MAX_SESSION_UI_IDS_PER_REQUEST
        ));
    }
    let mut ids: Vec<String> = Vec::new();
    for id in values {
        let JsonValue::Text(id) = id else {
            return Err("ids must be session ids".to_string());
        };
        if !is_session_id(id) {
            return Err("ids must be session ids".to_string());
        }
        if ids.contains(id) {
            continue;
        }
        ids.push(id.clone());
    }
    Ok(ids)
}

/// `parseSnapshotValue()`: `Some(Some(t))`, `Some(None)` for null, `None` when it is
/// neither.
fn parse_snapshot_value(value: Option<&JsonValue>) -> Option<Option<f64>> {
    match value {
        None => None,
        Some(JsonValue::Null) => Some(None),
        Some(JsonValue::Number(number)) if is_timestamp(&JsonValue::Number(*number)) => {
            Some(Some(*number))
        }
        Some(_) => None,
    }
}

/// `parseProjectKeys()`: a list of projectKeys, at most
/// `MAX_SESSION_UI_IDS_PER_REQUEST`, each a project string, deduped keeping the first.
pub fn parse_project_keys(
    value: Option<&JsonValue>,
    name: &str,
    allow_empty: bool,
) -> Result<Vec<String>, String> {
    let Some(JsonValue::Array(values)) = value else {
        return Err(format!(
            "{} must be {} array",
            name,
            if allow_empty { "an" } else { "a non-empty" }
        ));
    };
    if !allow_empty && values.is_empty() {
        return Err(format!("{} must be a non-empty array", name));
    }
    if values.len() > MAX_SESSION_UI_IDS_PER_REQUEST {
        return Err(format!(
            "{} may hold at most {} projectKeys",
            name, MAX_SESSION_UI_IDS_PER_REQUEST
        ));
    }
    let mut keys: Vec<String> = Vec::new();
    for key in values {
        let JsonValue::Text(key) = key else {
            return Err(format!(
                "{} must hold non-empty strings of at most {} characters",
                name, MAX_PROJECT_STRING_LENGTH
            ));
        };
        if !is_project_string(key) {
            return Err(format!(
                "{} must hold non-empty strings of at most {} characters",
                name, MAX_PROJECT_STRING_LENGTH
            ));
        }
        if keys.contains(key) {
            continue;
        }
        keys.push(key.clone());
    }
    Ok(keys)
}

fn project_string_error(name: &str) -> String {
    format!(
        "{} must be a non-empty string of at most {} characters",
        name, MAX_PROJECT_STRING_LENGTH
    )
}

/// `parseSessionUiStateRequest()`: validates an untrusted body. ids: non-empty, unique
/// after dedupe, each a session id, at most `MAX_SESSION_UI_IDS_PER_REQUEST`.
/// projectKey/root/anchorKey and every key of keys/add: non-empty strings <= 4096 chars.
/// name: null or a string `projectDisplayName()` takes, stored as it returns it.
pub fn parse_session_ui_state_request(body: &JsonValue) -> Result<SessionUiStateRequest, String> {
    let root = entries(body).ok_or_else(|| "Expected a JSON object".to_string())?;
    let action = match field(root, "action") {
        Some(JsonValue::Text(action)) => action.clone(),
        _ => String::new(),
    };
    match action.as_str() {
        "set" => {
            let has_pinned = has_own(root, "pinned");
            if has_pinned == has_own(root, "archived") {
                return Err("Send exactly one of pinned or archived".to_string());
            }
            let value = field(root, if has_pinned { "pinned" } else { "archived" });
            let JsonValue::Bool(value) = (match value {
                Some(value) => value.clone(),
                None => return Err(format!(
                    "{} must be a boolean",
                    if has_pinned { "pinned" } else { "archived" }
                )),
            }) else {
                return Err(format!(
                    "{} must be a boolean",
                    if has_pinned { "pinned" } else { "archived" }
                ));
            };
            let ids = parse_ids(field(root, "ids"))?;
            Ok(if has_pinned {
                SessionUiStateRequest::SetPinned { ids, pinned: value }
            } else {
                SessionUiStateRequest::SetArchived {
                    ids,
                    archived: value,
                }
            })
        }
        "restore" => {
            let Some(JsonValue::Array(raw)) = field(root, "entries") else {
                return Err("entries must be an array".to_string());
            };
            if raw.len() > MAX_SESSION_UI_IDS_PER_REQUEST {
                return Err(format!(
                    "entries may hold at most {} sessions",
                    MAX_SESSION_UI_IDS_PER_REQUEST
                ));
            }
            let mut entries: Vec<SessionUiFlagsSnapshot> = Vec::new();
            let mut seen: Vec<String> = Vec::new();
            for entry in raw {
                let Some(entry_entries) = entries_of(entry) else {
                    return Err("Each entry needs a session id".to_string());
                };
                let id = match text_field(entry_entries, "id") {
                    Some(id) if is_session_id(&id) => id,
                    _ => return Err("Each entry needs a session id".to_string()),
                };
                // Two prior values for one family would leave which one wins to chance.
                if seen.contains(&id) {
                    return Err("entries must name each session once".to_string());
                }
                seen.push(id.clone());
                let pinned_at = parse_snapshot_value(field(entry_entries, "pinnedAt"));
                let archived_at = parse_snapshot_value(field(entry_entries, "archivedAt"));
                let (Some(pinned_at), Some(archived_at)) = (pinned_at, archived_at) else {
                    return Err("pinnedAt and archivedAt must be timestamps or null".to_string());
                };
                entries.push(SessionUiFlagsSnapshot {
                    id,
                    pinned_at,
                    archived_at,
                });
            }
            Ok(SessionUiStateRequest::Restore { entries })
        }
        "pin-project" => {
            let project_key = match text_field(root, "projectKey") {
                Some(key) if is_project_string(&key) => key,
                _ => return Err(project_string_error("projectKey")),
            };
            let project_root = match text_field(root, "root") {
                Some(value) if is_project_string(&value) => value,
                _ => return Err(project_string_error("root")),
            };
            let pinned = match field(root, "pinned") {
                Some(JsonValue::Bool(pinned)) => *pinned,
                _ => return Err("pinned must be a boolean".to_string()),
            };
            Ok(SessionUiStateRequest::PinProject {
                project_key,
                root: project_root,
                pinned,
            })
        }
        "add-projects" => Ok(SessionUiStateRequest::AddProjects {
            keys: parse_project_keys(field(root, "keys"), "keys", false)?,
        }),
        "move-project" => {
            let project_key = match text_field(root, "projectKey") {
                Some(key) if is_project_string(&key) => key,
                _ => return Err(project_string_error("projectKey and anchorKey")),
            };
            let anchor_key = match text_field(root, "anchorKey") {
                Some(key) if is_project_string(&key) => key,
                _ => return Err(project_string_error("projectKey and anchorKey")),
            };
            if project_key == anchor_key {
                return Err("projectKey and anchorKey must differ".to_string());
            }
            let position = match field(root, "position") {
                Some(JsonValue::Text(position)) if position == "before" => {
                    ProjectMovePosition::Before
                }
                Some(JsonValue::Text(position)) if position == "after" => ProjectMovePosition::After,
                _ => {
                    return Err("position must be \"before\" or \"after\"".to_string());
                }
            };
            let add = match field(root, "add") {
                None => Vec::new(),
                value => parse_project_keys(value, "add", true)?,
            };
            Ok(SessionUiStateRequest::MoveProject {
                project_key,
                anchor_key,
                position,
                add,
            })
        }
        "rename-project" => {
            let project_key = match text_field(root, "projectKey") {
                Some(key) if is_project_string(&key) => key,
                _ => return Err(project_string_error("projectKey")),
            };
            let name = match project_display_name(field(root, "name")) {
                ProjectDisplayName::Undefined => {
                    return Err(format!(
                        "name must be null or one line of at most {} characters",
                        MAX_PROJECT_NAME_LENGTH
                    ))
                }
                ProjectDisplayName::None => None,
                ProjectDisplayName::Name(name) => Some(name),
            };
            Ok(SessionUiStateRequest::RenameProject { project_key, name })
        }
        "read" => Ok(SessionUiStateRequest::Read {
            ids: parse_ids(field(root, "ids"))?,
        }),
        _ => Err("action must be \"set\", \"restore\", \"pin-project\", \"add-projects\", \"move-project\", \"rename-project\" or \"read\"".to_string()),
    }
}

fn entries_of(value: &JsonValue) -> Option<&[(String, JsonValue)]> {
    entries(value)
}

/// `sameFamily()`.
fn same_family(previous: Option<&SessionUiFamilyState>, next: &SessionUiFamilyState) -> bool {
    match previous {
        None => false,
        Some(previous) => {
            previous.pinned_at == next.pinned_at && previous.archived_at == next.archived_at
        }
    }
}

fn record_get<'a, T>(record: &'a [(String, T)], key: &str) -> Option<&'a T> {
    record
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn record_set<T>(record: &mut Vec<(String, T)>, key: &str, value: T) {
    match record.iter_mut().find(|(name, _)| name == key) {
        Some((_, existing)) => *existing = value,
        None => record.push((key.to_string(), value)),
    }
}

fn record_remove<T>(record: &mut Vec<(String, T)>, key: &str) -> bool {
    match record.iter().position(|(name, _)| name == key) {
        Some(position) => {
            record.remove(position);
            true
        }
        None => false,
    }
}

/// `writeFamily()`: stores `next` for `id` (an empty entry is removed) and says whether
/// that changed anything.
fn write_family(
    sessions: &mut Vec<(String, SessionUiFamilyState)>,
    id: &str,
    next: SessionUiFamilyState,
) -> bool {
    let previous = record_get(sessions, id);
    let empty = next.pinned_at.is_none() && next.archived_at.is_none();
    if empty {
        if previous.is_none() {
            return false;
        }
        record_remove(sessions, id);
        return true;
    }
    if same_family(previous, &next) {
        return false;
    }
    record_set(sessions, id, next);
    true
}

/// `nextFamily()`: the entry a `set` request gives.
fn next_family(
    previous: Option<&SessionUiFamilyState>,
    request: &SessionUiStateRequest,
    now: f64,
) -> SessionUiFamilyState {
    let mut next = previous.cloned().unwrap_or_default();
    match request {
        SessionUiStateRequest::SetPinned { pinned, .. } => {
            if !pinned {
                next.pinned_at = None;
            } else if next.pinned_at.is_none() || next.archived_at.is_some() {
                // Pin and archive exclude each other: pinning an archived family
                // restores it.
                next.pinned_at = Some(now);
                next.archived_at = None;
            }
            next
        }
        SessionUiStateRequest::SetArchived { archived, .. } => {
            if *archived {
                // Archiving again refreshes the time, so a family that came back with
                // new activity can be archived again.
                next.archived_at = Some(now);
                next.pinned_at = None;
            } else {
                next.archived_at = None;
            }
            next
        }
        _ => next,
    }
}

/// `copyState()`: callers get their own copy.
pub fn copy_state(state: &SessionUiState) -> SessionUiState {
    state.clone()
}

fn same_order(left: &[String], right: &[String]) -> bool {
    left == right
}

/// `writeProjectOrder()`: stores `order` (an empty one removes the field) and says
/// whether that changed anything.
fn write_project_order(state: &mut SessionUiState, order: Vec<String>) -> bool {
    if same_order(state.project_order.as_deref().unwrap_or(&[]), &order) {
        return false;
    }
    if order.is_empty() {
        state.project_order = None;
    } else {
        state.project_order = Some(order);
    }
    true
}

/// `writeProjectName()`: stores `name` for `key` (null removes it; no names left removes
/// the field) and says whether that changed anything. A name that would take the names
/// past either limit is not stored: no other project's name is pushed out.
fn write_project_name(state: &mut SessionUiState, key: &str, name: Option<String>) -> bool {
    let mut names = state.project_names.clone().unwrap_or_default();
    let previous = record_get(&names, key).cloned();
    if previous == name {
        return false;
    }
    match name {
        None => {
            record_remove(&mut names, key);
        }
        Some(name) => {
            record_set(&mut names, key, name);
            if !names_fit(names.len(), names_bytes(&names)) {
                return false;
            }
        }
    }
    if names.is_empty() {
        state.project_names = None;
    } else {
        state.project_names = Some(names);
    }
    true
}

/// `missingProjectKeys()`: `keys` that `order` lacks, each once, in their order.
fn missing_project_keys(order: &[String], keys: &[String]) -> Vec<String> {
    let mut present: Vec<String> = order.to_vec();
    let mut missing: Vec<String> = Vec::new();
    for key in keys {
        if present.contains(key) {
            continue;
        }
        present.push(key.clone());
        missing.push(key.clone());
    }
    missing
}

/// `withProjectsAdded()`: the keys `order` lacks go in front, in their order. Nothing is
/// pushed out, so adding stays idempotent. When not all of them fit, the last ones that
/// do are added: those render right above the saved keys, so the ones left out (unsaved,
/// and unsaved keys render first in their band) keep their place on screen.
fn with_projects_added(order: &[String], keys: &[String]) -> Vec<String> {
    let missing = missing_project_keys(order, keys);
    let mut count = order.len();
    let mut bytes = order_bytes(order);
    let mut first = missing.len();
    while first > 0 {
        let size = order_entry_bytes(&missing[first - 1]);
        if !order_fits(count + 1, bytes + size) {
            break;
        }
        count += 1;
        bytes += size;
        first -= 1;
    }
    let mut result: Vec<String> = missing[first..].to_vec();
    result.extend(order.iter().cloned());
    result
}

/// `withProjectMoved()`: `key` right before or after `anchor`. A missing anchor goes to
/// the top first, which is where an unsaved project renders.
fn with_project_moved(
    order: &[String],
    key: &str,
    anchor: &str,
    position: ProjectMovePosition,
) -> Vec<String> {
    let mut list: Vec<String> = order
        .iter()
        .filter(|item| item.as_str() != key)
        .cloned()
        .collect();
    if !list.iter().any(|item| item == anchor) {
        list.insert(0, anchor.to_string());
    }
    let index = list.iter().position(|item| item == anchor).unwrap_or(0);
    let at = match position {
        ProjectMovePosition::Before => index,
        ProjectMovePosition::After => index + 1,
    };
    list.insert(at.min(list.len()), key.to_string());
    list
}

/// `withProjectRebanded()`: where a project goes when it changes band, next to the
/// boundary — a pin at the bottom of the pinned band, an unpin at the top of the others.
/// `pinned` holds the pinned projects after the change.
fn with_project_rebanded(
    order: &[String],
    key: &str,
    pinned: &[(String, SessionUiProjectState)],
    now_pinned: bool,
) -> Vec<String> {
    let mut list: Vec<String> = order
        .iter()
        .filter(|item| item.as_str() != key)
        .cloned()
        .collect();
    let index = if now_pinned {
        let mut index = 0;
        for (position, item) in list.iter().enumerate() {
            if record_get(pinned, item).is_some() {
                index = position + 1;
            }
        }
        index
    } else {
        match list.iter().position(|item| record_get(pinned, item).is_none()) {
            Some(position) => position,
            None => list.len(),
        }
    };
    list.insert(index.min(list.len()), key.to_string());
    list
}

/// `capProjectOrder()`: `order` within both limits — keys the request does not name go
/// from the end first; if the named ones alone are too many, the first of them that fit
/// stay.
fn cap_project_order(order: Vec<String>, keep: &[String]) -> Vec<String> {
    let mut count = order.len();
    let mut bytes = order_bytes(&order);
    if order_fits(count, bytes) {
        return order;
    }
    let mut dropped: Vec<usize> = Vec::new();
    let mut index = order.len();
    while index > 0 && !order_fits(count, bytes) {
        index -= 1;
        if keep.contains(&order[index]) {
            continue;
        }
        dropped.push(index);
        count -= 1;
        bytes -= order_entry_bytes(&order[index]);
    }
    let kept: Vec<String> = order
        .iter()
        .enumerate()
        .filter(|(position, _)| !dropped.contains(position))
        .map(|(_, key)| key.clone())
        .collect();
    if order_fits(count, bytes) {
        kept
    } else {
        fit_project_order(&kept)
    }
}

/// `applySessionUiStateRequest()`: pure — returns a NEW state (never mutates input) and
/// whether anything changed. Does NOT touch revision. The project order never depends on
/// `now`, and its requests are relative (keys added if missing, one key placed next to
/// one anchor), so a replay or another window's write in between gives the same
/// placements.
pub fn apply_session_ui_state_request(
    state: &SessionUiState,
    request: &SessionUiStateRequest,
    now: f64,
) -> (SessionUiState, bool) {
    let mut next = copy_state(state);
    let mut changed = false;
    match request {
        SessionUiStateRequest::SetPinned { ids, .. }
        | SessionUiStateRequest::SetArchived { ids, .. } => {
            for id in ids {
                let previous = record_get(&next.sessions, id).cloned();
                let family = next_family(previous.as_ref(), request, now);
                if write_family(&mut next.sessions, id, family) {
                    changed = true;
                }
            }
        }
        SessionUiStateRequest::Restore { entries } => {
            for entry in entries {
                let family = SessionUiFamilyState {
                    pinned_at: entry.pinned_at,
                    archived_at: entry.archived_at,
                };
                if write_family(&mut next.sessions, &entry.id, family) {
                    changed = true;
                }
            }
        }
        SessionUiStateRequest::PinProject {
            project_key,
            root,
            pinned,
        } => {
            let previous = record_get(&next.projects, project_key).cloned();
            if *pinned {
                if previous.as_ref().map(|previous| previous.root.as_str()) != Some(root.as_str()) {
                    record_set(
                        &mut next.projects,
                        project_key,
                        SessionUiProjectState {
                            pinned_at: now,
                            root: root.clone(),
                        },
                    );
                    changed = true;
                }
            } else if previous.is_some() {
                record_remove(&mut next.projects, project_key);
                changed = true;
            }
            // A project that changes band gets a saved place next to the boundary (a new
            // root for a pinned project is no change of band), never at the cost of
            // another key: a full list leaves a project it lacks unsaved.
            let rebanded = if *pinned {
                previous.is_none()
            } else {
                previous.is_some()
            };
            if rebanded {
                if let Some(order) = next.project_order.clone() {
                    let order = with_project_rebanded(&order, project_key, &next.projects, *pinned);
                    if order_fits(order.len(), order_bytes(&order))
                        && write_project_order(&mut next, order)
                    {
                        changed = true;
                    }
                }
            }
        }
        SessionUiStateRequest::AddProjects { keys } => {
            let order = with_projects_added(next.project_order.as_deref().unwrap_or(&[]), keys);
            if write_project_order(&mut next, order) {
                changed = true;
            }
        }
        SessionUiStateRequest::MoveProject {
            project_key,
            anchor_key,
            position,
            add,
        } => {
            let order = next.project_order.clone().unwrap_or_default();
            let mut extended = missing_project_keys(&order, add);
            extended.extend(order.iter().cloned());
            let moved = with_project_moved(&extended, project_key, anchor_key, *position);
            let mut named = vec![project_key.clone(), anchor_key.clone()];
            named.extend(add.iter().cloned());
            if write_project_order(&mut next, cap_project_order(moved, &named)) {
                changed = true;
            }
        }
        SessionUiStateRequest::RenameProject { project_key, name } => {
            // A parsed request's name is clean already; the client's optimistic copy
            // goes through the same rule, so a name the server refuses changes nothing.
            let name = match name {
                Some(name) => match project_display_name(Some(&JsonValue::Text(name.clone()))) {
                    ProjectDisplayName::Name(name) => Some(Some(name)),
                    ProjectDisplayName::None => Some(None),
                    // A name the server would refuse is no request at all.
                    ProjectDisplayName::Undefined => None,
                },
                None => Some(None),
            };
            if let Some(name) = name {
                if write_project_name(&mut next, project_key, name) {
                    changed = true;
                }
            }
        }
        SessionUiStateRequest::Read { ids } => {
            // Never back in time: a read replayed late, or a clock that stepped back,
            // keeps the later one.
            let mut reads = next.read_at.clone().unwrap_or_default();
            let mut read_changed = false;
            for id in ids {
                let previous = record_get(&reads, id).copied();
                if previous.is_some_and(|previous| previous >= now) {
                    continue;
                }
                record_set(&mut reads, id, now);
                read_changed = true;
            }
            if read_changed {
                next.read_at = Some(cap_read_at(reads));
                changed = true;
            }
        }
    }
    (next, changed)
}

/// `chunkForSessionUiRequests()`: `items` in slices of at most `size` (a request's
/// limit), in order. A change to more families than one request may carry is sent as
/// several requests.
pub fn chunk_for_session_ui_requests<T: Clone>(items: &[T], size: usize) -> Vec<Vec<T>> {
    let step = size.max(1);
    items.chunks(step).map(|chunk| chunk.to_vec()).collect()
}

/// `snapshotSessionUiFlags()`: snapshot of the current flags for undo; each id once, in
/// the order given.
pub fn snapshot_session_ui_flags(
    state: &SessionUiState,
    ids: &[String],
) -> Vec<SessionUiFlagsSnapshot> {
    let mut seen: Vec<String> = Vec::new();
    let mut snapshot: Vec<SessionUiFlagsSnapshot> = Vec::new();
    for id in ids {
        if seen.contains(id) {
            continue;
        }
        seen.push(id.clone());
        let entry = record_get(&state.sessions, id);
        snapshot.push(SessionUiFlagsSnapshot {
            id: id.clone(),
            pinned_at: entry.and_then(|entry| entry.pinned_at),
            archived_at: entry.and_then(|entry| entry.archived_at),
        });
    }
    snapshot
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "550e8400-e29b-41d4-a716-446655440000";
    const ID2: &str = "550e8400-e29b-41d4-a716-446655440001";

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

    fn number(value: f64) -> JsonValue {
        JsonValue::Number(value)
    }

    fn state_with_sessions(sessions: &[(&str, Option<f64>, Option<f64>)]) -> SessionUiState {
        let mut state = empty_session_ui_state();
        for (id, pinned_at, archived_at) in sessions {
            state.sessions.push((
                id.to_string(),
                SessionUiFamilyState {
                    pinned_at: *pinned_at,
                    archived_at: *archived_at,
                },
            ));
        }
        state
    }

    #[test]
    fn a_session_id_is_alphanumeric_at_both_ends() {
        assert!(is_session_id("a"));
        assert!(is_session_id(ID));
        assert!(is_session_id("a.b_c-d"));
        assert!(!is_session_id(""));
        assert!(!is_session_id("-abc"));
        assert!(!is_session_id("abc-"));
        assert!(!is_session_id("a b"));
        assert!(!is_session_id("a/b"));
    }

    #[test]
    fn a_display_name_is_one_line_and_eighty_characters() {
        assert_eq!(
            project_display_name(Some(&text("  Work  "))),
            ProjectDisplayName::Name("Work".to_string())
        );
        assert_eq!(
            project_display_name(Some(&JsonValue::Null)),
            ProjectDisplayName::None
        );
        assert_eq!(
            project_display_name(Some(&text("   "))),
            ProjectDisplayName::None
        );
        assert_eq!(
            project_display_name(Some(&text("two\nlines"))),
            ProjectDisplayName::Undefined
        );
        assert_eq!(
            project_display_name(Some(&text(&"x".repeat(81)))),
            ProjectDisplayName::Undefined
        );
        assert_eq!(
            project_display_name(Some(&number(1.0))),
            ProjectDisplayName::Undefined
        );
        assert_eq!(project_display_name(None), ProjectDisplayName::None);
        assert!(is_not_one_line("a\tb"));
        assert!(!is_not_one_line("a b"));
    }

    #[test]
    fn an_empty_state_has_version_and_no_records() {
        let state = empty_session_ui_state();
        assert_eq!(state.version, 1);
        assert_eq!(state.revision, 0);
        assert!(state.sessions.is_empty());
        assert!(state.projects.is_empty());
        assert_eq!(state.project_order, None);
        assert_eq!(stored_project_name(&state, "k"), None);
    }

    #[test]
    fn a_stored_state_is_read_tolerantly() {
        let raw = object(vec![
            ("version", number(1.0)),
            ("revision", number(7.0)),
            (
                "sessions",
                object(vec![
                    (ID, object(vec![("pinnedAt", number(100.0))])),
                    (ID2, object(vec![("other", number(1.0))])),
                    ("bad id", object(vec![("pinnedAt", number(1.0))])),
                ]),
            ),
            (
                "projects",
                object(vec![
                    (
                        "/repo",
                        object(vec![("pinnedAt", number(5.0)), ("root", text("/repo"))]),
                    ),
                    ("/bad", object(vec![("root", text("/bad"))])),
                ]),
            ),
            ("projectOrder", JsonValue::Array(vec![text("/repo"), text("/repo")])),
            ("projectNames", object(vec![("/repo", text("Repo"))])),
            ("readAt", object(vec![(ID, number(20.0)), ("bad", number(1.0))])),
        ]);
        let state = normalize_session_ui_state(&raw).unwrap();
        assert_eq!(state.revision, 7);
        assert_eq!(state.sessions.len(), 1);
        assert_eq!(state.sessions[0].1.pinned_at, Some(100.0));
        assert_eq!(state.projects.len(), 1);
        assert_eq!(state.projects[0].1.root, "/repo");
        assert_eq!(state.project_order, Some(vec!["/repo".to_string()]));
        assert_eq!(
            state.project_names,
            Some(vec![("/repo".to_string(), "Repo".to_string())])
        );
        assert_eq!(stored_project_name(&state, "/repo").as_deref(), Some("Repo"));
        // `bad` is a valid session id: only the non-timestamp drops out.
        assert_eq!(
            state.read_at,
            Some(vec![(ID.to_string(), 20.0), ("bad".to_string(), 1.0)])
        );
    }

    #[test]
    fn an_unusable_state_is_no_state() {
        assert!(normalize_session_ui_state(&JsonValue::Null).is_none());
        assert!(normalize_session_ui_state(&object(vec![("version", number(2.0))])).is_none());
        assert!(normalize_session_ui_state(&object(vec![("sessions", number(1.0))])).is_none());
        assert!(normalize_session_ui_state(&object(vec![("projects", JsonValue::Array(vec![]))])).is_none());
        // A malformed order or names section is dropped, not fatal.
        let state = normalize_session_ui_state(&object(vec![
            ("projectOrder", number(1.0)),
            ("projectNames", text("x")),
            ("readAt", JsonValue::Array(vec![])),
        ]))
        .unwrap();
        assert_eq!(state.project_order, None);
        assert_eq!(state.project_names, None);
        assert_eq!(state.read_at, None);
    }

    #[test]
    fn the_read_times_are_capped_at_their_newest() {
        let reads: Vec<(String, f64)> = (0..MAX_READ_AT_ENTRIES + 5)
            .map(|index| (format!("id{}", index), index as f64))
            .collect();
        let capped = cap_read_at(reads);
        assert_eq!(capped.len(), MAX_READ_AT_ENTRIES);
        assert!(capped.iter().all(|(_, at)| *at >= 5.0));
    }

    #[test]
    fn a_request_is_parsed_and_its_bad_fields_refused() {
        let set = parse_session_ui_state_request(&object(vec![
            ("action", text("set")),
            ("ids", JsonValue::Array(vec![text(ID), text(ID)])),
            ("pinned", JsonValue::Bool(true)),
        ]))
        .unwrap();
        assert_eq!(
            set,
            SessionUiStateRequest::SetPinned {
                ids: vec![ID.to_string()],
                pinned: true
            }
        );
        // Both flags, or neither, is refused.
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("set")),
                ("ids", JsonValue::Array(vec![text(ID)])),
                ("pinned", JsonValue::Bool(true)),
                ("archived", JsonValue::Bool(true)),
            ]))
            .unwrap_err(),
            "Send exactly one of pinned or archived"
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("set")),
                ("ids", JsonValue::Array(vec![text(ID)])),
            ]))
            .unwrap_err(),
            "Send exactly one of pinned or archived"
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("set")),
                ("ids", JsonValue::Array(vec![])),
                ("pinned", JsonValue::Bool(true)),
            ]))
            .unwrap_err(),
            "ids must be a non-empty array"
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("set")),
                ("ids", JsonValue::Array(vec![text("bad id")])),
                ("pinned", JsonValue::Bool(true)),
            ]))
            .unwrap_err(),
            "ids must be session ids"
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![("action", text("nope"))])).unwrap_err(),
            "action must be \"set\", \"restore\", \"pin-project\", \"add-projects\", \"move-project\", \"rename-project\" or \"read\""
        );
        assert_eq!(
            parse_session_ui_state_request(&JsonValue::Array(vec![])).unwrap_err(),
            "Expected a JSON object"
        );
    }

    #[test]
    fn a_project_request_is_parsed() {
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("pin-project")),
                ("projectKey", text("/repo")),
                ("root", text("/repo")),
                ("pinned", JsonValue::Bool(true)),
            ]))
            .unwrap(),
            SessionUiStateRequest::PinProject {
                project_key: "/repo".to_string(),
                root: "/repo".to_string(),
                pinned: true
            }
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("move-project")),
                ("projectKey", text("a")),
                ("anchorKey", text("b")),
                ("position", text("after")),
            ]))
            .unwrap(),
            SessionUiStateRequest::MoveProject {
                project_key: "a".to_string(),
                anchor_key: "b".to_string(),
                position: ProjectMovePosition::After,
                add: Vec::new()
            }
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("move-project")),
                ("projectKey", text("a")),
                ("anchorKey", text("a")),
                ("position", text("after")),
            ]))
            .unwrap_err(),
            "projectKey and anchorKey must differ"
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("move-project")),
                ("projectKey", text("a")),
                ("anchorKey", text("b")),
                ("position", text("middle")),
            ]))
            .unwrap_err(),
            "position must be \"before\" or \"after\""
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("rename-project")),
                ("projectKey", text("/repo")),
                ("name", text("Two\nlines")),
            ]))
            .unwrap_err(),
            "name must be null or one line of at most 80 characters"
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("rename-project")),
                ("projectKey", text("/repo")),
                ("name", JsonValue::Null),
            ]))
            .unwrap(),
            SessionUiStateRequest::RenameProject {
                project_key: "/repo".to_string(),
                name: None
            }
        );
    }

    #[test]
    fn a_restore_request_needs_one_entry_per_session() {
        let entry = |id: &str| {
            object(vec![
                ("id", text(id)),
                ("pinnedAt", JsonValue::Null),
                ("archivedAt", JsonValue::Null),
            ])
        };
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("restore")),
                ("entries", JsonValue::Array(vec![entry(ID)])),
            ]))
            .unwrap(),
            SessionUiStateRequest::Restore {
                entries: vec![SessionUiFlagsSnapshot {
                    id: ID.to_string(),
                    pinned_at: None,
                    archived_at: None
                }]
            }
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("restore")),
                ("entries", JsonValue::Array(vec![entry(ID), entry(ID)])),
            ]))
            .unwrap_err(),
            "entries must name each session once"
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("restore")),
                ("entries", JsonValue::Array(vec![object(vec![("pinnedAt", JsonValue::Null)])])),
            ]))
            .unwrap_err(),
            "Each entry needs a session id"
        );
        assert_eq!(
            parse_session_ui_state_request(&object(vec![
                ("action", text("restore")),
                (
                    "entries",
                    JsonValue::Array(vec![object(vec![
                        ("id", text(ID)),
                        ("pinnedAt", text("soon"))
                    ])])
                ),
            ]))
            .unwrap_err(),
            "pinnedAt and archivedAt must be timestamps or null"
        );
    }

    #[test]
    fn pinning_and_archiving_exclude_each_other() {
        let state = state_with_sessions(&[(ID, Some(10.0), None)]);
        let (pinned_again, changed) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::SetPinned {
                ids: vec![ID.to_string()],
                pinned: true,
            },
            50.0,
        );
        assert!(!changed);
        assert_eq!(pinned_again.sessions[0].1.pinned_at, Some(10.0));

        let (archived, changed) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::SetArchived {
                ids: vec![ID.to_string()],
                archived: true,
            },
            50.0,
        );
        assert!(changed);
        assert_eq!(archived.sessions[0].1.archived_at, Some(50.0));
        assert_eq!(archived.sessions[0].1.pinned_at, None);

        // Pinning an archived family restores it.
        let (restored, changed) = apply_session_ui_state_request(
            &archived,
            &SessionUiStateRequest::SetPinned {
                ids: vec![ID.to_string()],
                pinned: true,
            },
            60.0,
        );
        assert!(changed);
        assert_eq!(restored.sessions[0].1.pinned_at, Some(60.0));
        assert_eq!(restored.sessions[0].1.archived_at, None);

        // Unpinning an unpinned family changes nothing; an emptied entry is removed.
        let (unchanged, changed) = apply_session_ui_state_request(
            &empty_session_ui_state(),
            &SessionUiStateRequest::SetPinned {
                ids: vec![ID.to_string()],
                pinned: false,
            },
            60.0,
        );
        assert!(!changed);
        assert!(unchanged.sessions.is_empty());
        let (unpinned, changed) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::SetPinned {
                ids: vec![ID.to_string()],
                pinned: false,
            },
            60.0,
        );
        assert!(changed);
        assert!(unpinned.sessions.is_empty());
    }

    #[test]
    fn a_restore_writes_the_prior_values_back() {
        let state = state_with_sessions(&[(ID, Some(10.0), None)]);
        let snapshot = snapshot_session_ui_flags(&state, &[ID.to_string(), ID.to_string(), ID2.to_string()]);
        assert_eq!(snapshot.len(), 2);
        assert_eq!(snapshot[0].pinned_at, Some(10.0));
        assert_eq!(snapshot[1].pinned_at, None);

        let (changed, _) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::SetArchived {
                ids: vec![ID.to_string()],
                archived: true,
            },
            50.0,
        );
        let (restored, changed_flag) = apply_session_ui_state_request(
            &changed,
            &SessionUiStateRequest::Restore {
                entries: snapshot.clone(),
            },
            60.0,
        );
        assert!(changed_flag);
        assert_eq!(restored.sessions[0].1.pinned_at, Some(10.0));
        assert_eq!(restored.sessions[0].1.archived_at, None);
        // Restoring an absent family is no change.
        let (same, changed_flag) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::Restore { entries: snapshot },
            60.0,
        );
        assert!(!changed_flag);
        assert_eq!(same, state);
    }

    #[test]
    fn a_pinned_project_takes_its_band_and_a_full_list_leaves_it_unsaved() {
        let mut state = empty_session_ui_state();
        state.project_order = Some(vec!["/a".to_string(), "/b".to_string()]);
        let (pinned, changed) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::PinProject {
                project_key: "/a".to_string(),
                root: "/a".to_string(),
                pinned: true,
            },
            100.0,
        );
        assert!(changed);
        assert_eq!(pinned.projects.len(), 1);
        assert_eq!(pinned.projects[0].1.pinned_at, 100.0);
        // A pin goes to the bottom of the pinned band, after "/a".
        // A pin goes to the bottom of the pinned band: "/a" is the only pinned key.
        assert_eq!(
            pinned.project_order,
            Some(vec!["/a".to_string(), "/b".to_string()])
        );

        // Unpinning moves it before the first unpinned key.
        let (unpinned, changed) = apply_session_ui_state_request(
            &pinned,
            &SessionUiStateRequest::PinProject {
                project_key: "/a".to_string(),
                root: "/a".to_string(),
                pinned: false,
            },
            200.0,
        );
        assert!(changed);
        assert!(unpinned.projects.is_empty());
        // An unpin goes to the top of the others: before the first key not pinned.
        assert_eq!(
            unpinned.project_order,
            Some(vec!["/a".to_string(), "/b".to_string()])
        );

        // A new root for an already pinned project changes the record, not the band.
        let (rerooted, changed) = apply_session_ui_state_request(
            &pinned,
            &SessionUiStateRequest::PinProject {
                project_key: "/a".to_string(),
                root: "/a2".to_string(),
                pinned: true,
            },
            300.0,
        );
        assert!(changed);
        assert_eq!(rerooted.projects[0].1.root, "/a2");
        assert_eq!(rerooted.project_order, pinned.project_order);
    }

    #[test]
    fn adding_projects_puts_the_missing_ones_in_front() {
        let mut state = empty_session_ui_state();
        state.project_order = Some(vec!["/a".to_string()]);
        let (added, changed) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::AddProjects {
                keys: vec!["/new".to_string(), "/a".to_string()],
            },
            0.0,
        );
        assert!(changed);
        assert_eq!(
            added.project_order,
            Some(vec!["/new".to_string(), "/a".to_string()])
        );
        // Adding what is already there changes nothing.
        let (same, changed) = apply_session_ui_state_request(
            &added,
            &SessionUiStateRequest::AddProjects {
                keys: vec!["/new".to_string()],
            },
            0.0,
        );
        assert!(!changed);
        assert_eq!(same, added);
    }

    #[test]
    fn a_move_places_the_key_next_to_its_anchor() {
        let mut state = empty_session_ui_state();
        state.project_order = Some(vec!["/a".to_string(), "/b".to_string(), "/c".to_string()]);
        let (moved, changed) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::MoveProject {
                project_key: "/c".to_string(),
                anchor_key: "/a".to_string(),
                position: ProjectMovePosition::Before,
                add: Vec::new(),
            },
            0.0,
        );
        assert!(changed);
        assert_eq!(
            moved.project_order,
            Some(vec!["/c".to_string(), "/a".to_string(), "/b".to_string()])
        );
        // A missing anchor goes to the top, and the unsaved keys of `add` land first.
        let (to_top, _) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::MoveProject {
                project_key: "/b".to_string(),
                anchor_key: "/unsaved".to_string(),
                position: ProjectMovePosition::After,
                add: vec!["/extra".to_string()],
            },
            0.0,
        );
        // The unsaved anchor lands on top, the moved key right after it.
        assert_eq!(
            to_top.project_order,
            Some(vec![
                "/unsaved".to_string(),
                "/b".to_string(),
                "/extra".to_string(),
                "/a".to_string(),
                "/c".to_string()
            ])
        );
    }

    #[test]
    fn a_rename_is_stored_removed_and_bounded() {
        let state = empty_session_ui_state();
        let (renamed, changed) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::RenameProject {
                project_key: "/repo".to_string(),
                name: Some("Repo".to_string()),
            },
            0.0,
        );
        assert!(changed);
        assert_eq!(
            renamed.project_names,
            Some(vec![("/repo".to_string(), "Repo".to_string())])
        );
        // A name the server would refuse changes nothing.
        let (same, changed) = apply_session_ui_state_request(
            &renamed,
            &SessionUiStateRequest::RenameProject {
                project_key: "/repo".to_string(),
                name: Some("two\nlines".to_string()),
            },
            0.0,
        );
        assert!(!changed);
        assert_eq!(same, renamed);
        // Removing the last name removes the field.
        let (removed, changed) = apply_session_ui_state_request(
            &renamed,
            &SessionUiStateRequest::RenameProject {
                project_key: "/repo".to_string(),
                name: None,
            },
            0.0,
        );
        assert!(changed);
        assert_eq!(removed.project_names, None);
    }

    #[test]
    fn a_read_never_goes_back_in_time() {
        let state = state_with_sessions(&[(ID, None, None)]);
        let (read, changed) = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::Read {
                ids: vec![ID.to_string(), ID2.to_string()],
            },
            100.0,
        );
        assert!(changed);
        assert_eq!(
            read.read_at,
            Some(vec![(ID.to_string(), 100.0), (ID2.to_string(), 100.0)])
        );
        // A later read keeps the later time.
        let (later, changed) = apply_session_ui_state_request(
            &read,
            &SessionUiStateRequest::Read {
                ids: vec![ID.to_string()],
            },
            50.0,
        );
        assert!(!changed);
        assert_eq!(later.read_at, read.read_at);
    }

    #[test]
    fn the_input_state_is_never_mutated() {
        let state = state_with_sessions(&[(ID, Some(10.0), None)]);
        let before = state.clone();
        let _ = apply_session_ui_state_request(
            &state,
            &SessionUiStateRequest::SetArchived {
                ids: vec![ID.to_string()],
                archived: true,
            },
            50.0,
        );
        assert_eq!(state, before);
    }

    #[test]
    fn the_requests_are_chunked_at_their_limit() {
        let items: Vec<usize> = (0..5).collect();
        assert_eq!(
            chunk_for_session_ui_requests(&items, 2),
            vec![vec![0, 1], vec![2, 3], vec![4]]
        );
        // A size below one is one: a request carries at least one item.
        assert_eq!(chunk_for_session_ui_requests(&items, 0).len(), 5);
        assert_eq!(
            MAX_SESSION_UI_IDS_PER_REQUEST,
            500
        );
        assert_eq!(MAX_PROJECT_ORDER_KEYS, 1000);
        assert_eq!(PROJECT_ORDER_MAX_BYTES, 256 * 1024);
        assert_eq!(MAX_PROJECT_NAMES, 1000);
        assert_eq!(PROJECT_NAMES_MAX_BYTES, 256 * 1024);
        assert_eq!(MAX_READ_AT_ENTRIES, 2000);
        assert_eq!(MAX_PROJECT_STRING_LENGTH, 4096);
    }
}
