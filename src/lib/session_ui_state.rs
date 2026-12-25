//! Translated from pi-web lib/session-ui-state.ts, function by function, as far as it is
//! not the file system.
//!
//! The sidebar's pins, archive, project order, project names and read times
//! (`session_ui_state_shared.rs` has the rules) in `pi-web-session-state.json` beside
//! pi's own files. It holds what the user chose, so unlike the session index it is never
//! rebuilt: writes are serialized in-process, locked against other processes, replaced
//! atomically, and a file that cannot be parsed is set aside, never overwritten.
//!
//! The stat-keyed cache, the lock and the atomic write are the host's; the fingerprints
//! they compare, the revision they carry forward and the document they write are here.

use crate::lib::session_ui_state_shared::{
    apply_session_ui_state_request, empty_session_ui_state, normalize_session_ui_state,
    SessionUiState, SessionUiStateRequest, SESSION_UI_STATE_VERSION,
};
use crate::lib::subagent_settings::json_pretty;
use crate::lib::tool_fields::JsonValue;

/// `MAX_BYTES`: 4 MB.
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
/// `KNOWN_KEYS`: `__proto__` is never copied — assigning it would set the object's
/// prototype instead.
pub const KNOWN_KEYS: &[&str] = &[
    "version",
    "revision",
    "sessions",
    "projects",
    "projectOrder",
    "projectNames",
    "readAt",
    "__proto__",
];

/// `SessionUiStateLockedError`: another process held the file's lock for longer than the
/// retries wait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionUiStateLockedError {
    pub message: String,
}

impl SessionUiStateLockedError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn name(&self) -> &'static str {
        "SessionUiStateLockedError"
    }
}

impl Default for SessionUiStateLockedError {
    fn default() -> Self {
        Self::new("Another process holds the session UI state lock")
    }
}

/// `getSessionUiStatePath()`: `join(agentDir, "pi-web-session-state.json")`.
pub fn get_session_ui_state_path(agent_dir: &str) -> String {
    format!(
        "{}/pi-web-session-state.json",
        agent_dir.trim_end_matches('/')
    )
}

/// A parsed file: its state and the top-level fields this build does not know, kept for
/// a newer one.
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedState {
    pub state: SessionUiState,
    pub extras: Vec<(String, JsonValue)>,
}

/// `parseStateText()`: `None` is the source's `{ ok: false }`.
pub fn parse_state_text(parsed: Option<&JsonValue>) -> Option<ParsedState> {
    let raw = parsed?;
    let state = normalize_session_ui_state(raw)?;
    let JsonValue::Object(entries) = raw else {
        return None;
    };
    let extras = entries
        .iter()
        .filter(|(key, _)| !KNOWN_KEYS.contains(&key.as_str()))
        .cloned()
        .collect();
    Some(ParsedState { state, extras })
}

/// `FileStamp`: what `statSync()` gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileStamp {
    pub mtime_ms: f64,
    pub size: u64,
    pub ino: u64,
}

/// `CachedRead`: the last read per path, valid while the file's stat fingerprint
/// matches.
#[derive(Clone, Debug, PartialEq)]
pub struct CachedRead {
    pub stamp: FileStamp,
    pub state: SessionUiState,
}

/// `SessionUiStateCache`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionUiStateCache {
    /// The last read per path, valid while the file's stat fingerprint matches.
    pub reads: Vec<(String, CachedRead)>,
    /// The highest revision seen per path, so a reset after a corrupt or removed file
    /// still moves forward.
    pub revisions: Vec<(String, u64)>,
}

impl SessionUiStateCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// `noteRevision()`.
    pub fn note_revision(&mut self, path: &str, revision: u64) {
        match self.revisions.iter_mut().find(|(name, _)| name == path) {
            Some((_, existing)) => {
                if revision > *existing {
                    *existing = revision;
                }
            }
            None => self.revisions.push((path.to_string(), revision)),
        }
    }

    /// The revision this cache last saw for a path, `0` when it saw none.
    pub fn revision_of(&self, path: &str) -> u64 {
        self.revisions
            .iter()
            .find(|(name, _)| name == path)
            .map(|(_, revision)| *revision)
            .unwrap_or(0)
    }

    /// `cache().reads.get(path)`.
    pub fn cached_read(&self, path: &str) -> Option<&CachedRead> {
        self.reads
            .iter()
            .find(|(name, _)| name == path)
            .map(|(_, read)| read)
    }

    pub fn set_read(&mut self, path: &str, read: CachedRead) {
        match self.reads.iter_mut().find(|(name, _)| name == path) {
            Some((_, existing)) => *existing = read,
            None => self.reads.push((path.to_string(), read)),
        }
    }

    pub fn drop_read(&mut self, path: &str) {
        self.reads.retain(|(name, _)| name != path);
    }
}

