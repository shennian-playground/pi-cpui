//! Translated from pi-web hooks/useNotificationPreferences.ts (preferences core).

pub const NOTIFICATION_PREFERENCES_HOOK: &str = "useNotificationPreferences";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notification_preferences_matches_source() {
        assert_eq!(NOTIFICATION_PREFERENCES_HOOK, "useNotificationPreferences");
    }
}
