//! Translated from pi-web lib/mcp-tool-display.ts (mcp core).

pub const MCP_TOOL_DISPLAY_MODULE: &str = "mcp-tool-display";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_tool_display_matches_source() {
        assert_eq!(MCP_TOOL_DISPLAY_MODULE, "mcp-tool-display");
    }
}