/// `loadState()`'s cache hit: an atomic replace gives the file a new inode, so a write
/// within the mtime's granularity is still seen.
pub fn stamp_matches(cached: &FileStamp, current: &FileStamp) -> bool {
    cached.mtime_ms == current.mtime_ms && cached.size == current.size && cached.ino == current.ino
}

/// `backUpCorruptFile()`: the name an unparsable file is moved to.
pub fn corrupt_backup_name(path: &str, now: f64) -> String {
    format!("{}.corrupt-{}", path, now)
}

/// The state a removed file starts over with: empty, but its revision keeps counting so
/// clients notice.
pub fn empty_state_at_revision(revision: u64) -> SessionUiState {
    SessionUiState {
        revision,
        ..empty_session_ui_state()
    }
}

/// `editState()`'s next state: the edit's answer with the file's version and a revision
/// one past the read one when the edit changed something (`reset` writes a fresh state
/// even when the edit itself changed nothing).
pub fn next_state(
    state: &SessionUiState,
    result: &SessionUiState,
    changed: bool,
    reset: bool,
) -> Option<SessionUiState> {
    if !changed && !reset {
        return None;
    }
    Some(SessionUiState {
        version: SESSION_UI_STATE_VERSION,
        revision: state.revision + u64::from(changed),
        ..result.clone()
    })
}

/// The document `editState()` writes: `JSON.stringify(document, null, 2) + "\n"`, with
/// the optional sections only when they have entries and the unknown fields kept last.
pub fn state_document_json(state: &SessionUiState, extras: &[(String, JsonValue)]) -> String {
    let mut document: Vec<(String, JsonValue)> = vec![
        (
            "version".to_string(),
            JsonValue::Number(state.version as f64),
        ),
        (
            "revision".to_string(),
            JsonValue::Number(state.revision as f64),
        ),
        (
            "sessions".to_string(),
            JsonValue::Object(
                state
                    .sessions
                    .iter()
                    .map(|(id, family)| {
                        let mut entry: Vec<(String, JsonValue)> = Vec::new();
                        if let Some(pinned_at) = family.pinned_at {
                            entry.push(("pinnedAt".to_string(), JsonValue::Number(pinned_at)));
                        }
                        if let Some(archived_at) = family.archived_at {
                            entry.push(("archivedAt".to_string(), JsonValue::Number(archived_at)));
                        }
                        (id.clone(), JsonValue::Object(entry))
                    })
                    .collect(),
            ),
        ),
        (
            "projects".to_string(),
            JsonValue::Object(
                state
                    .projects
                    .iter()
                    .map(|(key, project)| {
                        (
                            key.clone(),
                            JsonValue::Object(vec![
                                ("pinnedAt".to_string(), JsonValue::Number(project.pinned_at)),
                                ("root".to_string(), JsonValue::Text(project.root.clone())),
                            ]),
                        )
                    })
                    .collect(),
            ),
        ),
    ];
    if let Some(order) = state.project_order.as_ref().filter(|order| !order.is_empty()) {
        document.push((
            "projectOrder".to_string(),
            JsonValue::Array(order.iter().cloned().map(JsonValue::Text).collect()),
        ));
    }
    if let Some(names) = state.project_names.as_ref().filter(|names| !names.is_empty()) {
        document.push((
            "projectNames".to_string(),
            JsonValue::Object(
                names
                    .iter()
                    .map(|(key, name)| (key.clone(), JsonValue::Text(name.clone())))
                    .collect(),
            ),
        ));
    }
    if let Some(reads) = state.read_at.as_ref().filter(|reads| !reads.is_empty()) {
        document.push((
            "readAt".to_string(),
            JsonValue::Object(
                reads
                    .iter()
                    .map(|(id, at)| (id.clone(), JsonValue::Number(*at)))
                    .collect(),
            ),
        ));
    }
    // `...extras` in the source object: a matching key replaces the value in
    // place, a new one is appended — it never becomes a duplicate key.
    for (key, value) in extras {
        match document.iter_mut().find(|(name, _)| name == key) {
            Some((_, existing)) => *existing = value.clone(),
            None => document.push((key.clone(), value.clone())),
        }
    }
    format!("{}\n", json_pretty(&JsonValue::Object(document)))
}

