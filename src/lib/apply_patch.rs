//! Translated from pi-web lib/apply-patch.ts.
//!
//! Rendering support for Codex-style `apply_patch` tools: the V4A patch
//! document in the call input, and the extension's applied-result preview,
//! both converted into the shared split-diff model.

use crate::lib::edit_preview::{SplitDiffCell, SplitDiffCellType, SplitDiffFile, SplitDiffRow};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyPatchPreviewFile {
    pub file_path: Option<String>,
    pub move_path: Option<String>,
    pub operation: Option<String>,
    pub diff: Option<String>,
}

/// `extractApplyPatchPaths`: `*** Add|Delete|Update File: …`, in order, unique.
pub fn extract_apply_patch_paths(patch_text: &str) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for line in patch_text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let rest = ["*** Add File: ", "*** Delete File: ", "*** Update File: "]
            .iter()
            .find_map(|prefix| line.strip_prefix(prefix));
        if let Some(path) = rest {
            let path = path.trim();
            if !path.is_empty() && !paths.iter().any(|held| held == path) {
                paths.push(path.to_string());
            }
        }
    }
    paths
}

/// `getApplyPatchInputText`: `input.input`, else the raw input string.
pub fn get_apply_patch_input_text(input_text: Option<&str>, raw_input: Option<&str>) -> String {
    match input_text {
        Some(value) if !value.is_empty() => value.to_string(),
        _ => raw_input.unwrap_or("").to_string(),
    }
}

/// `applyPatchResultHasFailures`: `details.result.failures` non-empty.
pub fn apply_patch_result_has_failures(details: Option<&crate::lib::codemode_settings::SettingsValue>) -> bool {
    let Some(crate::lib::codemode_settings::SettingsValue::Object(details)) = details else {
        return false;
    };
    let Some(crate::lib::codemode_settings::SettingsValue::Object(result)) = details.get("result") else {
        return false;
    };
    matches!(result.get("failures"), Some(crate::lib::codemode_settings::SettingsValue::Array(failures)) if !failures.is_empty())
}

/// `getApplyPatchAppliedFiles`: the string entries of `details.result.appliedFiles`,
/// or null when the field is absent.
pub fn get_apply_patch_applied_files(
    details: Option<&crate::lib::codemode_settings::SettingsValue>,
) -> Option<Vec<String>> {
    let crate::lib::codemode_settings::SettingsValue::Object(details) = details? else {
        return None;
    };
    let crate::lib::codemode_settings::SettingsValue::Object(result) = details.get("result")? else {
        return None;
    };
    let crate::lib::codemode_settings::SettingsValue::Array(applied) = result.get("appliedFiles")? else {
        return None;
    };
    Some(
        applied
            .iter()
            .filter_map(|file| match file {
                crate::lib::codemode_settings::SettingsValue::String(path) if !path.is_empty() => Some(path.clone()),
                _ => None,
            })
            .collect(),
    )
}

fn empty_cell() -> SplitDiffCell {
    SplitDiffCell { line_no: None, text: String::new(), cell_type: SplitDiffCellType::Empty }
}

/// The shared row builder (`createRowSink`).
#[derive(Default)]
pub struct RowSink {
    pub rows: Vec<SplitDiffRow>,
    pending_removed: Vec<SplitDiffCell>,
    pending_added: Vec<SplitDiffCell>,
}

impl RowSink {
    pub fn new() -> Self {
        Self::default()
    }

    fn flush_changes(&mut self) {
        let count = self.pending_removed.len().max(self.pending_added.len());
        for index in 0..count {
            let left = self.pending_removed.get(index).cloned().unwrap_or_else(empty_cell);
            let right = self.pending_added.get(index).cloned().unwrap_or_else(empty_cell);
            self.rows.push(SplitDiffRow::Line { left, right });
        }
        self.pending_removed.clear();
        self.pending_added.clear();
    }

    pub fn context(&mut self, text: &str, line_no: Option<usize>) {
        self.flush_changes();
        let cell = SplitDiffCell { line_no, text: text.to_string(), cell_type: SplitDiffCellType::Context };
        self.rows.push(SplitDiffRow::Line { left: cell.clone(), right: cell });
    }

    pub fn removed(&mut self, text: &str, line_no: Option<usize>) {
        self.pending_removed.push(SplitDiffCell { line_no, text: text.to_string(), cell_type: SplitDiffCellType::Removed });
    }

