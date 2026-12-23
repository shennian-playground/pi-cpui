//! Translated from pi-web components/LockToggle.tsx (numeric layout).

pub const LOCK_ICON_SIZE: f32 = 16.0;
pub const LOCK_ICON_STROKE: f32 = 2.0;
pub const LOCK_VIEWBOX: f32 = 24.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lock_matches_source() {
        assert_eq!(LOCK_ICON_SIZE, 16.0);
    }
}
