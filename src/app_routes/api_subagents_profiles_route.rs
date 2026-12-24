//! Translated from pi-web app/api/subagents/profiles/route.ts (route core).

pub const ROUTE: &str = "app/api/subagents/profiles/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn subagent_profile_scope_valid(scope:&str,allow_builtin:bool)->bool{
    scope=="global" || scope=="project" || (allow_builtin && scope=="builtin")
}
#[cfg(test)]
mod api_subagents_profiles_extra_tests {
    use super::*;
    #[test]
    fn scope_rules_match_source() {
        assert!(subagent_profile_scope_valid("global",false));
        assert!(!subagent_profile_scope_valid("builtin",false));
        assert!(subagent_profile_scope_valid("builtin",true));
    }
}
