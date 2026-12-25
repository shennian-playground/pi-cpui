//! Translated from pi-web hooks/useChatAppearance.ts, function by function:
//! the nine exported constants, `clampChatContentWidth` (`Number(value)`, a
//! non-finite value falls back to 820, then `Math.round` inside
//! `[820, 2000]`), `clampChatContentFontSize` (`value ?? 14`, non-finite → 14,
//! `Math.round` inside `[12, 24]`), `terminalFontSize`
//! (`clampChatContentFontSize(v) - 14 + 13`, so 14 → 13 and 18 → 17),
//! `readStoredPreference` (localStorage, a throw → null), `applyAppearance`
//! (the two custom properties `--chat-content-max-width` and
//! `--chat-content-font-size`, each `` `${n}px` ``), `getSnapshot` (built once
//! from the two stored preferences, clamped, and applied), the module-level
//! `appearance` cache and `listeners` set, `subscribeChatAppearance`
//! (add/remove), `setPreference` (clamp by key, rebuild the snapshot, apply,
//! write `String(nextValue)` to the key's storage key, notify every listener),
//! and the `setWidth`/`setFontSize` shorthands.
//!
//! TODO(untranslated): `useSyncExternalStore`, the `listeners` `Set` and
//! `document.documentElement.style.setProperty` — React/DOM; the store state
//! machine, the clamping and the exact property names and values are below.
//! TODO(untranslated): `window.localStorage` read/write — DOM; the keys and
//! the `String(value)` encoding are `read_stored_preference` /
//! `appearance_storage_value`.

pub const MODULE: &str = "hooks/useChatAppearance.ts";

pub const CHAT_CONTENT_WIDTH_DEFAULT: f64 = 820.0;
pub const CHAT_CONTENT_WIDTH_MIN: f64 = 820.0;
pub const CHAT_CONTENT_WIDTH_MAX: f64 = 2000.0;
pub const CHAT_CONTENT_WIDTH_STORAGE_KEY: &str = "pi-chat-content-width";
pub const CHAT_CONTENT_FONT_SIZE_DEFAULT: f64 = 14.0;
pub const CHAT_CONTENT_FONT_SIZE_MIN: f64 = 12.0;
pub const CHAT_CONTENT_FONT_SIZE_MAX: f64 = 24.0;
pub const CHAT_CONTENT_FONT_SIZE_STORAGE_KEY: &str = "pi-chat-content-font-size";
pub const TERMINAL_FONT_SIZE_DEFAULT: f64 = 13.0;

/// `applyAppearance`: `--chat-content-max-width: ${width}px`.
pub const SLOT_CHAT_WIDTH: &str = "--chat-content-max-width";
/// `applyAppearance`: `--chat-content-font-size: ${fontSize}px`.
pub const SLOT_CHAT_FONT_SIZE: &str = "--chat-content-font-size";

/// Which preference `setPreference` is writing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceKey {
    Width,
    FontSize,
}

impl AppearanceKey {
    /// The storage key and clamp `setPreference` picks for `key === "width"`.
    pub fn storage_key(self) -> &'static str {
        match self {
            AppearanceKey::Width => CHAT_CONTENT_WIDTH_STORAGE_KEY,
            AppearanceKey::FontSize => CHAT_CONTENT_FONT_SIZE_STORAGE_KEY,
        }
    }

    pub fn clamp(self, value: f64) -> f64 {
        match self {
            AppearanceKey::Width => clamp_chat_content_width(value),
            AppearanceKey::FontSize => clamp_chat_content_font_size(Some(value)),
        }
    }
}

/// The `ChatAppearance` snapshot: `width` and `fontSize`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChatAppearance {
    pub width: f64,
    pub font_size: f64,
}

impl Default for ChatAppearance {
    fn default() -> Self {
        Self {
            width: CHAT_CONTENT_WIDTH_DEFAULT,
            font_size: CHAT_CONTENT_FONT_SIZE_DEFAULT,
        }
    }
}

/// `clampChatContentWidth`: `Number(value)`; non-finite → 820; else
/// `Math.round` then clamp to `[820, 2000]`.
pub fn clamp_chat_content_width(value: f64) -> f64 {
    if !value.is_finite() {
        return CHAT_CONTENT_WIDTH_DEFAULT;
    }
    value
        .round()
        .clamp(CHAT_CONTENT_WIDTH_MIN, CHAT_CONTENT_WIDTH_MAX)
}

