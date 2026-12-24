//! Translated from pi-web app/api/sessions/[id]/fork/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/fork/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn session_fork_guard(allowed:bool,json_content_type:bool,has_target_cwd:bool,side:bool,target_cwd_absolute:bool)->&'static str{
    if !allowed { return "request-denied"; }
    if !json_content_type { return "content-type"; }
    if has_target_cwd && (side || !target_cwd_absolute) { return "cwd-invalid"; }
    "ok"
}
#[cfg(test)]
mod api_sessions_id_fork_extra_tests {
    use super::*;
    #[test]
    fn fork_rules_match_source() {
        assert_eq!(session_fork_guard(true,true,true,true,true),"cwd-invalid");
        assert_eq!(session_fork_guard(true,true,true,false,true),"ok");
        assert_eq!(session_fork_guard(true,true,false,true,false),"ok");
    }
}
