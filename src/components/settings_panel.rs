//! Translated from pi-web components/SettingsPanel.tsx (numeric layout).

pub const SETTINGS_ICON_SIZE: f32 = 14.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_panel_matches_source() {
        assert_eq!(SETTINGS_ICON_SIZE, 14.0);
    }
}

pub fn settings_panel_sections()->&'static [&'static str]{
    &["general","models","skills","agents","mcp","plugins"]
}
#[cfg(test)]
mod settings_panel_extra_tests {
    use super::*;
    #[test]
    fn section_rules_match_source() {
        assert_eq!(settings_panel_sections().len(),6);
    }
}
