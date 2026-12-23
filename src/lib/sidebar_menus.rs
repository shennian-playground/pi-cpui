//! Translated from pi-web lib/sidebar-menus.ts (naming core).

pub const SIDEBAR_MENUS_MODULE: &str = "sidebar-menus";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_menus_matches_source() {
        assert_eq!(SIDEBAR_MENUS_MODULE, "sidebar-menus");
    }
}
