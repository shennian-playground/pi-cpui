//! Translated from pi-web hooks/useScrollbarVisibility.ts (timing core).

pub const HIDE_DELAY_MS: u64 = 500;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrollbar_visibility_matches_source() {
        assert_eq!(HIDE_DELAY_MS, 500);
    }
}
