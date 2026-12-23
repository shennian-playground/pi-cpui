//! Translated from pi-web hooks/useGroupDrag.ts (timing core).

pub const DRAG_START_PX: f64 = 4.0;
pub const LONG_PRESS_MS: u64 = 350;
pub const LONG_PRESS_SLOP_PX: f64 = 8.0;
pub const AUTO_SCROLL_MAX_STEP: f64 = 14.0;
pub const GHOST_GAP_PX: f64 = 28.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_drag_matches_source() {
        assert_eq!(LONG_PRESS_MS, 350);
    }
}
