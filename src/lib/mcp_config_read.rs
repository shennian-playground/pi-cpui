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
