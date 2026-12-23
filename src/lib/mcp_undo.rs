//! Translated from pi-web lib/mcp-undo.ts (mcp core).

pub const MCP_UNDO_TTL_MS: u64 = 60_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_undo_matches_source() {
        assert_eq!(MCP_UNDO_TTL_MS, 60_000);
    }
}
