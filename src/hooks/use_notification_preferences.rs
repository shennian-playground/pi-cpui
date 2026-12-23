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

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct NotificationPreferences {
    pub enabled: bool,
    pub turn_complete: bool,
    pub needs_input: bool,
}
pub fn stored_switch_on(stored:Option<&str>)->bool{ stored.unwrap_or("true")=="true" }
pub fn notification_preferences_from_stored(enabled:Option<&str>,turn_complete:Option<&str>,needs_input:Option<&str>)->NotificationPreferences{
    NotificationPreferences{
        enabled:stored_switch_on(enabled),
        turn_complete:stored_switch_on(turn_complete),
        needs_input:stored_switch_on(needs_input),
    }
}
pub fn notification_preference_stored_value(on:bool)->&'static str{ if on {"true"} else {"false"} }
#[cfg(test)]
mod use_notification_preferences_extra_tests {
    use super::*;
    #[test]
    fn switches_default_on() {
        assert_eq!(notification_preferences_from_stored(None,Some("false"),Some("true")),
            NotificationPreferences{enabled:true,turn_complete:false,needs_input:true});
    }
}