/// `forgetSessionUiState()`'s edit: those sessions' entries and read times removed;
/// `None` when none of them is present (no write).
pub fn forget_sessions(state: &SessionUiState, ids: &[String]) -> Option<SessionUiState> {
    let mut wanted: Vec<String> = Vec::new();
    for id in ids {
        if !wanted.contains(id) {
            wanted.push(id.clone());
        }
    }
    if wanted.is_empty() {
        return None;
    }
    let has = |state: &SessionUiState| {
        wanted.iter().any(|id| {
            state.sessions.iter().any(|(name, _)| name == id)
                || state
                    .read_at
                    .as_ref()
                    .is_some_and(|reads| reads.iter().any(|(name, _)| name == id))
        })
    };
    if !has(state) {
        return None;
    }
    let sessions: Vec<(String, crate::lib::session_ui_state_shared::SessionUiFamilyState)> = state
        .sessions
        .iter()
        .filter(|(id, _)| !wanted.contains(id))
        .cloned()
        .collect();
    let reads: Vec<(String, f64)> = state
        .read_at
        .clone()
        .unwrap_or_default()
        .into_iter()
        .filter(|(id, _)| !wanted.contains(id))
        .collect();
    let mut next = SessionUiState {
        sessions,
        ..state.clone()
    };
    if reads.is_empty() {
        next.read_at = None;
    } else {
        next.read_at = Some(reads);
    }
    Some(next)
}

/// `updateSessionUiState()`'s edit: the request applied at `now`.
pub fn update_sessions(
    state: &SessionUiState,
    request: &SessionUiStateRequest,
    now: f64,
) -> (SessionUiState, bool) {
    apply_session_ui_state_request(state, request, now)
}

