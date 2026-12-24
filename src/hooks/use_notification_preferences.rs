//! Translated from pi-web hooks/useNotificationPreferences.ts, function by
//! function: the three `createStoredChoice` stores (`enabled`,
//! `turnComplete`, `needsInput`), each with `parseStoredSwitch` and the
//! default `"true"` — a missing key or junk reads as on;
//! `setNotificationPreference(key, on)` writes `on ? "true" : "false"` to the
//! matching store; `getNotificationPreferences()` reads all three outside a
//! render and answers `=== "true"` per switch (the effect of the first render
//! after server rendering would see the server's all-on snapshot, this reads
//! the browser's), and `useNotificationPreferences()` is the same three
//! reads through the store hooks, memoised into one object the components and
//! tabs share.
//!
//! TODO(untranslated): `createStoredChoice`/`useSyncExternalStore` and
//! `localStorage` — React/DOM; the `"true"`/`"false"` encoding, the all-on
//! default and the parse rule are below.
//! Integration: `NOTIFICATION_PREFERENCE_KEYS`, `parseStoredSwitch` and
//! `NotificationPreferences` live in lib/notification-preferences.ts (another
//! line); the three key names are carried as fields of the parameter object.

pub const MODULE: &str = "hooks/useNotificationPreferences.ts";

/// The three switches' names, in the object's own order.
pub const NOTIFICATION_SWITCHES: [&str; 3] = ["enabled", "turnComplete", "needsInput"];
/// The default for all three: on.
pub const NOTIFICATION_SWITCH_DEFAULT: &str = "true";
/// What `setNotificationPreference` writes.
pub const NOTIFICATION_ON: &str = "true";
pub const NOTIFICATION_OFF: &str = "false";

/// The three switches on one browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotificationPreferences {
    pub enabled: bool,
    pub turn_complete: bool,
    pub needs_input: bool,
}

impl Default for NotificationPreferences {
    fn default() -> Self {
        // `parseStoredSwitch` with the `"true"` default: all three on.
        Self {
            enabled: true,
            turn_complete: true,
            needs_input: true,
        }
    }
}

impl NotificationPreferences {
    pub fn get(&self, key: &str) -> bool {
        match key {
            "enabled" => self.enabled,
            "turnComplete" => self.turn_complete,
            "needsInput" => self.needs_input,
            _ => false,
        }
    }

    pub fn set(&mut self, key: &str, on: bool) {
        match key {
            "enabled" => self.enabled = on,
            "turnComplete" => self.turn_complete = on,
            "needsInput" => self.needs_input = on,
            _ => {}
        }
    }
}

/// `parseStoredSwitch` with the `"true"` default: `"false"` is off, anything
/// else — absent, `"true"`, junk — is on.
pub fn parse_stored_switch(raw: Option<&str>) -> bool {
    raw != Some(NOTIFICATION_OFF)
}

/// `setNotificationPreference(key, on)`: the value written to that switch's
/// store, and the same value the store reports back.
pub fn notification_switch_raw(on: bool) -> &'static str {
    if on {
        NOTIFICATION_ON
    } else {
        NOTIFICATION_OFF
    }
}

/// The read a store answers for a raw value: `=== "true"`.
pub fn notification_preferences_from_raw(
    enabled: Option<&str>,
    turn_complete: Option<&str>,
    needs_input: Option<&str>,
) -> NotificationPreferences {
    NotificationPreferences {
        enabled: enabled == Some(NOTIFICATION_ON),
        turn_complete: turn_complete == Some(NOTIFICATION_ON),
        needs_input: needs_input == Some(NOTIFICATION_ON),
    }
}

/// The server's snapshot: all three on (what `notification_preferences_from_raw`
/// gives for three stored `"true"`s, which is what `getNotificationPreferences`
/// is documented as *not* being — it reads the browser's).
pub fn notification_preferences_server_snapshot() -> NotificationPreferences {
    NotificationPreferences::default()
}

/// Writing a switch round-trips through the parse: `"true"` reads on, `"false"`
/// reads off.
pub fn notification_switch_round_trips(on: bool) -> bool {
    parse_stored_switch(Some(notification_switch_raw(on))) == on
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_match_source() {
        assert_eq!(
            NOTIFICATION_SWITCHES,
            ["enabled", "turnComplete", "needsInput"]
        );
        assert_eq!(NOTIFICATION_ON, "true");
        assert_eq!(NOTIFICATION_OFF, "false");
        assert!(notification_switch_round_trips(true));
        assert!(notification_switch_round_trips(false));
    }
}

#[cfg(test)]
mod use_notification_preferences_extra_tests {
    use super::*;

    #[test]
    fn the_default_is_all_on() {
        assert_eq!(parse_stored_switch(None), true);
        assert_eq!(parse_stored_switch(Some("true")), true);
        assert_eq!(parse_stored_switch(Some("false")), false);
        assert_eq!(parse_stored_switch(Some("junk")), true);
        assert_eq!(notification_preferences_server_snapshot(), NotificationPreferences::default());
    }

    #[test]
    fn reads_follow_the_stored_strings() {
        let prefs = notification_preferences_from_raw(Some("false"), Some("true"), None);
        assert!(!prefs.enabled);
        assert!(prefs.turn_complete);
        assert!(!prefs.needs_input);
    }

    #[test]
    fn set_writes_the_matching_switch_only() {
        let mut prefs = NotificationPreferences::default();
        prefs.set("needsInput", false);
        assert!(!prefs.needs_input);
        assert!(prefs.enabled);
        assert!(prefs.turn_complete);
        assert_eq!(notification_switch_raw(false), "false");
        assert_eq!(notification_switch_raw(true), "true");
        assert!(prefs.get("needsInput") == false);
        assert!(prefs.get("enabled"));
    }

    #[test]
    fn every_switch_name_is_readable() {
        for key in NOTIFICATION_SWITCHES {
            let mut prefs = NotificationPreferences::default();
            prefs.set(key, false);
            assert!(!prefs.get(key));
            prefs.set(key, true);
            assert!(prefs.get(key));
        }
    }
}
