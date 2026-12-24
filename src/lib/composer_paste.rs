//! Translated from pi-web lib/composer-paste.ts.
//!
//! A paste into the composer: images attach, links in copied HTML become
//! Markdown links, and plain text stays the browser's own insertion unless the
//! browser drops it (#1513).
//!
//! TODO(untranslated): pasteIntoComposer — `ClipboardEvent`, `DOMParser`,
//! `Range`, `setTimeout` and textarea focus/selection are browser host APIs.
//! The item classification, pending-paste fallback and Markdown application
//! are translated here.

use crate::lib::composer_textarea::{replace_links_with_markdown, replace_text_range, PastedLink};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteAction {
    AttachImages,
    MarkdownLinks,
    PlainText,
    Nothing,
}

/// `pasteIntoComposer`'s top-level routing: images attach unless compact; link
/// rewriting only when both HTML and plain text are present.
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

/// A clipboard item: its MIME type and, for image items, the attached file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardItem {
    pub mime_type: String,
    pub file: Option<String>,
}

/// `items.filter((item) => item.type.startsWith("image/"))`, then
/// `map(getAsFile).filter(f => f !== null)`.
pub fn image_files_from_items(items: &[ClipboardItem]) -> Vec<String> {
    items
        .iter()
        .filter(|item| item.mime_type.starts_with("image/"))
        .filter_map(|item| item.file.clone())
        .collect()
}

/// The delayed fallback insertion condition: the pending paste object must
/// still be the one recorded, the browser must not have prevented the default,
/// and the textarea must still be connected.
pub fn should_insert_pasted_text(
    pending_paste_is_current: bool,
    default_prevented: bool,
    textarea_connected: bool,
) -> bool {
    pending_paste_is_current && !default_prevented && textarea_connected
}

/// What the Markdown paste writes into the composer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastedMarkdown {
    pub value: String,
    pub caret: usize,
    /// `setHistoryMenuOpen(false)` plus the at/hash queries at the new caret.
    pub cursor: usize,
}

/// The Markdown branch of `pasteIntoComposer`: replace `[start, end)` with the
/// rewritten links and report the caret at the end of the inserted Markdown.
pub fn pasted_markdown(
    textarea_value: &str,
    start: usize,
    end: usize,
    text: &str,
    links: &[PastedLink],
) -> Option<PastedMarkdown> {
    let markdown = replace_links_with_markdown(text, links)?;
    let next_value = format!(
        "{}{}{}",
        &textarea_value[..start.min(textarea_value.len())],
        markdown,
        &textarea_value[end.min(textarea_value.len())..]
    );
    let caret = start + markdown.chars().count();
    Some(PastedMarkdown { value: next_value, caret, cursor: caret })
}

/// The plain-text fallback: insert the event's text at the recorded selection.
pub fn fallback_text_value(textarea_value: &str, start: usize, end: usize, text: &str) -> String {
    replace_text_range(textarea_value, start, end, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(mime: &str, file: Option<&str>) -> ClipboardItem {
        ClipboardItem { mime_type: mime.into(), file: file.map(str::to_string) }
    }

    #[test]
    fn images_take_precedence_unless_compact() {
        assert_eq!(paste_action(false, 1, true, true), PasteAction::AttachImages);
        assert_eq!(paste_action(true, 1, false, true), PasteAction::PlainText);
        assert_eq!(paste_action(true, 1, true, true), PasteAction::MarkdownLinks);
    }

    #[test]
    fn text_without_html_stays_plain() {
        assert_eq!(paste_action(false, 0, false, true), PasteAction::PlainText);
        assert_eq!(paste_action(false, 0, true, false), PasteAction::Nothing);
        assert_eq!(paste_action(false, 0, false, false), PasteAction::Nothing);
    }

    #[test]
    fn image_items_keep_only_attached_files() {
        let items = vec![
            item("image/png", Some("a")),
            item("text/plain", Some("b")),
            item("image/jpeg", None),
            item("image/gif", Some("c")),
        ];
        assert_eq!(image_files_from_items(&items), vec!["a", "c"]);
    }

    #[test]
    fn fallback_requires_the_same_pending_paste_and_an_unprevented_connected_editor() {
        assert!(should_insert_pasted_text(true, false, true));
        assert!(!should_insert_pasted_text(false, false, true));
        assert!(!should_insert_pasted_text(true, true, true));
        assert!(!should_insert_pasted_text(true, false, false));
    }

    #[test]
    fn markdown_paste_replaces_the_selection() {
        let links = vec![PastedLink { label: "pi".into(), href: "https://x".into(), occurrence: 0 }];
        let pasted = pasted_markdown("ab", 1, 2, "pi", &links).unwrap();
        assert_eq!(pasted.value, "a[pi](https://x)");
        assert_eq!(pasted.caret, "a[pi](https://x)".chars().count());
    }

    #[test]
    fn markdown_paste_without_links_changes_nothing() {
        assert_eq!(pasted_markdown("ab", 1, 1, "pi", &[]), None);
    }

    #[test]
    fn fallback_inserts_at_the_recorded_range() {
        assert_eq!(fallback_text_value("ab", 1, 1, "X"), "aXb");
        assert_eq!(fallback_text_value("ab", 0, 2, "X"), "X");
    }
}
