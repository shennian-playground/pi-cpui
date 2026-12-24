//! Translated from pi-web lib/theme.ts, data and all: `THEME_OPTIONS` — the
//! settings swatches in the source's order (System, the light row, the dark
//! row, then the high-contrast pair and Zenburn; the rows line up by hue,
//! each light theme above its dark counterpart, Rose and Slate have none),
//! with each option's `id`, i18n `label` key and `scheme` (`null` for
//! `auto`); `LIGHT_THEMES` and `DARK_THEMES` (the ids whose scheme matches);
//! `isThemePreference(value)` (an option id); `isDarkTheme(theme)`
//! (`DARK_THEMES.includes(theme)`); and `THEME_INIT_SCRIPT` — the script that
//! applies the saved palette before first paint, including when storage is
//! blocked: start at `"auto"`, read `localStorage.getItem("pi-theme")` inside a
//! try, adopt it when it is one of the option ids (`JSON.stringify` of the id
//! list), resolve `"auto"` through `matchMedia("(prefers-color-scheme:
//! dark)")`, then set `document.documentElement.dataset.theme = t` and toggle
//! the `dark` class by whether `t` is in `DARK_THEMES`.
//!
//! TODO(untranslated): the browser (localStorage, matchMedia, the DOM) the
//! init script drives; the script text, the storage key `pi-theme`, the id
//! list and the class name are exact.

pub const MODULE: &str = "lib/theme.ts";

/// One settings swatch: id, i18n label key, scheme (`None` for `auto`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeOption {
    pub id: &'static str,
    pub label: &'static str,
    pub scheme: Option<&'static str>,
}

/// `THEME_OPTIONS`, in the source's order.
pub const THEME_OPTIONS: [ThemeOption; 14] = [
    ThemeOption {
        id: "auto",
        label: "settings.themeSystem",
        scheme: None,
    },
    ThemeOption {
        id: "light",
        label: "settings.themeLight",
        scheme: Some("light"),
    },
    ThemeOption {
        id: "mist",
        label: "settings.themeMist",
        scheme: Some("light"),
    },
    ThemeOption {
        id: "lilac",
        label: "settings.themeLilac",
        scheme: Some("light"),
    },
    ThemeOption {
        id: "sand",
        label: "settings.themeSand",
        scheme: Some("light"),
    },
    ThemeOption {
        id: "rose",
        label: "settings.themeRose",
        scheme: Some("light"),
    },
    ThemeOption {
        id: "dark",
        label: "settings.themeDark",
        scheme: Some("dark"),
    },
    ThemeOption {
        id: "pine",
        label: "settings.themePine",
        scheme: Some("dark"),
    },
    ThemeOption {
        id: "dusk",
        label: "settings.themeDusk",
        scheme: Some("dark"),
    },
    ThemeOption {
        id: "ember",
        label: "settings.themeEmber",
        scheme: Some("dark"),
    },
    ThemeOption {
        id: "slate",
        label: "settings.themeSlate",
        scheme: Some("dark"),
    },
    ThemeOption {
        id: "contrast-light",
        label: "settings.themeContrastLight",
        scheme: Some("light"),
    },
    ThemeOption {
        id: "contrast-dark",
        label: "settings.themeContrastDark",
        scheme: Some("dark"),
    },
    ThemeOption {
        id: "zenburn",
        label: "settings.themeZenburn",
        scheme: Some("dark"),
    },
];

/// `LIGHT_THEMES`: the ids whose scheme is `"light"`, in table order.
pub const LIGHT_THEMES: [&str; 6] = [
    "light",
    "mist",
    "lilac",
    "sand",
    "rose",
    "contrast-light",
];

/// `DARK_THEMES`: the ids whose scheme is `"dark"`, in table order.
pub const DARK_THEMES: [&str; 7] = [
    "dark",
    "pine",
    "dusk",
    "ember",
    "slate",
    "contrast-dark",
    "zenburn",
];

/// The storage key the palette lives under.
pub const THEME_STORAGE_KEY: &str = "pi-theme";
/// The CSS class the dark palette toggles.
pub const THEME_DARK_CLASS: &str = "dark";
/// The `dataset.theme` attribute the script sets.
pub const THEME_DATASET_KEY: &str = "theme";
/// The preference value that follows the system scheme.
pub const THEME_AUTO: &str = "auto";

/// `isThemePreference(value)`: whether the value is one of the option ids.
pub fn is_theme_preference(value: &str) -> bool {
    THEME_OPTIONS.iter().any(|option| option.id == value)
}

