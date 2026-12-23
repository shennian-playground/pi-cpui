//! Translated from pi-web lib/user-attention.ts (session core).

pub const ATTENTION_WINDOW_MS: u64 = 2 * 60_000;
pub const ATTENTION_INPUT_EVENTS: [&str; 4] = ["pointerdown", "keydown", "wheel", "touchstart"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn user_attention_matches_source() {
        assert_eq!(ATTENTION_WINDOW_MS, 120000);
        assert_eq!(ATTENTION_INPUT_EVENTS.len(), 4);
    }
}
