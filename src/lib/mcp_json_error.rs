//! Translated from pi-web lib/mcp-json-error.ts (mcp core).

pub const MCP_JSON_ERROR_MODULE: &str = "mcp-json-error";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_json_error_matches_source() {
        assert_eq!(MCP_JSON_ERROR_MODULE, "mcp-json-error");
    }
}
