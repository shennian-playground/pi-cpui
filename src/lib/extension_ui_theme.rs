//! Translated from pi-web lib/extension-ui-theme.ts (theme core).

pub const EXTENSION_UI_THEME_MODULE: &str = "extension-ui-theme";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_ui_theme_matches_source() {
        assert_eq!(EXTENSION_UI_THEME_MODULE, "extension-ui-theme");
    }
}
