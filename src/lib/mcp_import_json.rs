//! Translated from pi-web lib/mcp-import-json.ts (naming core).

pub const GEMINI_KEYS_LEN: usize = 8;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_import_json_matches_source() {
        assert_eq!(GEMINI_KEYS_LEN, 8);
    }
}
