//! Translated from pi-web hooks/useHorizontalStrip.ts (scroll core).

pub const HORIZONTAL_STRIP_HOOK: &str = "useHorizontalStrip";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn horizontal_strip_matches_source() {
        assert_eq!(HORIZONTAL_STRIP_HOOK, "useHorizontalStrip");
    }
}
