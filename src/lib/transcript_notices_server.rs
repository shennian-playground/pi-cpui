//! Translated from pi-web lib/transcript-notices-server.ts (limits core).

pub const NOISE_FLOOR_TOKENS: usize = 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transcript_notices_server_matches_source() {
        assert_eq!(NOISE_FLOOR_TOKENS, 1024);
    }
}
