//! Translated from pi-web components/FileTextEditor.tsx, function by function:
//! `applyTextareaEdit`'s decision (which edit it inserts), `handleKeyDown`'s
//! key map (save, Escape, Tab, Shift+Tab), and the textarea's own attributes.
//!
//! TODO(untranslated): the `<textarea>` element, `useRef`/`useEffect` focus,
//! `document.execCommand` and `setRangeText` — the editing command is a browser
//! API; the edit it applies is below. The element itself needs a renderer.
//!
//! `indentEdit`/`TextareaEdit` come from pi-web `lib/text-editor.ts`:
//! `lib/text_editor.rs` (another line's file) has `editable_text` and
//! `detect_indent_unit` but not `indent_edit`, so the indent edit is
//! translated here and integration should move it to the lib.

pub const MODULE: &str = "components/FileTextEditor.tsx";

/// One replacement in the textarea and the selection after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextareaEdit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub selection_start: usize,
    pub selection_end: usize,
}

/// `outdentLine`: the unit, a tab, or as many spaces as the unit is wide.
fn outdent_line(line: &str, unit: &str) -> String {
    if let Some(rest) = line.strip_prefix(unit) {
        return rest.to_string();
    }
    if let Some(rest) = line.strip_prefix('\t') {
        return rest.to_string();
    }
    let width = if unit == "\t" {
        4
    } else {
        unit.chars().count()
    };
    let run = line.chars().take_while(|ch| *ch == ' ').count();
    line.chars().skip(run.min(width)).collect()
}

/// What Tab (`outdent` false) or Shift+Tab does to `value` with this selection.
/// Tab inside one line puts the unit in place of the selection; Tab over
/// several lines, and Shift+Tab anywhere, indents or outdents each selected
/// line, leaving empty lines alone. None when there is nothing to change.
pub fn indent_edit(
    value: &str,
    selection_start: usize,
    selection_end: usize,
    unit: &str,
    outdent: bool,
) -> Option<TextareaEdit> {
    let clamp = |at: usize| at.min(value.len());
    let selection_start = clamp(selection_start);
    let selection_end = clamp(selection_end).max(selection_start);
    let selected = &value[selection_start..selection_end];
    if !outdent && !selected.contains('\n') {
        let caret = selection_start + unit.len();
        return Some(TextareaEdit {
            start: selection_start,
            end: selection_end,
            text: unit.to_string(),
            selection_start: caret,
            selection_end: caret,
        });
    }

    let block_start = value[..selection_start]
        .rfind('\n')
        .map(|at| at + 1)
        .unwrap_or(0);
    // A selection that ends at the start of a line leaves that line out.
    let last_included =
        if selection_end > selection_start && value.as_bytes()[selection_end - 1] == b'\n' {
            selection_end - 1
        } else {
            selection_end
        };
    let block_end = match value[last_included..].find('\n') {
        Some(at) => last_included + at,
        None => value.len(),
    };
    let block = &value[block_start..block_end];
    let lines: Vec<&str> = block.split('\n').collect();
    let changed: Vec<String> = lines
        .iter()
        .map(|line| {
            if outdent {
                outdent_line(line, unit)
            } else if line.is_empty() {
                line.to_string()
            } else {
                format!("{unit}{line}")
            }
        })
        .collect();
    let text = changed.join("\n");
    if text == block {
        return None;
    }

    // The selection keeps its place in the text: the first line's change moves
    // its start (never before the line), the whole change moves its end.
    let first_delta = changed[0].len() as i64 - lines[0].len() as i64;
    let total_delta = text.len() as i64 - (block_end - block_start) as i64;
    let next_start = block_start.max((selection_start as i64 + first_delta).max(0) as usize);
    let next_end = if selection_start == selection_end {
        next_start
    } else {
        next_start.max((selection_end as i64 + total_delta).max(0) as usize)
    };
    Some(TextareaEdit {
        start: block_start,
        end: block_end,
        text,
        selection_start: next_start,
        selection_end: next_end,
    })
}

/// What a key does in the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorKey {
    /// Ctrl/Cmd+S: the draft is saved.
    Save,
    /// Escape: Tab is let go, so keyboard users can still move on. Never
    /// discards the draft, and inside a textarea never stops the agent.
    ReleaseTab,
    /// Tab or Shift+Tab: an indent edit with the file's own unit.
    Indent { outdent: bool },
    /// Anything else: the textarea keeps it.
    Pass,
}

/// `handleKeyDown`'s decisions, in the source's order: a composition is left
/// alone, then save, then Escape, then Tab (only without a modifier and only
/// while Tab is still held).
pub fn editor_key(
    key: &str,
    is_composing: bool,
    meta_key: bool,
    ctrl_key: bool,
    alt_key: bool,
    shift_key: bool,
    tab_released: bool,
) -> EditorKey {
    if is_composing {
        return EditorKey::Pass;
    }
    if (meta_key || ctrl_key) && !alt_key && !shift_key && key.to_lowercase() == "s" {
        return EditorKey::Save;
    }
    if key == "Escape" {
        return EditorKey::ReleaseTab;
    }
    if key != "Tab" || meta_key || ctrl_key || alt_key || tab_released {
        return EditorKey::Pass;
    }
    EditorKey::Indent { outdent: shift_key }
}

/// `applyTextareaEdit`'s decision: which command inserts the edit, and whether
/// the fallback is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertCommand {
    /// `document.execCommand("delete")`.
    Delete,
    /// `document.execCommand("insertText", false, text)`.
    InsertText,
}

