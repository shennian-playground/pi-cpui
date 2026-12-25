//! Translated from pi-web lib/chat-toolbar-feed.ts.
//!
//! The main chat's side of the page toolbar, handed to AppShell once: the chat
//! sets state as it changes and actions as they are made; the toolbar
//! subscribes and calls the actions. The store and its loading bookkeeping are
//! pure state and fully translated.
//!
//! The payload types below mirror only the fields this module reads; the full
//! `SessionTreeNode` / `SessionStatsInfo` types live with their own modules.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub struct ChatContextUsage {
    pub percent: Option<f64>,
    pub context_window: f64,
    pub tokens: Option<f64>,
}

/// Placeholder for the tree node type; only identity-bearing storage is used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionTreeNode {
    pub id: String,
}

/// pi's entry labels keyed by entry id.
pub type EntryLabels = HashMap<String, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolEntry {
    pub name: String,
}

/// The fields of `SessionStatsInfo` this module reads/writes.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SessionStatsInfo {
    pub session_id: Option<String>,
    pub session_name: Option<String>,
}

/// Opaque snapshot returned by the debug panel's reader.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DebugClientSession;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ChatToolbarState {
    pub branch_tree: Vec<SessionTreeNode>,
    pub branch_active_leaf_id: Option<String>,
    /// pi's entry labels, shown on the branch rows that hold their entries.
    pub branch_labels: Option<EntryLabels>,
    /// A run, `!` command or compaction is under way.
    pub branch_switch_locked: bool,
    pub system_prompt: Option<String>,
    pub system_tools: Option<Vec<ToolEntry>>,
    /// The system prompt and tools are being loaded for the toolbar's panel.
    pub system_info_loading: bool,
    pub session_stats: Option<SessionStatsInfo>,
    pub context_usage: Option<ChatContextUsage>,
    pub has_turns: bool,
}

pub const EMPTY_CHAT_TOOLBAR_STATE: ChatToolbarState = ChatToolbarState {
    branch_tree: Vec::new(),
    branch_active_leaf_id: None,
    branch_labels: None,
    branch_switch_locked: false,
    system_prompt: None,
    system_tools: None,
    system_info_loading: false,
    session_stats: None,
    context_usage: None,
    has_turns: false,
};

/// `Partial<Omit<ChatToolbarState, "systemInfoLoading">>`. Nullable fields use
/// a double `Option`: outer = key present in the patch, inner = its value.
#[derive(Clone, Debug, Default)]
pub struct ChatToolbarPatch {
    pub branch_tree: Option<Vec<SessionTreeNode>>,
    pub branch_active_leaf_id: Option<Option<String>>,
    pub branch_labels: Option<Option<EntryLabels>>,
    pub branch_switch_locked: Option<bool>,
    pub system_prompt: Option<Option<String>>,
    pub system_tools: Option<Option<Vec<ToolEntry>>>,
    pub session_stats: Option<Option<SessionStatsInfo>>,
    pub context_usage: Option<Option<ChatContextUsage>>,
    pub has_turns: Option<bool>,
}

#[derive(Default)]
pub struct ChatToolbarActions {
    pub change_leaf: Option<Box<dyn FnMut(Option<String>)>>,
    /// Starts the session if needed and loads its system prompt and tools.
    pub load_system_info: Option<Box<dyn FnMut() -> Result<(), String>>>,
    pub read_debug_snapshot: Option<Box<dyn Fn() -> DebugClientSession>>,
}

pub struct ChatToolbarFeed {
    state: ChatToolbarState,
    actions: ChatToolbarActions,
    /// A load's end clears `systemInfoLoading` only if no later load or loader
    /// replaced it.
    system_info_load_id: u64,
    listeners: Rc<RefCell<Vec<(u64, Box<dyn FnMut()>)>>>,
    next_listener_id: u64,
}

/// The unsubscribe function returned by `subscribe`.
pub struct ChatToolbarSubscription {
    listeners: Rc<RefCell<Vec<(u64, Box<dyn FnMut()>)>>>,
    id: u64,
}

impl Drop for ChatToolbarSubscription {
    fn drop(&mut self) {
        self.listeners.borrow_mut().retain(|(id, _)| *id != self.id);
    }
}

impl ChatToolbarFeed {
    pub fn new() -> Self {
        Self {
            state: EMPTY_CHAT_TOOLBAR_STATE,
            actions: ChatToolbarActions::default(),
            system_info_load_id: 0,
            listeners: Rc::new(RefCell::new(Vec::new())),
            next_listener_id: 0,
        }
    }

    pub fn subscribe(&mut self, listener: Box<dyn FnMut()>) -> ChatToolbarSubscription {
        let id = self.next_listener_id;
        self.next_listener_id += 1;
        self.listeners.borrow_mut().push((id, listener));
        ChatToolbarSubscription { listeners: self.listeners.clone(), id }
    }

    pub fn get_state(&self) -> &ChatToolbarState {
        &self.state
    }

    fn notify(&mut self) {
        for (_, listener) in self.listeners.borrow_mut().iter_mut() {
            listener();
        }
    }

