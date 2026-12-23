//! Translated from pi-web lib/mcp-read-only-policy.ts (mcp core).

pub const READ_ONLY_MCP_POLICY_EXTENSION_NAME: &str = "pi-web-read-only-mcp";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_read_only_policy_matches_source() {
        assert_eq!(READ_ONLY_MCP_POLICY_EXTENSION_NAME, "pi-web-read-only-mcp");
    }
}
