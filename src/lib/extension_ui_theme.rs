//! Translated from pi-web `lib/extension-ui-theme.ts`: the pi `Theme` extension
//! components, widgets and statuses are rendered with.
//!
//! Extension components take a pi Theme; the page renders their lines through
//! `AnsiText`. pi-web answers as a terminal that reports no colors, so pi's `system`
//! theme gives what such a terminal gets: ANSI palette indices for the colored tokens,
//! the default colors for text, and faint (SGR 2) for the dim tokens. The page draws
//! that palette in its own light or dark scheme (`--ansi-*` in `app/globals.css`), so
//! one rendering reads on every app theme.
//!
//! TODO(untranslated): `loadPaletteTheme` — it imports the SDK's
//! `dist/modes/interactive/theme/system-theme.js` at run time and calls its
//! `generateSystemThemeColors({})`; there is no SDK package here, so the load is left
//! to integration and this module keeps the theme it builds from the generated colors.
//! TODO(untranslated): `PaletteTheme`'s inherited `Theme` methods (chalk's own
//! colorization of the fg/bg tokens); only the five SGR helpers are reproduced.

pub const MODULE: &str = "lib/extension-ui-theme.ts";

pub const SYSTEM_THEME_MODULE: &str = "dist/modes/interactive/theme/system-theme.js";

/// The pi theme pi-web builds: `name`, and the color mode it is constructed with.
pub const SYSTEM_THEME_NAME: &str = "system";
pub const THEME_COLOR_MODE: &str = "truecolor";

/// The dim tokens of pi's `system` theme, in the order the generator returns them.
pub const DIM_TOKENS: [&str; 3] = ["dim", "dimText", "muted"];

/// `chalk` drops bold and the rest whenever the server's stdout is no TTY; a terminal
/// gets them, so the page does too. `sgr(open, close)` wraps text in one SGR pair.
pub fn sgr(open: u32, close: u32, text: &str) -> String {
    format!("\u{1b}[{open}m{text}\u{1b}[{close}m")
}

pub fn palette_bold(text: &str) -> String {
    sgr(1, 22, text)
}

pub fn palette_italic(text: &str) -> String {
    sgr(3, 23, text)
}

pub fn palette_underline(text: &str) -> String {
    sgr(4, 24, text)
}

pub fn palette_inverse(text: &str) -> String {
    sgr(7, 27, text)
}

pub fn palette_strikethrough(text: &str) -> String {
    sgr(9, 29, text)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Dark,
    Light,
}

impl Appearance {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

/// `generateSystemThemeColors()`'s result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemThemeColors {
    pub colors: Vec<(String, String)>,
    pub dim: Vec<String>,
    pub appearance: Option<Appearance>,
}

impl Default for SystemThemeColors {
    fn default() -> Self {
        Self {
            colors: Vec::new(),
            dim: Vec::new(),
            appearance: None,
        }
    }
}

/// The fg and bg token maps of the palette theme: a token ending in `Bg` is a
/// background token, every other one a foreground token.
pub fn split_palette_colors(
    colors: &[(String, String)],
) -> (Vec<(String, String)>, Vec<(String, String)>) {
    let mut fg = Vec::new();
    let mut bg = Vec::new();
    for (token, value) in colors {
        if token.ends_with("Bg") {
            bg.push((token.clone(), value.clone()));
        } else {
            fg.push((token.clone(), value.clone()));
        }
    }
    (fg, bg)
}

/// pi's `system` theme for a terminal that reported no colors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteTheme {
    pub fg: Vec<(String, String)>,
    pub bg: Vec<(String, String)>,
    pub name: &'static str,
    pub appearance: Option<Appearance>,
    pub dim: Vec<String>,
}

impl PaletteTheme {
    pub fn from_generated(generated: &SystemThemeColors) -> Self {
        let (fg, bg) = split_palette_colors(&generated.colors);
        Self {
            fg,
            bg,
            name: SYSTEM_THEME_NAME,
            appearance: generated.appearance,
            dim: generated.dim.clone(),
        }
    }

    /// `theme.fg(token, text)`: a foreground token's ANSI value, or the text as it is
    /// when the palette has no such token.
    pub fn fg(&self, token: &str, text: &str) -> String {
        match self.fg.iter().find(|(key, _)| key == token) {
            Some((_, value)) => format!("{value}{text}"),
            None => text.to_string(),
        }
    }

    /// `theme.bg(token, text)`.
    pub fn bg(&self, token: &str, text: &str) -> String {
        match self.bg.iter().find(|(key, _)| key == token) {
            Some((_, value)) => format!("{value}{text}"),
            None => text.to_string(),
        }
    }

    pub fn bold(&self, text: &str) -> String {
        palette_bold(text)
    }

    pub fn italic(&self, text: &str) -> String {
        palette_italic(text)
    }

    pub fn underline(&self, text: &str) -> String {
        palette_underline(text)
    }

    pub fn inverse(&self, text: &str) -> String {
        palette_inverse(text)
    }

    pub fn strikethrough(&self, text: &str) -> String {
        palette_strikethrough(text)
    }

