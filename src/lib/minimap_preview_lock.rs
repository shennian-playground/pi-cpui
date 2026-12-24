//! Translated from pi-web lib/minimap-preview-lock.ts.
//!
//! Per-browser choice of the minimap's lock toggle: while locked, hovering the
//! minimap does not open the turn preview. Falls back to unlocked.

use crate::lib::browser_flag::{load_browser_flag, save_browser_flag, FlagStorage};

pub const MINIMAP_PREVIEW_LOCK_STORAGE_KEY: &str = "pi-web:minimap-preview-locked";

/// `loadMinimapPreviewLocked`.
pub fn load_minimap_preview_locked(storage: Option<&dyn FlagStorage>) -> bool {
    load_browser_flag(MINIMAP_PREVIEW_LOCK_STORAGE_KEY, storage)
}

/// `saveMinimapPreviewLocked`.
pub fn save_minimap_preview_locked(locked: bool, storage: Option<&mut dyn FlagStorage>) {
    save_browser_flag(MINIMAP_PREVIEW_LOCK_STORAGE_KEY, locked, storage);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage {
        values: HashMap<String, String>,
    }
    impl FlagStorage for MemoryStorage {
        fn get_item(&self, key: &str) -> Option<String> {
            self.values.get(key).cloned()
        }
        fn set_item(&mut self, key: &str, value: &str) {
            self.values.insert(key.to_string(), value.to_string());
        }
    }

    #[test]
    fn defaults_to_unlocked() {
        assert!(!load_minimap_preview_locked(None));
        assert!(!load_minimap_preview_locked(Some(&MemoryStorage::default())));
    }

    #[test]
    fn saves_and_loads_the_lock() {
        let mut storage = MemoryStorage::default();
        save_minimap_preview_locked(true, Some(&mut storage));
        assert!(load_minimap_preview_locked(Some(&storage)));
        save_minimap_preview_locked(false, Some(&mut storage));
        assert!(!load_minimap_preview_locked(Some(&storage)));
        assert_eq!(storage.values.get(MINIMAP_PREVIEW_LOCK_STORAGE_KEY).map(String::as_str), Some("false"));
    }
}
