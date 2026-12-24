//! Translated from pi-web hooks/useFontPreferences.ts, function by function:
//! `FONT_KINDS = ["ui", "mono"]`, `PREFERENCE_KEYS = Object.keys(FONT_STORAGE_KEYS)`
//! (the four keys `ui`, `mono`, `uiWeight`, `monoWeight`),
//! `readStoredPreferences` (start from `DEFAULT_FONT_PREFERENCES`; per kind
//! `readFontPreference(localStorage.getItem(FONT_STORAGE_KEYS[kind]))` and
//! `readFontWeight(localStorage.getItem(FONT_STORAGE_KEYS[`${kind}Weight`]))`,
//! each kind in its own try/catch so blocked storage leaves the defaults),
//! `applyPreferences` (per kind: `--font-${kind}` set to
//! `fontFamilyOverride(kind, value)` when truthy, else removed;
//! `${property}-weight` removed when the weight equals `FONT_WEIGHT_DEFAULT`,
//! else set to `String(weight)`), `getSnapshot` (the server default, else the
//! lazy read-and-apply), `notify`, `onStorage` (a `StorageEvent` whose key is
//! non-null and not one of the four values is ignored; a re-read that differs
//! in no field does nothing; otherwise cache, apply and notify),
//! `subscribeFontPreferences` (attaches the window `storage` listener only
//! when the first listener arrives and removes it with the last; calls
//! `getSnapshot()` on subscribe) and `setPreferences` (only the changed keys,
//! applied and cached; per changed key the default removes the item and any
//! other value stores `String(next[key])`, a throw still leaving the value
//! applied in memory; notify).
//!
//! TODO(untranslated): `useSyncExternalStore`, the `storage` window event and
//! `document.documentElement.style.setProperty`/`removeProperty` — React/DOM;
//! the property names, the default-removal rule and the store are below.
//! TODO(untranslated): `localStorage` get/set/remove — DOM; the removal rule
//! for a default value is the part worth restating and is below.
//! Integration: `FONT_STORAGE_KEYS`, `DEFAULT_FONT_PREFERENCES`,
//! `FONT_WEIGHT_DEFAULT`, `fontFamilyOverride`, `readFontPreference`,
//! `readFontWeight`, `FontKind`, `FontPreferences` live in
//! lib/font-preferences.ts (another line); the storage keys are restated here
//! only as names, and the caller passes the parsed values in.

pub const MODULE: &str = "hooks/useFontPreferences.ts";

/// `const FONT_KINDS: FontKind[] = ["ui", "mono"]`.
pub const FONT_KINDS: [&str; 2] = ["ui", "mono"];
/// The custom properties `applyPreferences` writes: `` `--font-${kind}` `` and
/// `` `--font-${kind}-weight` ``.
pub const FONT_PROPERTY_PREFIX: &str = "--font-";
pub const FONT_WEIGHT_PROPERTY_SUFFIX: &str = "-weight";
/// The four preference keys, in the order `Object.keys(FONT_STORAGE_KEYS)`
/// yields them (the two families then their weights).
pub const PREFERENCE_KEYS: [&str; 4] = ["ui", "mono", "uiWeight", "monoWeight"];

/// The CSS custom property for a family: `--font-ui`, `--font-mono`.
pub fn font_property(kind: &str) -> String {
    format!("{FONT_PROPERTY_PREFIX}{kind}")
}

/// The CSS custom property for a weight: `--font-ui-weight`, `--font-mono-weight`.
pub fn font_weight_property(kind: &str) -> String {
    format!("{}{FONT_WEIGHT_PROPERTY_SUFFIX}", font_property(kind))
}

/// What `applyPreferences` does with a family: set the property to the
/// override when there is one, remove it otherwise.
pub fn apply_font_family(
    kind: &str,
    override_value: Option<&str>,
) -> (String, Option<String>) {
    let property = font_property(kind);
    match override_value {
        Some(value) if !value.is_empty() => (property, Some(value.to_string())),
        _ => (property, None),
    }
}

