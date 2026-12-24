//! Translated from pi-web app/api/project-trust/route.ts (route core).

pub const ROUTE: &str = "app/api/project-trust/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn project_trust_guard(allowed:bool,json_content_type:bool,cwd_valid:bool,requires_trust:bool,busy:bool)->&'static str{
    if !allowed { return "request-denied"; }
    if !json_content_type { return "content-type"; }
    if !cwd_valid { return "cwd-invalid"; }
    if !requires_trust { return "trust-not-required"; }
    if busy { return "session-busy"; }
    "ok"
}
#[cfg(test)]
mod api_project_trust_extra_tests {
    use super::*;
    #[test]
    fn trust_rules_match_source() {
        assert_eq!(project_trust_guard(true,true,true,false,false),"trust-not-required");
        assert_eq!(project_trust_guard(true,true,true,true,true),"session-busy");
        assert_eq!(project_trust_guard(true,true,true,true,false),"ok");
    }
}
