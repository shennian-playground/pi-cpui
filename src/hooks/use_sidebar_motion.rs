//! Translated from pi-web hooks/useSidebarMotion.ts (timing core).

pub const SIDEBAR_MOTION_MS: u64 = 180;
pub const SIDEBAR_MOTION_GRACE_MS: u64 = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarMotionPhase {
    In,
    Out,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_motion_matches_source() {
        assert_eq!(SIDEBAR_MOTION_MS, 180);
    }
}
