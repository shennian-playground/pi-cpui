//! Translated from pi-web lib/session-search-hit.ts, function by function.
//!
//! Where a side chat's search hit goes: its parent's chat, with this chat's tab.
//! A side chat never opens as the main chat (ADR 0007): it lives in its parent's
//! right panel. Picking its search hit opens the parent and then the side chat's
//! tab. `None` for every other session, which the hit selects as usual.

use crate::lib::session_family::{side_chat_title, SessionInfo, SessionRelation};

/// `interface SideChatHit`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideChatHit {
    pub parent_session_id: String,
    /// The parent's own title, when the list has it: the hit says whose side chat
    /// it is.
    pub parent_title: Option<String>,
    /// The tab's label, numbered the way the Agents switcher numbers untitled side
    /// chats.
    pub label: String,
}

/// `sideChatHit()`.
pub fn side_chat_hit(
    session: &SessionInfo,
    sessions: &[SessionInfo],
    untitled: &str,
) -> Option<SideChatHit> {
    let Some(SessionRelation::Side { parent_session_id }) = session.relation.as_ref() else {
        return None;
    };
    let parent = sessions
        .iter()
        .find(|item| &item.id == parent_session_id);
    let parent_title = parent.and_then(|parent| {
        parent
            .name
            .as_deref()
            .filter(|name| !name.is_empty())
            .or_else(|| {
                if parent.first_message.is_empty() {
                    None
                } else {
                    Some(parent.first_message.as_str())
                }
            })
            .map(str::to_string)
    });
    // Numbered among its own parent's side chats, as the Agents switcher does. The
    // hit itself counts even when the caller's list has not listed it yet (a search
    // can read a catalogue newer than the page), so the row and its tab carry the
    // same number.
    let siblings: Vec<SessionInfo> = sessions
        .iter()
        .filter(|item| {
            matches!(
                item.relation.as_ref(),
                Some(SessionRelation::Side {
                    parent_session_id: parent,
                }) if parent == parent_session_id
            )
        })
        .cloned()
        .collect();
    let mut members = siblings.clone();
    if !siblings.iter().any(|item| item.id == session.id) {
        members.push(session.clone());
    }
    Some(SideChatHit {
        parent_session_id: parent_session_id.clone(),
        parent_title,
        label: side_chat_title(session, untitled, &members),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, name: Option<&str>, first: &str, relation: Option<SessionRelation>) -> SessionInfo {
        SessionInfo {
            path: format!("/tmp/{}.jsonl", id),
            id: id.into(),
            cwd: "/home/me".into(),
            name: name.map(str::to_string),
            created: format!("2026-01-0{}", id.len()),
            modified: "2026-01-01".into(),
            message_count: 1,
            first_message: first.into(),
            relation,
            ..Default::default()
        }
    }

    fn side(id: &str, created: &str, parent: &str) -> SessionInfo {
        let mut session = session(
            id,
            None,
            "",
            Some(SessionRelation::Side {
                parent_session_id: parent.into(),
            }),
        );
        session.created = created.into();
        session
    }

    #[test]
    fn a_side_chat_hit_opens_its_parents_tab() {
        let parent = session("root", Some("Parent title"), "first", None);
        let sessions = vec![parent, side("s1", "2026-01-01", "root"), side("s2", "2026-01-02", "root")];
        let hit = side_chat_hit(&sessions[2], &sessions, "Side chat").unwrap();
        assert_eq!(hit.parent_session_id, "root");
        assert_eq!(hit.parent_title.as_deref(), Some("Parent title"));
        assert_eq!(hit.label, "Side chat 2");
    }

    #[test]
    fn the_parent_title_falls_back_to_its_first_message() {
        let parent = session("root", None, "hello there", None);
        let sessions = vec![parent, side("s1", "2026-01-01", "root")];
        let hit = side_chat_hit(&sessions[1], &sessions, "Side chat").unwrap();
        assert_eq!(hit.parent_title.as_deref(), Some("hello there"));
    }

    #[test]
    fn a_hit_that_is_not_listed_still_counts_itself() {
        let parent = session("root", None, "", None);
        let hit = side_chat_hit(&side("s1", "2026-01-01", "root"), &[parent], "Side chat").unwrap();
        assert_eq!(hit.parent_title, None);
        assert_eq!(hit.label, "Side chat 1");
    }

    #[test]
    fn every_other_session_selects_as_usual() {
        assert_eq!(
            side_chat_hit(&session("main", None, "", None), &[], "Side chat"),
            None
        );
        let fork = session(
            "fork",
            None,
            "",
            Some(SessionRelation::Fork {
                origin_session_id: Some("main".into()),
            }),
        );
        assert_eq!(side_chat_hit(&fork, &[], "Side chat"), None);
        let subagent = session(
            "sub",
            None,
            "",
            Some(SessionRelation::Subagent {
                parent_session_id: "main".into(),
                profile: "p".into(),
                description: "d".into(),
                status: crate::lib::session_family::SubagentSessionStatus::Completed,
            }),
        );
        assert_eq!(side_chat_hit(&subagent, &[], "Side chat"), None);
    }
}
