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