    /// `update(patch)`: skip entirely when every patched key already equals the
    /// state (`Object.is`), else merge and notify.
    fn update(&mut self, patch: ChatToolbarPatch) {
        let mut changed = false;
        if let Some(value) = patch.branch_tree {
            changed |= self.state.branch_tree != value;
            self.state.branch_tree = value;
        }
        if let Some(value) = patch.branch_active_leaf_id {
            changed |= self.state.branch_active_leaf_id != value;
            self.state.branch_active_leaf_id = value;
        }
        if let Some(value) = patch.branch_labels {
            changed |= self.state.branch_labels != value;
            self.state.branch_labels = value;
        }
        if let Some(value) = patch.branch_switch_locked {
            changed |= self.state.branch_switch_locked != value;
            self.state.branch_switch_locked = value;
        }
        if let Some(value) = patch.system_prompt {
            changed |= self.state.system_prompt != value;
            self.state.system_prompt = value;
            // The prompt arriving is the load's answer.
            changed |= self.state.system_info_loading;
            self.state.system_info_loading = false;
        }
        if let Some(value) = patch.system_tools {
            changed |= self.state.system_tools != value;
            self.state.system_tools = value;
        }
        if let Some(value) = patch.session_stats {
            changed |= self.state.session_stats != value;
            self.state.session_stats = value;
        }
        if let Some(value) = patch.context_usage {
            changed |= self.state.context_usage != value;
            self.state.context_usage = value;
        }
        if let Some(value) = patch.has_turns {
            changed |= self.state.has_turns != value;
            self.state.has_turns = value;
        }
        if changed {
            self.notify();
        }
    }

    /// `set(patch)`: the chat's values as they change.
    pub fn set(&mut self, patch: ChatToolbarPatch) {
        self.update(patch);
    }

    /// `setActions(next)`: a replaced loader bumps the load id and clears the
    /// in-flight flag.
    pub fn set_actions(&mut self, next: ChatToolbarActions) {
        if next.load_system_info.is_some() {
            self.system_info_load_id += 1;
        }
        if next.change_leaf.is_some() {
            self.actions.change_leaf = next.change_leaf;
        }
        if next.load_system_info.is_some() {
            self.actions.load_system_info = next.load_system_info;
        }
        if next.read_debug_snapshot.is_some() {
            self.actions.read_debug_snapshot = next.read_debug_snapshot;
        }
        if self.state.system_info_loading {
            self.state.system_info_loading = false;
            self.notify();
        }
    }

    /// `changeLeaf(leafId)`.
    pub fn change_leaf(&mut self, leaf_id: Option<String>) {
        if let Some(change_leaf) = self.actions.change_leaf.as_mut() {
            change_leaf(leaf_id);
        }
    }

    /// `loadSystemInfo()`: start one load unless one is under way or no loader
    /// was set. Returns the load id when a load started.
    pub fn load_system_info(&mut self) -> Option<u64> {
        if self.actions.load_system_info.is_none() {
            return None;
        }
        self.system_info_load_id += 1;
        let load_id = self.system_info_load_id;
        self.state.system_info_loading = true;
        self.notify();
        let result = (self.actions.load_system_info.as_mut()?)();
        if let Err(error) = result {
            eprintln!("Failed to load system information: {error}");
        }
        if self.system_info_load_id == load_id {
            self.state.system_info_loading = false;
            self.notify();
        }
        Some(load_id)
    }

    /// Mark a started load finished; only the latest load may clear the flag.
    pub fn finish_load_system_info(&mut self, load_id: u64) {
        if self.system_info_load_id == load_id {
            // Only notify when the flag actually changed.
            if self.state.system_info_loading {
                self.state.system_info_loading = false;
                self.notify();
            }
        }
    }

    pub fn debug_snapshot_reader(&self) -> Option<&dyn Fn() -> DebugClientSession> {
        self.actions.read_debug_snapshot.as_deref()
    }

    /// `renameSession(sessionId, name)`: only for the stats row of that session.
    pub fn rename_session(&mut self, session_id: &str, name: &str) {
        let should_rename = self
            .state
            .session_stats
            .as_ref()
            .map(|stats| stats.session_id.as_deref() == Some(session_id))
            .unwrap_or(false);
        if should_rename {
            let mut stats = self.state.session_stats.clone().unwrap();
            stats.session_name = Some(name.to_string());
            self.update(ChatToolbarPatch {
                session_stats: Some(Some(stats)),
                ..Default::default()
            });
        }
    }
}

impl Default for ChatToolbarFeed {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use std::cell::Cell;

    fn counting_listener(counter: Rc<Cell<usize>>) -> Box<dyn FnMut()> {
        Box::new(move || counter.set(counter.get() + 1))
    }

    #[test]
    fn empty_state_matches_source_constant() {
        assert_eq!(ChatToolbarFeed::new().get_state(), &EMPTY_CHAT_TOOLBAR_STATE);
        assert!(EMPTY_CHAT_TOOLBAR_STATE.branch_tree.is_empty());
        assert!(EMPTY_CHAT_TOOLBAR_STATE.context_usage.is_none());
    }

