//! Translated from pi-web lib/session-family.ts, function by function.
//!
//! A session's family: its root (a visible main/fork session) and every hidden
//! member — subagent runs and side chats (ADR 0007). `SessionInfo` here is the part
//! of `types.ts`'s `SessionInfo` these functions read; the full record (cwd,
//! messageCount, projectRoot, branch, …) lives in the shared model.

/// The hidden message at the end of a side chat's inherited history; the chat
/// draws its line there.
pub const SIDE_BOUNDARY_MESSAGE_TYPE: &str = "pi-web:side-boundary";

/// The name a side chat starts with, until its first question replaces it.
pub const SIDE_SESSION_NAME: &str = "Side chat";

/// The longest side-chat name, in code points.
pub const SIDE_NAME_MAX_LENGTH: usize = 40;

/// `SubagentSessionStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentSessionStatus {
    Starting,
    Queued,
    Running,
    Completed,
    Failed,
    Aborted,
    Interrupted,
}

impl SubagentSessionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            SubagentSessionStatus::Starting => "starting",
            SubagentSessionStatus::Queued => "queued",
            SubagentSessionStatus::Running => "running",
            SubagentSessionStatus::Completed => "completed",
            SubagentSessionStatus::Failed => "failed",
            SubagentSessionStatus::Aborted => "aborted",
            SubagentSessionStatus::Interrupted => "interrupted",
        }
    }
}

/// `SessionInfo["relation"]`: how a session relates to another one. Forks remain
/// top-level in the UI; subagent and side relations form a visible parent/child
/// tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionRelation {
    Fork {
        origin_session_id: Option<String>,
    },
    Subagent {
        parent_session_id: String,
        profile: String,
        description: String,
        status: SubagentSessionStatus,
    },
    Side {
        parent_session_id: String,
    },
}

impl SessionRelation {
    pub fn parent_session_id(&self) -> Option<&str> {
        match self {
            SessionRelation::Fork { .. } => None,
            SessionRelation::Subagent {
                parent_session_id, ..
            } => Some(parent_session_id),
            SessionRelation::Side { parent_session_id } => Some(parent_session_id),
        }
    }
}

/// The `SessionInfo` fields the family rules read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionInfo {
    pub path: String,
    pub id: String,
    pub cwd: String,
    pub name: Option<String>,
    pub created: String,
    pub modified: String,
    pub message_count: u64,
    pub first_message: String,
    pub relation: Option<SessionRelation>,
    /// `projectRoot`: where the session's project is, after worktrees and subdirectories
    /// were folded into it (`session-reader.ts`).
    pub project_root: Option<String>,
    /// `projectKey`: the project's identity key, when the reader knew it.
    pub project_key: Option<String>,
    /// `transient`: a session that has no file yet.
    pub transient: bool,
    /// `detailsPending`: only the header's stat metadata was read, so its times are not
    /// trusted (see `session_tree::is_family_archived`).
    pub details_pending: bool,
}

/// `{ role?: string; customType?: string }` of a rendered message, for the side
/// chat's boundary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SideHistoryMessage {
    pub role: Option<String>,
    pub custom_type: Option<String>,
}

/// `getSideChatHistoryState()`: collapse a side chat's inherited parent messages by
/// default until the user expands them. `boundary_index` is -1 when no boundary
/// message is present, as the source's `findIndex()` answer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideChatHistoryState {
    pub boundary_index: i64,
    pub has_inherited: bool,
    pub collapsed: bool,
    pub display_offset: i64,
}

pub fn get_side_chat_history_state(
    messages: &[SideHistoryMessage],
    has_earlier_messages: bool,
    expanded: bool,
) -> SideChatHistoryState {
    let boundary_index = messages
        .iter()
        .position(|message| {
            message.role.as_deref() == Some("custom")
                && message.custom_type.as_deref() == Some(SIDE_BOUNDARY_MESSAGE_TYPE)
        })
        .map(|index| index as i64)
        .unwrap_or(-1);
    let has_inherited = boundary_index > 0 || (boundary_index == 0 && has_earlier_messages);
    let collapsed = has_inherited && !expanded;
    SideChatHistoryState {
        boundary_index,
        has_inherited,
        collapsed,
        display_offset: if collapsed { boundary_index } else { 0 },
    }
}

