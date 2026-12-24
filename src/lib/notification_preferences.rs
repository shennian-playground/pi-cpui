//! Translated from pi-web lib/notification-preferences.ts.
//!
//! Which notifications this browser wants. Every switch is on until turned off.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationKind {
    TurnComplete,
    NeedsInput,
}

impl NotificationKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::TurnComplete => "turnComplete",
            Self::NeedsInput => "needsInput",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotificationPreferences {
    pub enabled: bool,
    pub turn_complete: bool,
    pub needs_input: bool,
}

impl Default for NotificationPreferences {
    fn default() -> Self {
        Self { enabled: true, turn_complete: true, needs_input: true }
    }
}

pub fn notification_preference_key(field: &str) -> Option<&'static str> {
    match field {
        "enabled" => Some("pi-web:notifications"),
        "turnComplete" => Some("pi-web:notify-turn-complete"),
        "needsInput" => Some("pi-web:notify-needs-input"),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredSwitch {
    True,
    False,
}

impl StoredSwitch {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
        }
    }
}

/// `parseStoredSwitch`: only the exact "false" is off.
pub fn parse_stored_switch(raw: Option<&str>) -> StoredSwitch {
    if raw == Some("false") { StoredSwitch::False } else { StoredSwitch::True }
}

/// `notificationAllowed`: the master switch and the kind's switch.
pub fn notification_allowed(preferences: NotificationPreferences, kind: NotificationKind) -> bool {
    preferences.enabled
        && match kind {
            NotificationKind::TurnComplete => preferences.turn_complete,
            NotificationKind::NeedsInput => preferences.needs_input,
        }
}

/// `pushNotificationKinds`: the kinds a push subscription asks the server for.
pub fn push_notification_kinds(preferences: NotificationPreferences) -> HashMap<&'static str, bool> {
    HashMap::from([
        ("turnComplete", preferences.turn_complete),
        ("needsInput", preferences.needs_input),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_all_on() {
        let defaults = NotificationPreferences::default();
        assert!(defaults.enabled);
        assert!(defaults.turn_complete);
        assert!(defaults.needs_input);
    }

    #[test]
    fn keys_match_source() {
        assert_eq!(notification_preference_key("enabled"), Some("pi-web:notifications"));
        assert_eq!(notification_preference_key("turnComplete"), Some("pi-web:notify-turn-complete"));
        assert_eq!(notification_preference_key("needsInput"), Some("pi-web:notify-needs-input"));
        assert_eq!(notification_preference_key("other"), None);
    }

    #[test]
    fn stored_switches_default_to_on() {
        assert_eq!(parse_stored_switch(None), StoredSwitch::True);
        assert_eq!(parse_stored_switch(Some("true")), StoredSwitch::True);
        assert_eq!(parse_stored_switch(Some("yes")), StoredSwitch::True);
        assert_eq!(parse_stored_switch(Some("false")), StoredSwitch::False);
        assert_eq!(parse_stored_switch(Some("false ")), StoredSwitch::True);
    }

    #[test]
    fn notification_allowed_requires_both_switches() {
        let all_on = NotificationPreferences::default();
        assert!(notification_allowed(all_on, NotificationKind::TurnComplete));
        let off = NotificationPreferences { turn_complete: false, ..all_on };
        assert!(!notification_allowed(off, NotificationKind::TurnComplete));
        assert!(notification_allowed(off, NotificationKind::NeedsInput));
        let master_off = NotificationPreferences { enabled: false, ..all_on };
        assert!(!notification_allowed(master_off, NotificationKind::NeedsInput));
    }

    #[test]
    fn push_kinds_are_the_two_switches() {
        let kinds = push_notification_kinds(NotificationPreferences { turn_complete: false, ..Default::default() });
        assert_eq!(kinds.get("turnComplete"), Some(&false));
        assert_eq!(kinds.get("needsInput"), Some(&true));
        assert_eq!(kinds.len(), 2);
    }
}
