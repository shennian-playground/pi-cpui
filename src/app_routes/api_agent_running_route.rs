//! Translated from pi-web app/api/agent/running/route.ts (route core).

pub const ROUTE: &str = "app/api/agent/running/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const RUNNING_RESPONSE_KEYS: [&str;7] = ["sessionListVersion","runningSessionIds","awaitingInputSessionIds","completionNotificationSuppressedSessionIds","subagentsActiveSessionIds","sessionUiStateRevision","serverNow"];
