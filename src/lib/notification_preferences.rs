//! Translated from pi-web lib/notification-preferences.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationKind {
    TurnComplete,
    NeedsInput,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotificationPreferences {
    pub enabled: bool,
    pub turn_complete: bool,
    pub needs_input: bool,
}

pub const NOTIFICATION_ENABLED_KEY: &str = "pi-web:notifications";
pub const NOTIFICATION_TURN_COMPLETE_KEY: &str = "pi-web:notify-turn-complete";
pub const NOTIFICATION_NEEDS_INPUT_KEY: &str = "pi-web:notify-needs-input";

pub fn parse_stored_switch(raw: Option<&str>) -> bool {
    raw != Some("false")
}

pub fn notification_allowed(preferences: NotificationPreferences, kind: NotificationKind) -> bool {
    preferences.enabled
        && match kind {
            NotificationKind::TurnComplete => preferences.turn_complete,
            NotificationKind::NeedsInput => preferences.needs_input,
        }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notification_matches_source() {
        assert!(parse_stored_switch(None));
        assert!(!parse_stored_switch(Some("false")));
        let prefs = NotificationPreferences { enabled: true, turn_complete: true, needs_input: false };
        assert!(notification_allowed(prefs, NotificationKind::TurnComplete));
        assert!(!notification_allowed(prefs, NotificationKind::NeedsInput));
    }
}
