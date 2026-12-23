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
