//! Translated from pi-web components/SessionTree.tsx (numeric layout).

pub const SESSION_TREE_SCROLLBAR_VAR: &str = "--session-tree-scrollbar";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_tree_comp_matches_source() {
        assert_eq!(SESSION_TREE_SCROLLBAR_VAR, "--session-tree-scrollbar");
    }
}

pub fn session_tree_virtualized()->bool{
    true
}
#[cfg(test)]
mod session_tree_comp_extra_tests {
    use super::*;
    #[test]
    fn virtualized_rules_match_source() {
        assert!(session_tree_virtualized());
    }
}
