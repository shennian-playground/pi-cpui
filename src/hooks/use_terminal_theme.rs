//! Translated from pi-web hooks/useTerminalTheme.ts (theme core).

pub const TERMINAL_THEME_DEFAULT: &str = "dark";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_theme_matches_source() {
        assert_eq!(TERMINAL_THEME_DEFAULT, "dark");
    }
}

pub const TERMINAL_THEME_STORAGE_KEY: &str = "pi-web:terminal-theme";
pub fn parse_terminal_theme_choice(stored:Option<&str>)->&'static str{
    match stored {
        Some("light")=>"light",
        Some("dark")=>"dark",
        _=>TERMINAL_THEME_DEFAULT,
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct TerminalThemeChoice { pub current: String }
impl TerminalThemeChoice {
    pub fn set(&mut self,next:&str){ self.current=parse_terminal_theme_choice(Some(next)).to_string(); }
}
#[cfg(test)]
mod use_terminal_theme_extra_tests {
    use super::*;
    #[test]
    fn terminal_theme_defaults_dark() {
        assert_eq!(parse_terminal_theme_choice(None),"dark");
        assert_eq!(parse_terminal_theme_choice(Some("light")),"light");
        assert_eq!(parse_terminal_theme_choice(Some("bogus")),"dark");
    }
}
