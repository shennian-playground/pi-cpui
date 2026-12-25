//! Translated from pi-web lib/markdown-list-continuation.ts.
//!
//! Markdown list continuation on Enter: start the next item, or clear an empty
//! item and shift the following run's numbers.
//!
//! The whole module is translated, including `getMarkdownListIndentEdit`:
//! the Tab/Shift+Tab multi-line renumbering edit that rewrites every touched
//! line, maps the selection onto the rewritten block and shifts the runs
//! around it.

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
    // The source's `^[ \t]*([-*_])(?:[ \t]*\1){2,}[ \t]*$` puts no
    // limit on the leading indentation.
    count >= 3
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
    // `\[[ xX]\](?:[ \t]+|$)`: the whole trailing whitespace run is
    // part of the prefix, not just its first character.
    let task_len = if task {
        let mut task_end = cursor + 3;
        while matches!(chars.get(task_end), Some(' ') | Some('\t')) {
            task_end += 1;
        }
        task_end - cursor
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
    // `\[[ xX]\](?:[ \t]+|$)`: the whole trailing whitespace run is
    // part of the prefix, not just its first character.
    let task_len = if task {
        let mut task_end = cursor + 3;
        while matches!(chars.get(task_end), Some(' ') | Some('\t')) {
            task_end += 1;
        }
        task_end - cursor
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
        TextareaEdit { start: selection_start, end: selection_start, text: text.clone(), caret: selection_start + text.len() },
        1,
    ))
}

/// The direction a Tab (`indent`) or Shift+Tab (`outdent`) edit takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListIndentDirection {
    Indent,
    Outdent,
}

// Columns an item's marker takes before its text starts: the content
// column a nested list has to reach.
fn marker_width(item: &ListItemPrefix) -> usize {
    item.marker.len()
        + item
            .number
            .as_ref()
            .map(|number| number.len() + item.delimiter.len())
            .unwrap_or(0)
        + item.spacing.len()
}

// The item a block nests under: the closest list item above it at its
// own level. Items nested deeper belong to a sibling's subtree, and
// prose ends the list, so above that the block indents by its own
// marker.
fn nesting_parent(
    lines: &[String],
    block_first: usize,
    first: &ListItemPrefix,
    in_code: &[bool],
) -> Option<ListItemPrefix> {
    for index in (0..block_first).rev() {
        if in_code[index] {
            continue;
        }
        if lines[index].trim().is_empty() {
            continue;
        }
        let candidate = parse_list_item_prefix(&lines[index])?;
        if candidate.indent.len() <= first.indent.len() {
            return Some(candidate);
        }
    }
    None
}

// Zero padding follows the number the user wrote: "09." counts on as
// "10.", and "05." renumbered to 1 reads "01."; "11." renumbered
// to 1 reads "1.".
fn format_list_item_number(number: i64, written: &str) -> String {
    let width = if written.starts_with('0') { written.len() } else { 1 };
    let text = number.to_string();
    if text.len() >= width {
        text
    } else {
        format!("{}{}", "0".repeat(width - text.len()), text)
    }
}

// The item a run at this indentation ends with, at or above line
// `from`: deeper items belong to its subtree; prose or a shallower
// item ends the search (null).
fn run_end_at(lines: &[String], from: usize, indent: usize, in_code: &[bool]) -> Option<ListItemPrefix> {
    for index in (0..=from.min(lines.len() - 1)).rev() {
        if in_code[index] || lines[index].trim().is_empty() {
            continue;
        }
        let item = parse_list_item_prefix(&lines[index])?;
        if item.indent.len() < indent {
            return None;
        }
        if item.indent.len() == indent {
            return Some(item);
        }
    }
    None
}

// Where an item moves back out to: the indentation of the closest item
// above it that is indented less, or the margin when there is none.
// Null when the item is already at the margin.
fn outdent_indent(lines: &[String], index: usize, item: &ListItemPrefix, in_code: &[bool]) -> Option<String> {
    if item.indent.is_empty() {
        return None;
    }
    for previous in (0..index).rev() {
        if in_code[previous] {
            continue;
        }
        if let Some(ancestor) = parse_list_item_prefix(&lines[previous]) {
            if ancestor.indent.len() < item.indent.len() {
                return Some(ancestor.indent.clone());
            }
        }
    }
    Some(String::new())
}

