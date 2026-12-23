//! Translated from pi-web lib/panel-tab-order.ts.

pub fn order_panel_tab_ids(tabs: &[String], order: &[String]) -> Vec<String> {
    if order.is_empty() {
        return tabs.to_vec();
    }
    let mut remaining: Vec<String> = tabs.to_vec();
    let mut ordered = Vec::new();
    for id in order {
        if let Some(position) = remaining.iter().position(|tab| tab == id) {
            ordered.push(remaining.remove(position));
        }
    }
    ordered.extend(remaining);
    ordered
}

pub fn move_panel_tab(ids: &[String], source: &str, target: &str, after: bool) -> Vec<String> {
    if source == target || !ids.iter().any(|id| id == source) || !ids.iter().any(|id| id == target) {
        return ids.to_vec();
    }
    let mut result: Vec<String> = ids.iter().filter(|id| id.as_str() != source).cloned().collect();
    let index = result.iter().position(|id| id == target).unwrap() + usize::from(after);
    result.insert(index, source.to_string());
    result
}

pub fn panel_tab_after_closing(strip_ids: &[String], closing: &[String], replacement: Option<&str>) -> Option<String> {
    if let Some(replacement) = replacement.filter(|value| !value.is_empty()) {
        return Some(replacement.to_string());
    }
    strip_ids.iter().rev().find(|id| !closing.contains(id)).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ids(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }
    #[test]
    fn tabs_match_source() {
        assert_eq!(order_panel_tab_ids(&ids(&["a", "b", "c"]), &ids(&["c", "a"])), ids(&["c", "a", "b"]));
        assert_eq!(move_panel_tab(&ids(&["a", "b", "c"]), "a", "c", true), ids(&["b", "c", "a"]));
        assert_eq!(panel_tab_after_closing(&ids(&["a", "b"]), &ids(&["b"]), None).unwrap(), "a");
    }
}
