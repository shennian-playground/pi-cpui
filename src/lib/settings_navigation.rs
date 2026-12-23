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
