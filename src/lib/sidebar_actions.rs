//! Translated from pi-web lib/sidebar-actions.ts, data and all: what a session
//! row's menu offers (and a project group's name entries), as plain data the
//! sidebar turns into labelled items. Pure, so the rules are testable without
//! a DOM: nothing disk-backed for a transient session; archive disabled while a
//! family runs; fork leaves the source untouched so it is offered everywhere
//! (while the family runs and from the archive too); Insert into chat only adds
//! a chip to the open composer so it is offered everywhere a saved session is,
//! beside Open in new tab; Open in new tab only navigates, after the actions
//! that manage the session and before Delete; never first (a menu's first item
//! takes focus when it opens, so Enter right after opening would leave the
//! tab).
//! `SessionMenuActionId` (11 ids), `SessionMenuEntry` (action with id,
//! shortcut and optional `disabledReason: "running"`, or separator),
//! `sessionMenuEntries(context, status)` — transient → `[]`; archive →
//! unarchive(A), pin(P), rename(R), fork(F), insert-into-chat(I), open-new-tab
//! (T), separator, delete(D); pinned → unpin(P) else pin(P); rename(R); fork
//! (F); `status.unread ? mark-read : mark-unread`(U); archive(A) disabled for
//! `running`; insert-into-chat(I); open-new-tab(T); separator; delete(D);
//! `projectNameMenuEntries(project)` — `customName === null` →
//! `["rename-project"]`, else `["rename-project", "reset-project-name"]`;
//! `projectRenameRequest(project, value)` — the trimmed value; equal to
//! `project.name` → null; clear when empty or equal to `projectNameOf(root)`;
//! clearing when `customName === null` → null; else `{ action:
//! "rename-project", projectKey: key, name: clear ? null : name }`;
//! `forkFailureMessage(code, error)` — not_found → `sidebar.forkNotFound`,
//! unsaved → `sidebar.forkUnsaved`, empty → `sidebar.forkEmpty`, subagent or
//! request-denied → `sidebar.forkUnavailable`, else `sidebar.forkFailed` with
//! `{ error }`; `worktreeCreateFailure(data, status)` — `branch_in_use` →
//! `sidebar.worktreeBranchInUse`, `branch_worktree_missing` →
//! `sidebar.worktreeBranchMissing`, with a key only when `branch` and
//! `worktreePath` are present (`{ branch, path }`), else `{ error: data.error
//! ?? "HTTP <status>" }`; `PROJECT_DELETE_IDS_PER_REQUEST = 500`;
//! `deleteSessionFamily(family, fetch, onDeleted)` — DELETE
//! `/api/sessions/<encodeURIComponent(id)>`; a successful response clears the
//! drafts of the root and every subagent, then `onDeleted(root id)` is called
//! either way; `deleteProjectSessions(ids, fetch)` — parts of 500, one request
//! at a time to POST `/api/sessions/delete` with `{ ids }`; a response whose
//! status is not ok or whose `deleted` is not an array sets `error = error ??
//! "HTTP <status>"` and ends the run; else the deleted ids are added, the part's
//! ids that were deleted go to `deletedRoots`, and `running` is added; a thrown
//! fetch sets `error = errorMessage(error)` and ends the run.
//!
//! TODO(untranslated): `fetch` — the network; the request shapes, the batching
//! and every message key are here.
//! Integration: `MessageKey` (lib/i18n/types.ts), `clearDraft`
//! (lib/draft-store.ts), `SessionFamily` (lib/session-family.ts),
//! `projectNameOf`/`SidebarFamilyStatus`/`SidebarProject`
//! (lib/session-tree.ts), `SessionUiStateRequest` (lib/session-ui-state-shared.ts)
//! and `errorMessage` (lib/errors.ts) are passed in or modelled here.

pub const MODULE: &str = "lib/sidebar-actions.ts";

/// Root ids per POST `/api/sessions/delete`.
pub const PROJECT_DELETE_IDS_PER_REQUEST: usize = 500;

