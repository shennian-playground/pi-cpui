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

pub const MOBILE_QUERY: &str = "(max-width: 640px)";
pub const NARROW_MOBILE_QUERY: &str = "(max-width: 480px)";
pub const TOUCH_ROWS_QUERY: &str = "(max-width: 640px), (pointer: coarse)";
pub fn mobile_query()->&'static str{ MOBILE_QUERY }
#[cfg(test)]
mod use_is_mobile_extra_tests {
    use super::*;
    #[test]
    fn queries_match_source() {
        assert_eq!(mobile_query(),"(max-width: 640px)");
        assert_eq!(TOUCH_ROWS_QUERY,"(max-width: 640px), (pointer: coarse)");
    }
}
