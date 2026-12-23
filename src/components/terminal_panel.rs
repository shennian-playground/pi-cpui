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
