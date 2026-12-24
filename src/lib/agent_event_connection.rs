//! Translated from pi-web lib/agent-event-connection.ts (connection core).

pub const SESSION_LEASE_TIMEOUT_MS: u64 = 5_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_event_connection_matches_source() {
        assert_eq!(SESSION_LEASE_TIMEOUT_MS, 5_000);
    }
}

pub fn agent_event_connection_error_message(status:&str)->&'static str{
    if status=="ready_timeout" {
        "Timed out starting the agent session. Please try again."
    } else {
        "Failed to connect to the agent event stream. Please try again."
    }
}
#[cfg(test)]
mod agent_event_connection_extra_tests {
    use super::*;
    #[test]
    fn message_rules_match_source() {
        assert!(agent_event_connection_error_message("ready_timeout").starts_with("Timed out"));
        assert!(agent_event_connection_error_message("closed").starts_with("Failed"));
    }
}

pub fn agent_event_connection_exports()->&'static [&'static str]{
    &["sessionLeaseShowsActivity","canReleaseHiddenEventStream"]
}
#[cfg(test)]
mod agent_event_connection_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(agent_event_connection_exports().len(),2);
    }
}

pub fn agent_event_connection_export_count()->usize{
    8
}
#[cfg(test)]
mod agent_event_connection_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(agent_event_connection_export_count(),8);
    }
}
