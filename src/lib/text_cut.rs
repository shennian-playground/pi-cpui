//! Translated from pi-web lib/text-cut.ts, function by function:
//! `isHighSurrogate(code)` (`0xd800..=0xdbff`), `isLowSurrogate(code)`
//! (`0xdc00..=0xdfff`), `sliceText(text, start, end = text.length)` — a budget
//! of UTF-16 units (`String.length`) that never splits a surrogate pair (a cut
//! through an emoji would show its lone half as U+FFFD): `from = max(0, start)`,
//! `to = min(length, end)`; a `from` on a low surrogate whose predecessor is a
//! high surrogate moves one unit up; a `to` whose last unit is a high surrogate
//! followed by a low surrogate moves one unit down; `from < to` slices, else
//! `""` (a `start` below 0 counts from the text's start, not its end); and
//! `shortenText(text, max)` — the text when at most `max` units, else
//! `sliceText(text, 0, max - 1)` plus `…` (U+2026).
//!
//! The port works on UTF-16 code units exactly as the source does, so the
//! budgets and the pair guards are the same numbers.

pub const MODULE: &str = "lib/text-cut.ts";

/// The ellipsis `shortenText` appends: U+2026.
pub const ELLIPSIS: char = '\u{2026}';

/// `isHighSurrogate(code)`.
pub fn is_high_surrogate(code: u32) -> bool {
    (0xd800..=0xdbff).contains(&code)
}

/// `isLowSurrogate(code)`.
pub fn is_low_surrogate(code: u32) -> bool {
    (0xdc00..=0xdfff).contains(&code)
}

/// `text.slice(start, end)` in UTF-16 units, narrowed at an end that would
/// split a surrogate pair.
pub fn slice_text(text: &str, start: i64, end: Option<i64>) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let length = units.len() as i64;
    let end = end.unwrap_or(length);
    let mut from = start.max(0);
    let mut to = end.min(length);
    let code_at = |index: i64| -> u32 {
        if index < 0 || index >= length {
            0
        } else {
            units[index as usize] as u32
        }
    };
    if from > 0
        && from < length
        && is_low_surrogate(code_at(from))
        && is_high_surrogate(code_at(from - 1))
    {
        from += 1;
    }
    if to > 0
        && to < length
        && is_high_surrogate(code_at(to - 1))
        && is_low_surrogate(code_at(to))
    {
        to -= 1;
    }
    if from >= to {
        return String::new();
    }
    String::from_utf16(&units[from as usize..to as usize]).unwrap_or_default()
}

/// `text` at most `max` UTF-16 units long, its last an ellipsis when it was
/// cut.
pub fn shorten_text(text: &str, max: i64) -> String {
    let length = text.encode_utf16().count() as i64;
    if length <= max {
        text.to_string()
    } else {
        let mut shortened = slice_text(text, 0, Some(max - 1));
        shortened.push(ELLIPSIS);
        shortened
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plain_slice_matches_source() {
        assert_eq!(slice_text("hello", 0, None), "hello");
        assert_eq!(slice_text("hello", 1, Some(3)), "el");
        // A negative start counts from the text's start.
        assert_eq!(slice_text("hello", -5, Some(2)), "he");
        // An end past the length is the length.
        assert_eq!(slice_text("hello", 0, Some(99)), "hello");
        // An empty or reversed range is empty.
        assert_eq!(slice_text("hello", 3, Some(3)), "");
        assert_eq!(slice_text("hello", 4, Some(2)), "");
        assert_eq!(slice_text("hello", 9, None), "");
    }

    #[test]
    fn a_cut_never_splits_a_surrogate_pair() {
        // "😀" is two UTF-16 units: D83D DE00.
        let text = "a😀b";
        // Slice [1, 2) would be the lone high surrogate: it is dropped whole.
        assert_eq!(slice_text(text, 1, Some(2)), "");
        // Slice [2, 3) would be the lone low surrogate: it is dropped whole.
        assert_eq!(slice_text(text, 2, Some(3)), "");
        // The whole emoji comes through.
        assert_eq!(slice_text(text, 1, Some(3)), "😀");
        // A plain end after the emoji is fine.
        assert_eq!(slice_text(text, 1, Some(4)), "😀b");
    }

    #[test]
    fn the_surrogate_predicates_match_source() {
        assert!(is_high_surrogate(0xd800));
        assert!(is_high_surrogate(0xdbff));
        assert!(!is_high_surrogate(0xdc00));
        assert!(is_low_surrogate(0xdc00));
        assert!(is_low_surrogate(0xdfff));
        assert!(!is_low_surrogate(0xd800));
        assert!(!is_low_surrogate(0x0041));
    }

    #[test]
    fn shortening_respects_the_budget() {
        assert_eq!(shorten_text("hello", 10), "hello");
        assert_eq!(shorten_text("hello", 5), "hello");
        // Cut to 4 units: 3 characters plus the ellipsis.
        assert_eq!(shorten_text("hello", 4), "hel…");
        // A budget of 1 is just the ellipsis.
        assert_eq!(shorten_text("hello", 1), "…");
        // A budget that lands inside an emoji drops the half whole.
        let short = shorten_text("a😀bcdef", 3);
        assert_eq!(short, "a…");
    }
}