/// What `applyPreferences` does with a weight: the default removes the
/// property, any other weight sets it to `String(weight)`.
pub fn apply_font_weight(kind: &str, weight: i32, default_weight: i32) -> (String, Option<String>) {
    let property = font_weight_property(kind);
    if weight == default_weight {
        (property, None)
    } else {
        (property, Some(weight.to_string()))
    }
}

/// Whether a `StorageEvent` for `key` is one this hook cares about: a null key
/// (`localStorage.clear()`) touches all of them, and only the four keys are
/// checked otherwise.
pub fn font_storage_event_relevant(key: Option<&str>) -> bool {
    match key {
        None => true,
        Some(key) => PREFERENCE_KEYS.contains(&key),
    }
}

/// `setPreferences`: what is written for one changed key — removed when the
/// new value equals the default, else `String(next)`. A localStorage throw is
/// swallowed and the value is still applied in memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontStorageWrite {
    Remove,
    Set(String),
}

pub fn font_storage_write(value: &str, default_value: &str) -> FontStorageWrite {
    if value == default_value {
        FontStorageWrite::Remove
    } else {
        FontStorageWrite::Set(value.to_string())
    }
}

/// The store's snapshot: the four text values (`ui`, `mono` families as their
/// overrides, `uiWeight`, `monoWeight` as strings) — exactly the fields
/// `PREFERENCE_KEYS` names.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FontPreferences {
    pub ui: String,
    pub mono: String,
    pub ui_weight: String,
    pub mono_weight: String,
}

impl FontPreferences {
    /// Field by key, for the `Object.keys` comparison in `onStorage` and the
    /// changed-key filter in `setPreferences`.
    pub fn get(&self, key: &str) -> &str {
        match key {
            "ui" => &self.ui,
            "mono" => &self.mono,
            "uiWeight" => &self.ui_weight,
            "monoWeight" => &self.mono_weight,
            _ => "",
        }
    }

    pub fn set(&mut self, key: &str, value: String) {
        match key {
            "ui" => self.ui = value,
            "mono" => self.mono = value,
            "uiWeight" => self.ui_weight = value,
            "monoWeight" => self.mono_weight = value,
            _ => {}
        }
    }

    /// The keys whose value differs between two snapshots, in
    /// `PREFERENCE_KEYS` order.
    pub fn changed_keys(&self, next: &FontPreferences) -> Vec<&'static str> {
        PREFERENCE_KEYS
            .iter()
            .copied()
            .filter(|key| self.get(key) != next.get(key))
            .collect()
    }

    /// `resetFontPreference(kind)`: the family is cleared (`""`) and the weight
    /// goes back to the default, the other font untouched.
    pub fn reset(&mut self, kind: &str, default_weight: i32) {
        self.set(kind, String::new());
        let weight_key = match kind {
            "ui" => "uiWeight",
            "mono" => "monoWeight",
            _ => return,
        };
        self.set(weight_key, default_weight.to_string());
    }
}

/// `onStorage`'s decision: a re-read that differs in no field is ignored, a
/// `key` outside the four is ignored, a null key is treated as a change.
pub fn font_storage_changed(current: &FontPreferences, next: &FontPreferences, key: Option<&str>) -> bool {
    if !font_storage_event_relevant(key) {
        return false;
    }
    !current.changed_keys(next).is_empty()
}

/// The listeners' bookkeeping behind `subscribeFontPreferences`: the window
/// `storage` listener is attached only while at least one listener is
/// subscribed.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FontSubscriptionState {
    pub listeners: usize,
    pub storage_listener_attached: bool,
}

impl FontSubscriptionState {
    /// Returns whether the window listener had to be added.
    pub fn subscribe(&mut self) -> bool {
        let added = !self.storage_listener_attached;
        self.listeners += 1;
        self.storage_listener_attached = true;
        added
    }

