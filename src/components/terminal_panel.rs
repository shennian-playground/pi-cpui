//! Translated from pi-web components/TerminalPanel.tsx (numeric layout).

pub const TERMINAL_PANEL_ICON_SIZE: f32 = 14.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_matches_source() {
        assert_eq!(TERMINAL_PANEL_ICON_SIZE, 14.0);
    }
}

pub fn terminal_should_autofocus(pointer_fine:bool)->bool{
    pointer_fine
}
#[cfg(test)]
mod terminal_panel_extra_tests {
    use super::*;
    #[test]
    fn focus_rules_match_source() {
        assert!(terminal_should_autofocus(true));
        assert!(!terminal_should_autofocus(false));
    }
}
