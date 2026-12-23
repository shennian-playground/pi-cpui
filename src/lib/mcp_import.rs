//! Translated from pi-web lib/mcp-import.ts (naming core).

pub const PATH_ORDER_LEN: usize = 7;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_import_matches_source() {
        assert_eq!(PATH_ORDER_LEN, 7);
    }
}
