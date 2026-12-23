//! Translated from pi-web lib/rpc-manager.ts (limits core).

pub const CLOSING_SESSION_WAIT_MARGIN_MS: u64 = 1_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rpc_manager_matches_source() {
        assert_eq!(CLOSING_SESSION_WAIT_MARGIN_MS, 1_000);
    }
}
