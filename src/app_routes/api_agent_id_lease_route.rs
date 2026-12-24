//! Translated from pi-web app/api/agent/[id]/lease/route.ts (route core).

pub const ROUTE: &str = "app/api/agent/[id]/lease/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct LeaseResponse {
    pub success: bool,
    pub running: bool,
    pub awaiting_input: bool,
    pub subagents_active: bool,
}
pub fn lease_response(alive:bool,is_running:bool,is_awaiting_input:bool,subagents_active:bool)->LeaseResponse{
    LeaseResponse{success:true,running:alive&&is_running,awaiting_input:alive&&is_awaiting_input,subagents_active}
}
pub const LEASE_CACHE_CONTROL: &str = "no-store";
#[cfg(test)]
mod api_agent_id_lease_extra_tests {
    use super::*;
    #[test]
    fn dead_session_reports_idle() {
        let response=lease_response(false,true,true,true);
        assert!(response.success && !response.running && !response.awaiting_input && response.subagents_active);
    }
}
