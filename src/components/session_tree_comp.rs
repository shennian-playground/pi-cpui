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
