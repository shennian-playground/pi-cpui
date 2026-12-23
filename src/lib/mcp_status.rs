//! Translated from pi-web lib/mcp-status.ts (mcp core).

pub const MCP_STATUS_MAX_RECORDS: usize = 500;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_status_matches_source() {
        assert_eq!(MCP_STATUS_MAX_RECORDS, 500);
    }
}
