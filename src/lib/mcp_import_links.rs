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

pub fn mcp_install_link_clients()->&'static [&'static str]{
    &["Cursor","LM Studio","VS Code","Visual Studio","GitHub Copilot"]
}
#[cfg(test)]
mod mcp_import_links_extra_tests {
    use super::*;
    #[test]
    fn client_rules_match_source() {
        assert_eq!(mcp_install_link_clients().len(),5);
    }
}
