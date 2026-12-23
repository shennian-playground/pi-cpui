//! Translated from pi-web lib/subagent-input.ts (session core).

pub const MAX_SUBAGENT_INPUT_FILES: usize = 8;
pub const MAX_SUBAGENT_INPUT_BYTES: usize = 512 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_input_matches_source() {
        assert_eq!(MAX_SUBAGENT_INPUT_FILES, 8);
        assert_eq!(MAX_SUBAGENT_INPUT_BYTES, 524288);
    }
}
