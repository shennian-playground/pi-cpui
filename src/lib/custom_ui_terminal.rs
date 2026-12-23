//! Translated from pi-web lib/custom-ui-terminal.ts (terminal core).

pub const DEFAULT_CUSTOM_UI_COLUMNS: usize = 92;
pub const DEFAULT_CUSTOM_UI_ROWS: usize = 40;
pub const MIN_CUSTOM_UI_COLUMNS: usize = 20;
pub const MAX_CUSTOM_UI_COLUMNS: usize = 140;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_ui_terminal_matches_source() {
        assert_eq!(DEFAULT_CUSTOM_UI_COLUMNS, 92);
        assert_eq!(MAX_CUSTOM_UI_COLUMNS, 140);
    }
}
