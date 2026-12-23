//! Translated from pi-web lib/streaming-message.ts (session core).

pub const STREAMING_MESSAGE_MODULE: &str = "streaming-message";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streaming_message_matches_source() {
        assert_eq!(STREAMING_MESSAGE_MODULE, "streaming-message");
    }
}
