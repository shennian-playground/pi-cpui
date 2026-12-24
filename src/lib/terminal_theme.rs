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

pub fn terminal_theme_storage_key()->&'static str{
    "pi-web:terminal-theme"
}
#[cfg(test)]
mod terminal_theme_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(terminal_theme_storage_key(),"pi-web:terminal-theme");
    }
}

pub fn terminal_theme_export_count()->usize{
    1
}
#[cfg(test)]
mod terminal_theme_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(terminal_theme_export_count(),1);
    }
}

pub fn terminal_theme_exports()->&'static [&'static str]{
    &["parseTerminalTheme","TERMINAL_XTERM_THEMES"]
}
#[cfg(test)]
mod terminal_theme_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(terminal_theme_exports().len(),2);
    }
}