/// `sideChatNameFromText()`: text as a side chat's name — its first line,
/// shortened by code points so a surrogate pair is never split.
pub fn side_chat_name_from_text(text: &str) -> Option<String> {
    let trimmed = text.trim();
    let line = trimmed.split('\n').next().unwrap_or("").trim();
    if line.is_empty() {
        return None;
    }
    let points: Vec<char> = line.chars().collect();
    if points.len() > SIDE_NAME_MAX_LENGTH {
        let kept: String = points.iter().take(SIDE_NAME_MAX_LENGTH).collect();
        Some(format!("{}…", kept.trim_end()))
    } else {
        Some(line.to_string())
    }
}

/// `sideChatNameFrom()`: a side chat's name from a message it is sent. Commands
/// name nothing.
pub fn side_chat_name_from(message: &str) -> Option<String> {
    let text = message.trim();
    if text.starts_with('/') || text.starts_with('!') {
        return None;
    }
    side_chat_name_from_text(text)
}

fn compare_created_then_id(a: &SessionInfo, b: &SessionInfo) -> std::cmp::Ordering {
    // `a.created.localeCompare(b.created) || a.id.localeCompare(b.id)`
    a.created.cmp(&b.created).then_with(|| a.id.cmp(&b.id))
}

/// `sideChatTitle()`: an unnamed side chat has the same number in the tab and the
/// Agents family.
pub fn side_chat_title(session: &SessionInfo, untitled: &str, family: &[SessionInfo]) -> String {
    if let Some(name) = session.name.as_deref() {
        if !name.is_empty() && name != SIDE_SESSION_NAME {
            return name.to_string();
        }
    }
    let mut sides: Vec<&SessionInfo> = family
        .iter()
        .filter(|item| matches!(item.relation.as_ref(), Some(SessionRelation::Side { .. })))
        .collect();
    sides.sort_by(|a, b| compare_created_then_id(a, b));
    match sides.iter().position(|item| item.id == session.id) {
        Some(index) => format!("{} {}", untitled, index + 1),
        None => untitled.to_string(),
    }
}

/// `isHiddenRelation()`: relation kinds that hide a session as a family member
/// instead of a sidebar row.
pub fn is_hidden_relation(relation: Option<&SessionRelation>) -> bool {
    matches!(
        relation,
        Some(SessionRelation::Subagent { .. }) | Some(SessionRelation::Side { .. })
    )
}

/// `interface SessionFamily`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionFamily {
    pub root: SessionInfo,
    /// Every hidden member of the family: subagent runs and side chats.
    pub subagents: Vec<SessionInfo>,
    pub latest_modified: String,
}

/// `resolveFamilyRoots()`: each session id's root id, `None` for a hidden chain
/// that never reaches a visible session. In map insertion order.
pub fn resolve_family_roots(sessions: &[SessionInfo]) -> Vec<(String, Option<String>)> {
    let find = |id: &str| sessions.iter().find(|session| session.id == id);
    let mut roots: Vec<(String, Option<String>)> = Vec::new();

    for session in sessions {
        if roots.iter().any(|(id, _)| id == &session.id) {
            continue;
        }
        let mut path: Vec<String> = Vec::new();
        let mut visited: Vec<String> = Vec::new();
        let mut current_id = session.id.clone();
        let mut root_id: Option<String> = None;

        loop {
            if let Some((_, known)) = roots.iter().find(|(id, _)| id == &current_id) {
                root_id = known.clone();
                break;
            }
            if visited.contains(&current_id) {
                break;
            }
            visited.push(current_id.clone());
            path.push(current_id.clone());
            let Some(current) = find(&current_id) else {
                break;
            };
            if !is_hidden_relation(current.relation.as_ref()) {
                root_id = Some(current.id.clone());
                break;
            }
            match current.relation.as_ref().and_then(SessionRelation::parent_session_id) {
                Some(parent) => current_id = parent.to_string(),
                None => break,
            }
        }

        for id in path {
            roots.push((id, root_id.clone()));
        }
    }

    roots
}

