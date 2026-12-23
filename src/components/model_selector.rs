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