/// `clampChatContentFontSize`: `Number(value ?? 14)`; non-finite → 14; else
/// `Math.round` then clamp to `[12, 24]`.
pub fn clamp_chat_content_font_size(value: Option<f64>) -> f64 {
    let size = value.unwrap_or(CHAT_CONTENT_FONT_SIZE_DEFAULT);
    if !size.is_finite() {
        return CHAT_CONTENT_FONT_SIZE_DEFAULT;
    }
    size.round()
        .clamp(CHAT_CONTENT_FONT_SIZE_MIN, CHAT_CONTENT_FONT_SIZE_MAX)
}

/// The stored value is a string, and `Number("")` is 0 — JS-side: an empty
/// string parses to 0, which clamps to the minimum, so a blank stored width
/// yields 820 and a blank stored font size 12. A missing key is `null` and
/// keeps the default: `Number(null ?? 14) === 14`.
pub fn clamp_stored(value: Option<&str>, key: AppearanceKey) -> f64 {
    match value {
        None => match key {
            AppearanceKey::Width => clamp_chat_content_width(f64::NAN),
            AppearanceKey::FontSize => clamp_chat_content_font_size(None),
        },
        Some(text) => {
            let parsed: f64 = if text.trim().is_empty() { 0.0 } else { text.trim().parse().unwrap_or(f64::NAN) };
            match key {
                AppearanceKey::Width => clamp_chat_content_width(parsed),
                AppearanceKey::FontSize => clamp_chat_content_font_size(Some(parsed)),
            }
        }
    }
}

/// `terminalFontSize`: the chat size clamped, minus the chat default, plus the
/// terminal's own 13px default — so 14 → 13 and 18 → 17.
pub fn terminal_font_size(chat_font_size: Option<f64>) -> f64 {
    clamp_chat_content_font_size(chat_font_size) - CHAT_CONTENT_FONT_SIZE_DEFAULT
        + TERMINAL_FONT_SIZE_DEFAULT
}

