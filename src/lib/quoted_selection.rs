//! Translated from pi-web lib/quoted-selection.ts, function by function:
//! `buildQuotedSelection(text)` (trim the text, split it on `"\n"`, prefix
//! every line with `"> "` and join with `"\n"`, then append `"\n\n"` — "a
//! blank line to type after"), `quoteSeparator(before)` (nothing when
//! `before.trim()` is empty or `before` already ends with `"\n\n"`; a single
//! `"\n"` when it ends with one newline; otherwise `"\n\n"` — "so the quote
//! starts a paragraph of its own") and `isQuoteKey(event)` (the key must be
//! `"q"` or `"Q"`; any of `ctrlKey`, `metaKey`, `altKey` or `repeat` is
//! refused; and the target must not be inside
//! `input, textarea, select, [contenteditable]:not([contenteditable='false'])`
//! — the letter alone, never typed into a field, so it follows the keyboard
//! layout, as in DeepWiki #2073).
//!
//! TODO(untranslated): `event.target.closest(...)` and the DOM `EventTarget` —
//! DOM; the selector string, the key rule and the two separators are below.

pub const MODULE: &str = "lib/quoted-selection.ts";

/// The quote line's prefix.
pub const QUOTE_PREFIX: &str = "> ";
/// The two suffixes `buildQuotedSelection` appends.
pub const QUOTE_TRAILING_BLANK: &str = "\n\n";
/// The selector a typing target must match to keep the letter for itself.
pub const QUOTE_IGNORE_SELECTOR: &str =
    "input, textarea, select, [contenteditable]:not([contenteditable='false'])";
/// The two keys that quote.
pub const QUOTE_KEY_LOWER: &str = "q";
pub const QUOTE_KEY_UPPER: &str = "Q";

/// `buildQuotedSelection(text)`: every trimmed line prefixed with `"> "`,
/// joined with newlines, then a blank line.
pub fn build_quoted_selection(text: &str) -> String {
    let quote = text
        .trim()
        .split('\n')
        .map(|line| format!("{QUOTE_PREFIX}{line}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{quote}{QUOTE_TRAILING_BLANK}")
}

/// `quoteSeparator(before)`: how much newline the quote needs before it.
/// A blank or whitespace-only `before` needs none; one already ending in a
/// blank line needs none; one ending in a single newline needs one more; else
/// two.
pub fn quote_separator(before: &str) -> &'static str {
    let trimmed = before.trim_end_matches([' ', '\t']);
    let had_trailing_spaces = trimmed.len() != before.len();
    if trimmed.trim().is_empty() || trimmed.ends_with("\n\n") {
        return "";
    }
    if trimmed.ends_with('\n') {
        if had_trailing_spaces { "\n\n" } else { "\n" }
    } else {
        "\n\n"
    }
}

/// `isQuoteKey`: the plain letter `q`/`Q`, not a chord, not a repeat, and not
/// while a typing target has focus.
pub fn is_quote_key(
    key: &str,
    ctrl_key: bool,
    meta_key: bool,
    alt_key: bool,
    repeat: bool,
    target_is_typing: bool,
) -> bool {
    if key != QUOTE_KEY_LOWER && key != QUOTE_KEY_UPPER {
        return false;
    }
    if ctrl_key || meta_key || alt_key || repeat {
        return false;
    }
    !target_is_typing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(QUOTE_PREFIX, "> ");
        assert_eq!(QUOTE_TRAILING_BLANK, "\n\n");
        assert_eq!(QUOTE_KEY_LOWER, "q");
        assert_eq!(QUOTE_KEY_UPPER, "Q");
        assert_eq!(
            QUOTE_IGNORE_SELECTOR,
            "input, textarea, select, [contenteditable]:not([contenteditable='false'])"
        );
    }

    #[test]
    fn the_quote_block_matches_source() {
        assert_eq!(build_quoted_selection("hi"), "> hi\n\n");
        // Every line is quoted, and the text is trimmed first.
        assert_eq!(
            build_quoted_selection("  a\nb  "),
            "> a\n> b\n\n"
        );
        // A blank line inside stays a quoted empty line.
        assert_eq!(build_quoted_selection("a\n\nb"), "> a\n> \n> b\n\n");
        // Only whitespace: one empty quote line.
        assert_eq!(build_quoted_selection("   "), "> \n\n");
    }

    #[test]
    fn the_separator_matches_source() {
        assert_eq!(quote_separator(""), "");
        assert_eq!(quote_separator("   \n "), "");
        assert_eq!(quote_separator("text"), "\n\n");
        assert_eq!(quote_separator("text\n"), "\n");
        assert_eq!(quote_separator("text\n\n"), "");
        // Already blank-terminated: no separator even with trailing spaces.
        assert_eq!(quote_separator("text\n\n  "), "");
        // A single newline then a space is not blank-terminated.
        assert_eq!(quote_separator("text\n "), "\n\n");
    }

    #[test]
    fn the_quote_key_matches_source() {
        assert!(is_quote_key("q", false, false, false, false, false));
        assert!(is_quote_key("Q", false, false, false, false, false));
        // Another key.
        assert!(!is_quote_key("w", false, false, false, false, false));
        // Any modifier or a repeat is refused.
        assert!(!is_quote_key("q", true, false, false, false, false));
        assert!(!is_quote_key("q", false, true, false, false, false));
        assert!(!is_quote_key("q", false, false, true, false, false));
        assert!(!is_quote_key("q", false, false, false, true, false));
        // A typing target keeps the letter.
        assert!(!is_quote_key("q", false, false, false, false, true));
    }
}
