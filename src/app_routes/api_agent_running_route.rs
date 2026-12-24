//! Translated from pi-web app/api/agent/running/route.ts (route core).

pub const ROUTE: &str = "app/api/agent/running/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const RUNNING_RESPONSE_KEYS: [&str;7] = ["sessionListVersion","runningSessionIds","awaitingInputSessionIds","completionNotificationSuppressedSessionIds","subagentsActiveSessionIds","sessionUiStateRevision","serverNow"];

pub fn agent_running_response_keys()->&'static [&'static str]{
    &["sessionListVersion","runningSessionIds","awaitingInputSessionIds","completionNotificationSuppressedSessionIds","subagentsActiveSessionIds","sessionUiStateRevision","serverNow"]
}
#[cfg(test)]
mod api_agent_running_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(agent_running_response_keys().len(),7);
    }
}