    #[test]
    fn set_merges_and_notifies_once() {
        let mut feed = ChatToolbarFeed::new();
        let counter = Rc::new(Cell::new(0));
        let _sub = feed.subscribe(counting_listener(counter.clone()));
        feed.set(ChatToolbarPatch { has_turns: Some(true), ..Default::default() });
        assert!(feed.get_state().has_turns);
        assert_eq!(counter.get(), 1);
        // Re-setting the same value is an Object.is no-op.
        feed.set(ChatToolbarPatch { has_turns: Some(true), ..Default::default() });
        assert_eq!(counter.get(), 1);
    }

    #[test]
    fn setting_system_prompt_clears_loading() {
        let mut feed = ChatToolbarFeed::new();
        feed.set(ChatToolbarPatch {
            system_prompt: Some(Some("loaded".into())),
            ..Default::default()
        });
        assert!(!feed.get_state().system_info_loading);
        assert_eq!(feed.get_state().system_prompt.as_deref(), Some("loaded"));
    }

    #[test]
    fn unsubscribe_stops_notifications() {
        let mut feed = ChatToolbarFeed::new();
        let counter = Rc::new(Cell::new(0));
        let subscription = feed.subscribe(counting_listener(counter.clone()));
        feed.set(ChatToolbarPatch { has_turns: Some(true), ..Default::default() });
        assert_eq!(counter.get(), 1);
        drop(subscription);
        feed.set(ChatToolbarPatch { branch_switch_locked: Some(true), ..Default::default() });
        assert_eq!(counter.get(), 1);
    }

    #[test]
    fn actions_forward_changes() {
        let mut feed = ChatToolbarFeed::new();
        let seen = Rc::new(Cell::new(0));
        let seen_in = seen.clone();
        feed.set_actions(ChatToolbarActions {
            change_leaf: Some(Box::new(move |leaf| seen_in.set(seen_in.get() + leaf.map(|id| id.len()).unwrap_or(0) + 1))),
            ..Default::default()
        });
        feed.change_leaf(Some("abc".into()));
        feed.change_leaf(None);
        assert_eq!(seen.get(), 5);
    }

    #[test]
    fn load_system_info_sets_and_clears_loading() {
        let mut feed = ChatToolbarFeed::new();
        let loads = Rc::new(Cell::new(0));
        let loads_in = loads.clone();
        feed.set_actions(ChatToolbarActions {
            load_system_info: Some(Box::new(move || {
                loads_in.set(loads_in.get() + 1);
                Ok(())
            })),
            ..Default::default()
        });
        assert_eq!(feed.load_system_info(), Some(2));
        assert_eq!(loads.get(), 1);
        assert!(!feed.get_state().system_info_loading);
    }

    #[test]
    fn load_without_action_is_a_no_op() {
        let mut feed = ChatToolbarFeed::new();
        assert_eq!(feed.load_system_info(), None);
        assert!(!feed.get_state().system_info_loading);
    }

    #[test]
    fn only_the_latest_load_clears_the_flag() {
        let mut feed = ChatToolbarFeed::new();
        feed.set_actions(ChatToolbarActions {
            load_system_info: Some(Box::new(|| Ok(()))),
            ..Default::default()
        });
        let first = feed.load_system_info().unwrap();
        // A later loader replacement bumps the id; the old finish is ignored.
        feed.set_actions(ChatToolbarActions {
            load_system_info: Some(Box::new(|| Ok(()))),
            ..Default::default()
        });
        feed.state.system_info_loading = true;
        feed.finish_load_system_info(first);
        assert!(feed.get_state().system_info_loading);
        let latest = feed.load_system_info().unwrap();
        feed.finish_load_system_info(latest);
        assert!(!feed.get_state().system_info_loading);
    }

    #[test]
    fn rename_only_touches_the_matching_session() {
        let mut feed = ChatToolbarFeed::new();
        feed.set(ChatToolbarPatch {
            session_stats: Some(Some(SessionStatsInfo {
                session_id: Some("s1".into()),
                session_name: Some("Old".into()),
            })),
            ..Default::default()
        });
        feed.rename_session("s2", "Nope");
        assert_eq!(feed.get_state().session_stats.as_ref().unwrap().session_name.as_deref(), Some("Old"));
        feed.rename_session("s1", "New");
        assert_eq!(feed.get_state().session_stats.as_ref().unwrap().session_name.as_deref(), Some("New"));
    }

    #[test]
    fn debug_reader_is_exposed_when_set() {
        let mut feed = ChatToolbarFeed::new();
        assert!(feed.debug_snapshot_reader().is_none());
        feed.set_actions(ChatToolbarActions {
            read_debug_snapshot: Some(Box::new(DebugClientSession::default)),
            ..Default::default()
        });
        assert!(feed.debug_snapshot_reader().is_some());
    }
}

/// `createChatToolbarFeed`.
pub fn create_chat_toolbar_feed() -> ChatToolbarFeed {
    ChatToolbarFeed::new()
}

