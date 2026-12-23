//! Translated from pi-web components/DismissButton.tsx (numeric layout).

pub const DISMISS_BUTTON_SIZE: f32 = 24.0;
pub const DISMISS_BUTTON_RADIUS: f32 = 4.0;
pub const DISMISS_ICON_SIZE: f32 = 13.0;
pub const DISMISS_ICON_STROKE: f32 = 2.2;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dismiss_matches_source() {
        assert_eq!(DISMISS_BUTTON_SIZE, 24.0);
        assert_eq!(DISMISS_ICON_SIZE, 13.0);
    }
}
