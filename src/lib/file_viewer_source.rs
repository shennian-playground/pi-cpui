//! Translated from pi-web lib/file-viewer-source.ts.
//!
//! What the text file viewer shows for a loaded file, and the line boxes its
//! source and diff views share. React `CSSProperties` values are translated as
//! plain style structs; the decisions are pure.

use crate::lib::delimited_table::is_delimited_table_path;
use crate::lib::file_links::FileLineRange;
use crate::lib::file_types::HTML_PREVIEW_MAX_BYTES;
use crate::lib::file_viewer_state::FileViewerDisplayMode;

pub const SOURCE_HIGHLIGHT_MAX_LINES: usize = 1_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileCodeStyle {
    pub font_family: &'static str,
    pub font_weight: &'static str,
    pub font_size: f64,
    pub line_height: f64,
}

pub const FILE_CODE_STYLE: FileCodeStyle = FileCodeStyle {
    font_family: "var(--font-mono)",
    font_weight: "var(--font-mono-weight)",
    font_size: 13.0,
    line_height: 1.6,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileLineNumberStyle {
    pub width: f64,
    pub min_width: f64,
    pub padding: &'static str,
    pub text_align: &'static str,
    pub color: &'static str,
    pub background: &'static str,
    pub border_right: &'static str,
    pub font_family: &'static str,
    pub font_weight: &'static str,
    pub font_size: f64,
    pub font_style: &'static str,
    pub font_variant_numeric: &'static str,
    pub line_height: &'static str,
    pub user_select: &'static str,
    pub flex_shrink: f64,
    pub vertical_align: &'static str,
}

pub const FILE_LINE_NUMBER_STYLE: FileLineNumberStyle = FileLineNumberStyle {
    width: 48.0,
    min_width: 48.0,
    padding: "0 10px",
    text_align: "right",
    color: "var(--text-dim)",
    background: "var(--bg-panel)",
    border_right: "1px solid var(--border)",
    font_family: "var(--font-mono)",
    font_weight: "var(--font-mono-weight)",
    font_size: 11.0,
    font_style: "normal",
    font_variant_numeric: "tabular-nums",
    line_height: "20.8px",
    user_select: "none",
    flex_shrink: 0.0,
    vertical_align: "top",
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilePinnedLineNumberStyle {
    pub base: FileLineNumberStyle,
    pub position: &'static str,
    pub left: f64,
    pub z_index: i32,
}

pub const FILE_PINNED_LINE_NUMBER_STYLE: FilePinnedLineNumberStyle = FilePinnedLineNumberStyle {
    base: FILE_LINE_NUMBER_STYLE,
    position: "sticky",
    left: 0.0,
    z_index: 1,
};

/// Two columns that still hold about 25 characters of code beside the gutter.
pub const SPLIT_DIFF_MIN_WIDTH: f64 = 520.0;

/// `sourceLineClassName`: a row among the linked lines is marked.
pub fn source_line_class_name(line_number: usize, target_lines: Option<FileLineRange>) -> &'static str {
    match target_lines {
        Some(range) if line_number >= range.start as usize && line_number <= range.end as usize => {
            "file-source-line is-link-target"
        }
        _ => "file-source-line",
    }
}

/// What `/api/files?type=read` answered, as far as the views go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFileData {
    pub content: String,
    pub language: String,
    pub size: u64,
    pub truncated: bool,
    pub binary: bool,
}

/// `fileHasPreview`: a table, an HTML file up to the preview limit, or an
/// untruncated Markdown file.
pub fn file_has_preview(
    data: Option<&SourceFileData>,
    is_html: bool,
    is_markdown: bool,
    is_delimited_table: bool,
) -> bool {
    is_delimited_table
        || (if is_html {
            data.map(|data| !data.truncated || data.size <= HTML_PREVIEW_MAX_BYTES).unwrap_or(false)
        } else {
            is_markdown && data.map(|data| !data.truncated).unwrap_or(false)
        })
}

/// The file's kind and the view it is shown in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileSourceView {
    pub is_binary: bool,
    pub is_delimited_table: bool,
    pub language: String,
    pub is_html: bool,
    pub is_markdown: bool,
    pub has_preview: bool,
    pub effective_display_mode: FileViewerDisplayMode,
    pub use_lightweight_source: bool,
}

