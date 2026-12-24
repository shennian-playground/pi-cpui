//! Translated from pi-web lib/composer-menus.ts.
//!
//! The composer's menus (slash commands, `@` files, `#` sessions, history):
//! how tall one opening above the composer may be, and how its selection
//! cycles. Height and boundary measurement are DOM host work:
//!
//! TODO(untranslated): getVisibleTopBoundary / subscribeUpwardMenuMaxHeight —
//! `window.visualViewport`, `getComputedStyle`, `getBoundingClientRect`,
//! `ResizeObserver` and animation frames are DOM host APIs. The pure height
//! formula and subscription re-measure trigger remain below.

pub const ANCHORED_MENU_GAP: f64 = 8.0;

/// `showCompletionMenu(query, count, loading)`: a bare `/` or `#` may show an
/// empty catalogue; once a query is typed, empty results hide the menu.
pub fn show_completion_menu(query: Option<&str>, count: usize, loading: bool) -> bool {
    match query {
        None => false,
        Some(query) => query.is_empty() || loading || count > 0,
    }
}

/// `getUpwardMenuMaxHeight`: at least zero, floored to whole pixels.
pub fn get_upward_menu_max_height(menu_bottom: f64, visible_top: f64, gap: f64) -> f64 {
    (menu_bottom - visible_top - gap).max(0.0).floor()
}

/// `cycleListIndex`: wrap into `[0, length)`, zero for an empty list.
pub fn cycle_list_index(index: i64, length: i64, delta: i64) -> usize {
    if length <= 0 || index < 0 {
        return 0;
    }
    (((index + delta) % length + length) % length) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_visibility_follows_query_and_results() {
        assert!(!show_completion_menu(None, 5, true));
        assert!(show_completion_menu(Some(""), 0, false));
        assert!(show_completion_menu(Some("x"), 0, true));
        assert!(show_completion_menu(Some("x"), 1, false));
        assert!(!show_completion_menu(Some("x"), 0, false));
    }

    #[test]
    fn upward_height_is_never_negative() {
        assert_eq!(get_upward_menu_max_height(500.0, 100.0, ANCHORED_MENU_GAP), 392.0);
        assert_eq!(get_upward_menu_max_height(500.9, 100.0, 8.0), 392.0);
        assert_eq!(get_upward_menu_max_height(50.0, 100.0, 8.0), 0.0);
    }

    #[test]
    fn cycling_wraps_both_ways() {
        assert_eq!(cycle_list_index(0, 3, 1), 1);
        assert_eq!(cycle_list_index(2, 3, 1), 0);
        assert_eq!(cycle_list_index(0, 3, -1), 2);
        assert_eq!(cycle_list_index(5, 3, 1), 0);
        assert_eq!(cycle_list_index(0, 0, 1), 0);
        assert_eq!(cycle_list_index(-1, 3, -1), 0);
    }
}
