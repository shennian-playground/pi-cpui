//! Translated from pi-web lib/mcp-server-display.ts (mcp core).

pub const MCP_SERVER_DISPLAY_MODULE: &str = "mcp-server-display";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_server_display_matches_source() {
        assert_eq!(MCP_SERVER_DISPLAY_MODULE, "mcp-server-display");
    }
}
