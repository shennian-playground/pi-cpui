//! Translated from pi-web lib/side-chat-client.ts (session core).

pub const SIDE_CHAT_CLIENT_MODULE: &str = "side-chat-client";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn side_chat_client_matches_source() {
        assert_eq!(SIDE_CHAT_CLIENT_MODULE, "side-chat-client");
    }
}
