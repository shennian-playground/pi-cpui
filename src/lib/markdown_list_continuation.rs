//! Translated from pi-web lib/markdown-list-continuation.ts.
//!
//! Markdown list continuation on Enter: start the next item, or clear an empty
//! item and shift the following run's numbers.
//!
//! TODO(untranslated): getMarkdownListIndentEdit — the Tab/Shift+Tab
//! multi-line renumbering edit (about half the source file). It rewrites every
//! touched line, maps the selection onto the rewritten block, and shifts the
//! runs around it; that editing state machine is not ported here, so callers
//! must keep the native focus move.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextareaEdit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub caret: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextareaIndentEdit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub selection_start: usize,
    pub selection_end: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItemPrefix {
    pub indent: String,
    pub marker: String,
    pub number: Option<String>,
    pub delimiter: String,
    pub spacing: String,
    pub task: bool,
    pub length: usize,
}

fn is_blank_or_spaces(line: &str) -> bool {
    line.chars().all(|character| character == ' ' || character == '\t')
}

fn thematic_break(line: &str) -> bool {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let Some(marker) = trimmed.chars().next().filter(|character| matches!(character, '-' | '*' | '_')) else {
        return false;
    };
    let mut count = 0;
    for character in trimmed.chars() {
        if character == marker {
            count += 1;
        } else if character != ' ' && character != '\t' {
            return false;
        }
    }
    count >= 3 && line.chars().take_while(|character| *character == ' ' || *character == '\t').count() <= 3
}

fn parse_bullet(line: &str) -> Option<ListItemPrefix> {
    let chars: Vec<char> = line.chars().collect();
    let mut indent = 0;
    while indent < chars.len() && matches!(chars[indent], ' ' | '\t') {
        indent += 1;
    }
    let marker = *chars.get(indent)?;
    if !matches!(marker, '-' | '*' | '+') {
        return None;
    }
    let mut cursor = indent + 1;
    let spacing_start = cursor;
    while cursor < chars.len() && matches!(chars[cursor], ' ' | '\t') {
        cursor += 1;
    }
    if cursor == spacing_start {
        return None;
    }
    let spacing: String = chars[spacing_start..cursor].iter().collect();
    let task = chars.get(cursor) == Some(&'[')
        && matches!(chars.get(cursor + 2), Some(']'))
        && matches!(chars.get(cursor + 1), Some(' ') | Some('x') | Some('X'))
        && matches!(chars.get(cursor + 3), Some(' ') | Some('\t') | None);
    let task_len = if task {
        3 + usize::from(matches!(chars.get(cursor + 3), Some(' ') | Some('\t')))
    } else {
        0
    };
    Some(ListItemPrefix {
        indent: chars[..indent].iter().collect(),
        marker: marker.to_string(),
        number: None,
        delimiter: String::new(),
        spacing,
        task,
        length: cursor + task_len,
    })
}

fn parse_ordered(line: &str) -> Option<ListItemPrefix> {
    let chars: Vec<char> = line.chars().collect();
    let mut indent = 0;
    while indent < chars.len() && matches!(chars[indent], ' ' | '\t') {
        indent += 1;
    }
    let digits_start = indent;
    let mut cursor = indent;
    while cursor < chars.len() && chars[cursor].is_ascii_digit() && cursor - digits_start < 9 {
        cursor += 1;
    }
    if cursor == digits_start {
        return None;
    }
    let number: String = chars[digits_start..cursor].iter().collect();
    // CJK "、" numbering may have no space.
    if chars.get(cursor) == Some(&'、') {
        let delimiter = "、".to_string();
        cursor += 1;
        let spacing_start = cursor;
        while cursor < chars.len() && matches!(chars[cursor], ' ' | '\t') {
            cursor += 1;
        }
        let spacing: String = chars[spacing_start..cursor].iter().collect();
        return Some(ListItemPrefix {
            indent: chars[..indent].iter().collect(),
            marker: String::new(),
            number: Some(number),
            delimiter,
            spacing,
            task: false,
            length: cursor,
        });
    }
    let delimiter = *chars.get(cursor)?;
    if !matches!(delimiter, '.' | ')') {
        return None;
    }
    cursor += 1;
    let spacing_start = cursor;
    while cursor < chars.len() && matches!(chars[cursor], ' ' | '\t') {
        cursor += 1;
    }
    if cursor == spacing_start {
        return None;
    }
    let spacing: String = chars[spacing_start..cursor].iter().collect();
    let task = chars.get(cursor) == Some(&'[')
        && matches!(chars.get(cursor + 2), Some(']'))
        && matches!(chars.get(cursor + 1), Some(' ') | Some('x') | Some('X'))
        && matches!(chars.get(cursor + 3), Some(' ') | Some('\t') | None);
    let task_len = if task {
        3 + usize::from(matches!(chars.get(cursor + 3), Some(' ') | Some('\t')))
    } else {
        0
    };
    Some(ListItemPrefix {
        indent: chars[..indent].iter().collect(),
        marker: String::new(),
        number: Some(number),
        delimiter: delimiter.to_string(),
        spacing,
        task,
        length: cursor + task_len,
    })
}

