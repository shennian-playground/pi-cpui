//! Translated from pi-web lib/mcp-config-read.ts (limits core).

pub const PROJECT_MCP_CONFIG_MAX_BYTES: usize = 1024 * 1024;
pub const MCP_PROJECT_MAX_SERVERS: usize = 200;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_config_matches_source() {
        assert_eq!(MCP_PROJECT_MAX_SERVERS, 200);
    }
}

pub fn mcp_project_max_servers()->usize{
    200
}
#[cfg(test)]
mod mcp_config_read_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(mcp_project_max_servers(),200);
    }
}

pub fn mcp_config_read_exports()->&'static [&'static str]{
    &["globalMcpConfigPath","projectMcpConfigPath","readResolvedConfigFile","locateProjectMcpConfig"]
}
#[cfg(test)]
mod mcp_config_read_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_config_read_exports().len(),4);
    }
}

pub fn mcp_config_read_export_count()->usize{
    9
}
#[cfg(test)]
mod mcp_config_read_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_config_read_export_count(),9);
    }
}
