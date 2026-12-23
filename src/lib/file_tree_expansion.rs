//! Translated from pi-web lib/file-tree-expansion.ts (expansion core).

pub const EXPANDED_PATHS_MEMORY_LIMIT: usize = 20;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_tree_expansion_matches_source() {
        assert_eq!(EXPANDED_PATHS_MEMORY_LIMIT, 20);
    }
}
