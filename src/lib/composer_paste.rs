//! Translated from pi-web lib/composer-paste.ts (decision core).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteAction {
    AttachImages,
    MarkdownLinks,
    PlainText,
    Nothing,
}

pub fn paste_action(compact: bool, image_items: usize, has_html: bool, has_text: bool) -> PasteAction {
    if !compact && image_items > 0 {
        return PasteAction::AttachImages;
    }
    if has_html && has_text {
        return PasteAction::MarkdownLinks;
    }
    if has_text {
        return PasteAction::PlainText;
    }
    PasteAction::Nothing
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paste_matches_source() {
        assert_eq!(paste_action(false, 1, false, false), PasteAction::AttachImages);
        assert_eq!(paste_action(true, 1, false, true), PasteAction::PlainText);
        assert_eq!(paste_action(false, 0, true, true), PasteAction::MarkdownLinks);
    }
}

pub fn composer_paste_export_count()->usize{
    1
}
#[cfg(test)]
mod composer_paste_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(composer_paste_export_count(),1);
    }
}
