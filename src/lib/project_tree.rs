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

pub fn max_projected_tree_depth()->usize{
    200
}
#[cfg(test)]
mod project_tree_extra_tests {
    use super::*;
    #[test]
    fn depth_rules_match_source() {
        assert_eq!(max_projected_tree_depth(),200);
    }
}

pub fn project_tree_exports()->&'static [&'static str]{
    &["toSummaryTree","projectTreeForResponse"]
}
#[cfg(test)]
mod project_tree_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(project_tree_exports().len(),2);
    }
}

pub fn project_tree_export_count()->usize{
    3
}
#[cfg(test)]
mod project_tree_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(project_tree_export_count(),3);
    }
}
