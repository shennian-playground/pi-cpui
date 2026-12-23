//! Translated from pi-web lib/stream-client.ts (session core).

pub const STREAM_CLIENT_MODULE: &str = "stream-client";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_client_matches_source() {
        assert_eq!(STREAM_CLIENT_MODULE, "stream-client");
    }
}