// TODO(untranslated): `loadState()`'s `statSync`/`readRegularFileText`, the
// `console.warn` paths, `backUpCorruptFile()`'s `renameSync`, `editState()`'s
// `serializeByKey`, `proper-lockfile` and `writePrivateFileAtomicSync`, and
// `updateSessionUiState()`/`forgetSessionUiState()`'s promise plumbing. The fingerprint
// comparison, the revision carry, the document and the two edits are above.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::session_ui_state_shared::SessionUiFamilyState;

    const ID: &str = "550e8400-e29b-41d4-a716-446655440000";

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

    fn stamp(mtime_ms: f64, size: u64, ino: u64) -> FileStamp {
        FileStamp {
            mtime_ms,
            size,
            ino,
        }
    }

    #[test]
    fn the_path_is_beside_pis_own_files() {
        assert_eq!(
            get_session_ui_state_path("/agent"),
            "/agent/pi-web-session-state.json"
        );
        assert_eq!(
            get_session_ui_state_path("/agent/"),
            "/agent/pi-web-session-state.json"
        );
    }

    #[test]
    fn a_parsed_file_keeps_the_fields_a_newer_build_wrote() {
        let parsed = parse_state_text(Some(&object(vec![
            ("version", number(1.0)),
            ("revision", number(3.0)),
            ("future", text("kept")),
        ])))
        .unwrap();
        assert_eq!(parsed.state.revision, 3);
        assert_eq!(parsed.extras, vec![("future".to_string(), text("kept"))]);
        // `__proto__` is never copied out as an extra.
        let proto = parse_state_text(Some(&object(vec![("__proto__", text("x"))]))).unwrap();
        assert!(proto.extras.is_empty());
        assert!(parse_state_text(None).is_none());
        assert!(parse_state_text(Some(&JsonValue::Array(vec![]))).is_none());
        assert!(parse_state_text(Some(&object(vec![("version", number(9.0))]))).is_none());
    }

    #[test]
    fn a_stamp_hit_needs_the_mtime_the_size_and_the_inode() {
        let cached = stamp(1000.0, 10, 7);
        assert!(stamp_matches(&cached, &stamp(1000.0, 10, 7)));
        assert!(!stamp_matches(&cached, &stamp(1001.0, 10, 7)));
        assert!(!stamp_matches(&cached, &stamp(1000.0, 11, 7)));
        assert!(!stamp_matches(&cached, &stamp(1000.0, 10, 8)));
    }

    #[test]
    fn the_cache_keeps_the_highest_revision_and_the_last_read() {
        let mut cache = SessionUiStateCache::new();
        assert_eq!(cache.revision_of("/state"), 0);
        cache.note_revision("/state", 4);
        cache.note_revision("/state", 2);
        assert_eq!(cache.revision_of("/state"), 4);
        cache.note_revision("/state", 5);
        assert_eq!(cache.revision_of("/state"), 5);
        assert!(cache.cached_read("/state").is_none());
        let state = empty_state_at_revision(5);
        cache.set_read(
            "/state",
            CachedRead {
                stamp: stamp(1.0, 2, 3),
                state: state.clone(),
            },
        );
        assert_eq!(cache.cached_read("/state").unwrap().state, state);
        cache.drop_read("/state");
        assert!(cache.cached_read("/state").is_none());
    }

    #[test]
    fn a_corrupt_file_is_moved_aside_beside_itself() {
        assert_eq!(
            corrupt_backup_name("/agent/pi-web-session-state.json", 1_700_000_000_000.0),
            "/agent/pi-web-session-state.json.corrupt-1700000000000"
        );
        assert_eq!(MAX_BYTES, 4 * 1024 * 1024);
        assert!(KNOWN_KEYS.contains(&"__proto__"));
        assert_eq!(SessionUiStateLockedError::default().name(), "SessionUiStateLockedError");
    }

    #[test]
    fn an_edit_that_changes_nothing_writes_nothing() {
        let state = empty_state_at_revision(2);
        assert_eq!(next_state(&state, &state, false, false), None);
        // A reset writes the fresh state even when the edit itself changed nothing.
        let reset = next_state(&state, &state, false, true).unwrap();
        assert_eq!(reset.revision, 2);
        let changed = next_state(&state, &state, true, false).unwrap();
        assert_eq!(changed.revision, 3);
        assert_eq!(changed.version, SESSION_UI_STATE_VERSION);
    }

    #[test]
    fn the_document_is_the_files_formatting() {
        let mut state = empty_session_ui_state();
        state.revision = 2;
        state.sessions.push((
            ID.to_string(),
            SessionUiFamilyState {
                pinned_at: Some(10.0),
                archived_at: None,
            },
        ));
        state.projects.push((
            "/repo".to_string(),
            crate::lib::session_ui_state_shared::SessionUiProjectState {
                pinned_at: 5.0,
                root: "/repo".to_string(),
            },
        ));
        state.project_order = Some(vec!["/repo".to_string()]);
        state.project_names = Some(vec![("/repo".to_string(), "Repo".to_string())]);
        state.read_at = Some(vec![(ID.to_string(), 20.0)]);
        assert_eq!(
            state_document_json(&state, &[("future".to_string(), number(1.0))]),
            "{\n  \"version\": 1,\n  \"revision\": 2,\n  \"sessions\": {\n    \"550e8400-e29b-41d4-a716-446655440000\": {\n      \"pinnedAt\": 10\n    }\n  },\n  \"projects\": {\n    \"/repo\": {\n      \"pinnedAt\": 5,\n      \"root\": \"/repo\"\n    }\n  },\n  \"projectOrder\": [\n    \"/repo\"\n  ],\n  \"projectNames\": {\n    \"/repo\": \"Repo\"\n  },\n  \"readAt\": {\n    \"550e8400-e29b-41d4-a716-446655440000\": 20\n  },\n  \"future\": 1\n}\n"
        );
        // Empty optional sections are left out.
        let empty = empty_session_ui_state();
        assert_eq!(
            state_document_json(&empty, &[]),
            "{\n  \"version\": 1,\n  \"revision\": 0,\n  \"sessions\": {},\n  \"projects\": {}\n}\n"
        );
    }

    #[test]
    fn forgetting_removes_the_entries_and_the_read_times() {
        let mut state = empty_session_ui_state();
        state.sessions.push((
            ID.to_string(),
            SessionUiFamilyState {
                pinned_at: Some(10.0),
                archived_at: None,
            },
        ));
        state.read_at = Some(vec![(ID.to_string(), 20.0)]);
        // No such session: no write at all.
        assert_eq!(
            forget_sessions(&state, &["550e8400-e29b-41d4-a716-446655440009".to_string()]),
            None
        );
        assert_eq!(forget_sessions(&state, &[]), None);
        let next = forget_sessions(&state, &[ID.to_string()]).unwrap();
        assert!(next.sessions.is_empty());
        assert_eq!(next.read_at, None);
    }
}

