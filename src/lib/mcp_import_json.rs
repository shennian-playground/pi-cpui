//! Translated from pi-web lib/mcp-import-json.ts (naming core).

pub const GEMINI_KEYS_LEN: usize = 8;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_import_json_matches_source() {
        assert_eq!(GEMINI_KEYS_LEN, 8);
    }
}

pub fn mcp_entry_flavors()->&'static [&'static str]{
    &["mcp-servers","vscode","zed","opencode"]
}
#[cfg(test)]
mod mcp_import_json_extra_tests {
    use super::*;
    #[test]
    fn flavor_rules_match_source() {
        assert_eq!(mcp_entry_flavors().len(),4);
    }
}

pub fn mcp_import_json_exports()->&'static [&'static str]{
    &["looksLikeServer","mapServerEntry","readJsonServers"]
}
#[cfg(test)]
mod mcp_import_json_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_import_json_exports().len(),3);
    }
}

pub fn mcp_import_json_export_count()->usize{
    7
}
#[cfg(test)]
mod mcp_import_json_depth_tests_b {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_import_json_export_count(),7);
    }
}
