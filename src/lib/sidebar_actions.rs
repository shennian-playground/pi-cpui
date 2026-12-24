//! Translated from pi-web lib/sidebar-actions.ts, function by function.
//!
//! What a session row's menu offers (and a project group's name entries), as plain data
//! the sidebar turns into labelled items. Pure, so the rules (nothing disk-backed for a
//! transient session, archive disabled while a family runs) are testable without a DOM.
//! Fork leaves the source untouched (it copies the finished entries of its current
//! branch), so it is offered everywhere: while the family runs and from the archive too.
//! Insert into chat only adds a chip to the open composer (nothing is written), so it is
//! offered everywhere a saved session is, beside Open in new tab. Open in new tab only
//! navigates (a browser tab loads the session's link): it is offered everywhere a saved
//! session is, after the actions that manage the session and before Delete. Never first:
//! a menu's first item takes focus when it opens, so Enter right after opening would
//! leave the tab. Also the requests behind a project group's "Delete all sessions" and
//! behind a row's Delete, with the request as a parameter.

use crate::lib::new_session_context::project_name_of;
use crate::lib::session_ui_state_shared::SessionUiStateRequest;
use crate::lib::tool_fields::JsonValue;

/// `SessionMenuActionId`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionMenuActionId {
    OpenNewTab,
    InsertIntoChat,
    Pin,
    Unpin,
    Rename,
    Fork,
    MarkRead,
    MarkUnread,
    Archive,
    Unarchive,
    Delete,
}

impl SessionMenuActionId {
    /// The source's string ids, in the order the union lists them.
    pub fn as_str(self) -> &'static str {
        match self {
            SessionMenuActionId::OpenNewTab => "open-new-tab",
            SessionMenuActionId::InsertIntoChat => "insert-into-chat",
            SessionMenuActionId::Pin => "pin",
            SessionMenuActionId::Unpin => "unpin",
            SessionMenuActionId::Rename => "rename",
            SessionMenuActionId::Fork => "fork",
            SessionMenuActionId::MarkRead => "mark-read",
            SessionMenuActionId::MarkUnread => "mark-unread",
            SessionMenuActionId::Archive => "archive",
            SessionMenuActionId::Unarchive => "unarchive",
            SessionMenuActionId::Delete => "delete",
        }
    }
}

/// `SessionMenuEntry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionMenuEntry {
    Action {
        id: SessionMenuActionId,
        shortcut: &'static str,
        /// `disabledReason: "running"`: the action is shown, but refused while the
        /// family runs.
        disabled_running: bool,
    },
    Separator,
}

impl SessionMenuEntry {
    const fn action(id: SessionMenuActionId, shortcut: &'static str) -> Self {
        SessionMenuEntry::Action {
            id,
            shortcut,
            disabled_running: false,
        }
    }
}

/// `SidebarFamilyStatus` (the parts a menu reads).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SidebarFamilyStatus {
    /// A session with no file yet.
    pub transient: bool,
    pub running: bool,
    pub unread: bool,
}

/// `SidebarRow["context"]` for a session row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionRowContext {
    Active,
    Pinned,
    Archive,
}

