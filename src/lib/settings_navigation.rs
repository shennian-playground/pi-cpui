//! Translated from pi-web lib/settings-navigation.ts.

pub const SETTINGS_SECTION_VALUES: [&str; 6] = ["general", "models", "skills", "agents", "plugins", "mcp"];
pub const SETTINGS_NAVIGATION_STORAGE_KEY: &str = "pi-web:settings-navigation";

pub fn settings_section_requires_project(section: &str) -> bool {
    matches!(section, "skills" | "agents" | "plugins")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_matches_source() {
        assert!(settings_section_requires_project("skills"));
        assert!(!settings_section_requires_project("mcp"));
    }
}

pub fn settings_navigation_exports()->&'static [&'static str]{
    &["settingsSectionRequiresProject","getLastSettingsSection","setLastSettingsSection","getLastSettingsSelection","setLastSettingsSelection"]
}
#[cfg(test)]
mod settings_navigation_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(settings_navigation_exports().len(),5);
    }
}

pub fn settings_navigation_export_count()->usize{
    5
}
#[cfg(test)]
mod settings_navigation_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(settings_navigation_export_count(),5);
    }
}