#[cfg(test)]
mod session_ui_state_depth_tests {
    use super::*;
    use crate::lib::session_ui_state_shared::{
        empty_session_ui_state, SessionUiFamilyState, SessionUiProjectState,
    };

    #[test]
    fn an_extra_replaces_a_known_key_in_place_and_is_otherwise_last() {
        let mut state = empty_session_ui_state();
        state.revision = 7;
        state.sessions = vec![(
            "s".into(),
            SessionUiFamilyState {
                pinned_at: Some(1.0),
                archived_at: None,
            },
        )];
        let doc = state_document_json(
            &state,
            &[
                ("custom".to_string(), JsonValue::Bool(true)),
                ("revision".to_string(), JsonValue::Number(99.0)),
            ],
        );
        // A single `revision` key, with the extra's value.
        assert_eq!(doc.matches("\"revision\"").count(), 1);
        assert!(doc.contains("\"revision\": 99"));
        assert!(doc.contains("\"custom\": true"));
        // It ends with exactly one newline.
        assert!(doc.ends_with("}\n"));
        // Optional sections are absent while empty.
        assert!(!doc.contains("projectOrder"));
        assert!(!doc.contains("projectNames"));
        assert!(!doc.contains("readAt"));
    }

    #[test]
    fn optional_sections_appear_only_when_non_empty() {
        let mut state = empty_session_ui_state();
        state.project_order = Some(vec!["k".into()]);
        state.project_names = Some(vec![("k".into(), "Name".into())]);
        state.read_at = Some(vec![("s".into(), 3.0)]);
        state.projects = vec![(
            "k".into(),
            SessionUiProjectState {
                pinned_at: 2.0,
                root: "/r".into(),
            },
        )];
        let doc = state_document_json(&state, &[]);
        assert!(doc.contains("\"projectOrder\": [\n    \"k\"\n  ]"));
        assert!(doc.contains("\"projectNames\""));
        assert!(doc.contains("\"readAt\""));
        assert!(doc.contains("\"root\": \"/r\""));
    }

    #[test]
    fn the_next_state_bumps_only_on_a_real_change_unless_reset() {
        let state = SessionUiState {
            revision: 5,
            ..empty_session_ui_state()
        };
        let result = SessionUiState {
            revision: 0,
            ..empty_session_ui_state()
        };
        assert_eq!(next_state(&state, &result, false, false), None);
        let changed = next_state(&state, &result, true, false).unwrap();
        assert_eq!(changed.revision, 6);
        let reset = next_state(&state, &result, false, true).unwrap();
        assert_eq!(reset.revision, 5);
        assert_eq!(reset.version, SESSION_UI_STATE_VERSION);
    }

    #[test]
    fn forgetting_removes_sessions_and_read_times_and_reports_absent_ids() {
        let mut state = empty_session_ui_state();
        state.sessions = vec![("a".into(), SessionUiFamilyState::default())];
        state.read_at = Some(vec![("a".into(), 1.0)]);
        assert_eq!(forget_sessions(&state, &[]), None);
        assert_eq!(forget_sessions(&state, &["gone".into()]), None);
        let next = forget_sessions(&state, &["a".into()]).unwrap();
        assert!(next.sessions.is_empty());
        assert_eq!(next.read_at, None);
        // A read time outside `sessions` still counts as present.
        let mut only_read = empty_session_ui_state();
        only_read.read_at = Some(vec![("r".into(), 2.0)]);
        assert!(forget_sessions(&only_read, &["r".into()]).is_some());
    }

    #[test]
    fn the_fingerprint_includes_the_inode_and_the_backup_name_is_derived() {
        let stamp = FileStamp {
            mtime_ms: 1.0,
            size: 2,
            ino: 3,
        };
        assert!(stamp_matches(&stamp, &stamp.clone()));
        assert!(!stamp_matches(&stamp, &FileStamp { ino: 4, ..stamp.clone() }));
        assert!(!stamp_matches(&stamp, &FileStamp { size: 9, ..stamp.clone() }));
        assert!(!stamp_matches(&stamp, &FileStamp { mtime_ms: 9.0, ..stamp }));
        assert_eq!(
            corrupt_backup_name("/a/state.json", 1_700_000_000_000.0),
            "/a/state.json.corrupt-1700000000000"
        );
        assert_eq!(empty_state_at_revision(4).revision, 4);
    }
}