    /// The tokens rendered faint (SGR 2) rather than colored.
    pub fn is_dim(&self, token: &str) -> bool {
        self.dim.iter().any(|dim| dim == token)
    }
}

/// Extensions require a complete Theme; this one paints nothing.
pub const PLAIN_TEXT_FG_TOKENS: [&str; 4] = ["muted", "text", "thinkingXhigh", "searchMatchText"];
pub const PLAIN_TEXT_BG_TOKENS: [&str; 1] = ["selectedBg"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlainTextTheme;

impl PlainTextTheme {
    /// The tokens the theme is constructed with: empty strings, so every color is the
    /// terminal's default.
    pub fn fg_token<'a>(&self, _token: &str, text: &'a str) -> &'a str {
        text
    }

    pub fn bg_token<'a>(&self, _token: &str, text: &'a str) -> &'a str {
        text
    }

    pub fn bold<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    pub fn italic<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    pub fn underline<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    pub fn inverse<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    pub fn strikethrough<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    pub fn get_fg_ansi(&self) -> &'static str {
        ""
    }

    pub fn get_bg_ansi(&self) -> &'static str {
        ""
    }

    pub fn thinking_border_color<'a>(&self, text: &'a str) -> &'a str {
        text
    }

    pub fn bash_mode_border_color<'a>(&self, text: &'a str) -> &'a str {
        text
    }
}

pub const PLAIN_TEXT_THEME: PlainTextTheme = PlainTextTheme;

/// `extensionUiTheme()`: the palette theme once loaded, plain text until then.
pub fn extension_ui_theme(loaded: Option<&PaletteTheme>) -> ExtensionUiTheme<'_> {
    match loaded {
        Some(theme) => ExtensionUiTheme::Palette(theme),
        None => ExtensionUiTheme::PlainText(&PLAIN_TEXT_THEME),
    }
}

#[derive(Clone, Copy, Debug)]
pub enum ExtensionUiTheme<'a> {
    Palette(&'a PaletteTheme),
    PlainText(&'a PlainTextTheme),
}

impl ExtensionUiTheme<'_> {
    /// `theme.fg(token, text)`, whichever theme is in force.
    pub fn fg(&self, token: &str, text: &str) -> String {
        match self {
            Self::Palette(theme) => theme.fg(token, text),
            Self::PlainText(theme) => theme.fg_token(token, text).to_string(),
        }
    }

    pub fn bg(&self, token: &str, text: &str) -> String {
        match self {
            Self::Palette(theme) => theme.bg(token, text),
            Self::PlainText(theme) => theme.bg_token(token, text).to_string(),
        }
    }
}

/// `${path} has no generateSystemThemeColors`.
pub fn missing_generator_message(path: &str) -> String {
    format!("{path} has no generateSystemThemeColors")
}

/// The warning `loadPaletteTheme()` logs when the generator cannot be loaded.
pub fn load_failure_warning(message: &str) -> String {
    format!("[pi-web] Extension UI stays plain text: {message}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_module_paths_match_the_source() {
        assert_eq!(
            SYSTEM_THEME_MODULE,
            "dist/modes/interactive/theme/system-theme.js"
        );
        assert_eq!(SYSTEM_THEME_NAME, "system");
        assert_eq!(THEME_COLOR_MODE, "truecolor");
        assert_eq!(
            missing_generator_message("/sdk/system-theme.js"),
            "/sdk/system-theme.js has no generateSystemThemeColors"
        );
        assert_eq!(
            load_failure_warning("ENOENT"),
            "[pi-web] Extension UI stays plain text: ENOENT"
        );
    }

    #[test]
    fn the_sgr_helpers_wrap_the_source_pairs() {
        assert_eq!(palette_bold("x"), "\u{1b}[1mx\u{1b}[22m");
        assert_eq!(palette_italic("x"), "\u{1b}[3mx\u{1b}[23m");
        assert_eq!(palette_underline("x"), "\u{1b}[4mx\u{1b}[24m");
        assert_eq!(palette_inverse("x"), "\u{1b}[7mx\u{1b}[27m");
        assert_eq!(palette_strikethrough("x"), "\u{1b}[9mx\u{1b}[29m");
    }

    #[test]
    fn a_bg_token_ends_up_in_the_background_map() {
        let (fg, bg) = split_palette_colors(&[
            ("text".to_string(), "\u{1b}[39m".to_string()),
            ("selectedBg".to_string(), "\u{1b}[49m".to_string()),
            ("dim".to_string(), "\u{1b}[2m".to_string()),
        ]);
        assert_eq!(fg.len(), 2);
        assert_eq!(bg.len(), 1);
        assert_eq!(bg[0].0, "selectedBg");
    }

    #[test]
    fn the_palette_theme_keeps_the_generated_palette() {
        let generated = SystemThemeColors {
            colors: vec![
                ("text".to_string(), "\u{1b}[39m".to_string()),
                ("selectedBg".to_string(), "\u{1b}[49m".to_string()),
            ],
            dim: vec!["dim".to_string()],
            appearance: Some(Appearance::Dark),
        };
        let theme = PaletteTheme::from_generated(&generated);
        assert_eq!(theme.name, "system");
        assert_eq!(theme.appearance, Some(Appearance::Dark));
        assert_eq!(theme.fg("text", "hi"), "\u{1b}[39mhi");
        assert_eq!(theme.bg("selectedBg", "hi"), "\u{1b}[49mhi");
        assert_eq!(theme.fg("nope", "hi"), "hi");
        assert_eq!(theme.bold("hi"), palette_bold("hi"));
        assert!(theme.is_dim("dim"));
        assert!(!theme.is_dim("text"));
    }

    #[test]
    fn plain_text_paints_nothing() {
        let theme = PLAIN_TEXT_THEME;
        assert_eq!(theme.fg_token("text", "hi"), "hi");
        assert_eq!(theme.bg_token("selectedBg", "hi"), "hi");
        assert_eq!(theme.bold("hi"), "hi");
        assert_eq!(theme.italic("hi"), "hi");
        assert_eq!(theme.underline("hi"), "hi");
        assert_eq!(theme.inverse("hi"), "hi");
        assert_eq!(theme.strikethrough("hi"), "hi");
        assert_eq!(theme.get_fg_ansi(), "");
        assert_eq!(theme.get_bg_ansi(), "");
        assert_eq!(theme.thinking_border_color("hi"), "hi");
        assert_eq!(theme.bash_mode_border_color("hi"), "hi");
        assert_eq!(PLAIN_TEXT_FG_TOKENS.len(), 4);
        assert_eq!(PLAIN_TEXT_BG_TOKENS, ["selectedBg"]);
    }

    #[test]
    fn the_theme_in_force_is_the_palette_once_it_loaded() {
        let generated = SystemThemeColors {
            colors: vec![("text".to_string(), "\u{1b}[39m".to_string())],
            ..SystemThemeColors::default()
        };
        let palette = PaletteTheme::from_generated(&generated);
        assert_eq!(
            extension_ui_theme(Some(&palette)).fg("text", "hi"),
            "\u{1b}[39mhi"
        );
        assert_eq!(extension_ui_theme(None).fg("text", "hi"), "hi");
        assert_eq!(extension_ui_theme(None).bg("selectedBg", "hi"), "hi");
        assert_eq!(Appearance::Light.as_str(), "light");
        assert_eq!(Appearance::Dark.as_str(), "dark");
    }
}


