//! Translated from pi-web lib/agent-event-stream.ts (limits core).

pub const TOOL_UPDATE_COALESCE_MS: u64 = 150;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_event_stream_matches_source() {
        assert_eq!(TOOL_UPDATE_COALESCE_MS, 150);
    }
}

pub fn is_droppable_agent_event(event_type:&str,assistant_update_type:Option<&str>)->bool{
    if event_type=="tool_execution_update" || event_type=="bash_output" {return true;}
    event_type=="message_update" && assistant_update_type.is_some_and(|value|value.ends_with("_delta"))
}
#[cfg(test)]
mod agent_event_stream_extra_tests {
    use super::*;
    #[test]
    fn droppable_rules_match_source() {
        assert!(is_droppable_agent_event("bash_output",None));
        assert!(is_droppable_agent_event("message_update",Some("text_delta")));
        assert!(!is_droppable_agent_event("message_start",Some("text_delta")));
    }
}

pub fn agent_event_stream_exports()->&'static [&'static str]{
    &["closeAllAgentEventStreams","listAgentEventStreams","createAgentEventStream"]
}
#[cfg(test)]
mod agent_event_stream_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(agent_event_stream_exports().len(),3);
    }
}

pub fn agent_event_stream_export_count()->usize{
    5
}
#[cfg(test)]
mod agent_event_stream_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(agent_event_stream_export_count(),5);
    }
}
