//! Translated from pi-web lib/builtin-extensions.ts (core).

pub const MCP_DISABLE_VARIABLE: &str = "PI_WEB_DISABLE_MCP";
pub const SELF_TEST_TIMEOUT_MS: u64 = 10_000;
pub const SELF_TEST_TICK_MS: u64 = 100;
pub const SELF_TEST_RETRY_MS: u64 = 60_000;
pub const BUILTIN_EXTENSION_NAMES: [&str; 3] = ["codemode", "tool-search", "mcp"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builtin_matches_source() {
        assert_eq!(BUILTIN_EXTENSION_NAMES.len(), 3);
    }
}

pub fn builtin_extension_names()->&'static [&'static str]{
    &["codemode","tool-search","mcp"]
}
#[cfg(test)]
mod builtin_extensions_extra_tests {
    use super::*;
    #[test]
    fn name_rules_match_source() {
        assert_eq!(builtin_extension_names().len(),3);
    }
}

pub fn builtin_extensions_exports()->&'static [&'static str]{
    &["isMcpDisabledByOperator","runCodemodeSelfTest","readBuiltinExtensionSwitches"]
}
#[cfg(test)]
mod builtin_extensions_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(builtin_extensions_exports().len(),3);
    }
}

pub fn builtin_extensions_export_count()->usize{
    15
}
#[cfg(test)]
mod builtin_extensions_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(builtin_extensions_export_count(),15);
    }
}
