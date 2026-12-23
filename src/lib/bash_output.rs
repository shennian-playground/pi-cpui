//! Translated from pi-web lib/bash-output.ts (output core).

pub const MAX_INLINE_BASH_OUTPUT_BYTES: usize = 5 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bash_output_matches_source() {
        assert_eq!(MAX_INLINE_BASH_OUTPUT_BYTES, 5_242_880);
    }
}
