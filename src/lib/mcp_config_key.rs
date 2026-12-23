//! Translated from pi-web lib/mcp-config-key.ts (mcp core).

pub const MCP_CONFIG_KEY_MAX_DEPTH: usize = 64;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_config_key_matches_source() {
        assert_eq!(MCP_CONFIG_KEY_MAX_DEPTH, 64);
    }
}
