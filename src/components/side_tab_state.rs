//! Translated from pi-web components/side-tab-state.ts (core).

/// `MODULE` mirrors the file's source path.
pub const MODULE: &str = "components/side-tab-state.ts";

/// `pi-web:side-tabs:${rootSessionId}` — the storage key prefix.
pub const SIDE_TABS_KEY_PREFIX: &str = "pi-web:side-tabs:";

/// `sideTabsKey(rootSessionId)`.
pub fn side_tabs_key(root_session_id: &str) -> String {
    format!("{}{}", SIDE_TABS_KEY_PREFIX, root_session_id)
}

/// `activeId: `agent:${sessionId}`` — how a side tab is named in the tab strip.
pub const SIDE_TAB_ACTIVE_PREFIX: &str = "agent:";

pub fn side_tab_active_id(session_id: &str) -> String {
    format!("{}{}", SIDE_TAB_ACTIVE_PREFIX, session_id)
}

/// One saved side tab: `{ sessionId, label, side: true }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideTab {
    pub session_id: String,
    pub label: String,
    pub side: bool,
}

impl SideTab {
    pub fn new(session_id: &str, label: &str) -> Self {
        SideTab {
            session_id: session_id.to_string(),
            label: label.to_string(),
            side: true,
        }
    }
}

/// The restored state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideTabsState {
    pub tabs: Vec<SideTab>,
    pub active_id: Option<String>,
    pub open: bool,
}

/// A saved entry as JSON.parse gives it back: `sessionId` and `label` are only
/// usable when they are strings, anything else is skipped.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedSideTab {
    pub session_id: Option<String>,
    pub label: Option<String>,
}

/// The stored value: `{ tabs, activeId, open }`, every field optional.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedSideTabs {
    pub tabs: Vec<SavedSideTab>,
    pub active_id: Option<String>,
    pub open: bool,
}

/// A session the restore may keep, with its family relation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCandidate {
    pub id: String,
    /// `session.relation?.kind === "side"` and the parent it names.
    pub side_parent: Option<String>,
}

/// `appendSideTab(raw, sessionId, label)`: the saved tabs plus the new one,
/// active and shown — what returning to its main session restores. A broken
/// saved entry is replaced by an empty list.
pub fn append_side_tab(
    saved: Option<&SavedSideTabs>,
    session_id: &str,
    label: &str,
) -> SavedSideTabs {
    let mut tabs: Vec<SavedSideTab> = saved.map(|saved| saved.tabs.clone()).unwrap_or_default();
    tabs.push(SavedSideTab {
        session_id: Some(session_id.to_string()),
        label: Some(label.to_string()),
    });
    SavedSideTabs {
        tabs,
        active_id: Some(side_tab_active_id(session_id)),
        open: true,
    }
}

/// The JSON `appendSideTab` writes:
/// `{ tabs: [...saved, { sessionId, label, side: true }], activeId: "agent:<id>",
/// open: true }`.
pub fn append_side_tab_json(
    saved_tabs: &[SideTab],
    session_id: &str,
    label: &str,
) -> String {
    let mut entries: Vec<String> = saved_tabs
        .iter()
        .map(|tab| {
            format!(
                "{{\"sessionId\":{},\"label\":{},\"side\":true}}",
                json_string(&tab.session_id),
                json_string(&tab.label)
            )
        })
        .collect();
    entries.push(format!(
        "{{\"sessionId\":{},\"label\":{},\"side\":true}}",
        json_string(session_id),
        json_string(label)
    ));
    format!(
        "{{\"tabs\":[{}],\"activeId\":{},\"open\":true}}",
        entries.join(","),
        json_string(&side_tab_active_id(session_id))
    )
}

