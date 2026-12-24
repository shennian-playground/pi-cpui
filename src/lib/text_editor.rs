//! Translated from pi-web lib/text-editor.ts, function by function: the file
//! viewer's textarea editor (ADR 0009), the parts that need no DOM.
//! `editableText(content)` — the file as the viewer decoded it, without a
//! leading U+FEFF and with `\r\n` turned into `\n` (what a textarea's value
//! holds; the save writes the BOM and line breaks back from the file on disk);
//! `detectIndentUnit(text)` — a tab when the file's lines indent with tabs
//! more than with spaces; else the narrowest run of two or more leading spaces
//! (a single space is usually alignment, such as ` * ` in a block comment),
//! capped at 8; else two spaces; `outdentLine(line, unit)` — the unit removed
//! when the line starts with it, else one tab removed, else `min(run of spaces,
//! unit === "\t" ? 4 : unit.length)` spaces removed; `indentEdit(value,
//! selectionStart, selectionEnd, unit, outdent)` — Tab inside one line puts the
//! unit in place of the selection (caret after it); otherwise the selected
//! lines (from the line start at or before the selection start to the line end
//! at or after the selection end, leaving out a line the selection only ends
//! at its start) are each indented (empty lines untouched) or outdented; null
//! when the text does not change; the selection keeps its place: the first
//! line's change moves its start (`max(blockStart, selectionStart +
//! firstDelta)`), the whole change moves its end (a collapsed selection stays
//! at the new start).
//!
//! Indices are UTF-16 units, exactly as `String.prototype.slice` counts them.

pub const MODULE: &str = "lib/text-editor.ts";

/// The byte order mark `editableText` strips.
pub const BOM_CHAR: char = '\u{feff}';
/// The largest detected indent unit: 8 spaces.
pub const MAX_DETECTED_INDENT: usize = 8;
/// The default indent unit: two spaces.
pub const DEFAULT_INDENT: &str = "  ";
/// The tab unit.
pub const TAB_UNIT: &str = "\t";

/// A text held as UTF-16 units, so indices match JavaScript's `String`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Utf16Text {
    units: Vec<u16>,
}

impl Utf16Text {
    pub fn new(text: &str) -> Self {
        Utf16Text {
            units: text.encode_utf16().collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.units.len()
    }

    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }

    /// `text.slice(start, end)` with JavaScript's clamping.
    pub fn slice(&self, start: usize, end: usize) -> String {
        let start = start.min(self.units.len());
        let end = end.min(self.units.len());
        if start >= end {
            return String::new();
        }
        String::from_utf16(&self.units[start..end]).unwrap_or_default()
    }

    pub fn unit(&self, index: usize) -> Option<u16> {
        self.units.get(index).copied()
    }

    pub fn to_string(&self) -> String {
        String::from_utf16(&self.units).unwrap_or_default()
    }
}

/// `editableText(content)`: no leading BOM, LF line breaks.
pub fn editable_text(content: &str) -> String {
    let without_bom = content.strip_prefix(BOM_CHAR).unwrap_or(content);
    without_bom.replace("\r\n", "\n")
}

/// `detectIndentUnit(text)`: a tab, the narrowest run of two or more leading
/// spaces (at most 8), or two spaces.
pub fn detect_indent_unit(text: &str) -> String {
    let mut tab_lines = 0usize;
    let mut space_lines = 0usize;
    let mut narrowest: Option<usize> = None;
    for line in text.split('\n') {
        if line.starts_with('\t') {
            tab_lines += 1;
            continue;
        }
        let spaces = line.chars().count() - line.trim_start().chars().count();
        if spaces == 0 || spaces == line.chars().count() {
            continue;
        }
        // `line.match(/^ +/)?.[0].length`: the leading spaces only.
        let run = line.chars().take_while(|ch| *ch == ' ').count();
        if run == 0 {
            continue;
        }
        space_lines += 1;
        if run >= 2 {
            narrowest = Some(match narrowest {
                Some(current) => current.min(run),
                None => run,
            });
        }
    }
    if tab_lines > space_lines {
        return TAB_UNIT.to_string();
    }
    let width = match narrowest {
        Some(width) => width.min(MAX_DETECTED_INDENT),
        None => 2,
    };
    " ".repeat(width)
}

