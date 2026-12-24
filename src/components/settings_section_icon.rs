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

/// The sections with a dedicated icon; anything else is the fallback icon.
pub const SETTINGS_SECTION_ICONS: [&str; 5] = ["general", "models", "skills", "agents", "mcp"];

/// The default stroke width.
pub const SETTINGS_SECTION_ICON_STROKE: f32 = 1.8;

/// `section === "agents"` also adds the `is-agent` class.
pub fn settings_section_icon_class(section: &str) -> &'static str {
    if section == "agents" {
        "settings-section-icon is-agent"
    } else {
        "settings-section-icon"
    }
}

/// The fallback icon is the last `return` in the component.
pub fn settings_section_icon_symbol(section: &str) -> &'static str {
    match section {
        "general" => "general",
        "models" => "models",
        "skills" => "skills",
        "agents" => "agents",
        "mcp" => "mcp",
        _ => "fallback",
    }
}

pub fn settings_section_has_icon(section: &str) -> bool {
    SETTINGS_SECTION_ICONS.contains(&section)
}
#[cfg(test)]
mod settings_section_icon_extra_tests {
    use super::*;
    #[test]
    fn size_rules_match_source() {
        assert_eq!(settings_section_icon_default_size(),16);
        assert!(settings_section_has_icon("agents"));
        assert!(!settings_section_has_icon("other"));
        assert_eq!(settings_section_icon_symbol("other"), "fallback");
        assert_eq!(settings_section_icon_class("agents"), "settings-section-icon is-agent");
        assert_eq!(settings_section_icon_class("mcp"), "settings-section-icon");
        assert_eq!(SETTINGS_SECTION_ICON_STROKE, 1.8);
    }
}
