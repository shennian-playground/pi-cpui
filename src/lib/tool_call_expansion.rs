//! Translated from pi-web lib/tool-call-expansion.ts, function by function:
//! the module-level `expandedToolCalls` set of tool-call ids the user has
//! expanded (kept outside React so a remounted card starts expanded: a
//! streaming assistant message is rendered from the streaming store, then
//! re-rendered from `messages` after `message_end`, and moves into Process
//! details when the run ends — each hop remounts `ToolCallBlock`, and so does
//! the session file's read when the message's key cannot pass to its entry
//! (`lib/message-keys.ts`), as in a run longer than the first page);
//! `isToolCallExpanded(toolCallId)` — `toolCallId !== undefined &&
//! expandedToolCalls.has(toolCallId)`; `setToolCallExpanded(toolCallId,
//! expanded)` — an empty/undefined id returns at once, else add or delete; and
//! `clearExpandedToolCalls()` — clears the set.
//!
//! The module-level set is kept as a guarded global here, so the hooks match
//! the source's process-wide lifetime; `ToolCallExpansionStore` is the same
//! state as an instance for tests.

pub const MODULE: &str = "lib/tool-call-expansion.ts";

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

/// The expanded ids, process-wide, as the source's module-level set.
#[derive(Debug, Default)]
pub struct ToolCallExpansionStore {
    expanded: HashSet<String>,
}

impl ToolCallExpansionStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// `isToolCallExpanded(toolCallId)`.
    pub fn is_expanded(&self, tool_call_id: Option<&str>) -> bool {
        match tool_call_id {
            Some(id) => self.expanded.contains(id),
            None => false,
        }
    }

    /// `setToolCallExpanded(toolCallId, expanded)`: an undefined or empty id
    /// returns at once.
    pub fn set_expanded(&mut self, tool_call_id: Option<&str>, expanded: bool) {
        let Some(id) = tool_call_id else {
            return;
        };
        if id.is_empty() {
            return;
        }
        if expanded {
            self.expanded.insert(id.to_string());
        } else {
            self.expanded.remove(id);
        }
    }

    /// `clearExpandedToolCalls()`.
    pub fn clear(&mut self) {
        self.expanded.clear();
    }

    /// How many ids are remembered.
    pub fn len(&self) -> usize {
        self.expanded.len()
    }

    pub fn is_empty(&self) -> bool {
        self.expanded.is_empty()
    }
}

/// The module-level store the three free functions operate on.
pub fn global_store() -> &'static Mutex<ToolCallExpansionStore> {
    static STORE: OnceLock<Mutex<ToolCallExpansionStore>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(ToolCallExpansionStore::new()))
}

/// `isToolCallExpanded(toolCallId)` against the module-level set.
pub fn is_tool_call_expanded(tool_call_id: Option<&str>) -> bool {
    global_store()
        .lock()
        .map(|store| store.is_expanded(tool_call_id))
        .unwrap_or(false)
}

/// `setToolCallExpanded(toolCallId, expanded)` against the module-level set.
pub fn set_tool_call_expanded(tool_call_id: Option<&str>, expanded: bool) {
    if let Ok(mut store) = global_store().lock() {
        store.set_expanded(tool_call_id, expanded);
    }
}

/// `clearExpandedToolCalls()` against the module-level set.
pub fn clear_expanded_tool_calls() {
    if let Ok(mut store) = global_store().lock() {
        store.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_undefined_id_is_never_expanded() {
        let mut store = ToolCallExpansionStore::new();
        assert!(!store.is_expanded(None));
        store.set_expanded(None, true);
        assert!(!store.is_expanded(None));
        assert!(store.is_empty());
    }

    #[test]
    fn setting_and_clearing_an_id_matches_source() {
        let mut store = ToolCallExpansionStore::new();
        store.set_expanded(Some("call-1"), true);
        assert!(store.is_expanded(Some("call-1")));
        assert!(!store.is_expanded(Some("call-2")));
        // Collapsing removes it.
        store.set_expanded(Some("call-1"), false);
        assert!(!store.is_expanded(Some("call-1")));
        // An empty id is ignored.
        store.set_expanded(Some(""), true);
        assert!(store.is_empty());
    }

    #[test]
    fn clear_empties_the_store() {
        let mut store = ToolCallExpansionStore::new();
        store.set_expanded(Some("a"), true);
        store.set_expanded(Some("b"), true);
        assert_eq!(store.len(), 2);
        store.clear();
        assert!(store.is_empty());
    }

    #[test]
    fn the_module_level_hooks_share_one_set() {
        clear_expanded_tool_calls();
        assert!(!is_tool_call_expanded(Some("x")));
        set_tool_call_expanded(Some("x"), true);
        assert!(is_tool_call_expanded(Some("x")));
        clear_expanded_tool_calls();
        assert!(!is_tool_call_expanded(Some("x")));
    }
}
