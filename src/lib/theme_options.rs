//! Translated from pi-web lib/theme.ts (the options half): the settings
//! swatches — `THEME_IDS` in the source's order (`auto`, the light row `light,
//! mist, lilac, sand, rose`, the dark row `dark, pine, dusk, ember, slate`, then
//! `contrast-light, contrast-dark, zenburn`), `LIGHT_THEMES`/`DARK_THEMES` (the
//! ids whose scheme matches), `isThemePreference` (an option id) and
//! `isDarkTheme` (in `DARK_THEMES`). The full option table (with each option's
//! i18n label key and scheme) lives in `src/lib/theme.rs`; this module keeps
//! the id/scheme views and the export counters the earlier skeleton exposed.

pub const MODULE: &str = "lib/theme.ts";

/// `THEME_OPTIONS` ids, in the source's order.
pub const THEME_IDS: [&str; 14] = [
    "auto",
    "light",
    "mist",
    "lilac",
    "sand",
    "rose",
    "dark",
    "pine",
    "dusk",
    "ember",
    "slate",
    "contrast-light",
    "contrast-dark",
    "zenburn",
];

/// `LIGHT_THEMES`: the ids whose scheme is light.
pub const LIGHT_THEMES: [&str; 6] = [
    "light",
    "mist",
    "lilac",
    "sand",
    "rose",
    "contrast-light",
];

/// `DARK_THEMES`: the ids whose scheme is dark.
pub const DARK_THEMES: [&str; 7] = [
    "dark",
    "pine",
    "dusk",
    "ember",
    "slate",
    "contrast-dark",
    "zenburn",
];

/// The scheme of a theme id, or `None` for an unknown id or `auto`.
pub fn theme_scheme(id: &str) -> Option<&'static str> {
    if LIGHT_THEMES.contains(&id) {
        Some("light")
    } else if DARK_THEMES.contains(&id) {
        Some("dark")
    } else {
        None
    }
}

/// `isThemePreference(value)`: one of the option ids.
pub fn is_theme_preference(value: &str) -> bool {
    THEME_IDS.contains(&value)
}

/// `isDarkTheme(theme)`: whether the id is in `DARK_THEMES`.
pub fn is_dark_theme(theme: &str) -> bool {
    DARK_THEMES.contains(&theme)
}

/// The theme-related exports the source module carries.
pub fn theme_options_exports() -> &'static [&'static str] {
    &["isThemePreference", "isDarkTheme"]
}

/// How many theme exports the source module has.
pub fn theme_options_export_count() -> usize {
    2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ids_match_source() {
        assert_eq!(THEME_IDS.len(), 14);
        assert_eq!(THEME_IDS[0], "auto");
        assert_eq!(THEME_IDS[13], "zenburn");
        // The rows line up: every light theme except auto is followed by its
        // dark counterpart where one exists.
        assert!(LIGHT_THEMES.contains(&"light"));
        assert!(DARK_THEMES.contains(&"dark"));
        assert!(LIGHT_THEMES.contains(&"contrast-light"));
        assert!(DARK_THEMES.contains(&"contrast-dark"));
        // Rose and Slate have no counterpart.
        assert!(LIGHT_THEMES.contains(&"rose"));
        assert!(DARK_THEMES.contains(&"slate"));
        assert!(!DARK_THEMES.contains(&"rose"));
    }

    #[test]
    fn the_preference_checks_match_source() {
        assert!(is_theme_preference("auto"));
        assert!(is_theme_preference("zenburn"));
        assert!(!is_theme_preference("nope"));
        assert!(is_dark_theme("dark"));
        assert!(!is_dark_theme("light"));
        assert!(!is_dark_theme("auto"));
        assert_eq!(theme_scheme("mist"), Some("light"));
        assert_eq!(theme_scheme("pine"), Some("dark"));
        assert_eq!(theme_scheme("auto"), None);
        assert_eq!(theme_scheme("nope"), None);
    }

    #[test]
    fn the_export_counters_match_source() {
        assert_eq!(theme_options_exports().len(), 2);
        assert_eq!(theme_options_export_count(), 2);
    }
}
