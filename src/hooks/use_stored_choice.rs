//! Translated from pi-web hooks/useStoredChoice.ts, function by function:
//! `createStoredChoice(key, parse, fallback)` — the module cache `value`
//! (built lazily on the first read), the `unsaved` flag ("the browser refused
//! the last choice: storage holds an older one, so it must not replace the
//! page's"), the `listeners` set, `readStored` (`parse(localStorage.getItem(key))`,
//! a throw is `fallback`), `getSnapshot` (lazily `readStored`), `notify`,
//! `onStorage` (a `StorageEvent` whose key is non-null and not ours is
//! ignored; otherwise `unsaved = false`, re-read, and only a value that
//! differs from the cached one updates and notifies), `subscribe` (attaching
//! the window `storage` listener only with the first listener — and there,
//! "nobody listened for another tab's choice meanwhile", so `value` is
//! re-read unless `unsaved`; the returned remover detaches the window listener
//! with the last), `set` (a no-op when the value already matches the
//! snapshot; else cache it, `setItem` — clearing `unsaved` — or catching and
//! setting `unsaved = true`, then notify) and `use` (`useSyncExternalStore`
//! with `fallback` as the server snapshot).
//!
//! TODO(untranslated): `useSyncExternalStore`, `localStorage`, the `storage`
//! window event and `Set` — React/DOM; the cache, the `unsaved` rule and the
//! listener lifecycle are below.

pub const MODULE: &str = "hooks/useStoredChoice.ts";

/// The one `chrome.storage`-shaped event a choice follows: `storage`.
pub const STORAGE_EVENT: &str = "storage";

/// A choice as one browser keeps it under `key`, with the parse that turns a
/// raw stored string into the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredChoice {
    pub key: String,
    pub fallback: String,
    /// `value` — `None` before the first read.
    pub value: Option<String>,
    /// `unsaved` — the browser refused the last write.
    pub unsaved: bool,
    /// `listeners.size`.
    pub listeners: usize,
    /// Whether the window `storage` listener is attached.
    pub storage_listener_attached: bool,
}

impl StoredChoice {
    pub fn new(key: &str, fallback: &str) -> Self {
        Self {
            key: key.to_string(),
            fallback: fallback.to_string(),
            value: None,
            unsaved: false,
            listeners: 0,
            storage_listener_attached: false,
        }
    }

    /// `readStored`: the parse of the raw stored value, or the fallback when
    /// the read threw (`None`) or the parse rejects it.
    pub fn read_stored(&self, stored: Option<&str>, parse: impl Fn(Option<&str>) -> Option<String>) -> String {
        parse(stored).unwrap_or_else(|| self.fallback.clone())
    }

    /// `getSnapshot`: the cache, built from storage on the first call.
    pub fn get_snapshot(&mut self, stored: Option<&str>, parse: impl Fn(Option<&str>) -> Option<String>) -> String {
        if self.value.is_none() {
            self.value = Some(self.read_stored(stored, parse));
        }
        self.value.clone().expect("just built")
    }

    /// `set(next)`: no-op when equal to the current snapshot; else cache it,
    /// try to persist (`None` = the write threw, so `unsaved = true`), notify.
    /// Returns whether the value changed.
    pub fn set(&mut self, next: &str, mut write: impl FnMut(&str) -> bool) -> bool {
        let current = self.value.clone().unwrap_or_else(|| self.fallback.clone());
        if next == current {
            return false;
        }
        self.value = Some(next.to_string());
        self.unsaved = !write(next);
        true
    }

    /// `onStorage`: another tab chose. A null key (`localStorage.clear()`) is
    /// ours. Returns whether the listeners should be notified.
    pub fn on_storage(
        &mut self,
        event_key: Option<&str>,
        stored: Option<&str>,
        parse: impl Fn(Option<&str>) -> Option<String>,
    ) -> bool {
        if let Some(key) = event_key {
            if key != self.key {
                return false;
            }
        }
        self.unsaved = false;
        let next = self.read_stored(stored, parse);
        if self.value.as_deref() == Some(next.as_str()) {
            return false;
        }
        self.value = Some(next);
        true
    }

    /// `subscribe`: the first listener attaches the window listener and — if
    /// the last write was saved — re-reads, since nobody listened for another
    /// tab's choice meanwhile.
    pub fn subscribe(&mut self, stored: Option<&str>, parse: impl Fn(Option<&str>) -> Option<String>) {
        if self.listeners == 0 {
            self.storage_listener_attached = true;
            if !self.unsaved {
                self.value = Some(self.read_stored(stored, parse));
            }
        }
        self.listeners += 1;
    }

    /// The remover: the last listener detaches the window listener.
    pub fn unsubscribe(&mut self) {
        self.listeners = self.listeners.saturating_sub(1);
        if self.listeners == 0 {
            self.storage_listener_attached = false;
        }
    }

