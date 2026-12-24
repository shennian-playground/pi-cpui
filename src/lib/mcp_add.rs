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

pub fn mcp_add_max_text()->usize{
    256*1024
}
#[cfg(test)]
mod mcp_add_extra_tests {
    use super::*;
    #[test]
    fn max_rules_match_source() {
        assert_eq!(mcp_add_max_text(),262144);
    }
}
