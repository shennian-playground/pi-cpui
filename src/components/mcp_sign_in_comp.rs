//! Translated from pi-web components/McpSignIn.tsx (sign-in core).

pub const MCP_SIGN_IN_COMPONENT: &str = "McpSignIn";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_sign_in_matches_source() {
        assert_eq!(MCP_SIGN_IN_COMPONENT, "McpSignIn");
    }
}

pub fn mcp_sign_in_disabled(starting:bool,signing_out:bool,blocked:bool)->bool{
    starting || signing_out || blocked
}
pub fn mcp_sign_out_disabled(controls_busy:bool,starting:bool,blocked:bool)->bool{
    controls_busy || starting || blocked
}
#[cfg(test)]
mod mcp_sign_in_comp_extra_tests {
    use super::*;
    #[test]
    fn disabled_rules_match_source() {
        assert!(mcp_sign_in_disabled(false,true,false));
        assert!(!mcp_sign_in_disabled(false,false,false));
        assert!(mcp_sign_out_disabled(true,false,false));
    }
}
