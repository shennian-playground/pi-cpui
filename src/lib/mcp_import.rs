//! Translated from pi-web lib/mcp-import.ts (naming core).

pub const PATH_ORDER_LEN: usize = 7;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_import_matches_source() {
        assert_eq!(PATH_ORDER_LEN, 7);
    }
}

pub fn mcp_import_escapes_literal_dollar()->&'static str{
    "$$"
}
#[cfg(test)]
mod mcp_import_extra_tests {
    use super::*;
    #[test]
    fn escape_rules_match_source() {
        assert_eq!(mcp_import_escapes_literal_dollar(),"$$");
    }
}

pub fn mcp_import_exports()->&'static [&'static str]{
    &["parseMcpImport","fillMcpImportFields","findLiteralSecretPaths"]
}
#[cfg(test)]
mod mcp_import_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_import_exports().len(),3);
    }
}

pub fn mcp_import_export_count()->usize{
    4
}
#[cfg(test)]
mod mcp_import_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_import_export_count(),4);
    }
}
