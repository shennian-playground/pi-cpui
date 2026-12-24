//! Translated from pi-web lib/panel-tab-order.ts, function by function.
//!
//! Keep an explicit right-panel order without losing tabs opened after the last
//! move.

/// `orderPanelTabs()`: `order` first (unknown ids skipped), then every tab the
/// order does not name, in the order the strip has them. The source returns the
/// very same array for an empty order; here the equal vector comes back.
pub fn order_panel_tabs<T: Clone, F: Fn(&T) -> &str>(tabs: &[T], order: &[String], id_of: F) -> Vec<T> {
    if order.is_empty() {
        return tabs.to_vec();
    }
    let mut remaining: Vec<T> = tabs.to_vec();
    let mut ordered: Vec<T> = Vec::with_capacity(tabs.len());
    for id in order {
        if let Some(index) = remaining.iter().position(|tab| id_of(tab) == id.as_str()) {
            ordered.push(remaining.remove(index));
        }
    }
    ordered.extend(remaining);
    ordered
}

/// `movePanelTab()`: `source` placed before or after `target`; an unknown id or
/// `source == target` returns the order unchanged.
pub fn move_panel_tab(ids: &[String], source: &str, target: &str, after: bool) -> Vec<String> {
    if source == target || !ids.iter().any(|id| id == source) || !ids.iter().any(|id| id == target) {
        return ids.to_vec();
    }
    let mut result: Vec<String> = ids.iter().filter(|id| id.as_str() != source).cloned().collect();
    let target_index = result
        .iter()
        .position(|id| id == target)
        .expect("target survives the filter: it differs from source");
    let at = target_index + if after { 1 } else { 0 };
    result.insert(at, source.to_string());
    result
}

/// `panelTabAfterClosing()`: the tab the right panel shows once `closing` tabs
/// leave it, when one of them was shown: `replacement` (a restarted terminal's
/// new tab), else the last tab left in the strip, in the order the strip shows
/// them. `None` when none is left, and the panel closes with its last tab.
pub fn panel_tab_after_closing(
    strip_ids: &[String],
    closing: &[String],
    replacement: Option<&str>,
) -> Option<String> {
    if let Some(replacement) = replacement {
        if !replacement.is_empty() {
            return Some(replacement.to_string());
        }
    }
    strip_ids
        .iter()
        .rev()
        .find(|id| !closing.iter().any(|closed| closed == *id))
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(tabs: &[&str]) -> Vec<String> {
        tabs.iter().map(|id| id.to_string()).collect()
    }

    #[derive(Clone, Debug, PartialEq)]
    struct Tab {
        id: String,
    }

    fn tabs(ids: &[&str]) -> Vec<Tab> {
        ids.iter()
            .map(|id| Tab { id: id.to_string() })
            .collect()
    }

    fn tab_ids(tabs: &[Tab]) -> Vec<String> {
        tabs.iter().map(|tab| tab.id.clone()).collect()
    }

    #[test]
    fn move_panel_tabs_before_or_after_across_file_terminal_and_agent_tabs() {
        let initial = ids(&["file:a", "file:b", "terminal:1", "agent:1"]);
        assert_eq!(
            move_panel_tab(&initial, "agent:1", "file:a", false),
            ids(&["agent:1", "file:a", "file:b", "terminal:1"])
        );
        assert_eq!(
            move_panel_tab(&initial, "file:a", "terminal:1", true),
            ids(&["file:b", "terminal:1", "file:a", "agent:1"])
        );
        assert_eq!(initial, ids(&["file:a", "file:b", "terminal:1", "agent:1"]));
        assert_eq!(move_panel_tab(&initial, "file:a", "file:a", true), initial);
        assert_eq!(move_panel_tab(&initial, "missing", "file:a", false), initial);
        assert_eq!(move_panel_tab(&initial, "file:a", "missing", true), initial);
    }

    #[test]
    fn removed_tabs_disappear_and_new_tabs_append_without_breaking_saved_order() {
        let strip = tabs(&["file:a", "terminal:1", "agent:1"]);
        let order = ids(&["agent:1", "file:closed", "file:a", "terminal:1"]);
        assert_eq!(
            tab_ids(&order_panel_tabs(&strip, &order, |tab| tab.id.as_str())),
            ids(&["agent:1", "file:a", "terminal:1"])
        );
        let mut with_new = strip.clone();
        with_new.push(Tab { id: "file:new".into() });
        assert_eq!(
            tab_ids(&order_panel_tabs(&with_new, &order, |tab| tab.id.as_str())),
            ids(&["agent:1", "file:a", "terminal:1", "file:new"])
        );
        assert_eq!(order_panel_tabs(&strip, &[], |tab| tab.id.as_str()), strip);
    }

    #[test]
    fn closing_the_shown_tab_shows_the_last_tab_left_in_the_strip() {
        let strip = ids(&["file:a", "terminal:1", "file:b", "agent:x", "extension:y"]);
        assert_eq!(
            panel_tab_after_closing(&strip, &ids(&["extension:y"]), None).as_deref(),
            Some("agent:x")
        );
        assert_eq!(
            panel_tab_after_closing(&strip, &ids(&["file:b", "agent:x", "extension:y"]), None).as_deref(),
            Some("terminal:1")
        );
        assert_eq!(
            panel_tab_after_closing(&ids(&["terminal:1", "file:a", "file:b"]), &ids(&["file:b"]), None)
                .as_deref(),
            Some("file:a")
        );
        assert_eq!(
            panel_tab_after_closing(&ids(&["file:b", "file:a", "terminal:1"]), &ids(&["terminal:1"]), None)
                .as_deref(),
            Some("file:a")
        );
        assert_eq!(
            panel_tab_after_closing(&strip, &ids(&["terminal:1"]), Some("terminal:2")).as_deref(),
            Some("terminal:2")
        );
        assert_eq!(panel_tab_after_closing(&ids(&["file:a"]), &ids(&["file:a"]), None), None);
        assert_eq!(panel_tab_after_closing(&[], &[], None), None);
    }
}
