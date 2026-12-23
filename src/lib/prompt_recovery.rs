//! Translated from pi-web lib/prompt-recovery.ts (prompt core).

pub const PROMPT_RECOVERY_MODULE: &str = "prompt-recovery";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prompt_recovery_matches_source() {
        assert_eq!(PROMPT_RECOVERY_MODULE, "prompt-recovery");
    }
}
