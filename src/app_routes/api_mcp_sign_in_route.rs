//! Translated from pi-web app/api/mcp/sign-in/route.ts (route core).

pub const ROUTE: &str = "app/api/mcp/sign-in/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn mcp_may_connect(disabled_by_operator:bool,scope:&str,has_project:bool,trust_refused:bool)->bool{
    !disabled_by_operator && (scope!="project" || !has_project || !trust_refused)
}
pub const MCP_SIGN_IN_NOT_OAUTH_REASON: &str = "sign-in-not-oauth";
pub const MCP_SIGN_IN_NOT_OAUTH_STATUS: u16 = 409;
#[cfg(test)]
mod api_mcp_sign_in_extra_tests {
    use super::*;
    #[test]
    fn may_connect_rules() {
        assert!(!mcp_may_connect(true,"global",false,false));
        assert!(mcp_may_connect(false,"global",true,true));
        assert!(!mcp_may_connect(false,"project",true,true));
        assert!(mcp_may_connect(false,"project",false,true));
    }
}