/// `isDarkTheme(theme)`: whether the id is in `DARK_THEMES`.
pub fn is_dark_theme(theme: &str) -> bool {
    DARK_THEMES.contains(&theme)
}

/// `JSON.stringify(ids)` for an array of strings: `["a","b"]`.
fn json_string_array(values: &[&str]) -> String {
    let quoted: Vec<String> = values.iter().map(|value| format!("\"{value}\"")).collect();
    format!("[{}]", quoted.join(","))
}

/// `THEME_INIT_SCRIPT`: the palette applied before first paint.
pub fn theme_init_script() -> String {
    let ids: Vec<&str> = THEME_OPTIONS.iter().map(|option| option.id).collect();
    format!(
        "(function(){{var t=\"auto\";try{{var s=localStorage.getItem(\"pi-theme\");if({ids}.includes(s))t=s}}catch(e){{}}if(t===\"auto\")t=window.matchMedia(\"(prefers-color-scheme: dark)\").matches?\"dark\":\"light\";var r=document.documentElement;r.dataset.theme=t;r.classList.toggle(\"dark\",{darks}.includes(t))}}}})();",
        ids = json_string_array(&ids),
        darks = json_string_array(&DARK_THEMES),
    )
}

/// The ids list the init script compares its stored value against.
pub fn theme_option_ids() -> Vec<&'static str> {
    THEME_OPTIONS.iter().map(|option| option.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_options_match_source() {
        let ids: Vec<&str> = THEME_OPTIONS.iter().map(|option| option.id).collect();
        assert_eq!(
            ids,
            vec![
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
                "zenburn"
            ]
        );
        // Auto has no scheme; the rest are light or dark.
        assert_eq!(THEME_OPTIONS[0].scheme, None);
        assert_eq!(THEME_OPTIONS[1].scheme, Some("light"));
        assert_eq!(THEME_OPTIONS[6].scheme, Some("dark"));
        assert_eq!(THEME_OPTIONS[0].label, "settings.themeSystem");
        assert_eq!(THEME_OPTIONS[13].label, "settings.themeZenburn");
    }

    #[test]
    fn the_scheme_lists_match_source() {
        assert_eq!(
            LIGHT_THEMES,
            ["light", "mist", "lilac", "sand", "rose", "contrast-light"]
        );
        assert_eq!(
            DARK_THEMES,
            [
                "dark",
                "pine",
                "dusk",
                "ember",
                "slate",
                "contrast-dark",
                "zenburn"
            ]
        );
        // The two lists are exactly the options' schemes.
        let light_from_options: Vec<&str> = THEME_OPTIONS
            .iter()
            .filter(|option| option.scheme == Some("light"))
            .map(|option| option.id)
            .collect();
        assert_eq!(light_from_options, LIGHT_THEMES);
    }

    #[test]
    fn the_predicates_match_source() {
        assert!(is_theme_preference("auto"));
        assert!(is_theme_preference("zenburn"));
        assert!(!is_theme_preference("nope"));
        assert!(is_dark_theme("dark"));
        assert!(is_dark_theme("zenburn"));
        assert!(!is_dark_theme("light"));
        // `auto` is not itself dark.
        assert!(!is_dark_theme("auto"));
    }

    #[test]
    fn the_init_script_matches_source() {
        let script = theme_init_script();
        assert!(script.starts_with("(function(){var t=\"auto\";try{var s=localStorage.getItem(\"pi-theme\");"));
        // Both JSON arrays appear exactly as JSON.stringify writes them.
        assert!(script.contains(
            "if([\"auto\",\"light\",\"mist\",\"lilac\",\"sand\",\"rose\",\"dark\",\"pine\",\"dusk\",\"ember\",\"slate\",\"contrast-light\",\"contrast-dark\",\"zenburn\"].includes(s))t=s"
        ));
        assert!(script.contains(
            "r.classList.toggle(\"dark\",[\"dark\",\"pine\",\"dusk\",\"ember\",\"slate\",\"contrast-dark\",\"zenburn\"].includes(t))"
        ));
        assert!(script.contains("t=window.matchMedia(\"(prefers-color-scheme: dark)\").matches?\"dark\":\"light\""));
        assert!(script.ends_with("}})();"));
        // The script's storage key and class are the module's constants.
        assert!(script.contains(THEME_STORAGE_KEY));
        assert!(script.contains(THEME_DARK_CLASS));
    }

    #[test]
    fn the_id_list_is_json_stringified() {
        assert_eq!(json_string_array(&["a", "b"]), "[\"a\",\"b\"]");
        assert_eq!(json_string_array(&[]), "[]");
        assert_eq!(theme_option_ids().len(), 14);
    }
}
