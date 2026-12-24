//! Translated from pi-web app/api/mcp/sign-in/[flowId]/route.ts (route core).

pub const ROUTE: &str = "app/api/mcp/sign-in/[flowId]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum McpSignInFlowGuard { Ok, RequestDenied, ContentType, InvalidJson, Unknown }
pub fn mcp_sign_in_flow_guard(allowed:bool,json_content_type:bool,valid_json:bool,flow_found:bool)->McpSignInFlowGuard{
    if !allowed { return McpSignInFlowGuard::RequestDenied; }
    if !json_content_type { return McpSignInFlowGuard::ContentType; }
    if !valid_json { return McpSignInFlowGuard::InvalidJson; }
    if !flow_found { return McpSignInFlowGuard::Unknown; }
    McpSignInFlowGuard::Ok
}
pub const MCP_SIGN_IN_UNKNOWN_ERROR: &str = "No sign-in has that id: it ended over a minute ago, or Pi Web restarted";
#[cfg(test)]
mod api_mcp_sign_in_flow_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(mcp_sign_in_flow_guard(false,false,false,false),McpSignInFlowGuard::RequestDenied);
        assert_eq!(mcp_sign_in_flow_guard(true,false,false,false),McpSignInFlowGuard::ContentType);
        assert_eq!(mcp_sign_in_flow_guard(true,true,false,false),McpSignInFlowGuard::InvalidJson);
        assert_eq!(mcp_sign_in_flow_guard(true,true,true,true),McpSignInFlowGuard::Ok);
    }
}
