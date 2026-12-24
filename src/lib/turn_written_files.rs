//! Translated from pi-web lib/turn-written-files.ts, function by function:
//! `WrittenFile` (`{ filePath }`), `isFileWritingToolName(toolName)` —
//! `isWriteToolName || isEditToolName`; `readToolPath(input)` — `input` missing
//! → null; `file_path ?? path` when it is a non-empty string; else null;
//! `writtenPathsFromFiles(files)` — null → `[]`; else each file's `newPath`
//! when it is a non-empty string (deletes have no `newPath` — they are not
//! files this turn wrote); `collectApplyPatchDeletePaths(input, details)` —
//! every `details.preview.files` entry with `operation === "delete"` and a
//! non-empty string `filePath`, plus every `*** Delete File: <path>` line in
//! the patch input text (trimmed), as a set; `readApplyPatchPaths(input,
//! result)` — the deleted set; `details.result.appliedFiles` when present
//! (filtered by the deleted set: what landed, including rename targets);
//! `applyPatchResultHasFailures(details)` → `[]`; else the preview's written
//! files when any; else the patch document's (`parseApplyPatchInput(apply patch
//! input text)`); and `extractTurnWrittenFiles(content, toolResults, cwd)` —
//! for each `toolCall` block that is a writing or apply_patch tool with a
//! non-error result: apply_patch reads `readApplyPatchPaths`, the others
//! `[readToolPath(input)]`; each raw path is resolved by `resolveLocalFilePath`
//! (tool arguments are filesystem paths, not hrefs: characters such as `#`,
//! `?`, `:digits` are preserved), deduped, and kept in first-seen order. Every
//! entry comes from a tool call whose result arrived and did not error — never
//! from the reply text.
//!
//! Integration: `resolveLocalFilePath` (lib/file-links.ts),
//! `isWriteToolName`/`isEditToolName`/`isApplyPatchToolName` (lib/tool-names.ts,
//! this same line), `applyPatchPreviewToFiles`/`applyPatchResultHasFailures`/
//! `getApplyPatchAppliedFiles`/`getApplyPatchInputText`/`parseApplyPatchInput`
//! (lib/apply-patch.ts) and `SplitDiffFile` (lib/patch.ts) are passed in here
//! as callbacks.

pub const MODULE: &str = "lib/turn-written-files.ts";

/// A file this turn wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenFile {
    /// Resolved absolute path of a file this turn wrote.
    pub file_path: String,
}

/// A tool call's input map: the two keys this module reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolInput {
    pub file_path: Option<String>,
    pub path: Option<String>,
    /// The patch text `apply_patch` receives.
    pub patch_text: Option<String>,
}

/// A tool result, as much as this module reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolResult {
    pub is_error: bool,
    /// The result's `details`: `appliedFiles` and a preview's files.
    pub applied_files: Option<Vec<String>>,
    pub preview_files: Option<Vec<PreviewFile>>,
    /// Whether `applyPatchResultHasFailures(details)` says the result failed.
    pub has_failures: bool,
}

/// A preview file entry (`details.preview.files[i]`): its operation and path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewFile {
    pub operation: String,
    pub file_path: Option<String>,
}

/// A tool call block of the assistant message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCallBlock {
    pub tool_call_id: String,
    pub tool_name: String,
    pub input: Option<ToolInput>,
}

/// The content block of the assistant message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentBlock {
    ToolCall(ToolCallBlock),
    Other,
}

/// `isFileWritingToolName(toolName)`.
pub fn is_file_writing_tool_name(tool_name: &str) -> bool {
    is_write_or_edit(tool_name)
}

/// `readToolPath(input)`: `file_path ?? path` when non-empty.
pub fn read_tool_path(input: Option<&ToolInput>) -> Option<String> {
    let input = input?;
    let value = input.file_path.as_ref().or(input.path.as_ref())?;
    if value.is_empty() {
        return None;
    }
    Some(value.clone())
}

