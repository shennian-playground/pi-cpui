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