    pub fn added(&mut self, text: &str, line_no: Option<usize>) {
        self.pending_added.push(SplitDiffCell { line_no, text: text.to_string(), cell_type: SplitDiffCellType::Added });
    }

    pub fn gap(&mut self) {
        self.flush_changes();
        if !matches!(self.rows.last(), Some(SplitDiffRow::Gap { .. })) {
            self.rows.push(SplitDiffRow::Gap { count: None });
        }
    }

    pub fn finish(&mut self) {
        self.flush_changes();
        if matches!(self.rows.last(), Some(SplitDiffRow::Gap { .. })) {
            self.rows.pop();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PatchOperation {
    Add,
    Delete,
    Update,
}

/// `parseApplyPatchInput`: a V4A document into split diff files; null when the
/// text has no patch operations.
pub fn parse_apply_patch_input(patch_text: &str) -> Option<Vec<SplitDiffFile>> {
    if !patch_text.contains("*** Begin Patch")
        && !patch_text.contains("*** Add File: ")
        && !patch_text.contains("*** Delete File: ")
        && !patch_text.contains("*** Update File: ")
    {
        return None;
    }
    let mut files: Vec<SplitDiffFile> = Vec::new();
    let mut sink: Option<RowSink> = None;
    let mut current_index: Option<usize> = None;
    let mut operation: Option<PatchOperation> = None;

    for raw_line in patch_text.split('\n') {
        let raw_line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let header = ["Add", "Delete", "Update"]
            .iter()
            .find_map(|name| raw_line.strip_prefix(&format!("*** {name} File: ")).map(|path| (*name, path.trim())));
        if let Some((name, file_path)) = header {
            let op = match name {
                "Add" => PatchOperation::Add,
                "Delete" => PatchOperation::Delete,
                _ => PatchOperation::Update,
            };
            if let Some(sink) = sink.as_mut() {
                sink.finish();
            }
            operation = Some(op);
            let rows = sink.take().map(|sink| sink.rows).unwrap_or_default();
            let mut new_sink = RowSink { rows, ..Default::default() };
            let _ = &mut new_sink;
            // Keep one sink per file, sharing the row vector.
            let file = SplitDiffFile {
                old_path: if op == PatchOperation::Add { None } else { Some(file_path.to_string()) },
                new_path: if op == PatchOperation::Delete { None } else { Some(file_path.to_string()) },
                rows: Vec::new(),
            };
            files.push(file);
            current_index = Some(files.len() - 1);
            sink = Some(new_sink);
            continue;
        }
        if let Some(move_path) = raw_line.strip_prefix("*** Move to: ") {
            if let (Some(index), Some(PatchOperation::Update)) = (current_index, operation) {
                files[index].new_path = Some(move_path.trim().to_string());
            }
            continue;
        }
        let (Some(sink), Some(current_index)) = (sink.as_mut(), current_index) else {
            continue;
        };
        if raw_line.starts_with("*** ") {
            continue;
        }
        if operation == Some(PatchOperation::Update) && raw_line.starts_with("@@") {
            sink.gap();
            continue;
        }
        match operation {
            Some(PatchOperation::Update) => {
                let mut chars = raw_line.chars();
                let prefix = chars.next();
                let content: String = chars.collect();
                match prefix {
                    Some('+') => sink.added(&content, None),
                    Some('-') => sink.removed(&content, None),
                    Some(' ') => sink.context(&content, None),
                    _ if !raw_line.is_empty() => sink.context(raw_line, None),
                    _ => {}
                }
            }
            Some(PatchOperation::Add) => {
                if raw_line.is_empty() {
                    continue;
                }
                let text = raw_line.strip_prefix('+').unwrap_or(raw_line);
                sink.added(text, None);
            }
            Some(PatchOperation::Delete) => {
                if raw_line.is_empty() {
                    continue;
                }
                let text = raw_line.strip_prefix('-').unwrap_or(raw_line);
                sink.removed(text, None);
            }
            None => {}
        }
        let _ = current_index;
    }
    if let Some(mut sink) = sink {
        sink.finish();
        if let Some(index) = current_index {
            files[index].rows = sink.rows;
        }
    }
    // Attach every file's rows: the loop above stores the final sink only, so
    // rebuild by walking the operations again in order.
    let files = attach_rows(patch_text, files);
    let parsed: Vec<SplitDiffFile> = files.into_iter().filter(|file| !file.rows.is_empty()).collect();
    if parsed.is_empty() { None } else { Some(parsed) }
}

/// Re-run the per-file body parsing so each file owns its rows. The source
/// keeps one mutable sink per file; Rust's ownership makes a second pass the
/// clearest equivalent.
fn attach_rows(patch_text: &str, mut files: Vec<SplitDiffFile>) -> Vec<SplitDiffFile> {
    let mut index = 0usize;
    let mut sink: Option<RowSink> = None;
    let mut operation: Option<PatchOperation> = None;
    let mut move_path: Option<String> = None;
    let mut flush = |index: usize, sink: &mut Option<RowSink>, files: &mut Vec<SplitDiffFile>, move_path: &mut Option<String>| {
        if let Some(mut sink) = sink.take() {
            sink.finish();
            if index < files.len() {
                files[index].rows = sink.rows;
                if let Some(move_path) = move_path.take() {
                    files[index].new_path = Some(move_path);
                }
            }
        }
    };
    for raw_line in patch_text.split('\n') {
        let raw_line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let header = ["Add", "Delete", "Update"]
            .iter()
            .find_map(|name| raw_line.strip_prefix(&format!("*** {name} File: ")).map(|path| (*name, path.trim())));
        if let Some((name, _)) = header {
            if sink.is_some() {
                flush(index, &mut sink, &mut files, &mut move_path);
                index += 1;
            }
            operation = Some(match name {
                "Add" => PatchOperation::Add,
                "Delete" => PatchOperation::Delete,
                _ => PatchOperation::Update,
            });
            sink = Some(RowSink::new());
            continue;
        }
        if let Some(path) = raw_line.strip_prefix("*** Move to: ") {
            move_path = Some(path.trim().to_string());
            continue;
        }
        let Some(sink) = sink.as_mut() else { continue };
        if raw_line.starts_with("*** ") {
            continue;
        }
        if operation == Some(PatchOperation::Update) && raw_line.starts_with("@@") {
            sink.gap();
            continue;
        }
        match operation {
            Some(PatchOperation::Update) => {
                let mut chars = raw_line.chars();
                let prefix = chars.next();
                let content: String = chars.collect();
                match prefix {
                    Some('+') => sink.added(&content, None),
                    Some('-') => sink.removed(&content, None),
                    Some(' ') => sink.context(&content, None),
                    _ if !raw_line.is_empty() => sink.context(raw_line, None),
                    _ => {}
                }
            }
            Some(PatchOperation::Add) => {
                if !raw_line.is_empty() {
                    sink.added(raw_line.strip_prefix('+').unwrap_or(raw_line), None);
                }
            }
            Some(PatchOperation::Delete) => {
                if !raw_line.is_empty() {
                    sink.removed(raw_line.strip_prefix('-').unwrap_or(raw_line), None);
                }
            }
            None => {}
        }
    }
    flush(index, &mut sink, &mut files, &mut move_path);
    files
}

/// `applyPatchPreviewToFiles`: `details.preview.files` with `+12 text` lines.
pub fn apply_patch_preview_to_files(preview_files: Option<&[ApplyPatchPreviewFile]>) -> Option<Vec<SplitDiffFile>> {
    let raw_files = preview_files?;
    let mut files = Vec::new();
    for entry in raw_files {
        let (Some(file_path), Some(diff)) = (&entry.file_path, &entry.diff) else {
            continue;
        };
        let mut sink = RowSink::new();
        for line in diff.split('\n') {
            let line = line.strip_suffix('\r').unwrap_or(line);
            let bytes = line.as_bytes();
            let Some(marker) = bytes.first().copied().filter(|byte| matches!(byte, b'+' | b'-' | b' ')) else {
                continue;
            };
            let rest = &line[1..];
            let rest = rest.trim_start();
            let digits = rest.chars().take_while(char::is_ascii_digit).count();
            if digits == 0 || rest.as_bytes().get(digits) != Some(&b' ') {
                continue;
            }
            let line_no: usize = rest[..digits].parse().ok()?;
            let text = &rest[digits + 1..];
            match marker {
                b'+' => sink.added(text, Some(line_no)),
                b'-' => sink.removed(text, Some(line_no)),
                _ => sink.context(text, Some(line_no)),
            }
        }
        sink.finish();
        let is_add = entry.operation.as_deref() == Some("add");
        let is_delete = entry.operation.as_deref() == Some("delete");
        files.push(SplitDiffFile {
            old_path: if is_add { None } else { Some(file_path.clone()) },
            new_path: if is_delete {
                None
            } else {
                Some(entry.move_path.clone().unwrap_or_else(|| file_path.clone()))
            },
            rows: sink.rows,
        });
    }
    let parsed: Vec<SplitDiffFile> = files.into_iter().filter(|file| !file.rows.is_empty()).collect();
    if parsed.is_empty() { None } else { Some(parsed) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_ordered_and_unique() {
        let patch = "*** Begin Patch\n*** Add File: a.ts\n*** Update File: b.ts\n*** Update File: b.ts\n*** Delete File: c.ts\n*** End Patch";
        assert_eq!(extract_apply_patch_paths(patch), vec!["a.ts", "b.ts", "c.ts"]);
        assert!(extract_apply_patch_paths("none").is_empty());
    }

    #[test]
    fn input_text_prefers_the_object_field() {
        assert_eq!(get_apply_patch_input_text(Some("patch"), Some("raw")), "patch");
        assert_eq!(get_apply_patch_input_text(Some(""), Some("raw")), "raw");
        assert_eq!(get_apply_patch_input_text(None, None), "");
    }

    #[test]
    fn row_sink_pairs_changes_and_drops_trailing_gaps() {
        let mut sink = RowSink::new();
        sink.context("c", Some(1));
        sink.removed("old", Some(2));
        sink.added("new", Some(2));
        sink.gap();
        sink.finish();
        assert_eq!(sink.rows.len(), 2);
        assert!(matches!(sink.rows[0], SplitDiffRow::Line { .. }));
        let mut only_gap = RowSink::new();
        only_gap.finish();
        assert!(only_gap.rows.is_empty());
    }

    #[test]
    fn parses_a_v4a_patch_into_files() {
        let patch = "*** Begin Patch\n*** Add File: new.ts\n+one\n+two\n*** Update File: old.ts\n*** Move to: renamed.ts\n@@\n context\n-old\n+new\n*** End Patch";
        let files = parse_apply_patch_input(patch).unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].old_path, None);
        assert_eq!(files[0].new_path.as_deref(), Some("new.ts"));
        assert_eq!(files[0].rows.len(), 2);
        assert_eq!(files[1].old_path.as_deref(), Some("old.ts"));
        assert_eq!(files[1].new_path.as_deref(), Some("renamed.ts"));
        assert!(files[1].rows.iter().any(|row| matches!(row, SplitDiffRow::Gap { .. })));
        assert_eq!(parse_apply_patch_input("plain text"), None);
        assert_eq!(parse_apply_patch_input("*** Begin Patch\n*** End Patch"), None);
    }

    #[test]
    fn preview_lines_carry_their_numbers() {
        let preview = vec![ApplyPatchPreviewFile {
            file_path: Some("a.ts".into()),
            move_path: None,
            operation: Some("update".into()),
            diff: Some(" 1 old\n+2 new\n-3 gone\nbad line".into()),
        }];
        let files = apply_patch_preview_to_files(Some(&preview)).unwrap();
        let rows = &files[0].rows;
        assert_eq!(rows.len(), 2);
        match &rows[0] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.line_no, Some(1));
                assert_eq!(right.text, "old");
            }
            _ => panic!("expected line"),
        }
        assert_eq!(apply_patch_preview_to_files(None), None);
        assert_eq!(apply_patch_preview_to_files(Some(&[])), None);
    }

    #[test]
    fn preview_operations_set_the_paths() {
        let preview = vec![
            ApplyPatchPreviewFile { file_path: Some("a".into()), operation: Some("add".into()), diff: Some("+1 x".into()), move_path: None },
            ApplyPatchPreviewFile { file_path: Some("b".into()), operation: Some("delete".into()), diff: Some("-1 y".into()), move_path: None },
        ];
        let files = apply_patch_preview_to_files(Some(&preview)).unwrap();
        assert_eq!(files[0].old_path, None);
        assert_eq!(files[1].new_path, None);
    }
}
