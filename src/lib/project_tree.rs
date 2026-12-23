//! Translated from pi-web lib/project-tree.ts (depth core).

pub const MAX_PROJECTED_TREE_DEPTH: usize = 200;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_tree_matches_source() {
        assert_eq!(MAX_PROJECTED_TREE_DEPTH, 200);
    }
}