/// `sessionMenuEntries()`: a session row's built-in menu. A transient session has no file
/// yet, so it gets none: pin, archive, rename, fork and delete would all act on a missing
/// file, and another tab could not load it. In the archive view, Pin also restores (pin
/// and archive exclude each other).
pub fn session_menu_entries(
    context: SessionRowContext,
    status: SidebarFamilyStatus,
) -> Vec<SessionMenuEntry> {
    if status.transient {
        return Vec::new();
    }
    let open_new_tab = SessionMenuEntry::action(SessionMenuActionId::OpenNewTab, "T");
    if context == SessionRowContext::Archive {
        return vec![
            SessionMenuEntry::action(SessionMenuActionId::Unarchive, "A"),
            SessionMenuEntry::action(SessionMenuActionId::Pin, "P"),
            SessionMenuEntry::action(SessionMenuActionId::Rename, "R"),
            SessionMenuEntry::action(SessionMenuActionId::Fork, "F"),
            SessionMenuEntry::action(SessionMenuActionId::InsertIntoChat, "I"),
            open_new_tab,
            SessionMenuEntry::Separator,
            SessionMenuEntry::action(SessionMenuActionId::Delete, "D"),
        ];
    }
    vec![
        SessionMenuEntry::action(
            if context == SessionRowContext::Pinned {
                SessionMenuActionId::Unpin
            } else {
                SessionMenuActionId::Pin
            },
            "P",
        ),
        SessionMenuEntry::action(SessionMenuActionId::Rename, "R"),
        SessionMenuEntry::action(SessionMenuActionId::Fork, "F"),
        SessionMenuEntry::action(
            if status.unread {
                SessionMenuActionId::MarkRead
            } else {
                SessionMenuActionId::MarkUnread
            },
            "U",
        ),
        // A running family would come straight back: archiving waits for the run.
        SessionMenuEntry::Action {
            id: SessionMenuActionId::Archive,
            shortcut: "A",
            disabled_running: status.running,
        },
        SessionMenuEntry::action(SessionMenuActionId::InsertIntoChat, "I"),
        open_new_tab,
        SessionMenuEntry::Separator,
        SessionMenuEntry::action(SessionMenuActionId::Delete, "D"),
    ]
}

/// `ProjectNameActionId`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectNameActionId {
    RenameProject,
    ResetProjectName,
}

/// `projectNameMenuEntries()`: a group menu's name entries — Rename…, and Reset name
/// while the project has a display name of its own.
pub fn project_name_menu_entries(custom_name: Option<&str>) -> Vec<ProjectNameActionId> {
    match custom_name {
        None => vec![ProjectNameActionId::RenameProject],
        Some(_) => vec![
            ProjectNameActionId::RenameProject,
            ProjectNameActionId::ResetProjectName,
        ],
    }
}

/// What a group header's rename saves. `None` is the source's null: it changes nothing.
///
/// The field starts with the name shown; an untouched one saves nothing. Empty, or the
/// folder's own name, clears the display name: the folder name shows either way, and a
/// name equal to it would only hide that it is one.
pub fn project_rename_request(
    key: &str,
    root: &str,
    name: &str,
    custom_name: Option<&str>,
    value: &str,
) -> Option<SessionUiStateRequest> {
    let trimmed = value.trim();
    // The field still holds the name shown: nothing to save.
    if trimmed == name {
        return None;
    }
    let clear = trimmed.is_empty() || trimmed == project_name_of(root);
    if clear && custom_name.is_none() {
        return None;
    }
    Some(SessionUiStateRequest::RenameProject {
        project_key: key.to_string(),
        name: if clear {
            None
        } else {
            Some(trimmed.to_string())
        },
    })
}

/// A toast message: a message key and its parameters.
#[derive(Clone, Debug, PartialEq)]
pub enum ToastMessage {
    /// `{ key }` with no parameters.
    Key(&'static str),
    /// `{ key, params: { error } }`.
    WithError(&'static str, String),
}

/// `forkFailureMessage()`: the toast for a refused fork (POST /api/sessions/[id]/fork's
/// `code`), as a message key and its parameters: a known refusal says why in the user's
/// language, anything else shows the server's error.
pub fn fork_failure_message(code: Option<&str>, error: &str) -> ToastMessage {
    match code {
        Some("not_found") => ToastMessage::Key("sidebar.forkNotFound"),
        Some("unsaved") => ToastMessage::Key("sidebar.forkUnsaved"),
        Some("empty") => ToastMessage::Key("sidebar.forkEmpty"),
        Some("subagent") | Some("request-denied") => ToastMessage::Key("sidebar.forkUnavailable"),
        _ => ToastMessage::WithError("sidebar.forkFailed", error.to_string()),
    }
}

/// The body of a refused POST /api/worktrees: `{ error?, code?, branch?, worktreePath? }`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorktreeCreateFailureData {
    pub error: Option<String>,
    pub code: Option<String>,
    pub branch: Option<String>,
    pub worktree_path: Option<String>,
}

/// `worktreeCreateFailure()`'s answer: a message key with `branch` and `path`, or the
/// server's error text.
#[derive(Clone, Debug, PartialEq)]
pub enum WorktreeCreateFailure {
    /// `{ key, params: { branch, path } }`.
    Message {
        key: &'static str,
        branch: String,
        path: String,
    },
    /// `{ error }`: the server's message, or `HTTP <status>`.
    Error(String),
}

/// `worktreeCreateFailure()`: a refused "New worktree…" (POST /api/worktrees): a branch
/// another worktree has checked out names that checkout in the user's language (git
/// checks a branch out once), or says its folder is gone and `git worktree prune` clears
/// it; anything else is the server's error, as before.
pub fn worktree_create_failure(data: &WorktreeCreateFailureData, status: u16) -> WorktreeCreateFailure {
    let key = match data.code.as_deref() {
        Some("branch_in_use") => Some("sidebar.worktreeBranchInUse"),
        Some("branch_worktree_missing") => Some("sidebar.worktreeBranchMissing"),
        _ => None,
    };
    if let Some(key) = key {
        if let (Some(branch), Some(path)) = (data.branch.clone(), data.worktree_path.clone()) {
            return WorktreeCreateFailure::Message { key, branch, path };
        }
    }
    WorktreeCreateFailure::Error(
        data.error
            .clone()
            .unwrap_or_else(|| format!("HTTP {}", status)),
    )
}

/// `data[key]` of an object.
fn json_field<'a>(value: &'a JsonValue, key: &str) -> Option<&'a JsonValue> {
    match value {
        JsonValue::Object(entries) => entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value),
        _ => None,
    }
}

