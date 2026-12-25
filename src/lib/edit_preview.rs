//! Translated from pi-web lib/edit-preview.ts.
//!
//! A diff preview of an `edit` call built from its arguments alone, for the
//! card while the call waits for its result. Each edit is a hunk of its own
//! without line numbers: its oldText's lines removed, its newText's added.
//! Shared leading/trailing lines are context, at most
//! EDIT_PREVIEW_CONTEXT_LINES next to the change; the rest is a gap row.
//!
//! The row/cell shapes mirror lib/patch.ts (SplitDiff*), which this module
//! consumes.
//!
//! The whole module is translated, including `editPreviewEdits`'
//! JSON-string `edits` branch: the string is decoded with the
//! module's strict JSON parser (the `JSON.parse` pi's
//! `prepareEditArguments` runs), and an undecodable or
//! non-pair-shaped value is refused exactly as pi's validation
//! refuses it, unless the legacy `oldText`/`newText` fields
//! stand in.

use crate::lib::codemode_settings::SettingsValue;
use crate::lib::text_cut::slice_text;

pub const EDIT_PREVIEW_CONTEXT_LINES: usize = 4;
/// Line rows the preview draws at most; a gap row stands for the rest.
pub const EDIT_PREVIEW_MAX_ROWS: usize = 1000;
/// Units of one line shown; a longer line ends in an ellipsis.
pub const EDIT_PREVIEW_MAX_LINE_CHARS: usize = 4000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditPair {
    pub old_text: String,
    pub new_text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditsInput {
    Single(EditPair),
    List(Vec<EditPair>),
    /// A JSON string of one edit or an array, decoded like
    /// the source's `JSON.parse`.
    JsonString(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct EditPreviewInput {
    pub edits: Option<EditsInput>,
    pub old_text: Option<String>,
    pub new_text: Option<String>,
    pub path: Option<String>,
    pub file_path: Option<String>,
}

/// `isEditPair(value)`: an object with string `oldText` and
/// `newText`, and nothing else it needs.
fn is_edit_pair(value: &SettingsValue) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    object
        .get("oldText")
        .and_then(SettingsValue::as_str)
        .is_some()
        && object
            .get("newText")
            .and_then(SettingsValue::as_str)
            .is_some()
}

/// One decoded edit pair, when the value is one.
fn decoded_edit_pair(value: &SettingsValue) -> Option<EditPair> {
    let object = value.as_object()?;
    let old_text = object.get("oldText")?.as_str()?;
    let new_text = object.get("newText")?.as_str()?;
    Some(EditPair {
        old_text: old_text.to_string(),
        new_text: new_text.to_string(),
    })
}

/// `editPreviewEdits`: `edits` as a list, plus the legacy top-level
/// `oldText`/`newText`; null unless at least one valid pair exists.
pub fn edit_preview_edits(input: &EditPreviewInput) -> Option<Vec<EditPair>> {
    let mut list: Vec<EditPair> = match &input.edits {
        Some(EditsInput::Single(pair)) => vec![pair.clone()],
        Some(EditsInput::List(pairs)) => pairs.clone(),
        Some(EditsInput::JsonString(text)) => {
            // `JSON.parse(edits)`: a string that does not parse,
            // or parses to a shape that is not an edit or a list
            // of edits, is left as it was — pi's validation
            // refuses it, unless legacy fields stand in.
            let decoded = match crate::lib::global_settings_file::parse_json_value(text) {
                Ok(parsed) => {
                    if is_edit_pair(&parsed) {
                        vec![parsed]
                    } else if let SettingsValue::Array(items) = parsed {
                        items
                    } else {
                        Vec::new()
                    }
                }
                Err(_) => Vec::new(),
            };
            if decoded.iter().any(|item| !is_edit_pair(item)) {
                return None;
            }
            decoded.iter().filter_map(decoded_edit_pair).collect()
        }
        None => Vec::new(),
    };
    if let (Some(old_text), Some(new_text)) = (&input.old_text, &input.new_text) {
        list.push(EditPair { old_text: old_text.clone(), new_text: new_text.clone() });
    }
    if list.is_empty() {
        None
    } else {
        Some(list)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLines {
    pub lines: Vec<String>,
    /// Whether the last line ends in a line break; every other line does.
    pub last_ended: bool,
}

/// `textLines`: split on CRLF/CR/LF; a text ending in a break has no line
/// after it.
pub fn text_lines(text: &str) -> TextLines {
    if text.is_empty() {
        return TextLines { lines: Vec::new(), last_ended: false };
    }
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines: Vec<String> = normalized.split('\n').map(str::to_string).collect();
    let last_ended = lines.len() > 1 && lines.last().map(String::is_empty).unwrap_or(false);
    if last_ended {
        lines.pop();
    }
    TextLines { lines, last_ended }
}

/// `sameLine`: text and line-break presence must both match.
pub fn same_line(a: &TextLines, i: usize, b: &TextLines, j: usize) -> bool {
    if a.lines.get(i) != b.lines.get(j) {
        return false;
    }
    let a_ended = i + 1 < a.lines.len() || a.last_ended;
    let b_ended = j + 1 < b.lines.len() || b.last_ended;
    a_ended == b_ended
}

/// `clipLine`: at most EDIT_PREVIEW_MAX_LINE_CHARS units plus an ellipsis.
pub fn clip_line(text: &str) -> String {
    if text.chars().count() <= EDIT_PREVIEW_MAX_LINE_CHARS {
        return text.to_string();
    }
    format!("{}…", slice_text(text, 0, Some(EDIT_PREVIEW_MAX_LINE_CHARS as i64)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDiffCellType {
    Context,
    Removed,
    Added,
    Empty,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitDiffCell {
    pub line_no: Option<usize>,
    pub text: String,
    pub cell_type: SplitDiffCellType,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitDiffRow {
    Hunk { text: String },
    /// Unchanged lines a diff leaves out; count is None without line numbers.
    Gap { count: Option<usize> },
    Line { left: SplitDiffCell, right: SplitDiffCell },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitDiffFile {
    pub old_path: Option<String>,
    pub new_path: Option<String>,
    pub rows: Vec<SplitDiffRow>,
}

fn empty_cell() -> SplitDiffCell {
    SplitDiffCell { line_no: None, text: String::new(), cell_type: SplitDiffCellType::Empty }
}

/// `editPreviewPath`.
pub fn edit_preview_path(input: &EditPreviewInput) -> Option<String> {
    input.path.clone().or_else(|| input.file_path.clone())
}

/// `editPreviewFile`: the preview as one split-diff file, null when the input
/// holds no edits or no line rows.
pub fn edit_preview_file(input: &EditPreviewInput) -> Option<SplitDiffFile> {
    let edits = edit_preview_edits(input)?;
    let path = edit_preview_path(input);

    let mut rows: Vec<SplitDiffRow> = Vec::new();
    let mut line_rows = 0usize;
    let mut full = false;

    fn push_gap(rows: &mut Vec<SplitDiffRow>, count: Option<usize>) {
        if let Some(SplitDiffRow::Gap { count: last }) = rows.last_mut() {
            *last = match (*last, count) {
                (Some(previous), Some(count)) => Some(previous + count),
                _ => None,
            };
        } else {
            rows.push(SplitDiffRow::Gap { count });
        }
    }
    fn push_line(
        rows: &mut Vec<SplitDiffRow>,
        line_rows: &mut usize,
        full: &mut bool,
        left: SplitDiffCell,
        right: SplitDiffCell,
    ) -> bool {
        if *line_rows >= EDIT_PREVIEW_MAX_ROWS {
            if !*full {
                push_gap(rows, None);
            }
            *full = true;
            return false;
        }
        rows.push(SplitDiffRow::Line { left, right });
        *line_rows += 1;
        true
    }
    fn push_context(rows: &mut Vec<SplitDiffRow>, line_rows: &mut usize, full: &mut bool, text: &str) -> bool {
        let cell = SplitDiffCell { line_no: None, text: clip_line(text), cell_type: SplitDiffCellType::Context };
        push_line(rows, line_rows, full, cell.clone(), cell)
    }

    for (index, edit) in edits.iter().enumerate() {
        if full {
            break;
        }
        // Edits are separate places in the file, how far apart unknown.
        if index > 0 {
            push_gap(&mut rows, None);
        }
        let old_text = text_lines(&edit.old_text);
        let new_text = text_lines(&edit.new_text);
        let old_lines = &old_text.lines;
        let new_lines = &new_text.lines;
        let mut start = 0usize;
        while start < old_lines.len() && start < new_lines.len() && same_line(&old_text, start, &new_text, start) {
            start += 1;
        }
        let mut old_end = old_lines.len();
        let mut new_end = new_lines.len();
        while old_end > start && new_end > start && same_line(&old_text, old_end - 1, &new_text, new_end - 1) {
            old_end -= 1;
            new_end -= 1;
        }

        let leading_hidden = start.saturating_sub(EDIT_PREVIEW_CONTEXT_LINES);
        if leading_hidden > 0 {
            push_gap(&mut rows, Some(leading_hidden));
        }
        for i in leading_hidden..start {
            if !push_context(&mut rows, &mut line_rows, &mut full, &old_lines[i]) {
                break;
            }
        }

        let changed = (old_end - start).max(new_end - start);
        for i in 0..changed {
            let removed = if start + i < old_end { Some(&old_lines[start + i]) } else { None };
            let added = if start + i < new_end { Some(&new_lines[start + i]) } else { None };
            let left = match removed {
                Some(text) => SplitDiffCell { line_no: None, text: clip_line(text), cell_type: SplitDiffCellType::Removed },
                None => empty_cell(),
            };
            let right = match added {
                Some(text) => SplitDiffCell { line_no: None, text: clip_line(text), cell_type: SplitDiffCellType::Added },
                None => empty_cell(),
            };
            if !push_line(&mut rows, &mut line_rows, &mut full, left, right) {
                break;
            }
        }

        let trailing = old_lines.len() - old_end;
        let trailing_shown = trailing.min(EDIT_PREVIEW_CONTEXT_LINES);
        for i in 0..trailing_shown {
            if !push_context(&mut rows, &mut line_rows, &mut full, &old_lines[old_end + i]) {
                break;
            }
        }
        if !full && trailing > trailing_shown {
            push_gap(&mut rows, Some(trailing - trailing_shown));
        }
    }

    if !rows.iter().any(|row| matches!(row, SplitDiffRow::Line { .. })) {
        return None;
    }
    Some(SplitDiffFile { old_path: path.clone(), new_path: path, rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn pair(old_text: &str, new_text: &str) -> EditPair {
        EditPair { old_text: old_text.into(), new_text: new_text.into() }
    }

    fn input(pairs: Vec<EditPair>) -> EditPreviewInput {
        EditPreviewInput { edits: Some(EditsInput::List(pairs)), ..Default::default() }
    }

    fn line_rows(rows: &[SplitDiffRow]) -> Vec<(SplitDiffCellType, SplitDiffCellType)> {
        rows.iter()
            .filter_map(|row| match row {
                SplitDiffRow::Line { left, right } => Some((left.cell_type, right.cell_type)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn edit_sources_combine_list_and_legacy_fields() {
        let mut value = EditPreviewInput {
            edits: Some(EditsInput::Single(pair("a", "b"))),
            old_text: Some("c".into()),
            new_text: Some("d".into()),
            ..Default::default()
        };
        let edits = edit_preview_edits(&value).unwrap();
        assert_eq!(edits, vec![pair("a", "b"), pair("c", "d")]);
        value.old_text = None;
        assert_eq!(edit_preview_edits(&value).unwrap(), vec![pair("a", "b")]);
        assert_eq!(edit_preview_edits(&EditPreviewInput::default()), None);
    }

    #[test]
    fn a_json_string_edits_value_is_refused_without_legacy_fields() {
        let value = EditPreviewInput {
            edits: Some(EditsInput::JsonString("[]".into())),
            ..Default::default()
        };
        assert_eq!(edit_preview_edits(&value), None);
        let with_legacy = EditPreviewInput {
            edits: Some(EditsInput::JsonString("[]".into())),
            old_text: Some("a".into()),
            new_text: Some("b".into()),
            ..Default::default()
        };
        assert_eq!(edit_preview_edits(&with_legacy), Some(vec![pair("a", "b")]));
    }

    #[test]
    fn text_lines_treat_crlf_and_trailing_breaks() {
        assert_eq!(text_lines(""), TextLines { lines: vec![], last_ended: false });
        assert_eq!(text_lines("a"), TextLines { lines: vec!["a".into()], last_ended: false });
        assert_eq!(text_lines("a\n"), TextLines { lines: vec!["a".into()], last_ended: true });
        assert_eq!(text_lines("a\r\nb\rc"), TextLines { lines: vec!["a".into(), "b".into(), "c".into()], last_ended: false });
    }

    #[test]
    fn same_line_requires_the_same_break_state() {
        let with_break = text_lines("a\n");
        let without_break = text_lines("a");
        assert!(!same_line(&with_break, 0, &without_break, 0));
        let both = text_lines("a\nb");
        assert!(same_line(&both, 0, &both, 0));
        assert!(!same_line(&both, 0, &both, 1));
    }

    #[test]
    fn clip_line_keeps_short_text_and_ellipsizes_long_text() {
        assert_eq!(clip_line("short"), "short");
        let long = "x".repeat(EDIT_PREVIEW_MAX_LINE_CHARS + 10);
        let clipped = clip_line(&long);
        assert_eq!(clipped.chars().count(), EDIT_PREVIEW_MAX_LINE_CHARS + 1);
        assert!(clipped.ends_with('…'));
    }

    #[test]
    fn a_single_edit_shows_removed_then_added_lines() {
        let file = edit_preview_file(&input(vec![pair("a\nb\n", "a\nc\n")])).unwrap();
        assert_eq!(file.old_path, None);
        assert_eq!(file.new_path, None);
        assert_eq!(
            file.rows,
            vec![
                SplitDiffRow::Line {
                    left: SplitDiffCell { line_no: None, text: "a".into(), cell_type: SplitDiffCellType::Context },
                    right: SplitDiffCell { line_no: None, text: "a".into(), cell_type: SplitDiffCellType::Context },
                },
                SplitDiffRow::Line {
                    left: SplitDiffCell { line_no: None, text: "b".into(), cell_type: SplitDiffCellType::Removed },
                    right: SplitDiffCell { line_no: None, text: "c".into(), cell_type: SplitDiffCellType::Added },
                },
            ]
        );
    }

    #[test]
    fn a_pure_addition_has_an_empty_left_cell() {
        let file = edit_preview_file(&input(vec![pair("a\n", "a\nb\n")])).unwrap();
        let rows = line_rows(&file.rows);
        assert_eq!(rows, vec![
            (SplitDiffCellType::Context, SplitDiffCellType::Context),
            (SplitDiffCellType::Empty, SplitDiffCellType::Added),
        ]);
    }

    #[test]
    fn a_pure_removal_has_an_empty_right_cell() {
        let file = edit_preview_file(&input(vec![pair("a\nb\n", "a\n")])).unwrap();
        let rows = line_rows(&file.rows);
        assert_eq!(rows, vec![
            (SplitDiffCellType::Context, SplitDiffCellType::Context),
            (SplitDiffCellType::Removed, SplitDiffCellType::Empty),
        ]);
    }

    #[test]
    fn leading_context_beyond_four_lines_becomes_a_gap() {
        let old = "0\n1\n2\n3\n4\n5\n6\nold\n";
        let new = "0\n1\n2\n3\n4\n5\n6\nnew\n";
        let file = edit_preview_file(&input(vec![pair(old, new)])).unwrap();
        assert_eq!(file.rows[0], SplitDiffRow::Gap { count: Some(3) });
        let context_count = file
            .rows
            .iter()
            .filter(|row| matches!(row, SplitDiffRow::Line { left, .. } if left.cell_type == SplitDiffCellType::Context))
            .count();
        assert_eq!(context_count, 4);
    }

    #[test]
    fn trailing_context_beyond_four_lines_becomes_a_gap() {
        let old = "old\n0\n1\n2\n3\n4\n5\n6\n";
        let new = "new\n0\n1\n2\n3\n4\n5\n6\n";
        let file = edit_preview_file(&input(vec![pair(old, new)])).unwrap();
        assert_eq!(file.rows.last(), Some(&SplitDiffRow::Gap { count: Some(3) }));
    }

    #[test]
    fn separate_edits_are_separated_by_a_gap() {
        let file = edit_preview_file(&input(vec![pair("a", "b"), pair("c", "d")])).unwrap();
        assert!(file.rows.iter().any(|row| matches!(row, SplitDiffRow::Gap { count: None })));
    }

    #[test]
    fn no_line_rows_yields_none() {
        assert_eq!(edit_preview_file(&EditPreviewInput::default()), None);
        assert_eq!(edit_preview_file(&input(vec![pair("", "")])), None);
    }

    #[test]
    fn path_uses_path_then_file_path() {
        let mut value = input(vec![pair("a", "b")]);
        value.file_path = Some("fallback".into());
        assert_eq!(edit_preview_path(&value).as_deref(), Some("fallback"));
        value.path = Some("primary".into());
        assert_eq!(edit_preview_path(&value).as_deref(), Some("primary"));
        let file = edit_preview_file(&value).unwrap();
        assert_eq!(file.old_path.as_deref(), Some("primary"));
        assert_eq!(file.new_path.as_deref(), Some("primary"));
    }

    #[test]
    fn row_limit_stops_with_a_gap() {
        let old_lines: Vec<String> = (0..EDIT_PREVIEW_MAX_ROWS + 10).map(|index| format!("old{index}")).collect();
        let new_lines: Vec<String> = (0..EDIT_PREVIEW_MAX_ROWS + 10).map(|index| format!("new{index}")).collect();
        let file = edit_preview_file(&input(vec![pair(&old_lines.join("\n"), &new_lines.join("\n"))])).unwrap();
        let rows = file.rows.iter().filter(|row| matches!(row, SplitDiffRow::Line { .. })).count();
        assert_eq!(rows, EDIT_PREVIEW_MAX_ROWS);
        assert!(matches!(file.rows.last(), Some(SplitDiffRow::Gap { count: None })));
    }
}

#[cfg(test)]
mod edit_preview_depth_tests {
    use super::*;
    use super::tests::*;

    fn json_string_edits(text: &str) -> EditPreviewInput {
        EditPreviewInput {
            edits: Some(EditsInput::JsonString(text.into())),
            ..Default::default()
        }
    }

    #[test]
    fn a_json_string_of_one_pair_decodes() {
        let value = json_string_edits("{\"oldText\":\"a\",\"newText\":\"b\"}");
        assert_eq!(edit_preview_edits(&value), Some(vec![pair("a", "b")]));
    }

    #[test]
    fn a_json_string_of_an_array_decodes() {
        let value = json_string_edits(
            "[{\"oldText\":\"a\",\"newText\":\"b\"},{\"oldText\":\"c\",\"newText\":\"d\"}]",
        );
        assert_eq!(
            edit_preview_edits(&value),
            Some(vec![pair("a", "b"), pair("c", "d")])
        );
    }

    #[test]
    fn an_empty_array_decodes_to_no_edits() {
        assert_eq!(edit_preview_edits(&json_string_edits("[]")), None);
    }

    #[test]
    fn an_undecodable_string_is_left_as_it_was() {
        for text in ["", "{", "not json", "[{\"oldText\":\"a\"]"] {
            let value = json_string_edits(text);
            assert_eq!(edit_preview_edits(&value), None, "{text}");
        }
    }

    #[test]
    fn a_json_value_that_is_not_an_edit_pair_is_refused() {
        // A pair missing newText, a number, a string and a
        // nested non-pair inside the array: pi's validation
        // refuses every one of them.
        for text in [
            "{\"oldText\":\"a\"}",
            "{\"oldText\":1,\"newText\":\"b\"}",
            "[\"a\"]",
            "[{\"oldText\":\"a\",\"newText\":\"b\"},\"c\"]",
            "42",
            "\"text\"",
        ] {
            let value = json_string_edits(text);
            assert_eq!(edit_preview_edits(&value), None, "{text}");
        }
    }

    #[test]
    fn legacy_fields_stand_in_for_an_undecodable_string() {
        let mut value = json_string_edits("not json");
        value.old_text = Some("a".into());
        value.new_text = Some("b".into());
        assert_eq!(edit_preview_edits(&value), Some(vec![pair("a", "b")]));
    }

    #[test]
    fn a_decoded_string_still_keeps_the_legacy_field() {
        // The decoded list comes first, the legacy pair after it.
        let mut value = json_string_edits("[{\"oldText\":\"a\",\"newText\":\"b\"}]");
        value.old_text = Some("c".into());
        value.new_text = Some("d".into());
        assert_eq!(edit_preview_edits(&value), Some(vec![pair("a", "b"), pair("c", "d")]));
    }
}
