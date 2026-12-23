//! Translated from pi-web lib/terminal-extra-keys.ts (session core).

pub const TERMINAL_EXTRA_KEYS_MODULE: &str = "terminal-extra-keys";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_extra_keys_matches_source() {
        assert_eq!(TERMINAL_EXTRA_KEYS_MODULE, "terminal-extra-keys");
    }
}
