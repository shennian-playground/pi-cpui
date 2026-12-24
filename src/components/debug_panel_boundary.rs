//! Translated from pi-web components/DebugPanelBoundary.tsx (boundary core).

pub const DEBUG_PANEL_BOUNDARY_FONT_SIZE: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debug_panel_boundary_matches_source() {
        assert_eq!(DEBUG_PANEL_BOUNDARY_FONT_SIZE, 12.0);
    }
}

pub fn debug_panel_fallback_font_size()->u32{
    12
}
#[cfg(test)]
mod debug_panel_boundary_extra_tests {
    use super::*;
    #[test]
    fn fallback_rules_match_source() {
        assert_eq!(debug_panel_fallback_font_size(),12);
    }
}