/// `listSessionFamilies()`: groups visible main/fork sessions with every persisted
/// subagent descendant, newest family first.
pub fn list_session_families(sessions: &[SessionInfo]) -> Vec<SessionFamily> {
    let roots_by_session_id = resolve_family_roots(sessions);
    let mut families: Vec<SessionFamily> = Vec::new();

    for session in sessions {
        if is_hidden_relation(session.relation.as_ref()) {
            continue;
        }
        families.push(SessionFamily {
            root: session.clone(),
            subagents: Vec::new(),
            latest_modified: session.modified.clone(),
        });
    }

    for session in sessions {
        if !is_hidden_relation(session.relation.as_ref()) {
            continue;
        }
        let root_id = roots_by_session_id
            .iter()
            .find(|(id, _)| id == &session.id)
            .and_then(|(_, root)| root.clone());
        let Some(root_id) = root_id else { continue };
        let Some(family) = families.iter_mut().find(|family| family.root.id == root_id) else {
            continue;
        };
        family.subagents.push(session.clone());
        if session.modified > family.latest_modified {
            family.latest_modified = session.modified.clone();
        }
    }

    families.sort_by(|a, b| b.latest_modified.cmp(&a.latest_modified));
    families
}

/// `getSessionFamily()`.
pub fn get_session_family(sessions: &[SessionInfo], session_id: Option<&str>) -> Option<SessionFamily> {
    let session_id = session_id.filter(|id| !id.is_empty())?;
    list_session_families(sessions).into_iter().find(|family| {
        family.root.id == session_id
            || family.subagents.iter().any(|session| session.id == session_id)
    })
}

/// `getAgentStripMembers()`: the Agents strip under the chat toolbar (#1658) —
/// while the main chat shows a member of a family other than its root, every member
/// in creation order, so the chips never move as runs start and end. On the root
/// only while the strip is locked and the family has a member; `None` otherwise,
/// and while the main chat shows no family member.
pub fn get_agent_strip_members(
    family: Option<&SessionFamily>,
    selected_session_id: Option<&str>,
    locked: bool,
) -> Option<Vec<SessionInfo>> {
    let family = family?;
    let selected_session_id = selected_session_id.filter(|id| !id.is_empty())?;
    if family.root.id == selected_session_id {
        if !locked || family.subagents.is_empty() {
            return None;
        }
    } else if !family
        .subagents
        .iter()
        .any(|session| session.id == selected_session_id)
    {
        return None;
    }
    let mut members = family.subagents.clone();
    members.sort_by(compare_created_then_id);
    Some(members)
}

/// `countRunningSubagents()`: subagents of a family that the sidebar's running poll
/// lists.
pub fn count_running_subagents(subagents: &[SessionInfo], running_session_ids: &[String]) -> usize {
    subagents
        .iter()
        .filter(|session| running_session_ids.contains(&session.id))
        .count()
}

/// `canDeleteFamilyMember()`: whether the Agents switcher offers Delete on a family
/// member — a side chat always (its run stops with its wrapper), a subagent only
/// once its run has settled. A run still starting, queued or running is part of the
/// parent's turn, so its row shows that instead (#1893).
pub fn can_delete_family_member(session: &SessionInfo, running_session_ids: &[String]) -> bool {
    match session.relation.as_ref() {
        Some(SessionRelation::Side { .. }) => true,
        Some(SessionRelation::Subagent { status, .. }) => {
            if running_session_ids.contains(&session.id) {
                return false;
            }
            !matches!(
                status,
                SubagentSessionStatus::Starting
                    | SubagentSessionStatus::Queued
                    | SubagentSessionStatus::Running
            )
        }
        _ => false,
    }
}

/// `getAgentsBadge()`: the top bar's Agents badge — how many run while any does,
/// else how many there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentsBadge {
    pub count: usize,
    pub running: bool,
}

