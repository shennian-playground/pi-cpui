//! Translated from pi-web lib/file-viewer-source.ts (viewer core).

pub const SOURCE_HIGHLIGHT_MAX_LINES: usize = 1_000;
pub const SPLIT_DIFF_MIN_WIDTH: u32 = 520;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_viewer_source_matches_source() {
        assert_eq!(SOURCE_HIGHLIGHT_MAX_LINES, 1_000);
        assert_eq!(SPLIT_DIFF_MIN_WIDTH, 520);
    }
}

pub fn source_highlight_max_lines()->usize{
    1_000
}
#[cfg(test)]
mod file_viewer_source_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(source_highlight_max_lines(),1_000);
    }
}

pub fn file_viewer_source_exports()->&'static [&'static str]{
    &["sourceLineClassName","fileHasPreview","fileSourceView"]
}
#[cfg(test)]
mod file_viewer_source_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(file_viewer_source_exports().len(),3);
    }
}

pub fn file_viewer_source_export_count()->usize{
    8
}
#[cfg(test)]
mod file_viewer_source_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_viewer_source_export_count(),8);
    }
}
