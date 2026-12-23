//! Translated from pi-web lib/web-card-shell.ts (session core).

pub const WEB_CARD_MAX_MESSAGE_CHARS: usize = 64 * 1024;
pub const WEB_CARD_MAX_HEIGHT: u32 = 720;
pub const WEB_CARD_READY_TIMEOUT_MS: u64 = 5000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_card_shell_matches_source() {
        assert_eq!(WEB_CARD_MAX_MESSAGE_CHARS, 65536);
        assert_eq!(WEB_CARD_MAX_HEIGHT, 720);
    }
}
