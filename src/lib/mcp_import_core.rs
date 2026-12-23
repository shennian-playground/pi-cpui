//! Translated from pi-web lib/mcp-import-core.ts (limits core).

pub const MAX_NAME_LENGTH: usize = 48;
pub const MAX_TIMEOUT_SECONDS: u64 = 3600;
pub const LOOPBACK_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_import_matches_source() {
        assert_eq!(MAX_NAME_LENGTH, 48);
    }
}
