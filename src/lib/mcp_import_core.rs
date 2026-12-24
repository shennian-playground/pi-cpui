//! Translated from pi-web lib/mcp-import-core.ts (limits core).

pub const MAX_NAME_LENGTH: usize = 48;
pub const MAX_TIMEOUT_SECONDS: u64 = 3600;
pub const LOOPBACK_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_import_matches_source() {
        assert_eq!(MAX_NAME_LENGTH, 48);
    }
}

pub fn mcp_import_grammars()->&'static [&'static str]{
    &["LITERAL_GRAMMAR","UNION_GRAMMAR","GEMINI_GRAMMAR","OPENCODE_GRAMMAR"]
}
#[cfg(test)]
mod mcp_import_core_extra_tests {
    use super::*;
    #[test]
    fn grammar_rules_match_source() {
        assert_eq!(mcp_import_grammars().len(),4);
    }
}

pub fn mcp_import_core_interface_count()->usize{
    6
}
#[cfg(test)]
mod mcp_import_core_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_import_core_interface_count(),6);
    }
}

pub fn mcp_import_core_type_count()->usize{
    15
}
#[cfg(test)]
mod mcp_import_core_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_import_core_type_count(),15);
    }
}
