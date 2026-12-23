//! Translated from pi-web lib/mcp-entry-request.ts (mcp core).

pub const MCP_ENTRY_REQUEST_MODULE: &str = "mcp-entry-request";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_entry_request_matches_source() {
        assert_eq!(MCP_ENTRY_REQUEST_MODULE, "mcp-entry-request");
    }
}