/// Root ids per POST /api/sessions/delete (the route's `MAX_SESSION_DELETE_IDS`).
pub const PROJECT_DELETE_IDS_PER_REQUEST: usize = 500;

/// What a project's "Delete all sessions" did, summed over its requests.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProjectSessionsDeleteOutcome {
    /// The root ids deleted; their subagent sessions went with them.
    pub deleted_roots: Vec<String>,
    /// Every session id deleted, subagent sessions included.
    pub deleted: Vec<String>,
    /// Root ids kept because they started running after the confirmation.
    pub running: Vec<String>,
    /// Why a request failed; the parts sent before it were deleted.
    pub error: Option<String>,
}

/// `deleteSessionFamily()`'s request: one DELETE per root; the server deletes its subagent
/// sessions with it.
pub fn delete_family_url(session_id: &str) -> String {
    format!("/api/sessions/{}", encode_uri_component(session_id))
}

/// `encodeURIComponent()`: everything but `A-Za-z0-9-_.!~*'()` is percent-encoded (the
/// caller's ids are validated session ids, so this only ever hits the uncommon ones).
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        let plain = byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')');
        if plain {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}

/// The draft ids `deleteSessionFamily()` clears once the server said ok: the root and
/// every subagent of it (drafts go with their sessions, only once the server deleted
/// them).
pub fn cleared_draft_ids(root: &str, subagents: &[String]) -> Vec<String> {
    let mut ids = vec![root.to_string()];
    ids.extend(subagents.iter().cloned());
    ids
}

/// `deleteProjectSessions()`'s parts: `ids` in slices of `PROJECT_DELETE_IDS_PER_REQUEST`,
/// sent one request at a time.
pub fn delete_project_parts(ids: &[String]) -> Vec<Vec<String>> {
    ids.chunks(PROJECT_DELETE_IDS_PER_REQUEST)
        .map(|part| part.to_vec())
        .collect()
}

/// The body of one POST /api/sessions/delete.
pub fn delete_project_body(part: &[String]) -> String {
    let ids: Vec<JsonValue> = part.iter().cloned().map(JsonValue::Text).collect();
    crate::lib::tool_fields::json_stringify(&JsonValue::Object(vec![(
        "ids".to_string(),
        JsonValue::Array(ids),
    )]))
}