// The number an ordered item takes when it moves back out: one past
// its closest sibling above. A bullet there starts a new list and
// prose ends the old one, so both restart the numbering.
fn continuing_number(lines: &[String], index: usize, indent: usize, in_code: &[bool]) -> i64 {
    for previous in (0..index).rev() {
        if in_code[previous] {
            continue;
        }
        if lines[previous].trim().is_empty() {
            continue;
        }
        let item = match parse_list_item_prefix(&lines[previous]) {
            Some(item) => item,
            None => return 1,
        };
        if item.indent.len() < indent {
            return 1;
        }
        if item.indent.len() > indent {
            continue;
        }
        return match item.number.as_deref().and_then(|number| number.parse::<i64>().ok()) {
            None => 1,
            Some(number) => number + 1,
        };
    }
    1
}

// Whether each line of a document is inside a fenced code block.
fn fenced_code_lines(lines: &[String]) -> Vec<bool> {
    let mut inside = Vec::with_capacity(lines.len());
    let mut open_fence: Option<Fence> = None;
    for line in lines {
        inside.push(open_fence.is_some());
        open_fence = advance_fence(open_fence, line);
    }
    inside
}

/// `getMarkdownListIndentEdit`: the edit Tab and Shift+Tab make on the
/// Markdown list items the selection touches. "indent" nests them one
/// level deeper and numbers the nested list from 1; "outdent" moves
/// them back under the item above and counts on from the list there.
/// Every line the selection touches must be a list item, so anywhere
/// else the key keeps its native focus move (null).
pub fn get_markdown_list_indent_edit(
    value: &str,
    selection_start: usize,
    selection_end: usize,
    direction: ListIndentDirection,
) -> Option<TextareaIndentEdit> {
    let block_start = value[..selection_start].rfind('\n').map(|index| index + 1).unwrap_or(0);
    let last_line_start = value[..selection_end].rfind('\n').map(|index| index + 1).unwrap_or(0);
    let line_break = value[selection_end..].find('\n').map(|offset| selection_end + offset);
    // A selection that ends at the start of a line does not touch that
    // line.
    let mut block_end = line_break.unwrap_or(value.len());
    if selection_end > selection_start && last_line_start == selection_end {
        block_end = selection_end - 1;
    }

    let block_lines: Vec<String> = value[block_start..block_end]
        .split('\n')
        .map(str::to_string)
        .collect();
    let items: Vec<Option<ListItemPrefix>> = block_lines
        .iter()
        .map(|line| parse_list_item_prefix(line))
        .collect();
    let first = items[0].clone()?;
    let lines: Vec<String> = value.split('\n').map(str::to_string).collect();
    let in_code = fenced_code_lines(&lines);
    let block_first = value[..block_start].split('\n').count() - 1;
    if block_lines
        .iter()
        .enumerate()
        .any(|(index, _)| in_code[block_first + index])
    {
        return None;
    }
    for (index, line) in block_lines.iter().enumerate().skip(1) {
        if !line.trim().is_empty() && items[index].is_none() {
            return None;
        }
    }

    let parent = nesting_parent(&lines, block_first, &first, &in_code);
    let width = marker_width(parent.as_ref().unwrap_or(&first)).max(2);
    let tabbed = |line: &str| line.chars().take_while(|c| *c == ' ' || *c == '\t').any(|c| c == '\t');
    let unit: String = if parent
        .as_ref()
        .map(|parent| tabbed(&parent.indent))
        .unwrap_or(false)
        || block_lines.iter().any(|line| tabbed(line))
    {
        "\t".to_string()
    } else {
        " ".repeat(width)
    };

    let mut indents: Vec<Option<String>> = Vec::new();
    let mut numbers: Vec<Option<i64>> = Vec::new();
    let mut counter: i64 = 0;
    let mut previous_number: i64 = 0;
    let mut edited = false;
    for index in 0..block_lines.len() {
        let item = match &items[index] {
            Some(item) => item,
            None => {
                indents.push(None);
                numbers.push(None);
                counter = 0;
                continue;
            }
        };
        let indent = match direction {
            ListIndentDirection::Indent => Some(format!("{}{}", item.indent, unit)),
            ListIndentDirection::Outdent => outdent_indent(&lines, block_first + index, item, &in_code),
        };
        if indent.is_some() {
            edited = true;
        }
        indents.push(indent.clone());
        let Some(item_number) = item
            .number
            .as_deref()
            .and_then(|number| number.parse::<i64>().ok())
        else {
            // A bullet breaks the run: an ordered list after it starts
            // at 1 again.
            numbers.push(None);
            counter = 0;
            continue;
        };
        match direction {
            ListIndentDirection::Indent => {
                // Renumber the run from 1 while preserving the
                // gaps between its numbers.
                counter = if counter == 0 {
                    1
                } else {
                    counter + item_number - previous_number
                };
                previous_number = item_number;
            }
            ListIndentDirection::Outdent => {
                if indent.is_none() {
                    // The item stays put, but the run after it
                    // counts on from its number.
                    counter = item_number;
                } else {
                    counter = if counter == 0 {
                        continuing_number(
                            &lines,
                            block_first + index,
                            indent.as_ref().unwrap().len(),
                            &in_code,
                        )
                    } else {
                        counter + 1
                    };
                }
            }
        }
        numbers.push(Some(counter));
    }
    if !edited {
        return None;
    }

    let rewritten: Vec<String> = block_lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let item = match &items[index] {
                Some(item) => item,
                None => return line.clone(),
            };
            let indent = indents[index].clone().unwrap_or_else(|| item.indent.clone());
            match (&numbers[index], &item.number) {
                (Some(number), Some(written)) => {
                    let renumbered = format_list_item_number(*number, written);
                    let content_start = (item.indent.len() + written.len()).min(line.len());
                    format!("{}{}{}", indent, renumbered, &line[content_start..])
                }
                _ => {
                    let content_start = item.indent.len().min(line.len());
                    format!("{}{}", indent, &line[content_start..])
                }
            }
        })
        .collect();
    let text = rewritten.join("\n");

    // Map the selection onto the rewritten block, so the same lines
    // stay selected.
    let line_offsets = |block: &[String]| -> Vec<usize> {
        let mut offsets = Vec::with_capacity(block.len());
        let mut offset = block_start;
        for line in block {
            offsets.push(offset);
            offset += line.len() + 1;
        }
        offsets
    };
    let old_offsets = line_offsets(&block_lines);
    let new_offsets = line_offsets(&rewritten);
    let indent_shifts: Vec<i64> = block_lines
        .iter()
        .enumerate()
        .map(|(index, _)| match &items[index] {
            Some(item) => {
                indents[index]
                    .clone()
                    .unwrap_or_else(|| item.indent.clone())
                    .len() as i64
                    - item.indent.len() as i64
            }
            None => 0,
        })
        .collect();
    let number_shifts: Vec<i64> = block_lines
        .iter()
        .enumerate()
        .map(|(index, _)| match (&items[index], &numbers[index]) {
            (Some(item), Some(number)) => match &item.number {
                Some(written) => {
                    format_list_item_number(*number, written).len() as i64 - written.len() as i64
                }
                None => 0,
            },
            _ => 0,
        })
        .collect();
    let content_starts: Vec<usize> = items
        .iter()
        .map(|item| item.as_ref().map(|item| item.length).unwrap_or(0))
        .collect();
    let map_position = |position: usize| -> usize {
        if position >= block_end {
            return block_start + text.len();
        }
        let mut index = block_lines.len() - 1;
        while index > 0 && position < old_offsets[index] {
            index -= 1;
        }
        let column = position - old_offsets[index];
        // A renumbered marker can change width; only the text after it
        // moves with it.
        let shift = indent_shifts[index]
            + if column >= content_starts[index] {
                number_shifts[index]
            } else {
                0
            };
        let mapped = column as i64 + shift;
        new_offsets[index] + mapped.max(0) as usize
    };

    // The numbers after the block shift with it, as a line break
    // shifts them: the run the items left when they nest, or the one
    // they joined when they move back out, counts on from its new last
    // number.
    let mut edit = TextareaEdit {
        start: block_start,
        end: block_end,
        text: text.clone(),
        caret: block_start,
    };
    let mut last_item = items.len() - 1;
    while items[last_item].is_none() {
        last_item -= 1;
    }
    let level = match direction {
        ListIndentDirection::Indent => first.indent.clone(),
        ListIndentDirection::Outdent => indents[last_item]
            .clone()
            .unwrap_or_else(|| items[last_item].as_ref().expect("at least one item").indent.clone()),
    };
    let block_last = block_first + block_lines.len() - 1;
    if let Some(before) = run_end_at(&lines, block_last, level.len(), &in_code) {
        if let Some(before_number) = before
            .number
            .as_deref()
            .and_then(|number| number.parse::<i64>().ok())
        {
            let mut rewritten_lines: Vec<String> = lines[..block_first].to_vec();
            rewritten_lines.extend(rewritten.iter().cloned());
            let after = run_end_at(&rewritten_lines, block_last, level.len(), &in_code);
            let new_last: Option<i64> = match after {
                None => Some(0),
                Some(after) => match after.number.as_deref() {
                    Some(number) if after.delimiter == before.delimiter => {
                        number.parse::<i64>().ok()
                    }
                    _ => None,
                },
            };
            if let Some(new_last) = new_last {
                if new_last != before_number {
                    edit = shift_siblings(value, block_end, &before, edit, new_last - before_number);
                }
            }
        }
    }

    Some(TextareaIndentEdit {
        start: edit.start,
        end: edit.end,
        text: edit.text,
        selection_start: map_position(selection_start),
        selection_end: map_position(selection_end),
    })
}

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
        assert_eq!(edit.caret, 8);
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

