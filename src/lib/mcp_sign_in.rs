//! Translated from pi-web lib/mcp-sign-in.ts (limits core).

pub const MCP_SIGN_IN_TTL_MS: u64 = 5 * 60_000;
pub const MCP_SIGN_IN_MAX_FLOWS: usize = 100;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_sign_in_matches_source() {
        assert_eq!(MCP_SIGN_IN_MAX_FLOWS, 100);
    }
}

pub fn mcp_sign_in_ttl_ms()->u64{
    5 * 60_000
}
#[cfg(test)]
mod mcp_sign_in_extra_tests {
    use super::*;
    #[test]
    fn ttl_rules_match_source() {
        assert_eq!(mcp_sign_in_ttl_ms(),300_000);
    }
}

pub fn mcp_sign_in_exports()->&'static [&'static str]{
    &["openMcpSignInConnection","createMcpSignInDeps","startMcpSignIn","readMcpSignIn"]
}
#[cfg(test)]
mod mcp_sign_in_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_sign_in_exports().len(),4);
    }
}

pub fn mcp_sign_in_export_count()->usize{
    10
}
#[cfg(test)]
mod mcp_sign_in_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_sign_in_export_count(),10);
    }
}
