//! Translated from pi-web lib/mcp-add.ts (mcp core).

pub const MCP_ADD_MAX_TEXT: usize = 256 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_add_matches_source() {
        assert_eq!(MCP_ADD_MAX_TEXT, 262_144);
    }
}