/// `deleteProjectSessions()`'s body for one part: adds what the server answered to
/// `outcome` and says whether another part may follow. A refused part ends the run: what
/// was deleted until then is reported with the error. `data` is `{}` when the body could
/// not be read, and `error` is the caught error's message when the request itself failed.
pub fn absorb_delete_project_response(
    outcome: &mut ProjectSessionsDeleteOutcome,
    part: &[String],
    ok: bool,
    status: u16,
    data: Option<&JsonValue>,
    caught: Option<&str>,
) -> bool {
    if let Some(caught) = caught {
        outcome.error = Some(caught.to_string());
        return false;
    }
    let data = data.cloned().unwrap_or(JsonValue::Object(Vec::new()));
    let deleted = match json_field(&data, "deleted") {
        Some(JsonValue::Array(deleted)) => deleted
            .iter()
            .filter_map(|id| match id {
                JsonValue::Text(id) => Some(id.clone()),
                _ => None,
            })
            .collect::<Vec<String>>(),
        _ => Vec::new(),
    };
    let usable = matches!(json_field(&data, "deleted"), Some(JsonValue::Array(_)));
    if !ok || !usable {
        let error = match json_field(&data, "error") {
            Some(JsonValue::Text(error)) => error.clone(),
            _ => format!("HTTP {}", status),
        };
        outcome.error = Some(error);
        return false;
    }
    outcome.deleted.extend(deleted.iter().cloned());
    outcome
        .deleted_roots
        .extend(part.iter().filter(|id| deleted.contains(id)).cloned());
    if let Some(JsonValue::Array(running)) = json_field(&data, "running") {
        outcome.running.extend(running.iter().filter_map(|id| match id {
            JsonValue::Text(id) => Some(id.clone()),
            _ => None,
        }));
    }
    true
}

