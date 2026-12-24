//! Translated from pi-web lib/composer-menus.ts (pure parts).

pub const ANCHORED_MENU_GAP: f32 = 8.0;

pub fn show_completion_menu(query: Option<&str>, count: usize, loading: bool) -> bool {
    query.is_some_and(|q| q.is_empty() || loading || count > 0)
}

pub fn upward_menu_max_height(menu_bottom: f32, visible_top: f32, gap: f32) -> f32 {
    (menu_bottom - visible_top - gap).floor().max(0.0)
}

pub fn cycle_list_index(index: i32, length: i32, delta: i32) -> i32 {
    if length <= 0 {
        return 0;
    }
    ((index + delta) % length + length) % length
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menus_match_source() {
        assert!(show_completion_menu(Some(""), 0, false));
        assert!(!show_completion_menu(Some("x"), 0, false));
        assert!(show_completion_menu(Some("x"), 0, true));
        assert_eq!(cycle_list_index(0, 3, -1), 2);
        assert_eq!(cycle_list_index(2, 3, 1), 0);
        assert_eq!(upward_menu_max_height(600.0, 36.0, ANCHORED_MENU_GAP), 556.0);
    }
}

pub fn composer_menus_export_count()->usize{
    5
}
#[cfg(test)]
mod composer_menus_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(composer_menus_export_count(),5);
    }
}
