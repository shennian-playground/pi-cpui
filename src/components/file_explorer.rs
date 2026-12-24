//! Translated from pi-web components/FileExplorer.tsx (numeric layout).

pub const FILE_EXPLORER_DEPTH_INDENT: f32 = 14.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_explorer_matches_source() {
        assert_eq!(FILE_EXPLORER_DEPTH_INDENT, 14.0);
    }
}

pub fn file_explorer_hidden_reason_excludes_always(reason:&str)->bool{
    reason!="always"
}
#[cfg(test)]
mod file_explorer_extra_tests {
    use super::*;
    #[test]
    fn hidden_rules_match_source() {
        assert!(!file_explorer_hidden_reason_excludes_always("always"));
        assert!(file_explorer_hidden_reason_excludes_always("ignored"));
    }
}