pub fn get_agents_badge(subagents: &[SessionInfo], running_session_ids: &[String]) -> AgentsBadge {
    let running = count_running_subagents(subagents, running_session_ids);
    if running > 0 {
        AgentsBadge {
            count: running,
            running: true,
        }
    } else {
        AgentsBadge {
            count: subagents.len(),
            running: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, created: &str, modified: &str, relation: Option<SessionRelation>) -> SessionInfo {
        SessionInfo {
            path: format!("/tmp/{}.jsonl", id),
            id: id.into(),
            cwd: "/home/me".into(),
            name: None,
            created: created.into(),
            modified: modified.into(),
            message_count: 1,
            first_message: String::new(),
            relation,
            ..Default::default()
        }
    }

    fn side(id: &str, created: &str, parent: &str) -> SessionInfo {
        session(
            id,
            created,
            created,
            Some(SessionRelation::Side {
                parent_session_id: parent.into(),
            }),
        )
    }

    fn subagent(id: &str, created: &str, parent: &str, status: SubagentSessionStatus) -> SessionInfo {
        session(
            id,
            created,
            created,
            Some(SessionRelation::Subagent {
                parent_session_id: parent.into(),
                profile: "review".into(),
                description: "d".into(),
                status,
            }),
        )
    }

    #[test]
    fn the_boundary_collapses_the_inherited_history() {
        let messages = vec![
            SideHistoryMessage { role: Some("user".into()), custom_type: None },
            SideHistoryMessage {
                role: Some("custom".into()),
                custom_type: Some(SIDE_BOUNDARY_MESSAGE_TYPE.into()),
            },
            SideHistoryMessage { role: Some("user".into()), custom_type: None },
        ];
        let state = get_side_chat_history_state(&messages, false, false);
        assert_eq!(state.boundary_index, 1);
        assert!(state.has_inherited);
        assert!(state.collapsed);
        assert_eq!(state.display_offset, 1);

        let expanded = get_side_chat_history_state(&messages, false, true);
        assert!(!expanded.collapsed);
        assert_eq!(expanded.display_offset, 0);

        let none = get_side_chat_history_state(&messages[2..], false, false);
        assert_eq!(none.boundary_index, -1);
        assert!(!none.has_inherited);
        assert!(!none.collapsed);

        // A boundary first only hides something when earlier messages exist.
        let first = get_side_chat_history_state(&messages[1..2], false, false);
        assert!(!first.has_inherited);
        let first_with_earlier = get_side_chat_history_state(&messages[1..2], true, false);
        assert!(first_with_earlier.has_inherited);
        assert_eq!(first_with_earlier.display_offset, 0);
    }

    #[test]
    fn a_side_chat_name_is_its_first_line_and_commands_name_nothing() {
        assert_eq!(side_chat_name_from_text("Fix the bug\nmore"), Some("Fix the bug".into()));
        assert_eq!(side_chat_name_from_text("   "), None);
        assert_eq!(side_chat_name_from("/clear"), None);
        assert_eq!(side_chat_name_from("!ls"), None);
        assert_eq!(side_chat_name_from("hello"), Some("hello".into()));
        let long = "x".repeat(50);
        let name = side_chat_name_from_text(&long).unwrap();
        assert_eq!(name.chars().count(), SIDE_NAME_MAX_LENGTH + 1);
        assert!(name.ends_with('…'));
    }

    #[test]
    fn an_unnamed_side_chat_is_numbered_in_creation_order() {
        let family = vec![
            side("s2", "2026-01-02", "root"),
            side("s1", "2026-01-01", "root"),
        ];
        assert_eq!(
            side_chat_title(&family[0], "Side chat", &family),
            "Side chat 2"
        );
        assert_eq!(
            side_chat_title(&family[1], "Side chat", &family),
            "Side chat 1"
        );
        let mut named = family[0].clone();
        named.name = Some("Named".into());
        assert_eq!(side_chat_title(&named, "Side chat", &family), "Named");
        let mut default_named = family[0].clone();
        default_named.name = Some(SIDE_SESSION_NAME.into());
        assert_eq!(
            side_chat_title(&default_named, "Side chat", &family),
            "Side chat 2"
        );
        let outside = side("s9", "2026-01-03", "root");
        assert_eq!(side_chat_title(&outside, "Side chat", &family), "Side chat");
    }

    #[test]
    fn families_group_hidden_descendants_under_their_root() {
        let sessions = vec![
            session("root", "2026-01-01", "2026-01-05", None),
            subagent("sub1", "2026-01-02", "root", SubagentSessionStatus::Completed),
            side("side1", "2026-01-03", "root"),
            // A subagent of a subagent still lands in the same family.
            subagent("sub2", "2026-01-04", "sub1", SubagentSessionStatus::Completed),
        ];
        let families = list_session_families(&sessions);
        assert_eq!(families.len(), 1);
        assert_eq!(families[0].root.id, "root");
        assert_eq!(
            families[0]
                .subagents
                .iter()
                .map(|session| session.id.as_str())
                .collect::<Vec<_>>(),
            ["sub1", "side1", "sub2"]
        );
        assert_eq!(families[0].latest_modified, "2026-01-05");

        let family = get_session_family(&sessions, Some("sub2")).unwrap();
        assert_eq!(family.root.id, "root");
        assert!(get_session_family(&sessions, Some("missing")).is_none());
        assert!(get_session_family(&sessions, None).is_none());
    }

    #[test]
    fn families_are_ordered_by_their_newest_member() {
        let sessions = vec![
            session("older", "2026-01-01", "2026-01-01", None),
            session("newer", "2026-01-01", "2026-01-02", None),
            side("newer-side", "2026-01-03", "newer"),
        ];
        let families = list_session_families(&sessions);
        assert_eq!(families[0].root.id, "newer");
        assert_eq!(families[0].latest_modified, "2026-01-03");
        assert_eq!(families[1].root.id, "older");
    }

    #[test]
    fn the_strip_shows_members_only_for_a_member_or_a_locked_root() {
        let sessions = vec![
            session("root", "2026-01-01", "2026-01-01", None),
            side("side1", "2026-01-02", "root"),
        ];
        let families = list_session_families(&sessions);
        let family = &families[0];
        assert!(get_agent_strip_members(Some(family), Some("root"), false).is_none());
        assert_eq!(
            get_agent_strip_members(Some(family), Some("root"), true)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            get_agent_strip_members(Some(family), Some("side1"), false)
                .unwrap()[0]
                .id,
            "side1"
        );
        assert!(get_agent_strip_members(Some(family), Some("other"), false).is_none());
        assert!(get_agent_strip_members(None, Some("side1"), false).is_none());
        assert!(get_agent_strip_members(Some(family), None, false).is_none());
    }

    #[test]
    fn delete_is_offered_for_side_chats_and_settled_subagents() {
        let running = vec!["running-sub".to_string()];
        assert!(can_delete_family_member(&side("side1", "2026-01-01", "root"), &running));
        assert!(!can_delete_family_member(
            &subagent("running-sub", "2026-01-01", "root", SubagentSessionStatus::Running),
            &running
        ));
        assert!(can_delete_family_member(
            &subagent("done", "2026-01-01", "root", SubagentSessionStatus::Completed),
            &running
        ));
        for status in [
            SubagentSessionStatus::Starting,
            SubagentSessionStatus::Queued,
            SubagentSessionStatus::Running,
        ] {
            assert!(!can_delete_family_member(
                &subagent("s", "2026-01-01", "root", status),
                &[]
            ));
        }
        assert!(!can_delete_family_member(&session("main", "2026-01-01", "2026-01-01", None), &[]));
    }

    #[test]
    fn the_badge_counts_running_members_first() {
        let subagents = vec![
            subagent("a", "2026-01-01", "root", SubagentSessionStatus::Completed),
            subagent("b", "2026-01-02", "root", SubagentSessionStatus::Running),
        ];
        assert_eq!(
            get_agents_badge(&subagents, &["b".to_string()]),
            AgentsBadge { count: 1, running: true }
        );
        assert_eq!(
            get_agents_badge(&subagents, &[]),
            AgentsBadge { count: 2, running: false }
        );
        assert_eq!(count_running_subagents(&subagents, &["a".into(), "b".into()]), 2);
    }

    #[test]
    fn the_source_constants_match() {
        assert_eq!(SIDE_BOUNDARY_MESSAGE_TYPE, "pi-web:side-boundary");
        assert_eq!(SIDE_SESSION_NAME, "Side chat");
        assert_eq!(SIDE_NAME_MAX_LENGTH, 40);
        assert!(is_hidden_relation(Some(&SessionRelation::Fork { origin_session_id: None })) == false);
    }
}
