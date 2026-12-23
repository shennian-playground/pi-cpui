//! Translated from pi-web lib/terminal-manager.ts (session core).

pub const TERMINAL_RECONNECT_MS: u64 = 120_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_manager_matches_source() {
        assert_eq!(TERMINAL_RECONNECT_MS, 120000);
    }
}
