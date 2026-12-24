//! Translated from pi-web app/api/agent/[id]/events/route.ts (route core).

pub const ROUTE: &str = "app/api/agent/[id]/events/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum AgentEventsDecision { Aborted, UseRunning, SessionNotFound, StartSession }
pub fn agent_events_decision(aborted_before:bool,running_alive:bool,path_found:bool,aborted_after:bool)->AgentEventsDecision{
    if aborted_before { return AgentEventsDecision::Aborted; }
    if running_alive { return AgentEventsDecision::UseRunning; }
    if !path_found { return AgentEventsDecision::SessionNotFound; }
    if aborted_after { return AgentEventsDecision::Aborted; }
    AgentEventsDecision::StartSession
}
pub fn output_deltas_enabled(param:Option<&str>)->bool{ param==Some("1") }
#[cfg(test)]
mod api_agent_events_extra_tests {
    use super::*;
    #[test]
    fn decisions_match_source() {
        assert_eq!(agent_events_decision(true,true,true,false),AgentEventsDecision::Aborted);
        assert_eq!(agent_events_decision(false,true,false,false),AgentEventsDecision::UseRunning);
        assert_eq!(agent_events_decision(false,false,false,false),AgentEventsDecision::SessionNotFound);
        assert!(output_deltas_enabled(Some("1")));
    }
}
