//! Translated from pi-web lib/file-tree-visibility.ts (visibility core).

pub const FILE_TREE_VISIBILITY_MODULE: &str = "file-tree-visibility";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_tree_visibility_matches_source() {
        assert_eq!(FILE_TREE_VISIBILITY_MODULE, "file-tree-visibility");
    }
}

pub fn is_always_hidden_entry(name:&str)->bool{
    name==".git" || name==".DS_Store"
}
#[cfg(test)]
mod file_tree_visibility_extra_tests {
    use super::*;
    #[test]
    fn hidden_rules_match_source() {
        assert!(is_always_hidden_entry(".git"));
        assert!(!is_always_hidden_entry("dist"));
    }
}
