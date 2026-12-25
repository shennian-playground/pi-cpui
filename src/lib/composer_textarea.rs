//! Translated from pi-web lib/composer-textarea.ts.
//!
//! The composer's textarea: replacing a range as typing would (undoable),
//! pasted links as Markdown, growing with its text, and keeping the caret in
//! view. The textarea editing primitives are DOM host work:
//!
//! TODO(untranslated): setTextareaRange / replaceTextareaRange — `setRangeText`,
//! `execCommand("insertText"/"delete"/"forwardDelete")`, selection APIs and the
//! synthetic `input` event are DOM host operations. The pure replacement and
//! caret decisions are translated here.
//! TODO(untranslated): autoGrowTextarea / scrollTextareaCaretIntoView — style,
//! `scrollHeight` and `scrollTop` are DOM host properties; their decisions are
//! in `auto_grow_textarea_decision` and `scroll_caret_into_view`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastedLink {
    pub label: String,
    pub href: String,
    pub occurrence: usize,
}

/// `replaceLinksWithMarkdown`. Returns `None` when nothing was replaced.
pub fn replace_links_with_markdown(text: &str, links: &[PastedLink]) -> Option<String> {
    let mut result = String::new();
    let mut search_from = 0usize;
    let mut replaced = false;

    for link in links {
        if link.label.is_empty() || link.href.is_empty() {
            continue;
        }
        let mut index: Option<usize> = None;
        let mut from = 0usize;
        for _ in 0..=link.occurrence {
            match text[from..].find(&link.label) {
                Some(at) => {
                    index = Some(from + at);
                    from += at + link.label.len();
                }
                None => {
                    index = None;
                    break;
                }
            }
        }
        let Some(index) = index else { continue };
        if index < search_from {
            continue;
        }
        let escaped_label = link
            .label
            .replace('\\', "\\\\")
            .replace('[', "\\[")
            .replace(']', "\\]");
        let escaped_href = link
            .href
            .replace('\\', "\\\\")
            .replace('(', "\\(")
            .replace(')', "\\)");
        result.push_str(&text[search_from..index]);
        result.push_str(&format!("[{escaped_label}]({escaped_href})"));
        search_from = index + link.label.len();
        replaced = true;
    }

    if replaced {
        result.push_str(&text[search_from..]);
        Some(result)
    } else {
        None
    }
}

/// `COMPOSER_MAX_HEIGHT` as CSS.
pub const COMPOSER_MAX_HEIGHT: &str =
    "max(200px, calc(var(--app-viewport-height, 100dvh) * 0.3))";
pub const COMPOSER_MIN_CAP: f64 = 200.0;

/// `composerHeightCap`: the resolved `max-height`, or 200 when unparsable.
pub fn composer_height_cap(parsed_max_height: Option<f64>) -> f64 {
    match parsed_max_height {
        Some(cap) if cap.is_finite() => cap,
        _ => COMPOSER_MIN_CAP,
    }
}

/// The style decisions `autoGrowTextarea` makes.
#[derive(Clone, Debug, PartialEq)]
pub struct AutoGrowDecision {
    pub height_px: f64,
    pub overflow_y: &'static str,
}

/// `autoGrowTextarea` over measured values: a non-empty value fits to the cap,
/// an empty one keeps the box's client height; a scrollbar appears only when
/// the text is still taller than the box.
pub fn auto_grow_textarea_decision(
    value: &str,
    scroll_height: f64,
    client_height: f64,
    cap: f64,
) -> AutoGrowDecision {
    let height_px = if value.is_empty() {
        client_height
    } else {
        scroll_height.min(cap)
    };
    let overflow_y = if !value.is_empty() && scroll_height > client_height {
        "auto"
    } else {
        "hidden"
    };
    AutoGrowDecision { height_px, overflow_y }
}

/// `scrollTextareaCaretIntoView`: only a caret at the very end scrolls.
pub fn scroll_caret_into_view(selection_end: usize, value_len: usize, scroll_height: f64) -> Option<f64> {
    if selection_end == value_len {
        Some(scroll_height)
    } else {
        None
    }
}

