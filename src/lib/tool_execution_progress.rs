//! Translated from pi-web lib/tool-execution-progress.ts:
//! `MAX_PROGRESS_LENGTH = 500` and `getToolExecutionProgress(partialResult)` —
//! not a record → null; `content` not an array → null; the text blocks
//! (`isRecord(block) && block.type === "text" && typeof block.text ===
//! "string"`) are joined with `"\n"`; the lines are split on `/\r?\n/` and the
//! loop from the last line up sets `latest = lines[index].trim()` and stops at
//! the first non-empty one; an empty `latest` → null; else the line's runs of
//! whitespace collapse to one space (`/\s+/g` → `" "`), and the result is
//! itself when at most 500 characters, else `"..." + normalized.slice(-(500 -
//! 3))` — the last 497 characters.
//!
//! The port's model is a tiny `PartialResult` value (content blocks); the
//! regex rules are kept: `\r?\n` line splits, `\s` runs collapsed to a single
//! space, and the 497-character tail.

pub const MODULE: &str = "lib/tool-execution-progress.ts";

/// The longest progress line carried: 500.
pub const MAX_PROGRESS_LENGTH: usize = 500;
/// How many characters the ellipsis keeps: `MAX_PROGRESS_LENGTH - 3`.
pub const PROGRESS_TAIL_LENGTH: usize = MAX_PROGRESS_LENGTH - 3;
/// The leading ellipsis a shortened line gets.
pub const PROGRESS_ELLIPSIS: &str = "...";

/// A content block as the helper reads it: `type` plus an optional string
/// `text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgressBlock {
    Text(String),
    Other,
}

/// `isRecord` + `Array.isArray(content)`: a content list, or `None` when the
/// partial result is not a record or has no array content.
pub fn extract_text_blocks(partial_result: Option<&[ProgressBlock]>) -> Option<Vec<&str>> {
    let blocks = partial_result?;
    Some(
        blocks
            .iter()
            .filter_map(|block| match block {
                ProgressBlock::Text(text) => Some(text.as_str()),
                ProgressBlock::Other => None,
            })
            .collect(),
    )
}

/// The last non-empty line of `text`, split on `/\r?\n/` and trimmed; `None`
/// when every line is blank.
pub fn latest_non_empty_line(text: &str) -> Option<String> {
    for line in split_lines(text).iter().rev() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    None
}

/// JavaScript's `text.split(/\r?\n/)`: a `\n` with an optional preceding `\r`.
fn split_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' && chars.peek() == Some(&'\n') {
            continue;
        }
        if ch == '\n' {
            lines.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    lines.push(current);
    lines
}

/// `latest.replace(/\s+/g, " ")`: every run of whitespace becomes one space.
pub fn collapse_whitespace(text: &str) -> String {
    let mut out = String::new();
    let mut in_whitespace = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !in_whitespace {
                out.push(' ');
                in_whitespace = true;
            }
        } else {
            out.push(ch);
            in_whitespace = false;
        }
    }
    out
}

/// `getToolExecutionProgress(partialResult)`: the last non-empty text line,
/// whitespace collapsed, shortened to 500 characters with a leading `...`
/// keeping the last 497.
pub fn get_tool_execution_progress(partial_result: Option<&[ProgressBlock]>) -> Option<String> {
    let texts = extract_text_blocks(partial_result)?;
    let joined = texts.join("\n");
    let latest = latest_non_empty_line(&joined)?;
    let normalized = collapse_whitespace(&latest);
    // The source measures with `String.length` (UTF-16 units); the port counts
    // `char`s, which differs only for astral characters.
    let length = normalized.chars().count();
    if length <= MAX_PROGRESS_LENGTH {
        Some(normalized)
    } else {
        let tail: String = normalized
            .chars()
            .skip(length - PROGRESS_TAIL_LENGTH)
            .collect();
        Some(format!("{PROGRESS_ELLIPSIS}{tail}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(MAX_PROGRESS_LENGTH, 500);
        assert_eq!(PROGRESS_TAIL_LENGTH, 497);
        assert_eq!(PROGRESS_ELLIPSIS, "...");
    }

    #[test]
    fn a_non_record_or_missing_content_answers_none() {
        assert_eq!(get_tool_execution_progress(None), None);
        // Content blocks of another type are skipped.
        let blocks = [ProgressBlock::Other];
        assert_eq!(get_tool_execution_progress(Some(&blocks)), None);
    }

    #[test]
    fn the_last_non_empty_line_wins() {
        let blocks = [
            ProgressBlock::Text("first line\nsecond line\n\n  \n".to_string()),
            ProgressBlock::Text("third".to_string()),
        ];
        // Joined with a newline: the last line is "third".
        assert_eq!(
            get_tool_execution_progress(Some(&blocks)).as_deref(),
            Some("third")
        );
        // A single block: the last non-empty line inside it.
        let blocks = [ProgressBlock::Text("one\n  two  \n\n".to_string())];
        assert_eq!(
            get_tool_execution_progress(Some(&blocks)).as_deref(),
            Some("two")
        );
        // All blank: none.
        let blocks = [ProgressBlock::Text("  \n\t\n".to_string())];
        assert_eq!(get_tool_execution_progress(Some(&blocks)), None);
    }

    #[test]
    fn carriages_and_whitespace_runs_are_normalized() {
        assert_eq!(split_lines("a\r\nb\nc"), vec!["a", "b", "c"]);
        assert_eq!(split_lines("a\rb"), vec!["a\rb"]);
        assert_eq!(collapse_whitespace("a \t  b\nc"), "a b c");
        let blocks = [ProgressBlock::Text("running   step\t one".to_string())];
        assert_eq!(
            get_tool_execution_progress(Some(&blocks)).as_deref(),
            Some("running step one")
        );
    }

    #[test]
    fn a_long_line_keeps_the_last_497_characters() {
        // Exactly 500 characters: unchanged.
        let exact = "x".repeat(500);
        let blocks = [ProgressBlock::Text(exact.clone())];
        assert_eq!(
            get_tool_execution_progress(Some(&blocks)).as_deref(),
            Some(exact.as_str())
        );
        // 501 characters: shortened to "..." plus the last 497.
        let long = format!("{}END", "y".repeat(498));
        let blocks = [ProgressBlock::Text(long)];
        let progress = get_tool_execution_progress(Some(&blocks)).unwrap();
        assert!(progress.starts_with("..."));
        assert_eq!(progress.chars().count(), 500);
        assert!(progress.ends_with("END"));
    }
}
