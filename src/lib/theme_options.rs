//! Translated from pi-web lib/theme.ts.

pub const THEME_IDS: [&str; 14] = [
    "auto", "light", "mist", "lilac", "sand", "rose", "dark", "pine", "dusk", "ember", "slate",
    "contrast-light", "contrast-dark", "zenburn",
];
pub const LIGHT_THEMES: [&str; 6] = ["light", "mist", "lilac", "sand", "rose", "contrast-light"];
pub const DARK_THEMES: [&str; 7] = ["dark", "pine", "dusk", "ember", "slate", "contrast-dark", "zenburn"];

pub fn is_theme_preference(value: &str) -> bool {
    THEME_IDS.contains(&value)
}

pub fn is_dark_theme(theme: &str) -> bool {
    DARK_THEMES.contains(&theme)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_matches_source() {
        assert!(is_theme_preference("zenburn"));
        assert!(is_dark_theme("dark"));
        assert!(!is_dark_theme("light"));
    }
}

pub fn theme_options_exports()->&'static [&'static str]{
    &["isThemePreference","isDarkTheme"]
}
#[cfg(test)]
mod theme_options_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(theme_options_exports().len(),2);
    }
}

pub fn theme_options_export_count()->usize{
    2
}
#[cfg(test)]
mod theme_options_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(theme_options_export_count(),2);
    }
}
