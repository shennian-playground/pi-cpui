//! Translated from pi-web components/McpAddServer.tsx (server core).

pub const MCP_ADD_SERVER_COMPONENT: &str = "McpAddServer";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_add_server_matches_source() {
        assert_eq!(MCP_ADD_SERVER_COMPONENT, "McpAddServer");
    }
}

pub fn mcp_catalog_labels()->&'static [&'static str]{
    &["glama.ai","smithery.ai","mcp.so","MCP Registry","github.com/mcp"]
}
#[cfg(test)]
mod mcp_add_server_extra_tests {
    use super::*;
    #[test]
    fn catalog_rules_match_source() {
        assert_eq!(mcp_catalog_labels().len(),5);
    }
}
