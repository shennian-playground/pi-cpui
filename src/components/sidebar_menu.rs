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
