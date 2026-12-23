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