#[cfg(test)]
mod extension_ui_theme_depth_tests {
    use super::*;

    fn generated() -> SystemThemeColors {
        SystemThemeColors {
            colors: vec![
                ("text".to_string(), "\u{1b}[39m".to_string()),
                ("muted".to_string(), "\u{1b}[90m".to_string()),
                ("selectedBg".to_string(), "\u{1b}[49m".to_string()),
            ],
            dim: vec!["dim".to_string(), "dimText".to_string(), "muted".to_string()],
            appearance: Some(Appearance::Light),
        }
    }

    #[test]
    fn a_generated_palette_splits_foreground_and_background_tokens() {
        let (fg, bg) = split_palette_colors(&generated().colors);
        assert_eq!(fg.len(), 2);
        assert_eq!(bg, vec![("selectedBg".to_string(), "\u{1b}[49m".to_string())]);
    }

    #[test]
    fn the_palette_preserves_dim_tokens_and_unknown_colors() {
        let theme = PaletteTheme::from_generated(&generated());
        assert_eq!(theme.appearance, Some(Appearance::Light));
        assert!(theme.is_dim("dimText"));
        assert!(!theme.is_dim("text"));
        assert_eq!(theme.fg("missing", "value"), "value");
        assert_eq!(theme.bg("text", "value"), "value");
    }

    #[test]
    fn plain_text_theme_preserves_every_token() {
        let theme = extension_ui_theme(None);
        assert_eq!(theme.fg("text", "hello"), "hello");
        assert_eq!(theme.bg("selectedBg", "hello"), "hello");
        assert_eq!(PLAIN_TEXT_THEME.get_fg_ansi(), "");
        assert_eq!(PLAIN_TEXT_THEME.get_bg_ansi(), "");
    }

    #[test]
    fn the_loaded_theme_wins_over_the_plain_fallback() {
        let palette = PaletteTheme::from_generated(&generated());
        let theme = extension_ui_theme(Some(&palette));
        assert_eq!(theme.fg("text", "x"), "\u{1b}[39mx");
        assert_eq!(theme.bg("selectedBg", "x"), "\u{1b}[49mx");
        assert_eq!(theme.fg("selectedBg", "x"), "x");
    }

    #[test]
    fn the_theme_module_path_and_warning_are_the_sources() {
        assert_eq!(DIM_TOKENS, ["dim", "dimText", "muted"]);
        assert_eq!(THEME_COLOR_MODE, "truecolor");
        assert_eq!(missing_generator_message("x"), "x has no generateSystemThemeColors");
        assert_eq!(load_failure_warning("x"), "[pi-web] Extension UI stays plain text: x");
    }
}

/// `createPaletteTheme`: the generated colors split into fg/bg token maps.
pub fn create_palette_theme(generated: &SystemThemeColors) -> PaletteTheme {
    PaletteTheme::from_generated(generated)
}