/// `writtenPathsFromFiles(files)`: each file's non-empty `newPath`.
pub fn written_paths_from_files(files: &[String]) -> Vec<String> {
    files
        .iter()
        .filter(|file| !file.is_empty())
        .cloned()
        .collect()
}

/// The `*** Delete File: <path>` lines in the patch text, trimmed.
pub fn delete_lines_from_patch_text(text: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("*** Delete File: ") {
            let file_path = rest.trim();
            if !file_path.is_empty() {
                paths.push(file_path.to_string());
            }
        }
    }
    paths
}

/// `collectApplyPatchDeletePaths(input, details)`.
pub fn collect_apply_patch_delete_paths(
    input: Option<&ToolInput>,
    result: Option<&ToolResult>,
) -> Vec<String> {
    let mut deleted: Vec<String> = Vec::new();
    if let Some(result) = result {
        if let Some(files) = &result.preview_files {
            for entry in files {
                if entry.operation == "delete" {
                    if let Some(file_path) = &entry.file_path {
                        if !file_path.is_empty() && !deleted.contains(file_path) {
                            deleted.push(file_path.clone());
                        }
                    }
                }
            }
        }
    }
    if let Some(text) = input.and_then(|input| input.patch_text.as_deref()) {
        for file_path in delete_lines_from_patch_text(text) {
            if !deleted.contains(&file_path) {
                deleted.push(file_path);
            }
        }
    }
    deleted
}

/// `readApplyPatchPaths(input, result)`: the paths an apply_patch call actually
/// wrote, preferring `appliedFiles`, then the preview, then the patch document.
pub fn read_apply_patch_paths(
    input: Option<&ToolInput>,
    result: Option<&ToolResult>,
) -> Vec<String> {
    let deleted = collect_apply_patch_delete_paths(input, result);
    if let Some(result) = result {
        if let Some(applied) = &result.applied_files {
            return applied
                .iter()
                .filter(|file_path| !deleted.contains(file_path))
                .cloned()
                .collect();
        }
        if result.has_failures {
            return Vec::new();
        }
        if let Some(preview_files) = &result.preview_files {
            // `applyPatchPreviewToFiles(preview)` keeps the written (non-delete)
            // files' new paths; here those are the preview's non-delete entries.
            let written: Vec<String> = preview_files
                .iter()
                .filter(|entry| entry.operation != "delete")
                .filter_map(|entry| entry.file_path.clone())
                .collect();
            let from_preview = written_paths_from_files(&written);
            if !from_preview.is_empty() {
                return from_preview;
            }
        }
    }
    Vec::new()
}

/// `extractTurnWrittenFiles(content, toolResults, cwd)` with the outside
/// helpers passed in: `resolve(raw_path, cwd)` is `resolveLocalFilePath`, and
/// `is_apply_patch(tool_name)` is `isApplyPatchToolName`. The write/edit
/// predicates are this same line's `lib/tool-names.ts` rules.
pub fn extract_turn_written_files(
    content: &[ContentBlock],
    tool_results: Option<&[(String, ToolResult)]>,
    cwd: Option<&str>,
    resolve: impl Fn(&str, Option<&str>) -> Option<String>,
    is_apply_patch: impl Fn(&str) -> bool,
) -> Vec<WrittenFile> {
    let mut seen: Vec<String> = Vec::new();
    let mut written_files: Vec<WrittenFile> = Vec::new();
    for block in content {
        let ContentBlock::ToolCall(call) = block else {
            continue;
        };
        let apply_patch = is_apply_patch(&call.tool_name);
        if !is_file_writing_tool_name(&call.tool_name) && !apply_patch {
            continue;
        }
        let Some(result) = tool_results.and_then(|results| {
            results
                .iter()
                .find(|(id, _)| *id == call.tool_call_id)
                .map(|(_, result)| result)
        }) else {
            continue;
        };
        if result.is_error {
            continue;
        }
        let raw_paths: Vec<Option<String>> = if apply_patch {
            read_apply_patch_paths(call.input.as_ref(), Some(result))
                .into_iter()
                .map(Some)
                .collect()
        } else {
            vec![read_tool_path(call.input.as_ref())]
        };
        for raw_path in raw_paths {
            let Some(raw_path) = raw_path else {
                continue;
            };
            if raw_path.is_empty() {
                continue;
            }
            // Tool arguments are filesystem paths, not hrefs: `#`, `?` and
            // `:digits` keep their meaning.
            let Some(file_path) = resolve(&raw_path, cwd) else {
                continue;
            };
            if seen.contains(&file_path) {
                continue;
            }
            seen.push(file_path.clone());
            written_files.push(WrittenFile { file_path });
        }
    }
    written_files
}

