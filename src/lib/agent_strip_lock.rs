//! Translated from pi-web lib/agent-strip-lock.ts.
//!
//! Per-browser choice of the Agents strip's lock: while locked, the strip also
//! shows on the main agent of a session that has subagents or side chats, not
//! only while the main chat shows one of them. A view choice like the sidebar's
//! folds, not a setting. Falls back to unlocked (`lib/browser-flag.ts`).

use crate::lib::browser_flag::{load_browser_flag_value, save_browser_flag_value};

/// `const STORAGE_KEY = "pi-web:agent-strip-locked"`.
pub const AGENT_STRIP_LOCK_STORAGE_KEY: &str = "pi-web:agent-strip-locked";

/// The `FlagStorage` interface from lib/browser-flag.ts: a `localStorage`-shaped
/// store. The host passes one (a memory map in tests); `None` is the source's
/// `null` — no `window`, or privacy mode refused `localStorage`.
pub trait FlagStorage {
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&mut self, key: &str, value: &str);
}

/// `loadAgentStripLocked()`: the stored choice, `false` when nothing was saved
/// or the store cannot be read.
pub fn load_agent_strip_locked(storage: Option<&dyn FlagStorage>) -> bool {
    let stored = storage.and_then(|store| store.get_item(AGENT_STRIP_LOCK_STORAGE_KEY));
    load_browser_flag_value(stored.as_deref())
}

/// `saveAgentStripLocked()`: persistence is best-effort, as in `saveBrowserFlag`.
pub fn save_agent_strip_locked(locked: bool, storage: Option<&mut dyn FlagStorage>) {
    if let Some(store) = storage {
        store.set_item(
            AGENT_STRIP_LOCK_STORAGE_KEY,
            &save_browser_flag_value(locked),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct MemoryStorage(BTreeMap<String, String>);

    impl FlagStorage for MemoryStorage {
        fn get_item(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_item(&mut self, key: &str, value: &str) {
            self.0.insert(key.to_string(), value.to_string());
        }
    }

    #[test]
    fn starts_unlocked_and_survives_a_reload() {
        let mut storage = MemoryStorage::default();
        assert!(!load_agent_strip_locked(Some(&storage)));
        save_agent_strip_locked(true, Some(&mut storage));
        assert!(load_agent_strip_locked(Some(&storage)));
        assert_eq!(
            storage.get_item(AGENT_STRIP_LOCK_STORAGE_KEY).as_deref(),
            Some("true")
        );
    }

    #[test]
    fn no_storage_reads_unlocked_and_writes_nothing() {
        assert!(!load_agent_strip_locked(None));
        save_agent_strip_locked(true, None);
    }

    #[test]
    fn the_key_is_the_documented_one() {
        assert_eq!(AGENT_STRIP_LOCK_STORAGE_KEY, "pi-web:agent-strip-locked");
        let mut storage = MemoryStorage::default();
        save_agent_strip_locked(false, Some(&mut storage));
        assert_eq!(
            storage.get_item("pi-web:agent-strip-locked").as_deref(),
            Some("false")
        );
        assert!(!load_agent_strip_locked(Some(&storage)));
    }
}
