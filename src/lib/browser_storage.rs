//! Translated from pi-web lib/browser-storage.ts.
//!
//! The page's `localStorage`, or null on the server or where the browser
//! blocks it. Accessing `window.localStorage` can throw (privacy mode, blocked
//! storage); the caller passes the already-obtained storage and whether that
//! access threw, because Rust has no `window`.
//!
//! TODO(untranslated): getBrowserStorage — the `window.localStorage ?? null`
//! access and its try/catch are browser-host concerns. The decision is below.

pub const BROWSER_STORAGE_MODULE: &str = "browser-storage";

/// The subset of the DOM `Storage` interface this module exposes.
pub trait BrowserStorageLike {
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&mut self, key: &str, value: &str);
}

/// `getBrowserStorage()` decision: on the server (`has_window == false`) or
/// when reading `window.localStorage` threw, there is no storage. A missing
/// (`null`) value also yields `None`.
pub fn get_browser_storage<'a>(
    has_window: bool,
    local_storage: Option<&'a dyn BrowserStorageLike>,
    access_threw: bool,
) -> Option<&'a dyn BrowserStorageLike> {
    if !has_window || access_threw {
        return None;
    }
    local_storage
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage {
        values: HashMap<String, String>,
    }

    impl BrowserStorageLike for MemoryStorage {
        fn get_item(&self, key: &str) -> Option<String> {
            self.values.get(key).cloned()
        }
        fn set_item(&mut self, key: &str, value: &str) {
            self.values.insert(key.to_string(), value.to_string());
        }
    }

    #[test]
    fn server_has_no_storage() {
        assert!(get_browser_storage(false, Some(&MemoryStorage::default()), false).is_none());
    }

    #[test]
    fn throwing_access_has_no_storage() {
        assert!(get_browser_storage(true, Some(&MemoryStorage::default()), true).is_none());
    }

    #[test]
    fn missing_storage_stays_none() {
        assert!(get_browser_storage(true, None, false).is_none());
    }

    #[test]
    fn available_storage_is_returned() {
        let mut storage = MemoryStorage::default();
        storage.set_item("k", "v");
        let found = get_browser_storage(true, Some(&storage), false).unwrap();
        assert_eq!(found.get_item("k").as_deref(), Some("v"));
    }
}