impl SessionUiStateCache {
    /// `loadState` over the cache: a stat error that is not missing
    /// propagates (`Err`), missing reads empty and drops the cached read, a
    /// stamp hit answers from cache, unparsable text reads empty (and is
    /// cached as such), and a parsed state notes its revision.
    /// `stat` is the file's stamp or the error code; `read_text` is
    /// `readRegularFileText` (None when it vanished or is not regular);
    /// `parse` is the host's JSON parse.
    pub fn load_state(
        &mut self,
        path: &str,
        stat: Result<FileStamp, &str>,
        read_text: &dyn Fn() -> Option<String>,
        parse: &dyn Fn(&str) -> Option<JsonValue>,
    ) -> Result<SessionUiState, String> {
        let stamp = match stat {
            Ok(stamp) => stamp,
            Err(code) if code == "ENOENT" || code == "ENOTDIR" => {
                self.drop_read(path);
                return Ok(empty_session_ui_state());
            }
            Err(code) => return Err(code.to_string()),
        };
        if let Some(cached) = self.cached_read(path) {
            if stamp_matches(&cached.stamp, &stamp) {
                return Ok(cached.state.clone());
            }
        }
        let Some(text) = read_text() else {
            self.drop_read(path);
            return Ok(empty_session_ui_state());
        };
        let state = match parse_state_text(parse(&text).as_ref()) {
            Some(parsed) => {
                self.note_revision(path, parsed.state.revision);
                parsed.state
            }
            None => empty_session_ui_state(),
        };
        self.set_read(
            path,
            CachedRead {
                stamp,
                state: state.clone(),
            },
        );
        Ok(state)
    }

    /// `readSessionUiState`: never throws; missing/corrupt reads empty.
    pub fn read_session_ui_state(
        &mut self,
        path: &str,
        stat: Result<FileStamp, &str>,
        read_text: &dyn Fn() -> Option<String>,
        parse: &dyn Fn(&str) -> Option<JsonValue>,
    ) -> SessionUiState {
        self.load_state(path, stat, read_text, parse)
            .unwrap_or_else(|_| empty_session_ui_state())
    }

    /// `getSessionUiStateRevision`: null on an unexpected error.
    pub fn get_session_ui_state_revision(
        &mut self,
        path: &str,
        stat: Result<FileStamp, &str>,
        read_text: &dyn Fn() -> Option<String>,
        parse: &dyn Fn(&str) -> Option<JsonValue>,
    ) -> Option<u64> {
        self.load_state(path, stat, read_text, parse)
            .ok()
            .map(|state| state.revision)
    }

    /// `resetSessionUiStateCacheForTests`.
    pub fn reset_session_ui_state_cache_for_tests(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod session_ui_state_depth2_tests {
    use super::*;

    fn stamp() -> FileStamp {
        FileStamp {
            mtime_ms: 1.0,
            size: 10,
            ino: 7,
        }
    }

    #[test]
    fn load_state_cache_and_error_rules() {
        let mut cache = SessionUiStateCache::new();
        // Missing reads empty; other stat errors propagate / read empty /
        // revision null.
        let state = cache.read_session_ui_state("/s.json", Err("ENOENT"), &|| None, &|_| None);
        assert_eq!(state.revision, 0);
        assert_eq!(
            cache.get_session_ui_state_revision("/s.json", Err("EACCES"), &|| None, &|_| None),
            None
        );
        // Unparsable reads empty and caches by stamp.
        let state = cache.read_session_ui_state("/s.json", Ok(stamp()), &|| Some("x".into()), &|_| None);
        assert_eq!(state.revision, 0);
        assert!(cache.cached_read("/s.json").is_some());
        // A stamp hit does not re-read.
        let state = cache.read_session_ui_state(
            "/s.json",
            Ok(stamp()),
            &|| panic!("must not read"),
            &|_| None,
        );
        assert_eq!(state.revision, 0);
        cache.reset_session_ui_state_cache_for_tests();
        assert!(cache.cached_read("/s.json").is_none());
    }
}