    /// Returns whether the window listener had to be removed.
    pub fn unsubscribe(&mut self) -> bool {
        self.listeners = self.listeners.saturating_sub(1);
        if self.listeners == 0 && self.storage_listener_attached {
            self.storage_listener_attached = false;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_property_names_match_source() {
        assert_eq!(font_property("ui"), "--font-ui");
        assert_eq!(font_property("mono"), "--font-mono");
        assert_eq!(font_weight_property("ui"), "--font-ui-weight");
        assert_eq!(FONT_KINDS, ["ui", "mono"]);
        assert_eq!(PREFERENCE_KEYS, ["ui", "mono", "uiWeight", "monoWeight"]);
    }
}

#[cfg(test)]
mod use_font_preferences_extra_tests {
    use super::*;

    #[test]
    fn family_override_sets_or_removes() {
        assert_eq!(
            apply_font_family("ui", Some("\"Inter\"")),
            ("--font-ui".to_string(), Some("\"Inter\"".to_string()))
        );
        assert_eq!(
            apply_font_family("ui", Some("")),
            ("--font-ui".to_string(), None)
        );
        assert_eq!(
            apply_font_family("mono", None),
            ("--font-mono".to_string(), None)
        );
    }

    #[test]
    fn a_default_weight_removes_the_property() {
        assert_eq!(apply_font_weight("ui", 400, 400), ("--font-ui-weight".into(), None));
        assert_eq!(
            apply_font_weight("ui", 600, 400),
            ("--font-ui-weight".to_string(), Some("600".to_string()))
        );
        assert_eq!(
            apply_font_weight("mono", 300, 400),
            ("--font-mono-weight".to_string(), Some("300".to_string()))
        );
    }

    #[test]
    fn storage_events_are_filtered() {
        assert!(font_storage_event_relevant(None));
        assert!(font_storage_event_relevant(Some("ui")));
        assert!(font_storage_event_relevant(Some("monoWeight")));
        assert!(!font_storage_event_relevant(Some("pi-theme")));
    }

    #[test]
    fn a_default_value_is_removed_not_stored() {
        assert_eq!(
            font_storage_write("", ""),
            FontStorageWrite::Remove
        );
        assert_eq!(
            font_storage_write("\"Inter\"", ""),
            FontStorageWrite::Set("\"Inter\"".to_string())
        );
        assert_eq!(
            font_storage_write("400", "400"),
            FontStorageWrite::Remove
        );
        assert_eq!(
            font_storage_write("600", "400"),
            FontStorageWrite::Set("600".to_string())
        );
    }

    #[test]
    fn unchanged_preferences_skip_the_write() {
        let current = FontPreferences {
            ui: "".into(),
            mono: "".into(),
            ui_weight: "400".into(),
            mono_weight: "400".into(),
        };
        let same = current.clone();
        assert!(same.changed_keys(&current).is_empty());
        assert!(!font_storage_changed(&current, &same, Some("ui")));

        let mut next = current.clone();
        next.mono_weight = "600".into();
        assert_eq!(next.changed_keys(&current), vec!["monoWeight"]);
        assert!(font_storage_changed(&current, &next, Some("monoWeight")));
        // An unrelated storage key never notifies.
        assert!(!font_storage_changed(&current, &next, Some("pi-theme")));
        // `localStorage.clear()` (a null key) re-reads everything.
        assert!(font_storage_changed(&current, &next, None));
    }

    #[test]
    fn reset_clears_family_and_weight_only_for_that_font() {
        let mut prefs = FontPreferences {
            ui: "\"Inter\"".into(),
            mono: "\"Mono\"".into(),
            ui_weight: "600".into(),
            mono_weight: "300".into(),
        };
        prefs.reset("ui", 400);
        assert_eq!(prefs.ui, "");
        assert_eq!(prefs.ui_weight, "400");
        assert_eq!(prefs.mono, "\"Mono\"");
        assert_eq!(prefs.mono_weight, "300");
    }

    #[test]
    fn the_storage_listener_follows_the_first_and_last_listener() {
        let mut state = FontSubscriptionState::default();
        assert!(state.subscribe());
        assert!(!state.subscribe());
        assert_eq!(state.listeners, 2);
        assert!(!state.unsubscribe());
        assert!(state.unsubscribe());
        assert!(!state.storage_listener_attached);
    }
}
