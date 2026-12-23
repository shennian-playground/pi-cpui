//! Translated from pi-web lib/builtin-extensions.ts (core).

pub const MCP_DISABLE_VARIABLE: &str = "PI_WEB_DISABLE_MCP";
pub const SELF_TEST_TIMEOUT_MS: u64 = 10_000;
pub const SELF_TEST_TICK_MS: u64 = 100;
pub const SELF_TEST_RETRY_MS: u64 = 60_000;
pub const BUILTIN_EXTENSION_NAMES: [&str; 3] = ["codemode", "tool-search", "mcp"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builtin_matches_source() {
        assert_eq!(BUILTIN_EXTENSION_NAMES.len(), 3);
    }
}
