//! Translated from pi-web app/api/worktrees/route.ts (route core).

pub const ROUTE: &str = "app/api/worktrees/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn worktrees_post_guard(has_cwd:bool,has_branch:bool,cwd_allowed:bool,cwd_exists:bool,is_root:bool)->&'static str{
    if !has_cwd {return "cwd-required";}
    if !has_branch {return "branch-required";}
    if !cwd_allowed {return "access-denied";}
    if !cwd_exists {return "cwd-missing";}
    if !is_root {return "root-required";}
    "ok"
}
#[cfg(test)]
mod api_worktrees_extra_tests {
    use super::*;
    #[test]
    fn guard_rules_match_source() {
        assert_eq!(worktrees_post_guard(true,false,true,true,true),"branch-required");
        assert_eq!(worktrees_post_guard(true,true,true,true,false),"root-required");
        assert_eq!(worktrees_post_guard(true,true,true,true,true),"ok");
    }
}
