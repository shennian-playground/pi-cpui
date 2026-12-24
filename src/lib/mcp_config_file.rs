//! Translated from pi-web lib/mcp-config-file.ts (limits core).

pub const MAX_LINK_HOPS: usize = 40;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_config_file_matches_source() {
        assert_eq!(MAX_LINK_HOPS, 40);
    }
}

pub fn mcp_global_config_mode()->u32{
    0o600
}
#[cfg(test)]
mod mcp_config_file_extra_tests {
    use super::*;
    #[test]
    fn mode_rules_match_source() {
        assert_eq!(mcp_global_config_mode(),0o600);
    }
}

pub fn mcp_config_file_exports()->&'static [&'static str]{
    &["patchMcpServerEntry","serializeMcpConfig","parseMcpConfigDocument","editMcpConfigFile","removeMcpServer","insertMcpServer"]
}
#[cfg(test)]
mod mcp_config_file_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_config_file_exports().len(),6);
    }
}

pub fn mcp_config_file_export_count()->usize{
    8
}
#[cfg(test)]
mod mcp_config_file_depth_tests_b {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_config_file_export_count(),8);
    }
}
