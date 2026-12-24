//! Translated from pi-web lib/terminal-theme.ts, data and all: `TerminalTheme`
//! (`"dark" | "light"` — the terminal's own light/dark choice, apart from the
//! app theme), `TERMINAL_THEME_STORAGE_KEY = "pi-web:terminal-theme"`,
//! `TERMINAL_THEME_DEFAULT = "dark"`, `parseTerminalTheme(raw)` — only the
//! exact string `"light"` answers light, anything else (including null) is the
//! default, and `TERMINAL_XTERM_THEMES` — both xterm palettes, every value
//! kept (the backgrounds are kept in step with `--terminal-bg` in
//! `app/globals.css`; the light palette's ANSI white and bright white stay
//! grey so text meant for a dark screen remains readable).

pub const MODULE: &str = "lib/terminal-theme.ts";

/// The terminal's own light/dark choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalTheme {
    Dark,
    Light,
}

impl TerminalTheme {
    pub fn as_str(self) -> &'static str {
        match self {
            TerminalTheme::Dark => "dark",
            TerminalTheme::Light => "light",
        }
    }
}

/// The storage key the terminal theme lives under.
pub const TERMINAL_THEME_STORAGE_KEY: &str = "pi-web:terminal-theme";
/// The theme used when nothing (or nothing valid) is stored.
pub const TERMINAL_THEME_DEFAULT: TerminalTheme = TerminalTheme::Dark;
/// The one stored value that selects the light palette.
pub const TERMINAL_THEME_LIGHT_VALUE: &str = "light";

/// `parseTerminalTheme(raw)`: `"light"` is light, anything else the default.
pub fn parse_terminal_theme(raw: Option<&str>) -> TerminalTheme {
    if raw == Some(TERMINAL_THEME_LIGHT_VALUE) {
        TerminalTheme::Light
    } else {
        TERMINAL_THEME_DEFAULT
    }
}

/// The xterm `ITheme` fields the source fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XtermTheme {
    pub background: &'static str,
    pub foreground: &'static str,
    pub cursor: &'static str,
    pub cursor_accent: Option<&'static str>,
    pub selection_background: &'static str,
    pub black: &'static str,
    pub red: &'static str,
    pub green: &'static str,
    pub yellow: &'static str,
    pub blue: &'static str,
    pub magenta: &'static str,
    pub cyan: &'static str,
    pub white: &'static str,
    pub bright_black: &'static str,
    pub bright_red: &'static str,
    pub bright_green: &'static str,
    pub bright_yellow: &'static str,
    pub bright_blue: &'static str,
    pub bright_magenta: &'static str,
    pub bright_cyan: &'static str,
    pub bright_white: &'static str,
}

/// `TERMINAL_XTERM_THEMES.dark`.
pub const TERMINAL_XTERM_THEME_DARK: XtermTheme = XtermTheme {
    background: "#111318",
    foreground: "#d7dce5",
    cursor: "#60a5fa",
    cursor_accent: None,
    selection_background: "#365b8a",
    black: "#1d222b",
    red: "#f87171",
    green: "#4ade80",
    yellow: "#facc15",
    blue: "#60a5fa",
    magenta: "#c084fc",
    cyan: "#22d3ee",
    white: "#e5e7eb",
    bright_black: "#6b7280",
    bright_red: "#fca5a5",
    bright_green: "#86efac",
    bright_yellow: "#fde047",
    bright_blue: "#93c5fd",
    bright_magenta: "#d8b4fe",
    bright_cyan: "#67e8f9",
    bright_white: "#ffffff",
};

/// `TERMINAL_XTERM_THEMES.light`. ANSI white and bright white stay grey so
/// text meant for a dark screen remains readable.
pub const TERMINAL_XTERM_THEME_LIGHT: XtermTheme = XtermTheme {
    background: "#fbfbfc",
    foreground: "#24292f",
    cursor: "#2563eb",
    cursor_accent: Some("#fbfbfc"),
    selection_background: "#bfd7fb",
    black: "#24292f",
    red: "#cf222e",
    green: "#116329",
    yellow: "#7d4e00",
    blue: "#0969da",
    magenta: "#8250df",
    cyan: "#1b7c83",
    white: "#6e7781",
    bright_black: "#57606a",
    bright_red: "#a40e26",
    bright_green: "#1a7f37",
    bright_yellow: "#633c01",
    bright_blue: "#218bff",
    bright_magenta: "#a475f9",
    bright_cyan: "#3192aa",
    bright_white: "#8c959f",
};

/// `TERMINAL_XTERM_THEMES[theme]`.
pub fn terminal_xterm_theme(theme: TerminalTheme) -> &'static XtermTheme {
    match theme {
        TerminalTheme::Dark => &TERMINAL_XTERM_THEME_DARK,
        TerminalTheme::Light => &TERMINAL_XTERM_THEME_LIGHT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(TERMINAL_THEME_STORAGE_KEY, "pi-web:terminal-theme");
        assert_eq!(TERMINAL_THEME_DEFAULT, TerminalTheme::Dark);
        assert_eq!(TERMINAL_THEME_DEFAULT.as_str(), "dark");
        assert_eq!(TerminalTheme::Light.as_str(), "light");
        assert_eq!(TERMINAL_THEME_LIGHT_VALUE, "light");
    }

    #[test]
    fn only_the_literal_light_parses_as_light() {
        assert_eq!(
            parse_terminal_theme(Some("light")),
            TerminalTheme::Light
        );
        assert_eq!(parse_terminal_theme(Some("dark")), TerminalTheme::Dark);
        assert_eq!(parse_terminal_theme(Some("Light")), TerminalTheme::Dark);
        assert_eq!(parse_terminal_theme(Some("")), TerminalTheme::Dark);
        assert_eq!(parse_terminal_theme(None), TerminalTheme::Dark);
    }

    #[test]
    fn both_palettes_match_source() {
        let dark = terminal_xterm_theme(TerminalTheme::Dark);
        assert_eq!(dark.background, "#111318");
        assert_eq!(dark.foreground, "#d7dce5");
        assert_eq!(dark.bright_white, "#ffffff");
        // The dark palette leaves cursorAccent unset.
        assert_eq!(dark.cursor_accent, None);

        let light = terminal_xterm_theme(TerminalTheme::Light);
        assert_eq!(light.background, "#fbfbfc");
        assert_eq!(light.foreground, "#24292f");
        assert_eq!(light.cursor_accent, Some("#fbfbfc"));
        // ANSI white and bright white stay grey in the light palette.
        assert_eq!(light.white, "#6e7781");
        assert_eq!(light.bright_white, "#8c959f");
    }
}
