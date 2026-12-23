//! Translated from pi-web lib/session-reference-block.ts (session core).

pub const SESSION_REFERENCE_BLOCK_MODULE: &str = "session-reference-block";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_reference_block_matches_source() {
        assert_eq!(SESSION_REFERENCE_BLOCK_MODULE, "session-reference-block");
    }
}
