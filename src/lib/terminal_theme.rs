//! Translated from pi-web lib/terminal-theme.ts (session core).

pub const TERMINAL_THEME_STORAGE_KEY: &str = "pi-web:terminal-theme";
pub const TERMINAL_THEME_DEFAULT: &str = "dark";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_theme_matches_source() {
        assert_eq!(TERMINAL_THEME_STORAGE_KEY, "pi-web:terminal-theme");
        assert_eq!(TERMINAL_THEME_DEFAULT, "dark");
    }
}

pub fn parse_terminal_theme(raw:Option<&str>)->&'static str{if raw==Some("light"){"light"}else{"dark"}}
