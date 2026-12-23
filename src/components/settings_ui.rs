//! Translated from pi-web components/SettingsUi.tsx (numeric layout).

pub const SETTINGS_PANEL_WIDTH: f32 = 900.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_ui_matches_source() {
        assert_eq!(SETTINGS_PANEL_WIDTH, 900.0);
    }
}