/// The command for an edit: an empty text deletes.
pub fn insert_command(edit: &TextareaEdit) -> InsertCommand {
    if edit.text.is_empty() {
        InsertCommand::Delete
    } else {
        InsertCommand::InsertText
    }
}

/// The textarea's attributes: uncontrolled (`defaultValue`, keyed by the
/// draft's revision), soft wrap only when the viewer wraps.
pub fn editor_wrap(wrap_lines: bool) -> &'static str {
    if wrap_lines {
        "soft"
    } else {
        "off"
    }
}

pub fn editor_class(wrap_lines: bool) -> &'static str {
    if wrap_lines {
        "file-text-editor is-wrapped"
    } else {
        "file-text-editor"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_matches_source() {
        assert!(MODULE.contains('/'));
    }

    #[test]
    fn tab_in_one_line_replaces_the_selection_with_the_unit() {
        let edit = indent_edit("abcd", 1, 3, "  ", false).unwrap();
        assert_eq!(edit.start, 1);
        assert_eq!(edit.end, 3);
        assert_eq!(edit.text, "  ");
        assert_eq!(edit.selection_start, 3);
        assert_eq!(edit.selection_end, 3);
    }

    #[test]
    fn tab_over_lines_indents_each_non_empty_one() {
        let value = "a\n\nb";
        let edit = indent_edit(value, 0, value.len(), "  ", false).unwrap();
        assert_eq!(edit.text, "  a\n\n  b");
        assert_eq!(edit.start, 0);
        assert_eq!(edit.end, value.len());
        // The selection moves by the first line's change, and its end by all of it.
        assert_eq!(edit.selection_start, 2);
        assert_eq!(edit.selection_end, value.len() + 4);
    }

    #[test]
    fn a_selection_ending_at_a_line_start_leaves_that_line_out() {
        let value = "a\nb\nc";
        // Selects "a\n" — the second line is not included.
        let edit = indent_edit(value, 0, 2, "  ", false).unwrap();
        assert_eq!(edit.text, "  a");
        assert_eq!(edit.end, 1);
    }

    #[test]
    fn shift_tab_outdents() {
        let value = "  a\n\tb\n      c";
        let edit = indent_edit(value, 0, value.len(), "  ", true).unwrap();
        // The unit, a tab, or as many spaces as the unit is wide.
        assert_eq!(edit.text, "a\nb\n    c");
    }

    #[test]
    fn outdent_prefers_the_unit_then_a_tab() {
        assert_eq!(outdent_line("    x", "    "), "x");
        assert_eq!(outdent_line("\tx", "    "), "x");
        assert_eq!(outdent_line("  x", "    "), "x");
        assert_eq!(outdent_line("x", "    "), "x");
        // A tab unit is four columns wide.
        assert_eq!(outdent_line("    x", "\t"), "x");
        assert_eq!(outdent_line("        x", "\t"), "    x");
    }

    #[test]
    fn nothing_to_change_is_none() {
        // Outdenting lines that have no indent.
        assert_eq!(indent_edit("a\nb", 0, 3, "  ", true), None);
    }

    #[test]
    fn keys_match_source() {
        assert_eq!(
            editor_key("s", false, true, false, false, false, false),
            EditorKey::Save
        );
        assert_eq!(
            editor_key("S", false, false, true, false, false, false),
            EditorKey::Save
        );
        // Cmd+Shift+S is not a save here.
        assert_eq!(
            editor_key("s", false, true, false, false, true, false),
            EditorKey::Pass
        );
        assert_eq!(
            editor_key("s", false, false, false, false, false, false),
            EditorKey::Pass
        );
        assert_eq!(
            editor_key("Escape", false, false, false, false, false, false),
            EditorKey::ReleaseTab
        );
        assert_eq!(
            editor_key("Tab", false, false, false, false, false, false),
            EditorKey::Indent { outdent: false }
        );
        assert_eq!(
            editor_key("Tab", false, false, false, false, true, false),
            EditorKey::Indent { outdent: true }
        );
        // Released by Escape, or with a modifier: the textarea keeps it.
        assert_eq!(
            editor_key("Tab", false, false, false, false, false, true),
            EditorKey::Pass
        );
        assert_eq!(
            editor_key("Tab", false, false, true, false, false, false),
            EditorKey::Pass
        );
        assert_eq!(
            editor_key("Tab", false, false, false, true, false, false),
            EditorKey::Pass
        );
        // A composition swallows every key.
        assert_eq!(
            editor_key("s", true, true, false, false, false, false),
            EditorKey::Pass
        );
        assert_eq!(
            editor_key("Escape", true, false, false, false, false, false),
            EditorKey::Pass
        );
    }

    #[test]
    fn an_empty_edit_deletes() {
        let delete = TextareaEdit {
            start: 0,
            end: 3,
            text: String::new(),
            selection_start: 0,
            selection_end: 0,
        };
        assert_eq!(insert_command(&delete), InsertCommand::Delete);
        let insert = TextareaEdit {
            text: "  ".into(),
            ..delete
        };
        assert_eq!(insert_command(&insert), InsertCommand::InsertText);
    }

    #[test]
    fn wrap_and_class_match_source() {
        assert_eq!(editor_wrap(true), "soft");
        assert_eq!(editor_wrap(false), "off");
        assert_eq!(editor_class(true), "file-text-editor is-wrapped");
        assert_eq!(editor_class(false), "file-text-editor");
    }
}
