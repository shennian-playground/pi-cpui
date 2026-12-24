//! Translated from pi-web components/ThinkingIcon.tsx (numeric layout).

pub const THINKING_ICON_SIZE: f32 = 14.0;
pub const THINKING_ICON_STROKE: f32 = 2.0;
pub const THINKING_ACTIVE_STROKE: u32 = 0xd4a017;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thinking_matches_source() {
        assert_eq!(THINKING_ICON_SIZE, 14.0);
    }
}

pub const THINKING_ICON_DEFAULT_SIZE: i32 = 14;
pub const THINKING_ICON_ACTIVE_STROKE: &str = "#d4a017";

pub fn thinking_icon_active_stroke()->&'static str{
    "#d4a017"
}
#[cfg(test)]
mod thinking_icon_extra_tests {
    use super::*;
    #[test]
    fn stroke_rules_match_source() {
        assert_eq!(thinking_icon_active_stroke(),"#d4a017");
    }
}
