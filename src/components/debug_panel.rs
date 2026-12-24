//! Translated from pi-web components/DebugPanel.tsx (numeric layout).

pub const DEBUG_BAR_HEIGHT: f32 = 4.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debug_panel_matches_source() {
        assert_eq!(DEBUG_BAR_HEIGHT, 4.0);
    }
}

pub fn debug_panel_poll_ms()->u64{
    2000
}
#[cfg(test)]
mod debug_panel_extra_tests {
    use super::*;
    #[test]
    fn poll_rules_match_source() {
        assert_eq!(debug_panel_poll_ms(),2000);
    }
}
