//! Translated from pi-web app/api/sessions/[id]/state/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/state/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SessionStateDecision { Running, NotRunning, NotFound }
pub fn session_state_decision(rpc_alive:bool,path_resolves:bool)->SessionStateDecision{
    if rpc_alive { SessionStateDecision::Running }
    else if !path_resolves { SessionStateDecision::NotFound }
    else { SessionStateDecision::NotRunning }
}
pub const SESSION_NOT_FOUND_ERROR: &str = "Session not found";
pub const SESSION_STATE_NOT_FOUND_STATUS: u16 = 404;
#[cfg(test)]
mod api_sessions_id_state_extra_tests {
    use super::*;
    #[test]
    fn state_decisions() {
        assert_eq!(session_state_decision(true,false),SessionStateDecision::Running);
        assert_eq!(session_state_decision(false,false),SessionStateDecision::NotFound);
        assert_eq!(session_state_decision(false,true),SessionStateDecision::NotRunning);
    }
}