/// `applyAppearance`: the two custom properties and their `px` values.
pub fn apply_appearance(appearance: ChatAppearance) -> [(&'static str, String); 2] {
    [
        (SLOT_CHAT_WIDTH, format!("{}px", appearance.width)),
        (SLOT_CHAT_FONT_SIZE, format!("{}px", appearance.font_size)),
    ]
}

/// `setPreference` writes `String(nextValue)` — an integer in every clamped
/// case, so no trailing `.0`.
pub fn appearance_storage_value(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// `getSnapshot`'s lazy initialisation: `appearance === null` → build it from
/// the two stored preferences (each clamped) and apply it.
pub fn initial_appearance(width_stored: Option<&str>, font_stored: Option<&str>) -> ChatAppearance {
    ChatAppearance {
        width: clamp_stored(width_stored, AppearanceKey::Width),
        font_size: clamp_stored(font_stored, AppearanceKey::FontSize),
    }
}

/// The module state behind `getSnapshot`/`setPreference`: the cached
/// `appearance` (built on first read) and the listeners `subscribeChatAppearance`
/// adds. `set` returns the value to persist and the property pairs to apply.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct AppearanceStore {
    pub appearance: Option<ChatAppearance>,
    pub width_stored: Option<String>,
    pub font_stored: Option<String>,
    pub listeners: usize,
    /// How many listener callbacks `set` has run so far (`listeners.forEach`).
    pub notified: u64,
}

impl AppearanceStore {
    /// `getSnapshot`: on the server (`typeof window === "undefined"`) the
    /// default is returned and nothing is cached; otherwise the first read
    /// builds and caches the snapshot.
    pub fn snapshot(&mut self, on_server: bool) -> ChatAppearance {
        if on_server {
            return ChatAppearance::default();
        }
        if self.appearance.is_none() {
            self.appearance = Some(initial_appearance(
                self.width_stored.as_deref(),
                self.font_stored.as_deref(),
            ));
        }
        self.appearance.expect("just built")
    }

    /// `subscribeChatAppearance`: add the listener, return a remover.
    pub fn subscribe(&mut self) {
        self.listeners += 1;
    }

    pub fn unsubscribe(&mut self) {
        self.listeners = self.listeners.saturating_sub(1);
    }

    /// `setPreference`: clamp by key, rebuild the snapshot from the current
    /// one with the one key replaced, store `String(nextValue)`, notify every
    /// listener. Returns the stored string for the caller to persist.
    pub fn set(&mut self, key: AppearanceKey, value: f64) -> String {
        let next = key.clamp(value);
        let mut appearance = self.snapshot(false);
        match key {
            AppearanceKey::Width => appearance.width = next,
            AppearanceKey::FontSize => appearance.font_size = next,
        }
        self.appearance = Some(appearance);
        match key {
            AppearanceKey::Width => self.width_stored = Some(appearance_storage_value(next)),
            AppearanceKey::FontSize => self.font_stored = Some(appearance_storage_value(next)),
        }
        self.notified += self.listeners as u64;
        appearance_storage_value(next)
    }
}

/// `readStoredPreference(key)`: the storage read's result, with a throw mapped
/// to the `null` the source returns from its catch.
pub fn read_stored_preference(
    read: impl FnOnce() -> Result<Option<String>, ()>,
) -> Option<String> {
    read().ok().flatten()
}

/// `setPreference`'s best-effort storage write: returns whether it succeeded.
/// The source swallows both a throw and the absence of `window`.
pub fn write_stored_preference(
    key: &str,
    value: &str,
    write: impl FnOnce(&str, &str) -> Result<(), ()>,
) -> bool {
    write(key, value).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_matches_source() {
        assert_eq!(clamp_chat_content_width(100.0), 820.0);
        assert_eq!(clamp_chat_content_width(3000.0), 2000.0);
        assert_eq!(clamp_chat_content_width(1200.4), 1200.0);
        assert_eq!(clamp_chat_content_width(1200.6), 1201.0);
        assert_eq!(clamp_chat_content_width(f64::NAN), 820.0);
    }

    #[test]
    fn keys_and_slots_match_source() {
        assert_eq!(AppearanceKey::Width.storage_key(), "pi-chat-content-width");
        assert_eq!(AppearanceKey::FontSize.storage_key(), "pi-chat-content-font-size");
        assert_eq!(SLOT_CHAT_WIDTH, "--chat-content-max-width");
        assert_eq!(SLOT_CHAT_FONT_SIZE, "--chat-content-font-size");
    }
}

#[cfg(test)]
mod use_chat_appearance_extra_tests {
    use super::*;

    #[test]
    fn font_clamps_match_source() {
        assert_eq!(clamp_chat_content_font_size(None), 14.0);
        assert_eq!(clamp_chat_content_font_size(Some(30.0)), 24.0);
        assert_eq!(clamp_chat_content_font_size(Some(1.0)), 12.0);
        assert_eq!(clamp_chat_content_font_size(Some(f64::NAN)), 14.0);
        assert_eq!(terminal_font_size(Some(18.0)), 17.0);
        assert_eq!(terminal_font_size(Some(14.0)), 13.0);
        assert_eq!(terminal_font_size(None), 13.0);
    }

    #[test]
    fn stored_values_match_source() {
        assert_eq!(clamp_stored(None, AppearanceKey::Width), 820.0);
        assert_eq!(clamp_stored(None, AppearanceKey::FontSize), 14.0);
        assert_eq!(clamp_stored(Some("1400"), AppearanceKey::Width), 1400.0);
        assert_eq!(clamp_stored(Some("9999"), AppearanceKey::Width), 2000.0);
        assert_eq!(clamp_stored(Some(""), AppearanceKey::Width), 820.0);
        assert_eq!(clamp_stored(Some(""), AppearanceKey::FontSize), 12.0);
        assert_eq!(clamp_stored(Some("junk"), AppearanceKey::FontSize), 14.0);
    }

    #[test]
    fn apply_appearance_strings_match_source() {
        assert_eq!(
            apply_appearance(ChatAppearance { width: 820.0, font_size: 14.0 }),
            [
                ("--chat-content-max-width", "820px".to_string()),
                ("--chat-content-font-size", "14px".to_string()),
            ]
        );
        assert_eq!(appearance_storage_value(820.0), "820");
        assert_eq!(appearance_storage_value(14.0), "14");
    }

    #[test]
    fn store_matches_source() {
        let mut store = AppearanceStore {
            width_stored: Some("1500".into()),
            font_stored: Some("18".into()),
            ..Default::default()
        };
        // Server snapshot leaves the cache alone.
        assert_eq!(store.snapshot(true), ChatAppearance::default());
        assert!(store.appearance.is_none());
        // First client read builds from storage.
        assert_eq!(
            store.snapshot(false),
            ChatAppearance { width: 1500.0, font_size: 18.0 }
        );
        // set clamps, caches and notifies.
        store.subscribe();
        assert_eq!(store.set(AppearanceKey::FontSize, 99.0), "24");
        assert_eq!(store.appearance.unwrap().font_size, 24.0);
        assert_eq!(store.appearance.unwrap().width, 1500.0);
        assert_eq!(store.font_stored.as_deref(), Some("24"));
        assert_eq!(store.listeners, 1);
        store.unsubscribe();
        assert_eq!(store.listeners, 0);
    }
}

#[cfg(test)]
mod use_chat_appearance_depth_tests {
    use super::*;

    #[test]
    fn storage_read_and_write_are_best_effort() {
        assert_eq!(
            read_stored_preference(|| Ok(Some("1500".to_string()))),
            Some("1500".to_string())
        );
        assert_eq!(read_stored_preference(|| Ok(None)), None);
        assert_eq!(read_stored_preference(|| Err(())), None);
        assert!(write_stored_preference("k", "v", |key, value| {
            assert_eq!((key, value), ("k", "v"));
            Ok(())
        }));
        assert!(!write_stored_preference("k", "v", |_, _| Err(())));
    }

    #[test]
    fn each_set_notifies_every_subscribed_listener_and_keeps_storage_keyed() {
        let mut store = AppearanceStore::default();
        store.subscribe();
        store.subscribe();
        assert_eq!(store.listeners, 2);
        let raw = store.set(AppearanceKey::Width, 100.0);
        assert_eq!(raw, "820");
        assert_eq!(store.notified, 2);
        assert_eq!(store.width_stored.as_deref(), Some("820"));
        assert_eq!(store.font_stored, None);
        let raw = store.set(AppearanceKey::FontSize, 30.0);
        assert_eq!(raw, "24");
        assert_eq!(store.notified, 4);
        assert_eq!(store.font_stored.as_deref(), Some("24"));
        assert_eq!(store.width_stored.as_deref(), Some("820"));
        store.unsubscribe();
        store.set(AppearanceKey::Width, 1200.0);
        assert_eq!(store.notified, 5);
        assert_eq!(store.listeners, 1);
        assert_eq!(store.width_stored.as_deref(), Some("1200"));
    }

    #[test]
    fn clamping_edges_match_javascript_rounding() {
        assert_eq!(clamp_chat_content_width(819.5), 820.0);
        assert_eq!(clamp_chat_content_width(2000.4), 2000.0);
        assert_eq!(clamp_chat_content_width(f64::INFINITY), 820.0);
        assert_eq!(clamp_chat_content_font_size(Some(12.4)), 12.0);
        assert_eq!(clamp_chat_content_font_size(Some(24.5)), 24.0);
        assert_eq!(clamp_chat_content_font_size(Some(f64::NEG_INFINITY)), 14.0);
        assert_eq!(terminal_font_size(Some(12.0)), 11.0);
        assert_eq!(terminal_font_size(Some(24.0)), 23.0);
    }

    #[test]
    fn server_read_does_not_cache_and_later_set_builds_from_storage() {
        let mut store = AppearanceStore::default();
        assert_eq!(store.snapshot(true), ChatAppearance::default());
        assert!(store.appearance.is_none());
        // set calls getSnapshot (client): builds default first, then applies.
        let raw = store.set(AppearanceKey::Width, 1400.0);
        assert_eq!(raw, "1400");
        assert_eq!(
            store.appearance,
            Some(ChatAppearance { width: 1400.0, font_size: 14.0 })
        );
        assert_eq!(store.width_stored.as_deref(), Some("1400"));
        assert_eq!(store.notified, 0);
    }
}
