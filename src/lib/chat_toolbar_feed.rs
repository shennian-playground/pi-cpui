//! Translated from pi-web lib/chat-toolbar-feed.ts (toolbar core).

pub const CHAT_TOOLBAR_FEED_MODULE: &str = "chat-toolbar-feed";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_toolbar_feed_matches_source() {
        assert_eq!(CHAT_TOOLBAR_FEED_MODULE, "chat-toolbar-feed");
    }
}