/// `fileSourceView`.
pub fn file_source_view(
    data: Option<&SourceFileData>,
    file_path: &str,
    display_mode: FileViewerDisplayMode,
    has_git_diff: bool,
    is_deleted_diff: bool,
    line_count: usize,
) -> FileSourceView {
    let is_binary = data.map(|data| data.binary).unwrap_or(false);
    let is_delimited_table = !is_binary && is_delimited_table_path(file_path);
    let language = data.map(|data| data.language.clone()).unwrap_or_else(|| "text".to_string());
    let is_html = !is_binary && language == "html";
    let is_markdown = !is_binary && language == "markdown";
    let has_preview = file_has_preview(data, is_html, is_markdown, is_delimited_table);
    let effective_display_mode = if is_deleted_diff { FileViewerDisplayMode::Diff } else { display_mode };
    let use_lightweight_source = line_count > SOURCE_HIGHLIGHT_MAX_LINES
        && !(effective_display_mode == FileViewerDisplayMode::Diff && has_git_diff)
        && !(effective_display_mode == FileViewerDisplayMode::Preview && has_preview);
    FileSourceView {
        is_binary,
        is_delimited_table,
        language,
        is_html,
        is_markdown,
        has_preview,
        effective_display_mode,
        use_lightweight_source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(language: &str, size: u64, truncated: bool, binary: bool) -> SourceFileData {
        SourceFileData { content: "x".into(), language: language.into(), size, truncated, binary }
    }

    #[test]
    fn line_class_marks_the_link_range() {
        let range = FileLineRange { start: 3, end: 5 };
        assert_eq!(source_line_class_name(2, Some(range)), "file-source-line");
        assert_eq!(source_line_class_name(3, Some(range)), "file-source-line is-link-target");
        assert_eq!(source_line_class_name(5, Some(range)), "file-source-line is-link-target");
        assert_eq!(source_line_class_name(6, Some(range)), "file-source-line");
        assert_eq!(source_line_class_name(3, None), "file-source-line");
    }

    #[test]
    fn preview_rules_match_source() {
        let markdown = data("markdown", 10, false, false);
        assert!(file_has_preview(Some(&markdown), false, true, false));
        assert!(!file_has_preview(Some(&data("markdown", 10, true, false)), false, true, false));
        assert!(!file_has_preview(None, false, true, false));
        assert!(file_has_preview(Some(&data("html", 10, true, false)), true, false, false));
        assert!(!file_has_preview(
            Some(&data("html", HTML_PREVIEW_MAX_BYTES + 1, true, false)),
            true,
            false,
            false
        ));
        assert!(file_has_preview(None, false, false, true));
    }

    #[test]
    fn source_view_detects_kinds_and_deleted_diffs() {
        let view = file_source_view(None, "a.md", FileViewerDisplayMode::Source, false, false, 5);
        assert_eq!(view.language, "text");
        assert!(!view.is_markdown);
        let view = file_source_view(Some(&data("markdown", 5, false, false)), "a.md", FileViewerDisplayMode::Source, false, false, 5);
        assert!(view.is_markdown);
        assert!(view.has_preview);
        let view = file_source_view(Some(&data("rust", 5, false, true)), "a.csv", FileViewerDisplayMode::Preview, false, true, 5);
        assert!(view.is_binary);
        assert!(!view.is_delimited_table);
        assert_eq!(view.effective_display_mode, FileViewerDisplayMode::Diff);
    }

    #[test]
    fn lightweight_source_applies_past_the_line_cap() {
        let view = file_source_view(Some(&data("text", 5, false, false)), "a.txt", FileViewerDisplayMode::Source, false, false, 1001);
        assert!(view.use_lightweight_source);
        let diff = file_source_view(Some(&data("text", 5, false, false)), "a.txt", FileViewerDisplayMode::Diff, true, false, 1001);
        assert!(!diff.use_lightweight_source);
        let preview = file_source_view(Some(&data("markdown", 5, false, false)), "a.md", FileViewerDisplayMode::Preview, false, false, 1001);
        assert!(!preview.use_lightweight_source);
        let plain = file_source_view(Some(&data("text", 5, false, false)), "a.txt", FileViewerDisplayMode::Source, false, false, 1000);
        assert!(!plain.use_lightweight_source);
    }

    #[test]
    fn styles_match_source_values() {
        assert_eq!(FILE_CODE_STYLE.font_size, 13.0);
        assert_eq!(FILE_CODE_STYLE.line_height, 1.6);
        assert_eq!(FILE_LINE_NUMBER_STYLE.width, 48.0);
        assert_eq!(FILE_LINE_NUMBER_STYLE.line_height, "20.8px");
        assert_eq!(FILE_PINNED_LINE_NUMBER_STYLE.position, "sticky");
        assert_eq!(FILE_PINNED_LINE_NUMBER_STYLE.z_index, 1);
        assert_eq!(SPLIT_DIFF_MIN_WIDTH, 520.0);
        assert_eq!(SOURCE_HIGHLIGHT_MAX_LINES, 1000);
    }
}