// TODO(untranslated): `deleteSessionFamily()`'s and `deleteProjectSessions()`'s promise
// plumbing (`fetch`, `res.ok`, `res.json().catch(() => ({}))`, `clearDraft` from
// draft-store). The URLs, the parts, the body and the response folding are above.

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(entries: &[SessionMenuEntry]) -> Vec<SessionMenuActionId> {
        entries
            .iter()
            .filter_map(|entry| match entry {
                SessionMenuEntry::Action { id, .. } => Some(*id),
                SessionMenuEntry::Separator => None,
            })
            .collect()
    }

    #[test]
    fn a_transient_session_has_no_menu() {
        let status = SidebarFamilyStatus {
            transient: true,
            running: false,
            unread: false,
        };
        assert!(session_menu_entries(SessionRowContext::Active, status).is_empty());
        assert!(session_menu_entries(SessionRowContext::Archive, status).is_empty());
    }

    #[test]
    fn an_active_row_offers_the_whole_set() {
        let entries = session_menu_entries(
            SessionRowContext::Active,
            SidebarFamilyStatus {
                transient: false,
                running: false,
                unread: false,
            },
        );
        assert_eq!(
            ids(&entries),
            vec![
                SessionMenuActionId::Pin,
                SessionMenuActionId::Rename,
                SessionMenuActionId::Fork,
                SessionMenuActionId::MarkUnread,
                SessionMenuActionId::Archive,
                SessionMenuActionId::InsertIntoChat,
                SessionMenuActionId::OpenNewTab,
                SessionMenuActionId::Delete,
            ]
        );
        // A separator, and Delete last.
        assert_eq!(entries[7], SessionMenuEntry::Separator);
        assert_eq!(entries.len(), 9);
        assert_eq!(
            entries[0],
            SessionMenuEntry::action(SessionMenuActionId::Pin, "P")
        );
    }

    #[test]
    fn a_pinned_or_unread_row_changes_the_toggle() {
        let pinned = session_menu_entries(
            SessionRowContext::Pinned,
            SidebarFamilyStatus {
                transient: false,
                running: false,
                unread: true,
            },
        );
        assert_eq!(pinned[0].clone(), SessionMenuEntry::action(SessionMenuActionId::Unpin, "P"));
        assert_eq!(ids(&pinned)[3], SessionMenuActionId::MarkRead);
    }

    #[test]
    fn a_running_family_cannot_be_archived_yet() {
        let entries = session_menu_entries(
            SessionRowContext::Active,
            SidebarFamilyStatus {
                transient: false,
                running: true,
                unread: false,
            },
        );
        assert_eq!(
            entries[4],
            SessionMenuEntry::Action {
                id: SessionMenuActionId::Archive,
                shortcut: "A",
                disabled_running: true
            }
        );
    }

    #[test]
    fn the_archive_view_restores_with_pin() {
        let entries = session_menu_entries(
            SessionRowContext::Archive,
            SidebarFamilyStatus {
                transient: false,
                running: true,
                unread: true,
            },
        );
        assert_eq!(
            ids(&entries),
            vec![
                SessionMenuActionId::Unarchive,
                SessionMenuActionId::Pin,
                SessionMenuActionId::Rename,
                SessionMenuActionId::Fork,
                SessionMenuActionId::InsertIntoChat,
                SessionMenuActionId::OpenNewTab,
                SessionMenuActionId::Delete,
            ]
        );
        // Archiving is not offered here at all, running or not.
        assert!(entries
            .iter()
            .all(|entry| *entry != SessionMenuEntry::action(SessionMenuActionId::Archive, "A")));
    }

    #[test]
    fn a_project_with_its_own_name_can_reset_it() {
        assert_eq!(
            project_name_menu_entries(None),
            vec![ProjectNameActionId::RenameProject]
        );
        assert_eq!(
            project_name_menu_entries(Some("Repo")),
            vec![
                ProjectNameActionId::RenameProject,
                ProjectNameActionId::ResetProjectName
            ]
        );
    }

    #[test]
    fn a_rename_saves_a_new_name_clears_or_nothing() {
        // Untouched: nothing to save.
        assert_eq!(project_rename_request("/repo", "/src/repo", "Repo", None, "Repo"), None);
        // A new name is saved, trimmed.
        assert_eq!(
            project_rename_request("/repo", "/src/repo", "Repo", None, "  Work  "),
            Some(SessionUiStateRequest::RenameProject {
                project_key: "/repo".to_string(),
                name: Some("Work".to_string())
            })
        );
        // Empty clears it.
        assert_eq!(
            project_rename_request("/repo", "/src/repo", "Repo", Some("Repo"), "   "),
            Some(SessionUiStateRequest::RenameProject {
                project_key: "/repo".to_string(),
                name: None
            })
        );
        // The folder's own name clears it too.
        assert_eq!(
            project_rename_request("/repo", "/src/repo", "Repo", Some("Repo"), "repo"),
            Some(SessionUiStateRequest::RenameProject {
                project_key: "/repo".to_string(),
                name: None
            })
        );
        // Nothing to clear: no request.
        assert_eq!(project_rename_request("/repo", "/src/repo", "Repo", None, ""), None);
    }

    #[test]
    fn a_refused_fork_says_why_or_shows_the_error() {
        assert_eq!(
            fork_failure_message(Some("not_found"), "x"),
            ToastMessage::Key("sidebar.forkNotFound")
        );
        assert_eq!(
            fork_failure_message(Some("unsaved"), "x"),
            ToastMessage::Key("sidebar.forkUnsaved")
        );
        assert_eq!(
            fork_failure_message(Some("empty"), "x"),
            ToastMessage::Key("sidebar.forkEmpty")
        );
        assert_eq!(
            fork_failure_message(Some("subagent"), "x"),
            ToastMessage::Key("sidebar.forkUnavailable")
        );
        assert_eq!(
            fork_failure_message(Some("request-denied"), "x"),
            ToastMessage::Key("sidebar.forkUnavailable")
        );
        assert_eq!(
            fork_failure_message(None, "boom"),
            ToastMessage::WithError("sidebar.forkFailed", "boom".to_string())
        );
        assert_eq!(
            fork_failure_message(Some("other"), "boom"),
            ToastMessage::WithError("sidebar.forkFailed", "boom".to_string())
        );
    }

    #[test]
    fn a_refused_worktree_names_its_branch_or_shows_the_error() {
        let in_use = WorktreeCreateFailureData {
            code: Some("branch_in_use".to_string()),
            branch: Some("feature".to_string()),
            worktree_path: Some("/src/wt".to_string()),
            ..Default::default()
        };
        assert_eq!(
            worktree_create_failure(&in_use, 409),
            WorktreeCreateFailure::Message {
                key: "sidebar.worktreeBranchInUse",
                branch: "feature".to_string(),
                path: "/src/wt".to_string()
            }
        );
        let missing = WorktreeCreateFailureData {
            code: Some("branch_worktree_missing".to_string()),
            branch: Some("feature".to_string()),
            worktree_path: Some("/src/wt".to_string()),
            ..Default::default()
        };
        assert_eq!(
            worktree_create_failure(&missing, 409),
            WorktreeCreateFailure::Message {
                key: "sidebar.worktreeBranchMissing",
                branch: "feature".to_string(),
                path: "/src/wt".to_string()
            }
        );
        // The code alone names nothing: the server's error shows.
        assert_eq!(
            worktree_create_failure(&in_use_without_branch(), 500),
            WorktreeCreateFailure::Error("HTTP 500".to_string())
        );
        assert_eq!(
            worktree_create_failure(
                &WorktreeCreateFailureData {
                    error: Some("nope".to_string()),
                    ..Default::default()
                },
                500
            ),
            WorktreeCreateFailure::Error("nope".to_string())
        );
    }

    fn in_use_without_branch() -> WorktreeCreateFailureData {
        WorktreeCreateFailureData {
            code: Some("branch_in_use".to_string()),
            ..Default::default()
        }
    }

    #[test]
    fn a_family_delete_is_one_request_and_its_drafts_follow() {
        assert_eq!(
            delete_family_url("550e8400-e29b-41d4-a716-446655440000"),
            "/api/sessions/550e8400-e29b-41d4-a716-446655440000"
        );
        assert_eq!(encode_uri_component("a b/c"), "a%20b%2Fc");
        assert_eq!(encode_uri_component("a-b_c.d~e"), "a-b_c.d~e");
        assert_eq!(
            cleared_draft_ids("root", &["child".to_string()]),
            vec!["root".to_string(), "child".to_string()]
        );
    }

    #[test]
    fn a_project_delete_is_sent_in_parts() {
        let ids: Vec<String> = (0..PROJECT_DELETE_IDS_PER_REQUEST + 2)
            .map(|index| format!("id{}", index))
            .collect();
        let parts = delete_project_parts(&ids);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].len(), PROJECT_DELETE_IDS_PER_REQUEST);
        assert_eq!(parts[1].len(), 2);
        assert_eq!(
            delete_project_body(&["a".to_string(), "b".to_string()]),
            "{\"ids\":[\"a\",\"b\"]}"
        );
    }

    #[test]
    fn a_refused_part_ends_the_run_with_the_error() {
        let mut outcome = ProjectSessionsDeleteOutcome::default();
        let part = vec!["a".to_string(), "b".to_string()];
        let data = JsonValue::Object(vec![
            (
                "deleted".to_string(),
                JsonValue::Array(vec![JsonValue::Text("a".to_string())]),
            ),
            (
                "running".to_string(),
                JsonValue::Array(vec![JsonValue::Text("b".to_string())]),
            ),
        ]);
        assert!(absorb_delete_project_response(
            &mut outcome,
            &part,
            true,
            200,
            Some(&data),
            None
        ));
        assert_eq!(outcome.deleted, vec!["a".to_string()]);
        assert_eq!(outcome.deleted_roots, vec!["a".to_string()]);
        assert_eq!(outcome.running, vec!["b".to_string()]);
        assert_eq!(outcome.error, None);

        // A refused part: the error is reported, the run ends.
        let mut refused = ProjectSessionsDeleteOutcome::default();
        let error_body = JsonValue::Object(vec![(
            "error".to_string(),
            JsonValue::Text("boom".to_string()),
        )]);
        assert!(!absorb_delete_project_response(
            &mut refused,
            &part,
            false,
            500,
            Some(&error_body),
            None
        ));
        assert_eq!(refused.error.as_deref(), Some("boom"));
        // No body: `HTTP <status>`.
        assert!(!absorb_delete_project_response(
            &mut refused,
            &part,
            false,
            500,
            None,
            None
        ));
        assert_eq!(refused.error.as_deref(), Some("HTTP 500"));
        // A caught error is the message.
        assert!(!absorb_delete_project_response(
            &mut refused,
            &part,
            true,
            200,
            None,
            Some("offline")
        ));
        assert_eq!(refused.error.as_deref(), Some("offline"));
        // ok but no `deleted` array is refused as well.
        let mut odd = ProjectSessionsDeleteOutcome::default();
        assert!(!absorb_delete_project_response(
            &mut odd,
            &part,
            true,
            200,
            Some(&JsonValue::Object(Vec::new())),
            None
        ));
        assert_eq!(odd.error.as_deref(), Some("HTTP 200"));
    }
}
