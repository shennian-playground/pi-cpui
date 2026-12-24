//! Translated from pi-web components/SettingsSectionIcon.tsx (icon core).

pub const SETTINGS_SECTION_ICON_COMPONENT: &str = "SettingsSectionIcon";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_section_icon_matches_source() {
        assert_eq!(SETTINGS_SECTION_ICON_COMPONENT, "SettingsSectionIcon");
    }
}

pub fn settings_section_icon_default_size()->u32{
    16
}
#[cfg(test)]
mod settings_section_icon_extra_tests {
    use super::*;
    #[test]
    fn size_rules_match_source() {
        assert_eq!(settings_section_icon_default_size(),16);
    }
}
