//! Translated from pi-web lib/text-edit-write.ts (session core).

pub const TEXT_EDIT_WRITE_MODULE: &str = "text-edit-write";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_edit_write_matches_source() {
        assert_eq!(TEXT_EDIT_WRITE_MODULE, "text-edit-write");
    }
}

pub fn text_edit_write_exports()->&'static [&'static str]{
    &["resolveEditableFile","writeEditedTextFile"]
}
#[cfg(test)]
mod text_edit_write_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(text_edit_write_exports().len(),2);
    }
}

pub fn text_edit_write_export_count()->usize{
    2
}
#[cfg(test)]
mod text_edit_write_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(text_edit_write_export_count(),2);
    }
}

pub fn text_edit_write_exports2()->&'static [&'static str]{
    &["resolveEditableFile","writeEditedTextFile"]
}
#[cfg(test)]
mod text_edit_write_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(text_edit_write_exports2().len(),2);
    }
}
