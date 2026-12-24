//! Translated from pi-web lib/browser-flag.ts.
//!
//! A per-browser on/off choice kept in localStorage under its own key, off
//! unless saved on. Best-effort: privacy mode or quota errors fall back to off
//! and never throw.
//!
//! TODO(untranslated): getBrowserStorage — `window.localStorage` access and its
//! try/catch are browser-host concerns; callers pass a storage implementation.

pub const BROWSER_FLAG_MODULE: &str = "browser-flag";

/// The subset of DOM `Storage` used by the flag helpers.
pub trait FlagStorage {
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&mut self, key: &str, value: &str);
}


/// `String(on)` for the flag value.
pub fn save_browser_flag_value(on: bool) -> String {
    if on { "true".to_string() } else { "false".to_string() }
}

/// Parse a stored flag value: only the exact string `"true"` is on.
pub fn load_browser_flag_value(value: Option<&str>) -> bool {
    value == Some("true")
}

/// `loadBrowserFlag(key, storage)`: only the exact string `"true"` is on.
/// Missing storage and storage errors both read as off.
pub fn load_browser_flag(key: &str, storage: Option<&dyn FlagStorage>) -> bool {
    let Some(storage) = storage else {
        return false;
    };
    storage.get_item(key).as_deref() == Some("true")
}

/// `saveBrowserFlag(key, on, storage)`: stores `String(on)`; errors are
/// swallowed because persistence is best-effort.
pub fn save_browser_flag(key: &str, on: bool, storage: Option<&mut dyn FlagStorage>) {
    let Some(storage) = storage else {
        return;
    };
    let value = if on { "true" } else { "false" };
    let _ = storage.set_item(key, value);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage {
        values: HashMap<String, String>,
        fail_writes: bool,
    }

    impl FlagStorage for MemoryStorage {
        fn get_item(&self, key: &str) -> Option<String> {
            self.values.get(key).cloned()
        }
        fn set_item(&mut self, key: &str, value: &str) {
            if self.fail_writes {
                return;
            }
            self.values.insert(key.to_string(), value.to_string());
        }
    }

    #[test]
    fn missing_storage_is_off() {
        assert!(!load_browser_flag("minimap-lock", None));
    }

    #[test]
    fn only_the_string_true_is_on() {
        let mut storage = MemoryStorage::default();
        for value in ["false", "1", "yes", "TRUE", ""] {
            storage.values.insert("k".into(), value.into());
            assert!(!load_browser_flag("k", Some(&storage)), "{value}");
        }
        storage.values.insert("k".into(), "true".into());
        assert!(load_browser_flag("k", Some(&storage)));
    }

    #[test]
    fn save_stringifies_on_state() {
        let mut storage = MemoryStorage::default();
        save_browser_flag("k", true, Some(&mut storage));
        assert_eq!(storage.values.get("k").map(String::as_str), Some("true"));
        save_browser_flag("k", false, Some(&mut storage));
        assert_eq!(storage.values.get("k").map(String::as_str), Some("false"));
    }

    #[test]
    fn save_without_storage_does_nothing() {
        save_browser_flag("k", true, None);
    }

    #[test]
    fn failed_persistence_does_not_panic() {
        let mut storage = MemoryStorage { fail_writes: true, ..Default::default() };
        save_browser_flag("k", true, Some(&mut storage));
        assert!(storage.values.is_empty());
        assert!(!load_browser_flag("k", Some(&storage)));
    }
}