/// The pure text edit `setTextareaRange` performs: replace `[start, end)`.
pub fn replace_text_range(value: &str, start: usize, end: usize, text: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let start = start.min(chars.len());
    let end = end.min(chars.len()).max(start);
    let mut next: String = chars[..start].iter().collect();
    next.push_str(text);
    next.extend(chars[end..].iter());
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(label: &str, href: &str, occurrence: usize) -> PastedLink {
        PastedLink { label: label.into(), href: href.into(), occurrence }
    }

    #[test]
    fn replaces_the_named_occurrence_only() {
        let links = vec![link("pi", "https://x.dev", 1)];
        assert_eq!(
            replace_links_with_markdown("pi and pi ok", &links).as_deref(),
            Some("pi and [pi](https://x.dev) ok")
        );
    }

    #[test]
    fn escapes_labels_and_hrefs() {
        let links = vec![link("a[b]c", "https://x/(y)", 0)];
        assert_eq!(
            replace_links_with_markdown("a[b]c", &links).as_deref(),
            Some("[a\\[b\\]c](https://x/\\(y\\))")
        );
        let backslash = vec![link("a\\b", "x\\y", 0)];
        assert_eq!(
            replace_links_with_markdown("a\\b", &backslash).as_deref(),
            Some("[a\\\\b](x\\\\y)")
        );
    }

    #[test]
    fn missing_or_empty_links_leave_text_unchanged() {
        assert_eq!(replace_links_with_markdown("nothing", &[link("pi", "x", 0)]), None);
        assert_eq!(replace_links_with_markdown("x", &[link("", "x", 0)]), None);
        assert_eq!(replace_links_with_markdown("x", &[link("x", "", 0)]), None);
        assert_eq!(replace_links_with_markdown("x", &[]), None);
    }

    #[test]
    fn links_behind_the_search_cursor_are_skipped() {
        let links = vec![link("b", "u", 0), link("a", "v", 0)];
        assert_eq!(replace_links_with_markdown("ab", &links).as_deref(), Some("a[b](u)"));
    }

    #[test]
    fn height_cap_has_a_200px_floor() {
        assert_eq!(composer_height_cap(Some(216.0)), 216.0);
        assert_eq!(composer_height_cap(Some(100.0)), 100.0);
        assert_eq!(composer_height_cap(None), 200.0);
        assert_eq!(composer_height_cap(Some(f64::NAN)), 200.0);
        assert_eq!(composer_height_cap(Some(f64::INFINITY)), 200.0);
    }

    #[test]
    fn auto_grow_uses_value_not_scroll_height_for_empty_text() {
        assert_eq!(
            auto_grow_textarea_decision("", 120.0, 40.0, 200.0),
            AutoGrowDecision { height_px: 40.0, overflow_y: "hidden" }
        );
        assert_eq!(
            auto_grow_textarea_decision("x", 500.0, 40.0, 200.0),
            AutoGrowDecision { height_px: 200.0, overflow_y: "auto" }
        );
        assert_eq!(
            auto_grow_textarea_decision("x", 80.0, 40.0, 200.0),
            AutoGrowDecision { height_px: 80.0, overflow_y: "auto" }
        );
    }

    #[test]
    fn caret_scrolls_only_from_the_end() {
        assert_eq!(scroll_caret_into_view(3, 3, 500.0), Some(500.0));
        assert_eq!(scroll_caret_into_view(2, 3, 500.0), None);
    }

    #[test]
    fn range_replacement_clamps_indices() {
        assert_eq!(replace_text_range("abcd", 1, 3, "X"), "aXd");
        assert_eq!(replace_text_range("abcd", 4, 4, "!"), "abcd!");
        assert_eq!(replace_text_range("abcd", 10, 20, "!"), "abcd!");
        assert_eq!(replace_text_range("a😀b", 1, 2, "X"), "aXb");
    }
}

#[cfg(test)]
mod composer_textarea_depth_tests {
    use super::*;

    fn link(label: &str, href: &str, occurrence: usize) -> PastedLink {
        PastedLink { label: label.into(), href: href.into(), occurrence }
    }

    #[test]
    fn an_occurrence_past_the_text_leaves_the_link_out() {
        // `indexOf` returns -1 and the loop breaks; `-1 < searchFrom` skips.
        assert_eq!(
            replace_links_with_markdown("pi pi", &[link("pi", "u", 2)]),
            None
        );
        assert_eq!(
            replace_links_with_markdown("pi pi", &[link("pi", "u", 1)]).as_deref(),
            Some("pi [pi](u)")
        );
    }

    #[test]
    fn the_search_continues_after_each_replacement() {
        let links = vec![link("a", "u", 0), link("b", "v", 0), link("c", "w", 1)];
        assert_eq!(
            replace_links_with_markdown("a b c c", &links).as_deref(),
            Some("[a](u) [b](v) c [c](w)")
        );
    }

    #[test]
    fn the_href_escapes_parentheses_and_backslashes_only() {
        let links = vec![link("x", "a(b)c[d]\\e", 0)];
        assert_eq!(
            replace_links_with_markdown("x", &links).as_deref(),
            Some("[x](a\\(b\\)c[d]\\\\e)")
        );
    }

    #[test]
    fn an_empty_value_never_shows_a_scrollbar_even_when_the_placeholder_is_tall() {
        // `ta.value && ta.scrollHeight > ta.clientHeight`.
        assert_eq!(
            auto_grow_textarea_decision("", 500.0, 40.0, 200.0),
            AutoGrowDecision { height_px: 40.0, overflow_y: "hidden" }
        );
        // Equal heights are not "still taller".
        assert_eq!(
            auto_grow_textarea_decision("x", 40.0, 40.0, 200.0),
            AutoGrowDecision { height_px: 40.0, overflow_y: "hidden" }
        );
        // The cap applies before the scrollbar test.
        assert_eq!(
            auto_grow_textarea_decision("x", 300.0, 250.0, 200.0),
            AutoGrowDecision { height_px: 200.0, overflow_y: "auto" }
        );
    }

    #[test]
    fn a_taller_cap_does_not_shrink_the_measured_height() {
        assert_eq!(
            auto_grow_textarea_decision("line", 90.0, 40.0, 1000.0),
            AutoGrowDecision { height_px: 90.0, overflow_y: "auto" }
        );
        assert_eq!(composer_height_cap(Some(0.0)), 0.0);
        assert_eq!(composer_height_cap(Some(-1.0)), -1.0);
    }

    #[test]
    fn range_replacement_counts_characters_not_utf8_bytes() {
        assert_eq!(replace_text_range("aé😀z", 1, 3, "X"), "aXz");
        assert_eq!(replace_text_range("abc", 2, 1, "X"), "abXc");
        assert_eq!(replace_text_range("", 0, 0, "X"), "X");
    }
}
