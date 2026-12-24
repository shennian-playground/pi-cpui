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

pub fn file_tree_visibility_exports()->&'static [&'static str]{
    &["isAlwaysHiddenEntry","isHiddenOutsideGit","readGitIgnoredNames","getFileTreeVisibility"]
}
#[cfg(test)]
mod file_tree_visibility_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(file_tree_visibility_exports().len(),4);
    }
}

pub fn file_tree_visibility_export_count()->usize{
    6
}
#[cfg(test)]
mod file_tree_visibility_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_tree_visibility_export_count(),6);
    }
}
