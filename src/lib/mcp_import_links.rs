//! Translated from pi-web lib/mcp-import-links.ts (mcp core).

pub const MCP_IMPORT_LINKS_MODULE: &str = "mcp-import-links";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_import_links_matches_source() {
        assert_eq!(MCP_IMPORT_LINKS_MODULE, "mcp-import-links");
    }
}
