//! Translated from pi-web components/ModelSelector.tsx (numeric layout).

pub const MODEL_SELECTOR_HEIGHT: f32 = 34.0;
pub const MODEL_SELECTOR_RADIUS: f32 = 5.0;
pub const MODEL_SELECTOR_FONT_SIZE: f32 = 12.0;
pub const MODEL_SELECTOR_MOBILE_HEIGHT: f32 = 44.0;
pub const MODEL_SELECTOR_DESKTOP_HEIGHT: f32 = 32.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_selector_matches_source() {
        assert_eq!(MODEL_SELECTOR_HEIGHT, 34.0);
    }
}

pub fn model_selector_show_filter(has_show_all:bool,option_count:usize)->bool{
    has_show_all || option_count>8
}
#[cfg(test)]
mod model_selector_extra_tests {
    use super::*;
    #[test]
    fn filter_rules_match_source() {
        assert!(model_selector_show_filter(true,1));
        assert!(model_selector_show_filter(false,9));
        assert!(!model_selector_show_filter(false,8));
    }
}
