//! Translated from pi-web components/FontSettings.tsx (settings core).

pub const FONT_SETTINGS_ICON_SIZE: f32 = 14.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn font_settings_matches_source() {
        assert_eq!(FONT_SETTINGS_ICON_SIZE, 14.0);
    }
}
