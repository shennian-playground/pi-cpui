//! Translated from pi-web components/McpConfig.tsx (numeric layout).

pub const MCP_CONFIG_MAX_VISIBLE: usize = 6;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_config_comp_matches_source() {
        assert_eq!(MCP_CONFIG_MAX_VISIBLE, 6);
    }
}
