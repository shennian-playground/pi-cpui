//! Translated from pi-web hooks/useViewportHeight.ts (timing core).

pub const KEYBOARD_MIN_HEIGHT_PX: f64 = 60.0;
pub const SETTLE_DELAYS_MS: [u64; 5] = [48, 120, 240, 420, 720];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_matches_source() {
        assert_eq!(SETTLE_DELAYS_MS.len(), 5);
    }
}
