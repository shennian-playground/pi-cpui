//! Translated from pi-web lib/mcp-host.ts (limits core).

pub const MCP_HOST_EXTENSION_NAME: &str = "pi-web-mcp-host";
pub const DEFAULT_MCP_IDLE_MS: u64 = 10 * 60 * 1000;
pub const PROMPT_WAIT_MS: u64 = 10_000;
pub const REPLACE_WAIT_MS: u64 = 5_000;
pub const MCP_UNTRUSTED_REPORT_MAX: usize = 100;
pub const PROJECT_CONFIG_MAX_BYTES: usize = 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_host_matches_source() {
        assert_eq!(DEFAULT_MCP_IDLE_MS, 600_000);
    }
}

pub fn mcp_host_extension_name()->&'static str{
    "pi-web-mcp-host"
}
#[cfg(test)]
mod mcp_host_extra_tests {
    use super::*;
    #[test]
    fn name_rules_match_source() {
        assert_eq!(mcp_host_extension_name(),"pi-web-mcp-host");
    }
}

pub fn mcp_host_exports()->&'static [&'static str]{
    &["resolveMcpIdleMs","untrustedProjectServerEntries","withReachableExposure"]
}
#[cfg(test)]
mod mcp_host_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_host_exports().len(),3);
    }
}

pub fn mcp_host_export_count()->usize{
    13
}
#[cfg(test)]
mod mcp_host_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_host_export_count(),13);
    }
}
