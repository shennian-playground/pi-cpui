//! Translated from pi-web hooks/useIsMobile.ts.

pub const MOBILE_MAX_WIDTH: f32 = 640.0;
pub const NARROW_MOBILE_MAX_WIDTH: f32 = 480.0;

pub fn is_mobile(viewport_width: f32) -> bool {
    viewport_width <= MOBILE_MAX_WIDTH
}

pub fn is_narrow_mobile(viewport_width: f32) -> bool {
    viewport_width <= NARROW_MOBILE_MAX_WIDTH
}

pub fn touch_rows(viewport_width: f32, pointer_coarse: bool) -> bool {
    is_mobile(viewport_width) || pointer_coarse
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mobile_matches_source() {
        assert!(is_mobile(640.0));
        assert!(!is_mobile(641.0));
        assert!(is_narrow_mobile(480.0));
        assert!(touch_rows(1280.0, true));
    }
}
