//! Translated from pi-web components/SidebarMenu.tsx (numeric layout).

pub const MENU_MARGIN: f32 = 8.0;
pub const ANCHOR_GAP: f32 = 4.0;
pub const DEFAULT_MENU_WIDTH: f32 = 208.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_menu_matches_source() {
        assert_eq!(DEFAULT_MENU_WIDTH, 208.0);
    }
}

pub fn sidebar_menu_filter_min_choices()->usize{
    8
}
#[cfg(test)]
mod sidebar_menu_extra_tests {
    use super::*;
    #[test]
    fn filter_rules_match_source() {
        assert_eq!(sidebar_menu_filter_min_choices(),8);
    }
}
