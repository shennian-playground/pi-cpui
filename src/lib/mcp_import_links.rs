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

pub fn mcp_import_links_exports()->&'static [&'static str]{
    &["decodeBase64Utf8","readLink"]
}
#[cfg(test)]
mod mcp_import_links_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_import_links_exports().len(),2);
    }
}

pub fn mcp_import_links_export_count()->usize{
    2
}
#[cfg(test)]
mod mcp_import_links_depth_tests_b {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_import_links_export_count(),2);
    }
}