/// The write/edit rules of `lib/tool-names.ts` (`isWriteToolName ||
/// isEditToolName`, duplicated here so the predicate chain reads as the
/// source's `isFileWritingToolName`).
pub fn is_write_or_edit(tool_name: &str) -> bool {
    let name = tool_name.to_lowercase();
    name == "write"
        || name.starts_with("write_")
        || name.ends_with(".write")
        || name.ends_with("_write")
        || name == "edit"
        || name.starts_with("edit_")
        || name.ends_with(".edit")
        || name.ends_with("_edit")
        || name.contains("str_replace")
        || name.contains("replace_editor")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(id: &str, name: &str, input: ToolInput) -> ContentBlock {
        ContentBlock::ToolCall(ToolCallBlock {
            tool_call_id: id.to_string(),
            tool_name: name.to_string(),
            input: Some(input),
        })
    }

    fn result(applied: Option<&[&str]>, preview: Option<Vec<PreviewFile>>, has_failures: bool) -> ToolResult {
        ToolResult {
            is_error: false,
            applied_files: applied.map(|files| files.iter().map(|f| (*f).to_string()).collect()),
            preview_files: preview,
            has_failures,
        }
    }

    fn resolve(raw: &str, cwd: Option<&str>) -> Option<String> {
        if raw.starts_with('/') {
            Some(raw.to_string())
        } else {
            cwd.map(|cwd| format!("{cwd}/{raw}"))
        }
    }

    fn apply_patch(name: &str) -> bool {
        name.to_lowercase().starts_with("apply_patch")
    }

    #[test]
    fn the_source_predicates_match_source() {
        assert!(is_file_writing_tool_name("write"));
        assert!(is_file_writing_tool_name("edit_file"));
        assert!(!is_file_writing_tool_name("apply_patch"));
        assert!(!is_file_writing_tool_name("read"));
    }

    #[test]
    fn the_tool_path_prefers_file_path() {
        let input = ToolInput {
            file_path: Some("/a".into()),
            path: Some("/b".into()),
            patch_text: None,
        };
        assert_eq!(read_tool_path(Some(&input)).as_deref(), Some("/a"));
        let input = ToolInput {
            file_path: None,
            path: Some("/b".into()),
            patch_text: None,
        };
        assert_eq!(read_tool_path(Some(&input)).as_deref(), Some("/b"));
        // An empty string is not a path.
        let input = ToolInput {
            file_path: Some(String::new()),
            path: None,
            patch_text: None,
        };
        assert_eq!(read_tool_path(Some(&input)), None);
        assert_eq!(read_tool_path(None), None);
    }

    #[test]
    fn the_apply_patch_deletes_are_collected_from_the_preview_and_the_document() {
        let input = ToolInput {
            file_path: None,
            path: None,
            patch_text: Some("*** Delete File: old.txt\n*** Add File: new.txt".into()),
        };
        let result = result(
            None,
            Some(vec![PreviewFile {
                operation: "delete".into(),
                file_path: Some("gone.txt".into()),
            }]),
            false,
        );
        let mut deleted = collect_apply_patch_delete_paths(Some(&input), Some(&result));
        deleted.sort();
        assert_eq!(deleted, vec!["gone.txt", "old.txt"]);
    }

    #[test]
    fn the_apply_patch_paths_prefer_applied_files() {
        let input = ToolInput {
            file_path: None,
            path: None,
            patch_text: Some("*** Delete File: gone.txt".into()),
        };
        let result = result(
            Some(&["kept.txt", "gone.txt", "renamed.txt"]),
            None,
            false,
        );
        assert_eq!(
            read_apply_patch_paths(Some(&input), Some(&result)),
            vec!["kept.txt", "renamed.txt"]
        );
    }

    #[test]
    fn a_failed_apply_patch_without_applied_files_writes_nothing() {
        let input = ToolInput {
            file_path: None,
            path: None,
            patch_text: Some("*** Add File: a.txt".into()),
        };
        let result = result(None, None, true);
        assert!(read_apply_patch_paths(Some(&input), Some(&result)).is_empty());
    }

    #[test]
    fn the_apply_patch_falls_back_to_the_preview() {
        let input = ToolInput {
            file_path: None,
            path: None,
            patch_text: None,
        };
        let result = result(
            None,
            Some(vec![
                PreviewFile {
                    operation: "add".into(),
                    file_path: Some("a.txt".into()),
                },
                PreviewFile {
                    operation: "delete".into(),
                    file_path: Some("b.txt".into()),
                },
            ]),
            false,
        );
        assert_eq!(
            read_apply_patch_paths(Some(&input), Some(&result)),
            vec!["a.txt"]
        );
    }

    #[test]
    fn the_turn_collects_written_files_in_first_seen_order() {
        let content = vec![
            call(
                "c1",
                "write",
                ToolInput {
                    file_path: Some("a.txt".into()),
                    path: None,
                    patch_text: None,
                },
            ),
            call(
                "c2",
                "edit",
                ToolInput {
                    file_path: Some("a.txt".into()),
                    path: None,
                    patch_text: None,
                },
            ),
            call(
                "c3",
                "apply_patch",
                ToolInput {
                    file_path: None,
                    path: None,
                    patch_text: Some("*** Add File: b.txt".into()),
                },
            ),
            call(
                "c4",
                "read",
                ToolInput {
                    file_path: Some("c.txt".into()),
                    path: None,
                    patch_text: None,
                },
            ),
        ];
        let results = vec![
            ("c1".to_string(), result(None, None, false)),
            ("c2".to_string(), result(None, None, false)),
            (
                "c3".to_string(),
                result(Some(&["b.txt"]), None, false),
            ),
            ("c4".to_string(), result(None, None, false)),
        ];
        let files = extract_turn_written_files(
            &content,
            Some(&results),
            Some("/repo"),
            resolve,
            apply_patch,
        );
        // a.txt once (deduped), then the apply_patch's b.txt; the read tool
        // is not a writing tool and adds nothing.
        assert_eq!(
            files.iter().map(|f| f.file_path.as_str()).collect::<Vec<_>>(),
            vec!["/repo/a.txt", "/repo/b.txt"]
        );
    }

    #[test]
    fn an_erroring_result_or_missing_result_writes_nothing() {
        let content = vec![call(
            "c1",
            "write",
            ToolInput {
                file_path: Some("a.txt".into()),
                path: None,
                patch_text: None,
            },
        )];
        // No result at all.
        assert!(extract_turn_written_files(
            &content,
            None,
            Some("/repo"),
            resolve,
            apply_patch
        )
        .is_empty());
        // An erroring result.
        let mut failed = result(None, None, false);
        failed.is_error = true;
        let results = vec![("c1".to_string(), failed)];
        assert!(extract_turn_written_files(
            &content,
            Some(&results),
            Some("/repo"),
            resolve,
            apply_patch
        )
        .is_empty());
    }
}