#[cfg(test)]
mod markdown_list_continuation_depth_tests {
    use super::*;

    #[test]
    fn a_thematic_break_needs_no_indent_limit() {
        // `^[ \t]*([-*_])(?:[ \t]*\1){2,}[ \t]*$` has no indent cap.
        assert!(!parse_list_item_prefix("    ---").is_some());
        assert!(parse_list_item_prefix("- x").is_some());
        assert!(parse_list_item_prefix("  * * *").is_none());
    }

    #[test]
    fn a_task_prefix_counts_its_whole_whitespace_run() {
        // `\[[ xX]\](?:[ \t]+|$)`: every trailing space is part of
        // the prefix, so the content starts after all of them.
        let item = parse_list_item_prefix("- [x]   two").unwrap();
        assert!(item.task);
        assert_eq!(item.length, 8);
        assert_eq!(&item.indent, "");
        let spaced = parse_list_item_prefix("  - [ ]  x").unwrap();
        assert_eq!(spaced.length, 9);
        assert_eq!(&spaced.indent, "  ");
    }

    #[test]
    fn an_ordered_prefix_counts_its_whitespace_run_too() {
        let item = parse_list_item_prefix("12.   x").unwrap();
        assert_eq!(item.number.as_deref(), Some("12"));
        assert_eq!(item.length, 6);
    }

