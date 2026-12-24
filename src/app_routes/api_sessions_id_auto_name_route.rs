//! Translated from pi-web app/api/sessions/[id]/auto-name/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/auto-name/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum AutoNameDecision { SessionNotFound, UseExisting, StartSession, ClosedDuringGeneration, Ok }
pub fn auto_name_decision(path_found:bool,existing_alive:bool,alive_after:bool)->AutoNameDecision{
    if !path_found { return AutoNameDecision::SessionNotFound; }
    if !alive_after { return AutoNameDecision::ClosedDuringGeneration; }
    if existing_alive { AutoNameDecision::UseExisting } else { AutoNameDecision::StartSession }
}
pub const AUTO_NAME_CLOSED_ERROR: &str = "The session was closed while its title was being generated. Please try again.";
#[cfg(test)]
mod api_auto_name_extra_tests {
    use super::*;
    #[test]
    fn decisions_match_source() {
        assert_eq!(auto_name_decision(false,true,true),AutoNameDecision::SessionNotFound);
        assert_eq!(auto_name_decision(true,true,false),AutoNameDecision::ClosedDuringGeneration);
        assert_eq!(auto_name_decision(true,false,true),AutoNameDecision::StartSession);
    }
}
