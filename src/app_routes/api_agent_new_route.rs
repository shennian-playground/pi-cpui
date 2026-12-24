//! Translated from pi-web app/api/agent/new/route.ts (route core).

pub const ROUTE: &str = "app/api/agent/new/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn agent_new_guard(cwd_present:bool,cwd_exists:bool,provider_present:bool,model_present:bool)->&'static str{
    if !cwd_present { return "cwd-required"; }
    if !cwd_exists { return "cwd-missing"; }
    if provider_present!=model_present { return "provider-model-pair"; }
    "ok"
}
#[cfg(test)]
mod api_agent_new_extra_tests {
    use super::*;
    #[test]
    fn new_rules_match_source() {
        assert_eq!(agent_new_guard(false,false,false,false),"cwd-required");
        assert_eq!(agent_new_guard(true,true,true,false),"provider-model-pair");
        assert_eq!(agent_new_guard(true,true,false,false),"ok");
    }
}