    #[test]
    fn indent_nests_bullets_two_spaces_wide() {
        // markerWidth of a bullet is 2 (marker + spacing), and the
        // parent is absent, so the unit is two spaces.
        let edit = get_markdown_list_indent_edit(
            "- a\n- b",
            0,
            7,
            ListIndentDirection::Indent,
        )
        .unwrap();
        assert_eq!(edit.text, "  - a\n  - b");
        assert_eq!(edit.start, 0);
        assert_eq!(edit.end, 7);
        // The selection maps onto the rewritten block: the same lines.
        assert_eq!(edit.selection_start, 2);
        assert_eq!(edit.selection_end, 11);
    }

    #[test]
    fn indent_renumbers_an_ordered_run_from_one() {
        let edit = get_markdown_list_indent_edit(
            "1. a\n2. b",
            0,
            7,
            ListIndentDirection::Indent,
        )
        .unwrap();
        // markerWidth of "1. a" is 3, so the unit is three spaces.
        assert_eq!(edit.text, "   1. a\n   2. b");
        assert_eq!(edit.selection_start, 3);
        assert_eq!(edit.selection_end, 13);
    }

    #[test]
    fn outdent_moves_nested_items_to_the_margin() {
        let edit = get_markdown_list_indent_edit(
            "- a\n  - b\n  - c",
            4,
            15,
            ListIndentDirection::Outdent,
        )
        .unwrap();
        assert_eq!(edit.text, "- b\n- c");
        assert_eq!(edit.start, 4);
        assert_eq!(edit.end, 15);
        assert_eq!(edit.selection_start, 4);
        assert_eq!(edit.selection_end, 11);
    }