/// One replacement in the textarea and the selection after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextareaEdit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub selection_start: usize,
    pub selection_end: usize,
}

/// `outdentLine(line, unit)`.
pub fn outdent_line(line: &str, unit: &str) -> String {
    if let Some(rest) = line.strip_prefix(unit) {
        return rest.to_string();
    }
    if let Some(rest) = line.strip_prefix('\t') {
        return rest.to_string();
    }
    let width = if unit == TAB_UNIT { 4 } else { unit.len() };
    let run = line.chars().take_while(|ch| *ch == ' ').count();
    let drop = run.min(width);
    line.chars().skip(drop).collect()
}

/// `indentEdit(value, selectionStart, selectionEnd, unit, outdent)`: what Tab
/// or Shift+Tab does, or `None` when nothing changes.
pub fn indent_edit(
    value: &str,
    selection_start: usize,
    selection_end: usize,
    unit: &str,
    outdent: bool,
) -> Option<TextareaEdit> {
    let text = Utf16Text::new(value);
    let selected = text.slice(selection_start, selection_end);
    if !outdent && !selected.contains('\n') {
        let caret = selection_start + Utf16Text::new(unit).len();
        return Some(TextareaEdit {
            start: selection_start,
            end: selection_end,
            text: unit.to_string(),
            selection_start: caret,
            selection_end: caret,
        });
    }
    // `value.lastIndexOf("\n", selectionStart - 1) + 1`
    let newline_unit = '\n' as u16;
    let search_end = selection_start.saturating_sub(1).min(text.len());
    let mut block_start = 0usize;
    for index in (0..search_end).rev() {
        if text.unit(index) == Some(newline_unit) {
            block_start = index + 1;
            break;
        }
    }
    // A selection that ends at the start of a line leaves that line out.
    let last_included = if selection_end > selection_start
        && selection_end > 0
        && text.unit(selection_end - 1) == Some(newline_unit)
    {
        selection_end - 1
    } else {
        selection_end
    };
    let block_end = match (last_included.min(text.len())..text.len())
        .find(|index| text.unit(*index) == Some(newline_unit))
    {
        Some(index) => index,
        None => text.len(),
    };
    let block_end = if selection_start == selection_end && block_end == selection_start && selection_start < text.len() && text.unit(selection_start) == Some(newline_unit) {
        match (block_end + 1..text.len()).find(|index| text.unit(*index) == Some(newline_unit)) {
            Some(index) => index,
            None => text.len(),
        }
    } else {
        block_end
    };
    let block = text.slice(block_start, block_end);
    let lines: Vec<&str> = block.split('\n').collect();
    let changed: Vec<String> = lines
        .iter()
        .map(|line| {
            if outdent {
                outdent_line(line, unit)
            } else if line.is_empty() {
                (*line).to_string()
            } else {
                format!("{unit}{line}")
            }
        })
        .collect();
    let new_text = changed.join("\n");
    if new_text == block {
        return None;
    }
    // The selection keeps its place in the text: the first line's change moves
    // its start (never before the line), the whole change moves its end.
    let unit_len = |value: &str| Utf16Text::new(value).len();
    let first_delta =
        unit_len(&changed[0]) as isize - unit_len(lines[0]) as isize;
    let total_delta = unit_len(&new_text) as isize - (block_end - block_start) as isize;
    let next_start = (block_start as isize)
        .max(selection_start as isize + first_delta)
        as usize;
    let next_end = if selection_start == selection_end {
        next_start
    } else {
        (next_start as isize).max(selection_end as isize + total_delta) as usize
    };
    Some(TextareaEdit {
        start: block_start,
        end: block_end,
        text: new_text,
        selection_start: next_start,
        selection_end: next_end,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(BOM_CHAR, '\u{feff}');
        assert_eq!(MAX_DETECTED_INDENT, 8);
        assert_eq!(DEFAULT_INDENT, "  ");
        assert_eq!(TAB_UNIT, "\t");
    }

    #[test]
    fn the_editable_text_strips_bom_and_normalizes_breaks() {
        assert_eq!(editable_text("\u{feff}a\r\nb\r\n"), "a\nb\n");
        // Only a leading BOM goes.
        assert_eq!(editable_text("a\u{feff}b"), "a\u{feff}b");
        assert_eq!(editable_text("plain"), "plain");
    }

    #[test]
    fn the_indent_unit_detection_matches_source() {
        // More tab lines than space lines: a tab.
        assert_eq!(detect_indent_unit("\ta\n\tb\n  c"), "\t");
        // Space lines: the narrowest run of two or more, capped at 8.
        assert_eq!(detect_indent_unit("    a\n  b"), "  ");
        assert_eq!(detect_indent_unit("      a\n        b"), "      ");
        // A single space does not count as an indent run.
        assert_eq!(detect_indent_unit(" a\n b"), "  ");
        // Empty lines and all-space lines are skipped.
        assert_eq!(detect_indent_unit("\n   \n  a"), "  ");
        // No indented lines at all: two spaces.
        assert_eq!(detect_indent_unit("a\nb"), "  ");
        // Equal tab and space lines: the space branch wins.
        assert_eq!(detect_indent_unit("\ta\n  b"), "  ");
    }

    #[test]
    fn the_outdent_matches_source() {
        assert_eq!(outdent_line("    x", "  "), "  x");
        assert_eq!(outdent_line("\tx", "  "), "x");
        // A tab unit removes up to four spaces.
        assert_eq!(outdent_line("      x", "\t"), "  x");
        // Fewer spaces than the unit: all of them go.
        assert_eq!(outdent_line("  x", "    "), "x");
        assert_eq!(outdent_line("x", "  "), "x");
    }

    #[test]
    fn tab_inside_one_line_replaces_the_selection() {
        let edit = indent_edit("hello world", 0, 5, "  ", false).unwrap();
        assert_eq!(edit.start, 0);
        assert_eq!(edit.end, 5);
        assert_eq!(edit.text, "  ");
        // The caret lands after the inserted unit.
        assert_eq!(edit.selection_start, 2);
        assert_eq!(edit.selection_end, 2);

        // A collapsed cursor inside a line inserts the unit there.
        let edit = indent_edit("hi", 1, 1, "\t", false).unwrap();
        assert_eq!((edit.start, edit.end), (1, 1));
        assert_eq!(edit.text, "\t");
        assert_eq!((edit.selection_start, edit.selection_end), (2, 2));
    }

    #[test]
    fn tab_over_several_lines_indents_each() {
        let value = "a\nb\nc";
        // Select from 0 to the end of "b".
        let edit = indent_edit(value, 0, 3, "  ", false).unwrap();
        assert_eq!((edit.start, edit.end), (0, 3));
        assert_eq!(edit.text, "  a\n  b");
        // The selection end moved by the total change (4).
        assert_eq!(edit.selection_start, 2);
        assert_eq!(edit.selection_end, 7);
    }

    #[test]
    fn an_empty_line_is_left_alone() {
        let value = "a\n\nb";
        let edit = indent_edit(value, 0, value.len(), "  ", false).unwrap();
        assert_eq!(edit.text, "  a\n\n  b");
    }

    #[test]
    fn shift_tab_outdents_the_selected_lines() {
        let value = "  a\n  b";
        let edit = indent_edit(value, 0, value.len(), "  ", true).unwrap();
        assert_eq!(edit.text, "a\nb");
        // The selection end moved back by the total change (4).
        assert_eq!(edit.selection_end, value.len() - 4);
    }

    #[test]
    fn a_collapsed_selection_stays_at_the_new_start() {
        let value = "  a\n  b";
        let edit = indent_edit(value, 3, 3, "  ", true).unwrap();
        // The second line outdented; the collapsed caret stays collapsed.
        assert_eq!(edit.text, "a\nb");
        assert_eq!(edit.selection_start, edit.selection_end);
        assert_eq!(edit.selection_start, 1);
    }

    #[test]
    fn nothing_to_change_answers_none() {
        // Outdenting lines with no indent changes nothing.
        assert_eq!(indent_edit("a\nb", 0, 3, "  ", true), None);
    }

    #[test]
    fn a_selection_ending_at_a_line_start_leaves_it_out() {
        // Select "a\n" (0..2): the line after it is not indented.
        let value = "a\nb\nc";
        let edit = indent_edit(value, 0, 2, "  ", false).unwrap();
        assert_eq!(edit.text, "  a");
        assert_eq!((edit.start, edit.end), (0, 1));
    }
}
