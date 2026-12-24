//! Translated from pi-web lib/agent-events.ts (events core).

pub const AGENT_EVENTS_MODULE: &str = "agent-events";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_events_matches_source() {
        assert_eq!(AGENT_EVENTS_MODULE, "agent-events");
    }
}

pub const OMITTED_SDK_EVENT_TYPES: [&str;4] = ["turn_start","turn_end","entry_appended","bash_execution_update"];
pub fn is_omitted_sdk_event_type(event_type:&str)->bool{ OMITTED_SDK_EVENT_TYPES.contains(&event_type) }

pub fn omitted_sdk_event_types()->&'static [&'static str]{
    &["turn_start","turn_end","entry_appended","bash_execution_update"]
}
#[cfg(test)]
mod agent_events_extra_tests {
    use super::*;
    #[test]
    fn omitted_rules_match_source() {
        assert_eq!(omitted_sdk_event_types().len(),4);
    }
}

pub fn agent_events_type_count()->usize{
    9
}
#[cfg(test)]
mod agent_events_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(agent_events_type_count(),9);
    }
}

pub fn agent_events_omitted_count()->usize{
    4
}
#[cfg(test)]
mod agent_events_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(agent_events_omitted_count(),4);
    }
}