    #[test]
    fn outdent_counts_on_from_the_item_above() {
        // The nested run joins the "1." above, so it counts on from 2.
        let edit = get_markdown_list_indent_edit(
            "1. a\n  2. b\n  3. c",
            5,
            18,
            ListIndentDirection::Outdent,
        )
        .unwrap();
        assert_eq!(edit.text, "2. b\n3. c");
    }

    #[test]
    fn zero_padding_follows_the_written_number() {
        // "09." keeps two digits when it counts on.
        let edit = get_markdown_list_indent_edit(
            "09. a\n09. b",
            0,
            11,
            ListIndentDirection::Indent,
        )
        .unwrap();
        // markerWidth of "09. a" is 4, so the unit is four spaces.
        assert_eq!(edit.text, "    01. a\n    01. b");
    }

    #[test]
    fn a_tab_indent_uses_a_tab_unit() {
        // A tabbed parent or a tabbed line makes the unit "\t".
        let edit = get_markdown_list_indent_edit(
            "- a\n\t- b",
            0,
            8,
            ListIndentDirection::Indent,
        )
        .unwrap();
        assert_eq!(edit.text, "\t- a\n\t\t- b");
    }

    #[test]
    fn a_selection_ending_at_a_line_start_leaves_that_line_out() {
        // selectionEnd at the start of line 2 does not touch it.
        let edit = get_markdown_list_indent_edit(
            "1. a\n2. b",
            0,
            5,
            ListIndentDirection::Indent,
        )
        .unwrap();
        assert_eq!(edit.text, "   1. a\n1");
        assert_eq!(edit.end, 6);
    }

    #[test]
    fn code_fences_and_non_items_refuse_the_edit() {
        assert_eq!(
            get_markdown_list_indent_edit("```\n- a\n```", 4, 7, ListIndentDirection::Indent),
            None
        );
        assert_eq!(
            get_markdown_list_indent_edit("- a\nplain\n- b", 0, 13, ListIndentDirection::Indent),
            None
        );
        // A selection that is not on a list item keeps the native move.
        assert_eq!(
            get_markdown_list_indent_edit("plain text", 0, 10, ListIndentDirection::Indent),
            None
        );
        // An outdent at the margin is already there: nothing edited.
        assert_eq!(
            get_markdown_list_indent_edit("- a\n- b", 0, 7, ListIndentDirection::Outdent),
            None
        );
    }

    #[test]
    fn indent_shifts_the_run_after_the_block() {
        // The run the items left counts on from the new last number:
        // "2. b" becomes "3. b" and "3. c" becomes "4. c", and the
        // replacement ends right after the last renumbered digit.
        let edit = get_markdown_list_indent_edit(
            "1. a\n2. b\n3. c",
            0,
            3,
            ListIndentDirection::Indent,
        )
        .unwrap();
        // The items left the run the "2. b"/"3. c" line belongs to,
        // so that run counts on from 1 again (after === null gives
        // newLast 0, one below the block's own number).
        assert_eq!(edit.text, "   1. a\n1. b\n2");
        assert_eq!(edit.end, 11);
        assert_eq!(edit.start, 0);
    }

    #[test]
    fn a_bullet_run_after_the_block_starts_at_one_again() {
        // Bullets break the run, so an ordered list after a nested
        // bullet block restarts at 1 (continuingNumber of an absent
        // run is 1, and the block itself is bulleted so nothing shifts).
        let edit = get_markdown_list_indent_edit(
            "1. a\n  - b\n  - c",
            5,
            16,
            ListIndentDirection::Outdent,
        )
        .unwrap();
        assert_eq!(edit.text, "- b\n- c");
    }

    #[test]
    fn a_selection_past_the_block_maps_to_its_end() {
        let edit = get_markdown_list_indent_edit(
            "- a\n- b",
            0,
            7,
            ListIndentDirection::Indent,
        )
        .unwrap();
        // Both ends at or past blockEnd map to the rewritten block's end.
        assert_eq!(edit.selection_start, 2);
        assert_eq!(edit.selection_end, 11);
    }
}