/// `restoreSideTabs`: keep only side chats of this root that still exist,
/// deduplicated by session id; an active id must still name a kept tab, and
/// `open` is only true when it was saved as `true`.
pub fn restore_side_tabs(
    saved: Option<&SavedSideTabs>,
    root_session_id: &str,
    sessions: &[SessionCandidate],
) -> SideTabsState {
    let saved = match saved {
        Some(saved) => saved,
        None => {
            return SideTabsState {
                tabs: Vec::new(),
                active_id: None,
                open: false,
            }
        }
    };
    let mut tabs: Vec<SideTab> = Vec::new();
    for tab in &saved.tabs {
        let session_id = match &tab.session_id {
            Some(session_id) => session_id,
            None => continue,
        };
        let label = match &tab.label {
            Some(label) => label,
            None => continue,
        };
        let session = match sessions.iter().find(|session| &session.id == session_id) {
            Some(session) => session,
            None => continue,
        };
        if session.side_parent.as_deref() != Some(root_session_id) {
            continue;
        }
        if tabs.iter().any(|existing| &existing.session_id == session_id) {
            continue;
        }
        tabs.push(SideTab::new(session_id, label));
    }
    let active_id = saved
        .active_id
        .as_ref()
        .filter(|active_id| tabs.iter().any(|tab| &side_tab_active_id(&tab.session_id) == *active_id))
        .cloned();
    SideTabsState {
        tabs,
        active_id,
        open: saved.open,
    }
}

/// A broken stored entry restores as nothing: `catch { return { tabs: [],
/// activeId: null, open: false } }`.
pub fn side_tabs_restore_failed() -> SideTabsState {
    SideTabsState {
        tabs: Vec::new(),
        active_id: None,
        open: false,
    }
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

// TODO(untranslated): JSON.parse and localStorage — the browser's storage API is
// not translated here; `restore_side_tabs` takes the parsed value.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
    #[test]
    fn key_and_active_id() {
        assert_eq!(side_tabs_key("abc"), "pi-web:side-tabs:abc");
        assert_eq!(SIDE_TABS_KEY_PREFIX, "pi-web:side-tabs:");
        assert_eq!(side_tab_active_id("abc"), "agent:abc");
    }
    #[test]
    fn append_keeps_saved_tabs() {
        let saved = SavedSideTabs {
            tabs: vec![SavedSideTab { session_id: Some("a".into()), label: Some("A".into()) }],
            active_id: Some("agent:a".into()),
            open: false,
        };
        let appended = append_side_tab(Some(&saved), "b", "B");
        assert_eq!(appended.tabs.len(), 2);
        assert_eq!(appended.active_id.as_deref(), Some("agent:b"));
        assert!(appended.open);
        let appended = append_side_tab(None, "b", "B");
        assert_eq!(appended.tabs.len(), 1);
        assert_eq!(
            append_side_tab_json(&[], "b", "B"),
            "{\"tabs\":[{\"sessionId\":\"b\",\"label\":\"B\",\"side\":true}],\"activeId\":\"agent:b\",\"open\":true}"
        );
    }
    #[test]
    fn restore_keeps_only_this_roots_side_chats() {
        let saved = SavedSideTabs {
            tabs: vec![
                SavedSideTab { session_id: Some("a".into()), label: Some("A".into()) },
                SavedSideTab { session_id: Some("a".into()), label: Some("A again".into()) },
                SavedSideTab { session_id: Some("b".into()), label: Some("B".into()) },
                SavedSideTab { session_id: Some("c".into()), label: Some("C".into()) },
                SavedSideTab { session_id: None, label: Some("D".into()) },
                SavedSideTab { session_id: Some("e".into()), label: None },
            ],
            active_id: Some("agent:a".into()),
            open: true,
        };
        let sessions = vec![
            SessionCandidate { id: "a".into(), side_parent: Some("root".into()) },
            // Another root's side chat.
            SessionCandidate { id: "b".into(), side_parent: Some("other".into()) },
            // A plain session, not a side chat.
            SessionCandidate { id: "c".into(), side_parent: None },
        ];
        let restored = restore_side_tabs(Some(&saved), "root", &sessions);
        assert_eq!(restored.tabs.len(), 1);
        assert_eq!(restored.tabs[0], SideTab::new("a", "A"));
        assert_eq!(restored.active_id.as_deref(), Some("agent:a"));
        assert!(restored.open);
    }
    #[test]
    fn restore_drops_unknown_active_and_open() {
        let saved = SavedSideTabs {
            tabs: vec![SavedSideTab { session_id: Some("a".into()), label: Some("A".into()) }],
            active_id: Some("agent:z".into()),
            open: false,
        };
        let sessions = vec![SessionCandidate { id: "a".into(), side_parent: Some("root".into()) }];
        let restored = restore_side_tabs(Some(&saved), "root", &sessions);
        assert_eq!(restored.active_id, None);
        assert!(!restored.open);
        let restored = restore_side_tabs(None, "root", &sessions);
        assert_eq!(restored, side_tabs_restore_failed());
    }
}
