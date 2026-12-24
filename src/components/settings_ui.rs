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

pub fn config_panel_default_width()->u32{
    900
}
#[cfg(test)]
mod settings_ui_extra_tests {
    use super::*;
    #[test]
    fn width_rules_match_source() {
        assert_eq!(config_panel_default_width(),900);
    }
}
