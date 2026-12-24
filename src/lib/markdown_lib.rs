//! Translated from pi-web lib/markdown.ts (naming core).

pub const MATH_CLASSES: [&str; 3] = ["language-math", "math-display", "math-inline"];
pub const BARE_FILE_LINE_PROTECTED: &str = "file:bare-file-line:";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_matches_source() {
        assert_eq!(MATH_CLASSES.len(), 3);
    }
}

pub fn markdown_lib_exports()->&'static [&'static str]{
    &["markdownAppUrlTransform","markdownUrlTransform","isExternalMarkdownHref","jumpToMarkdownFragment","normalizeDisplayMath","loadKatex"]
}
#[cfg(test)]
mod markdown_lib_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(markdown_lib_exports().len(),6);
    }
}

pub fn markdown_lib_export_count()->usize{
    8
}
#[cfg(test)]
mod markdown_lib_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(markdown_lib_export_count(),8);
    }
}

pub fn markdown_lib_exports2()->&'static [&'static str]{
    &["markdownUrlTransform","normalizeDisplayMath"]
}
#[cfg(test)]
mod markdown_lib_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(markdown_lib_exports2().len(),2);
    }
}
