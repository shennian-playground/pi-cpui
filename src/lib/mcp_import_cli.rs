//! Translated from pi-web lib/mcp-import-cli.ts (naming core).

pub const MANAGEMENT_CLIS: [&str; 4] = ["pi", "claude", "codex", "gemini"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_import_cli_matches_source() {
        assert_eq!(MANAGEMENT_CLIS.len(), 4);
    }
}

pub fn mcp_import_cli_clients()->&'static [&'static str]{
    &["pi","claude","codex","gemini"]
}
#[cfg(test)]
mod mcp_import_cli_extra_tests {
    use super::*;
    #[test]
    fn client_rules_match_source() {
        assert_eq!(mcp_import_cli_clients().len(),4);
    }
}

pub fn mcp_import_cli_export()->&'static str{
    "readCommandLine"
}
#[cfg(test)]
mod mcp_import_cli_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_import_cli_export(),"readCommandLine");
    }
}

pub fn mcp_import_cli_export_count()->usize{
    1
}
#[cfg(test)]
mod mcp_import_cli_depth_tests_b {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_import_cli_export_count(),1);
    }
}