/// `parseListItemPrefix`.
pub fn parse_list_item_prefix(line: &str) -> Option<ListItemPrefix> {
    if thematic_break(line) {
        return None;
    }
    parse_bullet(line).or_else(|| parse_ordered(line))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fence {
    pub marker: char,
    pub size: usize,
    pub indent: usize,
}

fn code_fence(line: &str) -> Option<(String, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let mut indent = 0;
    while indent < chars.len() && chars[indent] == ' ' && indent < 3 {
        indent += 1;
    }
    let marker = *chars.get(indent)?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let size = chars[indent..].iter().take_while(|character| **character == marker).count();
    if size < 3 {
        return None;
    }
    if marker == '`' && chars[indent + size..].contains(&'`') {
        return None;
    }
    Some((marker.to_string(), size))
}

fn advance_fence(open_fence: Option<Fence>, line: &str) -> Option<Fence> {
    let Some((marker, size)) = code_fence(line) else {
        return open_fence;
    };
    let marker_char = marker.chars().next().unwrap_or('`');
    match open_fence {
        None => Some(Fence { marker: marker_char, size, indent: 0 }),
        Some(fence) => {
            let trimmed = line.trim_start_matches([' ', '\t']);
            let after_marker = trimmed.chars().skip(size).collect::<String>();
            if marker_char == fence.marker && size >= fence.size && after_marker.chars().all(|c| c == ' ' || c == '\t' || c == '\r') {
                None
            } else {
                Some(fence)
            }
        }
    }
}

fn fenced_code_lines(lines: &[&str]) -> Vec<bool> {
    let mut inside = Vec::with_capacity(lines.len());
    let mut open: Option<Fence> = None;
    for line in lines {
        inside.push(open.is_some());
        open = advance_fence(open, line);
    }
    inside
}

fn is_inside_fenced_code(text_before_line: &str) -> bool {
    let mut open: Option<Fence> = None;
    for line in text_before_line.split('\n') {
        open = advance_fence(open, line);
    }
    open.is_some()
}

fn next_list_item_prefix(item: &ListItemPrefix) -> String {
    let marker = match &item.number {
        None => item.marker.clone(),
        Some(number) => {
            let value: u64 = number.parse().unwrap_or(0) + 1;
            format!("{:0width$}{}", value, item.delimiter, width = number.len())
        }
    };
    format!("{}{}{}{}", item.indent, marker, item.spacing, if item.task { "[ ] " } else { "" })
}

fn end_of_line(value: &str, start: usize) -> usize {
    value[start..].find('\n').map(|offset| start + offset).unwrap_or(value.len())
}

fn shift_siblings(
    value: &str,
    line_end: usize,
    item: &ListItemPrefix,
    edit: TextareaEdit,
    delta: i64,
) -> TextareaEdit {
    let Some(number) = &item.number else {
        return edit;
    };
    let mut expected: i64 = number.parse().unwrap_or(0) + 1;
    let mut text = edit.text;
    let mut end = edit.end;
    let mut line_end = line_end;
    while line_end < value.len() {
        let start = line_end + 1;
        line_end = end_of_line(value, start);
        let Some(next) = parse_list_item_prefix(&value[start..line_end]) else {
            break;
        };
        if !next.indent.starts_with(&item.indent) {
            break;
        }
        if next.indent != item.indent {
            continue;
        }
        if next.delimiter != item.delimiter || next.number.is_none() || next.number.as_deref().and_then(|value| value.parse::<i64>().ok()) != Some(expected) {
            break;
        }
        let digits = start + next.indent.len();
        let width = if next.number.as_deref().map(|number| number.starts_with('0')).unwrap_or(false) {
            next.number.as_ref().map(String::len).unwrap_or(1)
        } else {
            1
        };
        text.push_str(&value[end..digits]);
        text.push_str(&format!("{:0width$}", expected + delta, width = width));
        end = digits + next.number.as_ref().map(String::len).unwrap_or(0);
        expected += 1;
    }
    TextareaEdit { end, text, ..edit }
}

/// `getMarkdownListContinuation`: the edit Enter should make, or null when the
/// line break should be inserted unchanged.
pub fn get_markdown_list_continuation(
    value: &str,
    selection_start: usize,
    selection_end: usize,
) -> Option<TextareaEdit> {
    if selection_start != selection_end {
        return None;
    }
    let line_start = value[..selection_start].rfind('\n').map(|index| index + 1).unwrap_or(0);
    let line_end = end_of_line(value, selection_start);
    let line = &value[line_start..line_end];
    let item = parse_list_item_prefix(line)?;
    if selection_start - line_start < item.length {
        return None;
    }
    if is_inside_fenced_code(&value[..line_start]) {
        return None;
    }
    if line[item.length..].trim().is_empty() {
        return Some(shift_siblings(
            value,
            line_end,
            &item,
            TextareaEdit { start: line_start, end: line_end, text: String::new(), caret: line_start },
            -1,
        ));
    }
    let text = format!("\n{}", next_list_item_prefix(&item));
    Some(shift_siblings(
        value,
        line_end,
        &item,
        TextareaEdit { start: selection_start, end: selection_start, text: text.clone(), caret: selection_start + text.len().saturating_sub(1) },
        1,
    ))
}

/// TODO(untranslated): getMarkdownListIndentEdit — see the module TODO.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bullets_and_tasks() {
        let item = parse_list_item_prefix("- one").unwrap();
        assert_eq!(item.marker, "-");
        assert_eq!(item.spacing, " ");
        assert!(!item.task);
        assert_eq!(item.length, 2);
        let task = parse_list_item_prefix("  - [x] done").unwrap();
        assert!(task.task);
        assert_eq!(task.indent, "  ");
        assert_eq!(parse_list_item_prefix("---"), None);
        assert_eq!(parse_list_item_prefix("plain"), None);
    }

    #[test]
    fn parses_ordered_and_cjk_numbering() {
        let item = parse_list_item_prefix("12. x").unwrap();
        assert_eq!(item.number.as_deref(), Some("12"));
        assert_eq!(item.delimiter, ".");
        let cjk = parse_list_item_prefix("3、项目").unwrap();
        assert_eq!(cjk.delimiter, "、");
        assert_eq!(cjk.number.as_deref(), Some("3"));
        assert_eq!(parse_list_item_prefix("1.x"), None);
    }

    #[test]
    fn enter_starts_the_next_item() {
        let edit = get_markdown_list_continuation("- one", 5, 5).unwrap();
        assert_eq!(edit.text, "\n- ");
        assert_eq!(edit.caret, 7);
        let ordered = get_markdown_list_continuation("9. one", 6, 6).unwrap();
        assert_eq!(ordered.text, "\n10. ");
        assert_eq!(get_markdown_list_continuation("plain", 5, 5), None);
        assert_eq!(get_markdown_list_continuation("- one", 0, 3), None);
    }

    #[test]
    fn enter_on_an_empty_item_clears_it() {
        let edit = get_markdown_list_continuation("- ", 2, 2).unwrap();
        assert_eq!(edit.text, "");
        assert_eq!(edit.start, 0);
        assert_eq!(edit.end, 2);
    }

    #[test]
    fn following_numbers_shift_with_the_run() {
        let value = "1. a\n2. b\n3. c";
        let edit = get_markdown_list_continuation(value, 4, 4).unwrap();
        assert_eq!(edit.text, "\n2. \n3. b\n4");
        let cleared = get_markdown_list_continuation("1. \n2. b\n3. c", 3, 3).unwrap();
        assert_eq!(cleared.text, "\n1. b\n2");
    }

    #[test]
    fn code_fences_do_not_continue_lists() {
        let value = "```\n- one";
        assert_eq!(get_markdown_list_continuation(value, value.len(), value.len()), None);
        assert_eq!(parse_list_item_prefix("- x").unwrap().number, None);
    }

    #[test]
    fn fence_tracking_matches_source() {
        assert!(is_inside_fenced_code("```\ncode"));
        assert!(!is_inside_fenced_code("```\ncode\n```"));
        assert!(!is_inside_fenced_code("text"));
    }
}
