//! Translated from pi-web lib/idle-message-read.ts (idle core).

pub const IDLE_MESSAGE_READ_MODULE: &str = "idle-message-read";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_message_read_matches_source() {
        assert_eq!(IDLE_MESSAGE_READ_MODULE, "idle-message-read");
    }
}
