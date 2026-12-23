//! Translated from pi-web lib/codemode-settings.ts (limits core).

pub const CODEMODE_INLINE_BUDGET_MAX: usize = 1_000_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codemode_settings_matches_source() {
        assert_eq!(CODEMODE_INLINE_BUDGET_MAX, 1_000_000);
    }
}
