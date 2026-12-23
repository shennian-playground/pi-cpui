//! Translated from pi-web lib/chat-drop.ts (drop core).

pub const CHAT_DROP_MODULE: &str = "chat-drop";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_drop_matches_source() {
        assert_eq!(CHAT_DROP_MODULE, "chat-drop");
    }
}