    /// `use()`: the snapshot, or `fallback` on the server.
    pub fn use_snapshot(&mut self, on_server: bool, stored: Option<&str>, parse: impl Fn(Option<&str>) -> Option<String>) -> String {
        if on_server {
            return self.fallback.clone();
        }
        self.get_snapshot(stored, parse)
    }
}

/// The server snapshot a `use()` call renders: `() => fallback`.
pub fn stored_choice_server_snapshot(fallback: &str) -> String {
    fallback.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(raw: Option<&str>) -> Option<String> {
        match raw {
            Some("a") | Some("b") => Some(raw.unwrap().to_string()),
            _ => None,
        }
    }

    #[test]
    fn constants_match_source() {
        assert_eq!(STORAGE_EVENT, "storage");
        assert_eq!(stored_choice_server_snapshot("unset"), "unset");
    }
}

#[cfg(test)]
mod use_stored_choice_extra_tests {
    use super::*;

    fn parse(raw: Option<&str>) -> Option<String> {
        match raw {
            Some("a") | Some("b") => Some(raw.unwrap().to_string()),
            _ => None,
        }
    }

    #[test]
    fn the_first_read_takes_storage_or_the_fallback() {
        let mut choice = StoredChoice::new("k", "unset");
        assert_eq!(choice.get_snapshot(Some("a"), parse), "a");
        // Junk and a missing key both fall back.
        let mut junk = StoredChoice::new("k", "unset");
        assert_eq!(junk.get_snapshot(Some("zzz"), parse), "unset");
        let mut missing = StoredChoice::new("k", "unset");
        assert_eq!(missing.get_snapshot(None, parse), "unset");
        // The server snapshot never reads storage.
        let mut server = StoredChoice::new("k", "unset");
        assert_eq!(server.use_snapshot(true, Some("a"), parse), "unset");
        assert!(server.value.is_none());
    }

    #[test]
    fn set_is_a_no_op_for_the_same_value() {
        let mut choice = StoredChoice::new("k", "unset");
        choice.get_snapshot(Some("a"), parse);
        let mut writes = 0;
        assert!(!choice.set("a", |_| {
            writes += 1;
            true
        }));
        assert_eq!(writes, 0);
        assert!(choice.set("b", |_| {
            writes += 1;
            true
        }));
        assert_eq!(writes, 1);
        assert_eq!(choice.value.as_deref(), Some("b"));
        assert!(!choice.unsaved);
    }

    #[test]
    fn a_refused_write_still_applies_but_marks_unsaved() {
        let mut choice = StoredChoice::new("k", "unset");
        choice.get_snapshot(Some("a"), parse);
        assert!(choice.set("b", |_| false));
        assert_eq!(choice.value.as_deref(), Some("b"));
        assert!(choice.unsaved);
    }

    #[test]
    fn another_tabs_choice_is_followed() {
        let mut choice = StoredChoice::new("k", "unset");
        choice.get_snapshot(Some("a"), parse);
        // A different key is ignored.
        assert!(!choice.on_storage(Some("other"), Some("b"), parse));
        assert_eq!(choice.value.as_deref(), Some("a"));
        // Our key, a new value.
        assert!(choice.on_storage(Some("k"), Some("b"), parse));
        assert_eq!(choice.value.as_deref(), Some("b"));
        // Our key, the same value.
        assert!(!choice.on_storage(Some("k"), Some("b"), parse));
        // A cleared storage (a null key) reads the fallback.
        assert!(choice.on_storage(None, None, parse));
        assert_eq!(choice.value.as_deref(), Some("unset"));
        assert!(!choice.unsaved);
    }

    #[test]
    fn subscribing_rereads_unless_the_last_write_was_unsaved() {
        let mut choice = StoredChoice::new("k", "unset");
        choice.get_snapshot(Some("a"), parse);
        // Another tab changed storage while nobody listened.
        choice.subscribe(Some("b"), parse);
        assert_eq!(choice.value.as_deref(), Some("b"));
        assert!(choice.storage_listener_attached);

        // An unsaved choice wins over the older stored value.
        let mut refused = StoredChoice::new("k", "unset");
        refused.get_snapshot(Some("a"), parse);
        refused.set("b", |_| false);
        refused.unsaved = true;
        refused.subscribe(Some("a"), parse);
        assert_eq!(refused.value.as_deref(), Some("b"));
    }

    #[test]
    fn the_window_listener_follows_the_first_and_last_subscriber() {
        let mut choice = StoredChoice::new("k", "unset");
        choice.subscribe(Some("a"), parse);
        choice.subscribe(Some("a"), parse);
        assert_eq!(choice.listeners, 2);
        assert!(choice.storage_listener_attached);
        choice.unsubscribe();
        assert!(choice.storage_listener_attached);
        choice.unsubscribe();
        assert!(!choice.storage_listener_attached);
        assert_eq!(choice.listeners, 0);
    }
}