/// The session row menu's action ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// One menu entry: an action with its shortcut, or a separator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionMenuEntry {
    Action {
        id: SessionMenuActionId,
        shortcut: &'static str,
        disabled_reason: Option<&'static str>,
    },
    Separator,
}

fn action(id: SessionMenuActionId, shortcut: &'static str) -> SessionMenuEntry {
    SessionMenuEntry::Action {
        id,
        shortcut,
        disabled_reason: None,
    }
}

/// The session row's context in the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionContext {
    All,
    Pinned,
    Archive,
}

/// The family status fields the menu reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SidebarFamilyStatus {
    pub transient: bool,
    pub unread: bool,
    pub running: bool,
}

/// `sessionMenuEntries(context, status)`.
pub fn session_menu_entries(
    context: SessionContext,
    status: SidebarFamilyStatus,
) -> Vec<SessionMenuEntry> {
    // A transient session has no file yet, so it gets none.
    if status.transient {
        return Vec::new();
    }
    let open_new_tab = action(SessionMenuActionId::OpenNewTab, "T");
    if context == SessionContext::Archive {
        // In the archive view, Pin also restores (pin and archive exclude each
        // other).
        return vec![
            action(SessionMenuActionId::Unarchive, "A"),
            action(SessionMenuActionId::Pin, "P"),
            action(SessionMenuActionId::Rename, "R"),
            action(SessionMenuActionId::Fork, "F"),
            action(SessionMenuActionId::InsertIntoChat, "I"),
            open_new_tab,
            SessionMenuEntry::Separator,
            action(SessionMenuActionId::Delete, "D"),
        ];
    }
    let pin_id = if context == SessionContext::Pinned {
        SessionMenuActionId::Unpin
    } else {
        SessionMenuActionId::Pin
    };
    let archive = if status.running {
        // A running family would come straight back: archiving waits for the
        // run.
        SessionMenuEntry::Action {
            id: SessionMenuActionId::Archive,
            shortcut: "A",
            disabled_reason: Some("running"),
        }
    } else {
        action(SessionMenuActionId::Archive, "A")
    };
    vec![
        action(pin_id, "P"),
        action(SessionMenuActionId::Rename, "R"),
        action(SessionMenuActionId::Fork, "F"),
        action(
            if status.unread {
                SessionMenuActionId::MarkRead
            } else {
                SessionMenuActionId::MarkUnread
            },
            "U",
        ),
        archive,
        action(SessionMenuActionId::InsertIntoChat, "I"),
        open_new_tab,
        SessionMenuEntry::Separator,
        action(SessionMenuActionId::Delete, "D"),
    ]
}

/// The group menu's name action ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectNameActionId {
    RenameProject,
    ResetProjectName,
}

impl ProjectNameActionId {
    pub fn as_str(self) -> &'static str {
        match self {
            ProjectNameActionId::RenameProject => "rename-project",
            ProjectNameActionId::ResetProjectName => "reset-project-name",
        }
    }
}

/// `projectNameMenuEntries(project)`: Rename…, and Reset name while the
/// project has a display name of its own.
pub fn project_name_menu_entries(custom_name: Option<&str>) -> Vec<ProjectNameActionId> {
    match custom_name {
        None => vec![ProjectNameActionId::RenameProject],
        Some(_) => vec![
            ProjectNameActionId::RenameProject,
            ProjectNameActionId::ResetProjectName,
        ],
    }
}

/// The rename request a group header's rename saves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameProjectRequest {
    pub action: &'static str,
    pub project_key: String,
    pub name: Option<String>,
}

/// `projectRenameRequest(project, value)`: what a rename saves, or `None` when
/// it changes nothing.
pub fn project_rename_request(
    project_key: &str,
    project_root: &str,
    project_name: &str,
    custom_name: Option<&str>,
    value: &str,
    project_name_of: impl Fn(&str) -> String,
) -> Option<RenameProjectRequest> {
    let name = value.trim();
    if name == project_name {
        return None;
    }
    let clear = name.is_empty() || name == project_name_of(project_root);
    // Empty, or the folder's own name, clears the display name; a name equal
    // to the folder's would only hide that it is one.
    if clear && custom_name.is_none() {
        return None;
    }
    Some(RenameProjectRequest {
        action: "rename-project",
        project_key: project_key.to_string(),
        name: if clear {
            None
        } else {
            Some(name.to_string())
        },
    })
}

