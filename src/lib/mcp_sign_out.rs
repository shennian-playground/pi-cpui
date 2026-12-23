//! Translated from pi-web lib/mcp-sign-out.ts (mcp core).

pub const MCP_SIGN_OUT_MODULE: &str = "mcp-sign-out";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_sign_out_matches_source() {
        assert_eq!(MCP_SIGN_OUT_MODULE, "mcp-sign-out");
    }
}
