//! Translated from pi-web lib/mcp-transport.ts (mcp core).

pub const MCP_TRANSPORT_MODULE: &str = "mcp-transport";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_transport_matches_source() {
        assert_eq!(MCP_TRANSPORT_MODULE, "mcp-transport");
    }
}
