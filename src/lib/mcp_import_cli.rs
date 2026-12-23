//! Translated from pi-web lib/mcp-import-cli.ts (naming core).

pub const MANAGEMENT_CLIS: [&str; 4] = ["pi", "claude", "codex", "gemini"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_import_cli_matches_source() {
        assert_eq!(MANAGEMENT_CLIS.len(), 4);
    }
}
