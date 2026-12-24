//! Translated from pi-web lib/font-preferences.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontKind {
    Ui,
    Mono,
}

impl FontKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Ui => "ui",
            Self::Mono => "mono",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontWeightOption {
    pub value: u16,
    pub label: &'static str,
}

pub const FONT_WEIGHT_OPTIONS: [FontWeightOption; 6] = [
    FontWeightOption { value: 100, label: "settings.fontWeightThin" },
    FontWeightOption { value: 200, label: "settings.fontWeightExtraLight" },
    FontWeightOption { value: 300, label: "settings.fontWeightLight" },
    FontWeightOption { value: 400, label: "settings.fontWeightRegular" },
    FontWeightOption { value: 500, label: "settings.fontWeightMedium" },
    FontWeightOption { value: 600, label: "settings.fontWeightSemiBold" },
];

pub const FONT_FAMILY_MAX_LENGTH: usize = 500;
pub const FONT_WEIGHT_DEFAULT: u16 = 400;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontPreferences {
    pub ui: String,
    pub mono: String,
    pub ui_weight: u16,
    pub mono_weight: u16,
}

pub fn default_font_preferences() -> FontPreferences {
    FontPreferences {
        ui: String::new(),
        mono: String::new(),
        ui_weight: FONT_WEIGHT_DEFAULT,
        mono_weight: FONT_WEIGHT_DEFAULT,
    }
}

pub fn font_storage_key(kind: &str) -> Option<&'static str> {
    match kind {
        "ui" => Some("pi-ui-font-family"),
        "mono" => Some("pi-mono-font-family"),
        "uiWeight" => Some("pi-ui-font-weight"),
        "monoWeight" => Some("pi-mono-font-weight"),
        _ => None,
    }
}

/// `readFontWeight`: a supported weight, else Regular (400). A numeric string
/// is parsed, as the source's `Number(value)` does.
pub fn read_font_weight(value: Option<&str>) -> u16 {
    let Some(value) = value else {
        return FONT_WEIGHT_DEFAULT;
    };
    let parsed: Option<u16> = value.trim().parse().ok();
    parsed
        .filter(|weight| FONT_WEIGHT_OPTIONS.iter().any(|option| option.value == *weight))
        .unwrap_or(FONT_WEIGHT_DEFAULT)
}

/// `readFontPreference`: a string within the length cap, else empty. Whitespace
/// is kept while typing.
pub fn read_font_preference(value: Option<&str>) -> String {
    match value {
        Some(value) if value.chars().count() <= FONT_FAMILY_MAX_LENGTH => value.to_string(),
        _ => String::new(),
    }
}

pub const GENERIC_FAMILIES: [&str; 10] = [
    "serif", "sans-serif", "monospace", "cursive", "fantasy", "system-ui",
    "ui-serif", "ui-sans-serif", "ui-monospace", "ui-rounded",
];

fn quote_css_string(name: &str) -> String {
    let mut out = String::from("\"");
    for character in name.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `fontFamilyCss`: comma-separated font names, each quoted unless it is a
/// generic family. Optional enclosing quotes are stripped; commas always split.
pub fn font_family_css(value: Option<&str>) -> String {
    read_font_preference(value)
        .split(',')
        .filter_map(|part| {
            let mut name = part.split_whitespace().collect::<Vec<_>>().join(" ");
            let quoted = name.chars().count() >= 2
                && (name.starts_with('"') || name.starts_with('\''))
                && name.ends_with(name.chars().next().unwrap());
            if quoted {
                name = name[1..name.len() - 1].trim().to_string();
            }
            if name.is_empty() {
                return None;
            }
            Some(if !quoted && GENERIC_FAMILIES.contains(&name.to_lowercase().as_str()) {
                name.to_lowercase()
            } else {
                quote_css_string(&name)
            })
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// `fontFamilyOverride`: custom names first, then the kind's default stack.
pub fn font_family_override(kind: FontKind, value: Option<&str>) -> String {
    let family = font_family_css(value);
    if family.is_empty() {
        String::new()
    } else {
        format!("{family}, var(--font-{}-default)", kind.id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_match_the_options() {
        assert_eq!(FONT_WEIGHT_OPTIONS.len(), 6);
        assert_eq!(FONT_WEIGHT_OPTIONS[0].value, 100);
        assert_eq!(FONT_WEIGHT_OPTIONS[5].value, 600);
        assert_eq!(read_font_weight(Some("600")), 600);
        assert_eq!(read_font_weight(Some(" 400 ")), 400);
        assert_eq!(read_font_weight(Some("700")), 400);
        assert_eq!(read_font_weight(Some("heavy")), 400);
        assert_eq!(read_font_weight(None), 400);
    }

    #[test]
    fn preferences_keep_whitespace_within_the_cap() {
        assert_eq!(read_font_preference(Some("  Inter  ")), "  Inter  ");
        assert_eq!(read_font_preference(None), "");
        assert_eq!(read_font_preference(Some(&"x".repeat(FONT_FAMILY_MAX_LENGTH + 1))), "");
    }

    #[test]
    fn storage_keys_match_source() {
        assert_eq!(font_storage_key("ui"), Some("pi-ui-font-family"));
        assert_eq!(font_storage_key("mono"), Some("pi-mono-font-family"));
        assert_eq!(font_storage_key("uiWeight"), Some("pi-ui-font-weight"));
        assert_eq!(font_storage_key("monoWeight"), Some("pi-mono-font-weight"));
        assert_eq!(font_storage_key("other"), None);
    }

    #[test]
    fn family_css_quotes_names_and_keeps_generics() {
        assert_eq!(font_family_css(Some("Inter, monospace")), "\"Inter\", monospace");
        assert_eq!(font_family_css(Some("\"My Font\", 'Mono'")), "\"My Font\", \"Mono\"");
        assert_eq!(font_family_css(Some("A   B, , C")), "\"A B\", \"C\"");
        assert_eq!(font_family_css(Some("SYSTEM-UI")), "system-ui");
        assert_eq!(font_family_css(Some("")), "");
        assert_eq!(font_family_css(None), "");
    }

    #[test]
    fn overrides_append_the_default_stack() {
        assert_eq!(font_family_override(FontKind::Ui, Some("Inter")), "\"Inter\", var(--font-ui-default)");
        assert_eq!(font_family_override(FontKind::Mono, Some("Fira Code")), "\"Fira Code\", var(--font-mono-default)");
        assert_eq!(font_family_override(FontKind::Ui, Some("")), "");
    }

    #[test]
    fn defaults_are_regular_weight() {
        let defaults = default_font_preferences();
        assert_eq!(defaults.ui, "");
        assert_eq!(defaults.mono, "");
        assert_eq!(defaults.ui_weight, 400);
        assert_eq!(defaults.mono_weight, 400);
    }
}
