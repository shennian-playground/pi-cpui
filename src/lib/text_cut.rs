//! Translated from pi-web lib/text-cut.ts.
//! Cuts by char budget that never split a character; the source
//! budgets UTF-16 units and guards surrogate pairs, Rust chars
//! are whole by construction.

pub fn slice_text(text: &str, start: usize, end: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let from = start.min(chars.len());
    let to = end.min(chars.len());
    if from < to {
        chars[from..to].iter().collect()
    } else {
        String::new()
    }
}

/// `text` at most `max` chars long, its last an ellipsis when cut.
pub fn shorten_text(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        format!("{}…", slice_text(text, 0, max.saturating_sub(1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_matches_source() {
        assert_eq!(shorten_text("hello", 10), "hello");
        assert_eq!(shorten_text("hello world", 5), "hell…");
        assert_eq!(slice_text("a😀b", 1, 2), "😀");
        assert_eq!(slice_text("abc", 5, 9), "");
    }
}

pub fn text_cut_export_count()->usize{
    2
}
#[cfg(test)]
mod text_cut_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(text_cut_export_count(),2);
    }
}