/// `forkFailureMessage(code, error)`: the toast for a refused fork, as a
/// message key and its parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForkFailureMessage {
    pub key: &'static str,
    pub error: Option<String>,
}

pub fn fork_failure_message(code: Option<&str>, error: &str) -> ForkFailureMessage {
    match code {
        Some("not_found") => ForkFailureMessage {
            key: "sidebar.forkNotFound",
            error: None,
        },
        Some("unsaved") => ForkFailureMessage {
            key: "sidebar.forkUnsaved",
            error: None,
        },
        Some("empty") => ForkFailureMessage {
            key: "sidebar.forkEmpty",
            error: None,
        },
        Some("subagent") | Some("request-denied") => ForkFailureMessage {
            key: "sidebar.forkUnavailable",
            error: None,
        },
        _ => ForkFailureMessage {
            key: "sidebar.forkFailed",
            error: Some(error.to_string()),
        },
    }
}

/// The body of a refused `POST /api/worktrees`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorktreeErrorBody {
    pub error: Option<String>,
    pub code: Option<String>,
    pub branch: Option<String>,
    pub worktree_path: Option<String>,
}

/// The answer to a refused "New worktree…".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeCreateFailure {
    Message {
        key: &'static str,
        branch: String,
        path: String,
    },
    Error(String),
}

/// `worktreeCreateFailure(data, status)`.
pub fn worktree_create_failure(
    data: &WorktreeErrorBody,
    status: u16,
) -> WorktreeCreateFailure {
    let key = match data.code.as_deref() {
        Some("branch_in_use") => Some("sidebar.worktreeBranchInUse"),
        Some("branch_worktree_missing") => Some("sidebar.worktreeBranchMissing"),
        _ => None,
    };
    // `data.branch && data.worktreePath`: an empty string is falsy and falls
    // back to the server's error text.
    if let (Some(key), Some(branch), Some(path)) = (
        key,
        data.branch.as_ref().filter(|branch| !branch.is_empty()),
        data.worktree_path.as_ref().filter(|path| !path.is_empty()),
    ) {
        return WorktreeCreateFailure::Message {
            key,
            branch: branch.clone(),
            path: path.clone(),
        };
    }
    WorktreeCreateFailure::Error(
        data.error
            .clone()
            .unwrap_or_else(|| format!("HTTP {status}")),
    )
}

/// The session family a delete covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionFamily {
    pub root_id: String,
    pub subagent_ids: Vec<String>,
}

/// `deleteSessionFamily`'s decisions: the URL called; a successful response
/// clears the drafts of the root and every subagent, and `on_deleted` hears
/// the root either way.
pub fn delete_session_family(
    family: &SessionFamily,
    mut delete_call: impl FnMut(&str) -> bool,
    mut clear_draft: impl FnMut(&str),
    mut on_deleted: impl FnMut(&str),
) {
    let url = format!("/api/sessions/{}", encode_uri_component(&family.root_id));
    let ok = delete_call(&url);
    if ok {
        clear_draft(&family.root_id);
        for id in &family.subagent_ids {
            clear_draft(id);
        }
    }
    on_deleted(&family.root_id);
}

