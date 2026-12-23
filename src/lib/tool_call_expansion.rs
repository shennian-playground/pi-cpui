//! Translated from pi-web lib/tool-call-expansion.ts.
use std::collections::HashSet;

#[derive(Default)]
pub struct ExpandedToolCalls {
    set: HashSet<String>,
}

impl ExpandedToolCalls {
    pub fn is_expanded(&self, tool_call_id: Option<&str>) -> bool {
        tool_call_id.is_some_and(|id| self.set.contains(id))
    }

    pub fn set_expanded(&mut self, tool_call_id: Option<&str>, expanded: bool) {
        let Some(id) = tool_call_id.filter(|id| !id.is_empty()) else { return };
        if expanded {
            self.set.insert(id.to_string());
        } else {
            self.set.remove(id);
        }
    }

    pub fn clear(&mut self) {
        self.set.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expansion_matches_source() {
        let mut expanded = ExpandedToolCalls::default();
        assert!(!expanded.is_expanded(Some("a")));
        expanded.set_expanded(Some("a"), true);
        assert!(expanded.is_expanded(Some("a")));
        expanded.set_expanded(None, true);
        expanded.clear();
        assert!(!expanded.is_expanded(Some("a")));
    }
}

// full logic

pub fn is_tool_call_expanded(id: Option<&str>, expanded: &std::collections::HashSet<String>) -> bool { id.map(|i| expanded.contains(i)).unwrap_or(false) }
pub fn set_tool_call_expanded(id: Option<&str>, on: bool, expanded: &mut std::collections::HashSet<String>) {
    if let Some(i)=id { if !i.is_empty() { if on { expanded.insert(i.into()); } else { expanded.remove(i); } } }
}
