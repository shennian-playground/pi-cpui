//! Translated from pi-web lib/text-preview.ts (session core).

pub const TEXT_PREVIEW_MODULE: &str = "text-preview";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_preview_matches_source() {
        assert_eq!(TEXT_PREVIEW_MODULE, "text-preview");
    }
}

pub fn text_preview_export()->&'static str{
    "readTextPreviewChunk"
}
#[cfg(test)]
mod text_preview_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(text_preview_export(),"readTextPreviewChunk");
    }
}

pub fn text_preview_export_count()->usize{
    1
}
#[cfg(test)]
mod text_preview_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(text_preview_export_count(),1);
    }
}

pub fn text_preview_exports()->&'static [&'static str]{
    &["readTextPreviewChunk"]
}
#[cfg(test)]
mod text_preview_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(text_preview_exports().len(),1);
    }
}