/// `encodeURIComponent`.
pub fn encode_uri_component(value: &str) -> String {
    const UNRESERVED: &[u8] = b"-_.!~*'()";
    let mut out = String::new();
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || UNRESERVED.contains(byte) {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// What a project's "Delete all sessions" did, summed over its requests.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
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

/// The answer of one `POST /api/sessions/delete`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteSessionsResponse {
    pub ok: bool,
    pub status: u16,
    pub deleted: Option<Vec<String>>,
    pub running: Vec<String>,
    pub error: Option<String>,
}

/// `deleteProjectSessions(ids, fetch)`: the parts of 500, one request at a
/// time; a refused part ends the run with what was deleted until then.
pub fn delete_project_sessions(
    ids: &[String],
    mut post: impl FnMut(&[String]) -> Result<DeleteSessionsResponse, String>,
) -> ProjectSessionsDeleteOutcome {
    let mut outcome = ProjectSessionsDeleteOutcome::default();
    let mut start = 0usize;
    while start < ids.len() {
        let end = (start + PROJECT_DELETE_IDS_PER_REQUEST).min(ids.len());
        let part: Vec<String> = ids[start..end].to_vec();
        match post(&part) {
            Ok(response) => {
                let deleted = match response.deleted {
                    Some(deleted) if response.ok => deleted,
                    _ => {
                        outcome.error = Some(
                            response
                                .error
                                .unwrap_or_else(|| format!("HTTP {}", response.status)),
                        );
                        break;
                    }
                };
                outcome.deleted.extend(deleted.iter().cloned());
                for id in &part {
                    if deleted.contains(id) {
                        outcome.deleted_roots.push(id.clone());
                    }
                }
                outcome.running.extend(response.running);
            }
            Err(message) => {
                outcome.error = Some(message);
                break;
            }
        }
        start += PROJECT_DELETE_IDS_PER_REQUEST;
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(entries: &[SessionMenuEntry]) -> Vec<(String, &'static str, Option<&'static str>)> {
        entries
            .iter()
            .filter_map(|entry| match entry {
                SessionMenuEntry::Action {
                    id,
                    shortcut,
                    disabled_reason,
                } => Some((id.as_str().to_string(), *shortcut, *disabled_reason)),
                SessionMenuEntry::Separator => None,
            })
            .collect()
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(PROJECT_DELETE_IDS_PER_REQUEST, 500);
        assert_eq!(SessionMenuActionId::OpenNewTab.as_str(), "open-new-tab");
        assert_eq!(SessionMenuActionId::Delete.as_str(), "delete");
        assert_eq!(ProjectNameActionId::ResetProjectName.as_str(), "reset-project-name");
    }

    #[test]
    fn a_transient_session_has_no_menu() {
        let status = SidebarFamilyStatus {
            transient: true,
            unread: false,
            running: false,
        };
        assert!(session_menu_entries(SessionContext::All, status).is_empty());
    }

    #[test]
    fn the_archive_menu_matches_source() {
        let status = SidebarFamilyStatus::default();
        let entries = session_menu_entries(SessionContext::Archive, status);
        let list = ids(&entries);
        let order: Vec<&str> = list.iter().map(|(id, _, _)| id.as_str()).collect();
        assert_eq!(
            order,
            vec![
                "unarchive",
                "pin",
                "rename",
                "fork",
                "insert-into-chat",
                "open-new-tab",
                "delete"
            ]
        );
        // The separator sits right before delete.
        assert_eq!(entries[6], SessionMenuEntry::Separator);
        // Every shortcut matches.
        let shortcuts: Vec<&str> = list.iter().map(|(_, shortcut, _)| *shortcut).collect();
        assert_eq!(shortcuts, vec!["A", "P", "R", "F", "I", "T", "D"]);
        // Nothing is disabled in the archive.
        assert!(list.iter().all(|(_, _, disabled)| disabled.is_none()));
    }

    #[test]
    fn the_all_menu_matches_source() {
        let entries = session_menu_entries(
            SessionContext::All,
            SidebarFamilyStatus {
                transient: false,
                unread: false,
                running: false,
            },
        );
        let list = ids(&entries);
        let order: Vec<&str> = list.iter().map(|(id, _, _)| id.as_str()).collect();
        assert_eq!(
            order,
            vec![
                "pin",
                "rename",
                "fork",
                "mark-unread",
                "archive",
                "insert-into-chat",
                "open-new-tab",
                "delete"
            ]
        );
        assert_eq!(entries[7], SessionMenuEntry::Separator);
    }

    #[test]
    fn a_pinned_unread_running_session_changes_three_entries() {
        let entries = session_menu_entries(
            SessionContext::Pinned,
            SidebarFamilyStatus {
                transient: false,
                unread: true,
                running: true,
            },
        );
        let list = ids(&entries);
        let order: Vec<&str> = list.iter().map(|(id, _, _)| id.as_str()).collect();
        // Pinned: unpin. Unread: mark-read. Running: archive disabled.
        assert_eq!(order[0], "unpin");
        assert_eq!(order[3], "mark-read");
        assert_eq!(list[4].0, "archive");
        assert_eq!(list[4].2, Some("running"));
        // Shortcuts stay: P, R, F, U, A, I, T, D.
        let shortcuts: Vec<&str> = list.iter().map(|(_, shortcut, _)| *shortcut).collect();
        assert_eq!(shortcuts, vec!["P", "R", "F", "U", "A", "I", "T", "D"]);
    }

    #[test]
    fn the_project_name_menu_matches_source() {
        assert_eq!(
            project_name_menu_entries(None),
            vec![ProjectNameActionId::RenameProject]
        );
        assert_eq!(
            project_name_menu_entries(Some("My repo")),
            vec![
                ProjectNameActionId::RenameProject,
                ProjectNameActionId::ResetProjectName
            ]
        );
    }

    #[test]
    fn the_rename_request_matches_source() {
        let name_of = |root: &str| root.rsplit('/').next().unwrap_or("").to_string();
        // Unchanged: nothing to save.
        assert_eq!(
            project_rename_request("k", "/repo/pi-web", "pi-web", Some("Mine"), "pi-web", name_of),
            None
        );
        // An untouched field with a custom name saves nothing.
        assert_eq!(
            project_rename_request("k", "/repo/pi-web", "Mine", Some("Mine"), "Mine", name_of),
            None
        );
        // A new name: saved trimmed.
        assert_eq!(
            project_rename_request("k", "/repo/pi-web", "pi-web", None, "  New name  ", name_of),
            Some(RenameProjectRequest {
                action: "rename-project",
                project_key: "k".to_string(),
                name: Some("New name".to_string())
            })
        );
        // Empty clears a custom name.
        assert_eq!(
            project_rename_request("k", "/repo/pi-web", "Mine", Some("Mine"), "   ", name_of),
            Some(RenameProjectRequest {
                action: "rename-project",
                project_key: "k".to_string(),
                name: None
            })
        );
        // The folder's own name clears a custom name too.
        assert_eq!(
            project_rename_request("k", "/repo/pi-web", "Mine", Some("Mine"), "pi-web", name_of),
            Some(RenameProjectRequest {
                action: "rename-project",
                project_key: "k".to_string(),
                name: None
            })
        );
        // Clearing with no custom name: nothing to save.
        assert_eq!(
            project_rename_request("k", "/repo/pi-web", "pi-web", None, "pi-web", name_of),
            None
        );
    }

    #[test]
    fn the_fork_failure_messages_match_source() {
        assert_eq!(
            fork_failure_message(Some("not_found"), "x").key,
            "sidebar.forkNotFound"
        );
        assert_eq!(
            fork_failure_message(Some("unsaved"), "x").key,
            "sidebar.forkUnsaved"
        );
        assert_eq!(
            fork_failure_message(Some("empty"), "x").key,
            "sidebar.forkEmpty"
        );
        assert_eq!(
            fork_failure_message(Some("subagent"), "x").key,
            "sidebar.forkUnavailable"
        );
        assert_eq!(
            fork_failure_message(Some("request-denied"), "x").key,
            "sidebar.forkUnavailable"
        );
        let other = fork_failure_message(None, "boom");
        assert_eq!(other.key, "sidebar.forkFailed");
        assert_eq!(other.error.as_deref(), Some("boom"));
    }

    #[test]
    fn the_worktree_failure_matches_source() {
        // A branch another worktree has checked out: the message names it.
        let data = WorktreeErrorBody {
            code: Some("branch_in_use".into()),
            branch: Some("feature".into()),
            worktree_path: Some("/repo-wt".into()),
            error: Some("in use".into()),
        };
        assert_eq!(
            worktree_create_failure(&data, 409),
            WorktreeCreateFailure::Message {
                key: "sidebar.worktreeBranchInUse",
                branch: "feature".into(),
                path: "/repo-wt".into()
            }
        );
        // A missing worktree folder.
        let data = WorktreeErrorBody {
            code: Some("branch_worktree_missing".into()),
            branch: Some("feature".into()),
            worktree_path: Some("/repo-wt".into()),
            error: None,
        };
        assert_eq!(
            worktree_create_failure(&data, 409),
            WorktreeCreateFailure::Message {
                key: "sidebar.worktreeBranchMissing",
                branch: "feature".into(),
                path: "/repo-wt".into()
            }
        );
        // A code without the fields: the server's error.
        let data = WorktreeErrorBody {
            code: Some("branch_in_use".into()),
            branch: Some("feature".into()),
            worktree_path: None,
            error: Some("boom".into()),
        };
        assert_eq!(
            worktree_create_failure(&data, 409),
            WorktreeCreateFailure::Error("boom".into())
        );
        // No error text: the HTTP status.
        let data = WorktreeErrorBody::default();
        assert_eq!(
            worktree_create_failure(&data, 500),
            WorktreeCreateFailure::Error("HTTP 500".into())
        );
    }

    #[test]
    fn deleting_a_family_clears_drafts_only_on_success() {
        let family = SessionFamily {
            root_id: "root".into(),
            subagent_ids: vec!["sub1".into(), "sub2".into()],
        };
        // Success: every draft is cleared, onDeleted hears the root.
        let mut cleared: Vec<String> = Vec::new();
        let mut deleted: Vec<String> = Vec::new();
        let mut url_called = String::new();
        delete_session_family(
            &family,
            |url| {
                url_called = url.to_string();
                true
            },
            |id| cleared.push(id.to_string()),
            |id| deleted.push(id.to_string()),
        );
        assert_eq!(url_called, "/api/sessions/root");
        assert_eq!(cleared, vec!["root", "sub1", "sub2"]);
        assert_eq!(deleted, vec!["root"]);

        // Failure: no drafts cleared, onDeleted still hears the root.
        let mut cleared: Vec<String> = Vec::new();
        let mut deleted: Vec<String> = Vec::new();
        delete_session_family(
            &family,
            |_| false,
            |id| cleared.push(id.to_string()),
            |id| deleted.push(id.to_string()),
        );
        assert!(cleared.is_empty());
        assert_eq!(deleted, vec!["root"]);
    }

    #[test]
    fn the_project_delete_batches_by_500() {
        let ids: Vec<String> = (0..1200).map(|i| format!("s{i}")).collect();
        let mut batches: Vec<usize> = Vec::new();
        let outcome = delete_project_sessions(&ids, |part| {
            batches.push(part.len());
            Ok(DeleteSessionsResponse {
                ok: true,
                status: 200,
                deleted: Some(part.to_vec()),
                running: vec![],
                error: None,
            })
        });
        assert_eq!(batches, vec![500, 500, 200]);
        assert_eq!(outcome.deleted.len(), 1200);
        assert_eq!(outcome.deleted_roots.len(), 1200);
        assert_eq!(outcome.error, None);
    }

    #[test]
    fn a_refused_part_keeps_what_was_deleted_and_reports() {
        let ids: Vec<String> = (0..700).map(|i| format!("s{i}")).collect();
        let mut calls = 0;
        let outcome = delete_project_sessions(&ids, |part| {
            calls += 1;
            if calls == 1 {
                // Only some of the roots were deleted; one is still running.
                Ok(DeleteSessionsResponse {
                    ok: true,
                    status: 200,
                    deleted: Some(vec![part[0].clone(), "sub".to_string()]),
                    running: vec![part[1].clone()],
                    error: None,
                })
            } else {
                Ok(DeleteSessionsResponse {
                    ok: false,
                    status: 500,
                    deleted: None,
                    running: vec![],
                    error: Some("server down".into()),
                })
            }
        });
        // The second part failed: the run ended there.
        assert_eq!(calls, 2);
        assert_eq!(outcome.deleted, vec!["s0", "sub"]);
        assert_eq!(outcome.deleted_roots, vec!["s0"]);
        assert_eq!(outcome.running, vec!["s1"]);
        assert_eq!(outcome.error.as_deref(), Some("server down"));
    }

    #[test]
    fn a_thrown_fetch_reports_the_error_message() {
        let ids: Vec<String> = vec!["s0".into()];
        let outcome = delete_project_sessions(&ids, |_| Err("network down".into()));
        assert_eq!(outcome.error.as_deref(), Some("network down"));
        assert!(outcome.deleted.is_empty());
        // A failed status with no error text shows the HTTP status.
        let outcome = delete_project_sessions(&ids, |_| {
            Ok(DeleteSessionsResponse {
                ok: false,
                status: 503,
                deleted: Some(vec!["s0".into()]),
                running: vec![],
                error: None,
            })
        });
        assert_eq!(outcome.error.as_deref(), Some("HTTP 503"));
        assert!(outcome.deleted.is_empty());
    }
}

#[cfg(test)]
mod sidebar_actions_depth_tests {
    use super::*;

    #[test]
    fn worktree_failures_need_a_nonempty_branch_and_path() {
        let body = |branch: &str, path: &str| WorktreeErrorBody {
            error: Some("raw".into()),
            code: Some("branch_in_use".into()),
            branch: Some(branch.into()),
            worktree_path: Some(path.into()),
        };
        assert_eq!(
            worktree_create_failure(&body("b", "/p"), 409),
            WorktreeCreateFailure::Message {
                key: "sidebar.worktreeBranchInUse",
                branch: "b".into(),
                path: "/p".into()
            }
        );
        assert_eq!(
            worktree_create_failure(&body("", "/p"), 409),
            WorktreeCreateFailure::Error("raw".into())
        );
        assert_eq!(
            worktree_create_failure(&body("b", ""), 409),
            WorktreeCreateFailure::Error("raw".into())
        );
        // An unknown code is the server's error, or the status.
        let unknown = WorktreeErrorBody {
            code: Some("other".into()),
            ..body("b", "/p")
        };
        assert_eq!(
            worktree_create_failure(&unknown, 400),
            WorktreeCreateFailure::Error("raw".into())
        );
        assert_eq!(
            worktree_create_failure(&WorktreeErrorBody::default(), 400),
            WorktreeCreateFailure::Error("HTTP 400".into())
        );
    }

    #[test]
    fn a_rename_that_matches_the_shown_name_saves_nothing() {
        let name_of = |root: &str| root.rsplit('/').next().unwrap_or(root).to_string();
        assert_eq!(
            project_rename_request("k", "/a/repo", "repo", None, "repo", name_of),
            None
        );
        // Clearing when there is no custom name is a no-op.
        assert_eq!(
            project_rename_request("k", "/a/repo", "repo", None, "  ", name_of),
            None
        );
        // Clearing a custom name writes null.
        let cleared = project_rename_request("k", "/a/repo", "mine", Some("mine"), "", name_of)
            .unwrap();
        assert_eq!(cleared.name, None);
        // The folder's own name clears it too.
        let cleared =
            project_rename_request("k", "/a/repo", "mine", Some("mine"), "repo", name_of).unwrap();
        assert_eq!(cleared.name, None);
        // A new name is trimmed and kept.
        let kept = project_rename_request("k", "/a/repo", "repo", None, "  New  ", name_of)
            .unwrap();
        assert_eq!(kept.name.as_deref(), Some("New"));
        assert_eq!(kept.action, "rename-project");
    }

    #[test]
    fn the_group_name_menu_offers_reset_only_with_a_custom_name() {
        assert_eq!(
            project_name_menu_entries(None),
            vec![ProjectNameActionId::RenameProject]
        );
        assert_eq!(
            project_name_menu_entries(Some("Mine")),
            vec![
                ProjectNameActionId::RenameProject,
                ProjectNameActionId::ResetProjectName
            ]
        );
        assert_eq!(
            ProjectNameActionId::ResetProjectName.as_str(),
            "reset-project-name"
        );
    }

    #[test]
    fn every_fork_refusal_code_maps_to_its_key() {
        assert_eq!(fork_failure_message(Some("not_found"), "e").key, "sidebar.forkNotFound");
        assert_eq!(fork_failure_message(Some("unsaved"), "e").key, "sidebar.forkUnsaved");
        assert_eq!(fork_failure_message(Some("empty"), "e").key, "sidebar.forkEmpty");
        assert_eq!(fork_failure_message(Some("subagent"), "e").key, "sidebar.forkUnavailable");
        assert_eq!(
            fork_failure_message(Some("request-denied"), "e").key,
            "sidebar.forkUnavailable"
        );
        let fallback = fork_failure_message(None, "boom");
        assert_eq!(fallback.key, "sidebar.forkFailed");
        assert_eq!(fallback.error.as_deref(), Some("boom"));
    }

    #[test]
    fn deleting_a_family_clears_drafts_only_on_a_success_and_always_reports() {
        let family = SessionFamily {
            root_id: "r/1".into(),
            subagent_ids: vec!["s1".into(), "s2".into()],
        };
        let mut urls = Vec::new();
        let mut cleared = Vec::new();
        let mut reported = Vec::new();
        delete_session_family(
            &family,
            |url| {
                urls.push(url.to_string());
                true
            },
            |id| cleared.push(id.to_string()),
            |id| reported.push(id.to_string()),
        );
        assert_eq!(urls, vec!["/api/sessions/r%2F1"]);
        assert_eq!(cleared, vec!["r/1", "s1", "s2"]);
        assert_eq!(reported, vec!["r/1"]);

        let mut cleared = Vec::new();
        let mut reported = Vec::new();
        delete_session_family(
            &family,
            |_| false,
            |id| cleared.push(id.to_string()),
            |id| reported.push(id.to_string()),
        );
        assert!(cleared.is_empty());
        assert_eq!(reported, vec!["r/1"]);
    }

    #[test]
    fn a_refused_part_ends_the_project_delete_with_the_earlier_parts_kept() {
        let ids: Vec<String> = (0..PROJECT_DELETE_IDS_PER_REQUEST + 2)
            .map(|index| format!("id{index}"))
            .collect();
        let mut requests = 0;
        let outcome = delete_project_sessions(&ids, |part| {
            requests += 1;
            if requests == 1 {
                Ok(DeleteSessionsResponse {
                    ok: true,
                    status: 200,
                    deleted: Some(part.to_vec()),
                    running: Vec::new(),
                    error: None,
                })
            } else {
                Ok(DeleteSessionsResponse {
                    ok: false,
                    status: 500,
                    deleted: Some(Vec::new()),
                    running: Vec::new(),
                    error: None,
                })
            }
        });
        assert_eq!(requests, 2);
        assert_eq!(outcome.deleted.len(), PROJECT_DELETE_IDS_PER_REQUEST);
        assert_eq!(outcome.deleted_roots.len(), PROJECT_DELETE_IDS_PER_REQUEST);
        assert_eq!(outcome.error.as_deref(), Some("HTTP 500"));
    }

    #[test]
    fn a_part_whose_deleted_field_is_not_an_array_is_a_failure() {
        let outcome = delete_project_sessions(&["a".to_string()], |_| {
            Ok(DeleteSessionsResponse {
                ok: true,
                status: 200,
                deleted: None,
                running: Vec::new(),
                error: Some("bad body".into()),
            })
        });
        assert_eq!(outcome.error.as_deref(), Some("bad body"));
        assert!(outcome.deleted.is_empty());
    }
}
