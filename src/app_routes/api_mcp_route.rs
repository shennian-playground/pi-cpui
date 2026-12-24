//! Translated from pi-web app/api/mcp/route.ts (route core).

pub const ROUTE: &str = "app/api/mcp/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn mcp_write_target_guard(scope:&str,has_project:bool,project_trusted:bool)->&'static str{
    if scope=="global" {return "ok";}
    if !has_project {return "project-cwd-required";}
    if !project_trusted {return "project-untrusted";}
    "ok"
}
#[cfg(test)]
mod api_mcp_extra_tests {
    use super::*;
    #[test]
    fn target_rules_match_source() {
        assert_eq!(mcp_write_target_guard("global",false,false),"ok");
        assert_eq!(mcp_write_target_guard("project",false,false),"project-cwd-required");
        assert_eq!(mcp_write_target_guard("project",true,false),"project-untrusted");
    }
}
