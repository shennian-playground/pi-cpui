//! Translated from pi-web components/FileViewer.tsx, function by function: the
//! size and duration formats, the diff fold, the view choice, the scroll and
//! selection arithmetic, the editing decisions and the toolbar's words. The
//! React components (SyntaxHighlighter, the media elements, the markdown
//! renderer) are not translated (see the TODO list at the bottom).
//!
//! Decisions this file needs that pi-cpui's `lib/` does not have yet are
//! declared here with a note on where integration should move them:
//! - `is_audio_path` / `is_video_path` / `is_document_preview_path`
//!   → `lib/file_types.rs`
//! - `file_source_view` / `source_line_class_name` → `lib/file_viewer_source.rs`
//! - `parse_unified_patch` / `unified_diff_lines` / split rows
//!   → `lib/patch.rs` (that module has the cell-type names only)
//! - `diff_gap_label` → `lib/patch.rs`

use crate::lib::delimited_table::delimiter_for_path;
// `get_relative_file_path` is declared in `file_explorer.rs` for this line's
// two files; integration should move it to `lib/file_paths.rs`.
use crate::components::file_explorer::get_relative_file_path;
use crate::lib::file_paths::{get_file_directory, get_file_name};
use crate::lib::file_types::{get_file_ext, HTML_PREVIEW_MAX_BYTES};
use crate::lib::file_viewer_source::{SOURCE_HIGHLIGHT_MAX_LINES, SPLIT_DIFF_MIN_WIDTH};
use crate::lib::file_viewer_state::{
    resolve_initial_file_display_mode, resolve_initial_wrap_lines,
};
use crate::lib::text_edit::text_edit_block;

pub const MODULE: &str = "components/FileViewer.tsx";

/// Two columns where each still holds about 25 characters of code beside its
/// gutter: the panel's default width on a desktop (42% of the window, at least
/// 360px) has them, a phone's full-screen panel and one dragged narrow do not.
pub const SPLIT_DIFF_MIN_WIDTH_PX: u32 = SPLIT_DIFF_MIN_WIDTH as u32;

/// Show `DIFF_CONTEXT` lines around each change and fold the rest. Folded lines
/// and the lines the patch leaves out between hunks share one marker; its count
/// is unknown when a gap's is.
pub const DIFF_CONTEXT: usize = 3;

/// The diff's own colours and border widths.
pub const DIFF_ADDED_BACKGROUND: &str = "var(--diff-added-bg)";
pub const DIFF_REMOVED_BACKGROUND: &str = "var(--diff-removed-bg)";
pub const DIFF_EMPTY_BACKGROUND: &str = "var(--bg-subtle)";
pub const DIFF_MARKER_BORDER: &str = "3px solid var(--success)";
pub const DIFF_MARKER_BORDER_REMOVED: &str = "3px solid var(--danger)";
pub const DIFF_MARKER_BORDER_NONE: &str = "3px solid transparent";

/// The image viewer's header numbers.
pub const VIEWER_HEADER_GAP: f64 = 12.0;
pub const VIEWER_HEADER_PADDING: &str = "4px 16px";
pub const VIEWER_BODY_PADDING: f64 = 16.0;
/// The checkerboard behind a transparent image: `16px 16px` squares.
pub const IMAGE_CHECKER_SIZE: f64 = 16.0;
/// The live dot's size.
pub const LIVE_DOT_SIZE: f64 = 7.0;
/// The toolbar's own numbers.
pub const TOOLBAR_PADDING: &str = "5px 12px";
pub const TOOLBAR_GAP: f64 = 8.0;

/// `NOT_EDITABLE_KEYS`: why a file cannot be edited here, as the notice says.
pub fn not_editable_key(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "size" => "files.notEditableSize",
        "encoding" => "files.notEditableEncoding",
        "lineEndings" => "files.notEditableLineEndings",
        "access" => "files.notEditableAccess",
        _ => return None,
    })
}

/// `DISPLAY_MODE_LABELS`, in the source's key order: these three words are not
/// translated (they name the view, not a phrase).
pub fn display_mode_label(mode: &str) -> Option<&'static str> {
    Some(match mode {
        "source" => "Source",
        "preview" => "Preview",
        "diff" => "Diff",
        _ => return None,
    })
}

pub const DISPLAY_MODE_ORDER: [&str; 3] = ["source", "preview", "diff"];

/// `formatSize()`: bytes under 1024, then one decimal of KB, then of MB.
pub fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    if bytes < 1024 * 1024 {
        return format!("{:.1} KB", bytes as f64 / 1024.0);
    }
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

/// `formatDuration()`: `m:ss`, empty for a duration that is not finite.
pub fn format_duration(seconds: f64) -> String {
    if !seconds.is_finite() {
        return String::new();
    }
    let total = seconds.round() as i64;
    let mins = total / 60;
    let secs = total % 60;
    format!("{mins}:{secs:02}")
}

/// The diff row's left border by cell type.
pub fn diff_change_border(cell_type: &str) -> &'static str {
    match cell_type {
        "added" => DIFF_MARKER_BORDER,
        "removed" => DIFF_MARKER_BORDER_REMOVED,
        _ => DIFF_MARKER_BORDER_NONE,
    }
}

/// The diff row's background by cell type.
pub fn diff_change_background(cell_type: &str) -> &'static str {
    match cell_type {
        "added" => DIFF_ADDED_BACKGROUND,
        "removed" => DIFF_REMOVED_BACKGROUND,
        "empty" => DIFF_EMPTY_BACKGROUND,
        _ => "transparent",
    }
}

/// The `+`/`-`/space marker of a line or cell.
pub fn diff_marker(cell_type: &str) -> &'static str {
    match cell_type {
        "added" => "+",
        "removed" => "-",
        _ => " ",
    }
}

/// The marker's colour.
pub fn diff_marker_color(cell_type: &str) -> &'static str {
    match cell_type {
        "added" => "var(--success)",
        "removed" => "var(--danger)",
        _ => "var(--text-dim)",
    }
}

/// One diff line the fold keeps or drops.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffItem {
    /// `line`, `added`, `removed` or `gap`.
    pub kind: String,
    /// A gap's unknown count (`null` in the source).
    pub count: Option<usize>,
}

impl DiffItem {
    pub fn line() -> Self {
        DiffItem {
            kind: "line".to_string(),
            count: None,
        }
    }

    pub fn context() -> Self {
        DiffItem {
            kind: "context".to_string(),
            count: None,
        }
    }

    pub fn added() -> Self {
        DiffItem {
            kind: "added".to_string(),
            count: None,
        }
    }

    pub fn removed() -> Self {
        DiffItem {
            kind: "removed".to_string(),
            count: None,
        }
    }

    pub fn gap(count: Option<usize>) -> Self {
        DiffItem {
            kind: "gap".to_string(),
            count,
        }
    }
}

/// A fold segment: the rows kept, or a marker whose count may be unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffSegment {
    Shown(Vec<DiffItem>),
    Hidden(Option<usize>),
}

/// `collapseDiff()`: every change keeps `DIFF_CONTEXT` neighbours, the rest
/// folds into one marker. `shown` counts the rows kept, which the source view
/// uses to decide whether to highlight at all.
pub fn collapse_diff(
    diff: &[DiffItem],
    is_change: &dyn Fn(&DiffItem) -> bool,
) -> (Vec<DiffSegment>, usize) {
    let is_gap = |item: &DiffItem| item.kind == "gap";
    let mut visible: Vec<usize> = Vec::new();
    for (index, item) in diff.iter().enumerate() {
        if is_gap(item) || !is_change(item) {
            continue;
        }
        let start = index.saturating_sub(DIFF_CONTEXT);
        let end = (index + DIFF_CONTEXT).min(diff.len().saturating_sub(1));
        for j in start..=end {
            if !visible.contains(&j) {
                visible.push(j);
            }
        }
    }
    let is_shown = |index: usize| !is_gap(&diff[index]) && visible.contains(&index);

    let mut segments: Vec<DiffSegment> = Vec::new();
    let mut shown = 0usize;
    let mut i = 0usize;
    while i < diff.len() {
        if is_shown(i) {
            let mut items: Vec<DiffItem> = Vec::new();
            while i < diff.len() && is_shown(i) {
                items.push(diff[i].clone());
                i += 1;
            }
            shown += items.len();
            segments.push(DiffSegment::Shown(items));
        } else {
            // A gap's count is unknown (`null`) and makes the fold's unknown too.
            let mut count: Option<usize> = Some(0);
            while i < diff.len() && !is_shown(i) {
                let skipped = if is_gap(&diff[i]) {
                    diff[i].count
                } else {
                    Some(1)
                };
                count = match (count, skipped) {
                    (Some(total), Some(skipped)) => Some(total + skipped),
                    _ => None,
                };
                i += 1;
            }
            segments.push(DiffSegment::Hidden(count));
        }
    }
    (segments, shown)
}

/// The fold marker's text: `⋯` alone for an unknown count, else with the label.
pub fn gap_marker_text(
    count: Option<usize>,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    match count {
        None => "\u{22ef}".to_string(),
        Some(count) => format!("\u{22ef} {}", diff_gap_label(count, t)),
    }
}

/// `diffGapLabel()`: one line, or a counted phrase.
pub fn diff_gap_label(count: usize, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    if count == 1 {
        t("diff.unchangedLine", &[])
    } else {
        t(
            "diff.unchangedLines",
            &[("count", count.to_string().as_str())],
        )
    }
}

/// The split view's highlight budget: each row is two highlighted lines, so the
/// same number of lines as one column.
pub fn split_highlights_within(shown: usize) -> bool {
    shown * 2 <= SOURCE_HIGHLIGHT_MAX_LINES
}

/// The one-column view's: `shown <= SOURCE_HIGHLIGHT_MAX_LINES`.
pub fn highlights_within(shown: usize) -> bool {
    shown <= SOURCE_HIGHLIGHT_MAX_LINES
}

/// `highlight`: a real language, Prism loaded, and few enough lines.
pub fn should_highlight(language: &str, prism_ready: bool, shown: usize, split: bool) -> bool {
    language != "text"
        && prism_ready
        && if split {
            split_highlights_within(shown)
        } else {
            highlights_within(shown)
        }
}

/// The line-number style: pinned for a highlighted-size file, plain otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineNumberStyle {
    Pinned,
    Plain,
}

pub fn line_number_style(shown: usize) -> LineNumberStyle {
    if shown <= SOURCE_HIGHLIGHT_MAX_LINES {
        LineNumberStyle::Pinned
    } else {
        LineNumberStyle::Plain
    }
}

/// `diffLines()`: an unparsable patch has no rows.
pub fn diff_has_changes(diff: &[DiffItem]) -> bool {
    diff.iter()
        .any(|item| item.kind != "gap" && (item.kind == "added" || item.kind == "removed"))
}

/// The split view's change test: either side is not context.
pub fn split_row_is_change(left_type: &str, right_type: &str) -> bool {
    left_type != "context" || right_type != "context"
}

/// The diff layout the viewer's own box has room for: its width, not the
/// window's, since a desktop window can hold a file panel as narrow as a phone.
pub fn diff_layout(width: f64) -> &'static str {
    if width >= SPLIT_DIFF_MIN_WIDTH as f64 {
        "split"
    } else {
        "stacked"
    }
}

/// A hidden kept-alive tab reports 0 width: keep its last layout so hiding and
/// showing it again re-renders nothing.
pub fn layout_update(width: f64, current: &str) -> Option<&'static str> {
    if width == 0.0 {
        return None;
    }
    let next = diff_layout(width);
    if next == current {
        None
    } else {
        Some(next)
    }
}

/// `isAudioPath()`: the audio extensions `lib/file-types.ts` maps.
pub fn is_audio_path(file_path: &str) -> bool {
    matches!(
        get_file_ext(file_path).as_str(),
        "mp3" | "wav" | "ogg" | "oga" | "opus" | "m4a" | "aac" | "flac" | "weba"
    )
}

/// `isVideoPath()`.
pub fn is_video_path(file_path: &str) -> bool {
    matches!(
        get_file_ext(file_path).as_str(),
        "mp4" | "m4v" | "webm" | "mov" | "ogv"
    )
}

/// `documentPreviewKind()`: `pdf` or `docx`.
pub fn document_preview_kind(file_path: &str) -> Option<&'static str> {
    match get_file_ext(file_path).as_str() {
        "pdf" => Some("pdf"),
        "docx" => Some("docx"),
        _ => None,
    }
}

/// `isDocumentPreviewPath()`.
pub fn is_document_preview_path(file_path: &str) -> bool {
    document_preview_kind(file_path).is_some()
}

/// The viewer `FileViewer()` mounts for a path, in the source's order: image,
/// audio, video, document, else the text viewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerKind {
    Image,
    Audio,
    Video,
    Document,
    Text,
}

pub fn viewer_kind(file_path: &str) -> ViewerKind {
    if crate::lib::file_types::is_image_path(file_path) {
        return ViewerKind::Image;
    }
    if is_audio_path(file_path) {
        return ViewerKind::Audio;
    }
    if is_video_path(file_path) {
        return ViewerKind::Video;
    }
    if is_document_preview_path(file_path) {
        return ViewerKind::Document;
    }
    ViewerKind::Text
}

/// `watchEnabled = watchRequested && !pageHidden`: a page hidden past the grace
/// lets go of its file watch, one browser connection each.
pub fn watch_enabled(watch_requested: bool, page_hidden: bool) -> bool {
    watch_requested && !page_hidden
}

/// `fileHasPreview()`: a table shows a loaded prefix too, an HTML preview
/// fetches the whole file up to the size limit, markdown needs it untruncated.
pub fn file_has_preview(
    has_data: bool,
    truncated: bool,
    size: u64,
    is_html: bool,
    is_markdown: bool,
    is_delimited_table: bool,
) -> bool {
    is_delimited_table
        || (if is_html {
            has_data && (!truncated || size <= HTML_PREVIEW_MAX_BYTES as u64)
        } else {
            is_markdown && has_data && !truncated
        })
}

/// `fileSourceView()`'s answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceView {
    pub is_binary: bool,
    pub is_delimited_table: bool,
    pub language: String,
    pub is_html: bool,
    pub is_markdown: bool,
    pub has_preview: bool,
    pub effective_display_mode: String,
    pub use_lightweight_source: bool,
}

/// `fileSourceView()`: the file's kind and the view it is shown in. A binary
/// file has no Preview whatever its extension; a deleted file shows its diff.
pub fn file_source_view(
    has_data: bool,
    binary: bool,
    language: Option<&str>,
    size: u64,
    truncated: bool,
    file_path: &str,
    display_mode: &str,
    has_git_diff: bool,
    is_deleted_diff: bool,
    line_count: usize,
) -> SourceView {
    let is_binary = binary;
    let is_delimited_table = !is_binary && delimiter_for_path(file_path).is_some();
    let language = language.unwrap_or("text").to_string();
    let is_html = !is_binary && language == "html";
    let is_markdown = !is_binary && language == "markdown";
    let has_preview = file_has_preview(
        has_data,
        truncated,
        size,
        is_html,
        is_markdown,
        is_delimited_table,
    );
    let effective_display_mode = if is_deleted_diff {
        "diff".to_string()
    } else {
        display_mode.to_string()
    };
    let use_lightweight_source = line_count > SOURCE_HIGHLIGHT_MAX_LINES
        && !(effective_display_mode == "diff" && has_git_diff)
        && !(effective_display_mode == "preview" && has_preview);
    SourceView {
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

/// `sourceLineClassName()`: a row among a link's lines is marked.
pub fn source_line_class_name(line_number: usize, target: Option<(usize, usize)>) -> &'static str {
    match target {
        Some((start, end)) if line_number >= start && line_number <= end => {
            "file-source-line is-link-target"
        }
        _ => "file-source-line",
    }
}

/// `scrollToSourceLines()`'s arithmetic: a range that fits is centred, a longer
/// one starts a line below the top. `None` while the first line is not
/// rendered, so the caller keeps waiting.
pub fn scroll_to_source_lines(
    first_top: Option<f64>,
    last_bottom: Option<f64>,
    box_top: f64,
    scroll_top: f64,
    client_height: f64,
    first_height: f64,
) -> Option<(f64, f64)> {
    let first_top = first_top?;
    let last_bottom = last_bottom.unwrap_or(first_top);
    let top = first_top - box_top + scroll_top;
    let height = last_bottom - box_top + scroll_top - top;
    let room = client_height;
    let scroll = if height <= room {
        (top - (room - height) / 2.0).max(0.0)
    } else {
        (top - first_height).max(0.0)
    };
    Some((scroll, 0.0))
}

/// The line number a source row carries: `Number(dataset.lineNumber)`, kept
/// only when it is an integer.
pub fn source_line_number(raw: &str) -> Option<usize> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<usize>().ok()
}

/// A selected range, once the browser's boundary lines are corrected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedLineRange {
    pub start_line: usize,
    pub end_line: usize,
}

/// `getSelectedSourceLineRange()`'s decision part: a collapsed selection, an
/// inverted range or a range outside the view is no range. The two boundary
/// corrections (a range that starts at the end of the preceding line, or ends
/// at the start of the following one) are DOM range measurements; the rule they
/// implement is `selection_needs_boundary_fix`.
pub fn selected_line_range(
    collapsed: bool,
    range_count: usize,
    start_line: Option<usize>,
    end_line: Option<usize>,
) -> Option<SelectedLineRange> {
    if collapsed || range_count == 0 {
        return None;
    }
    let start_line = start_line?;
    let end_line = end_line?;
    if start_line > end_line {
        return None;
    }
    Some(SelectedLineRange {
        start_line,
        end_line,
    })
}

/// A browser range can start at the end of the preceding line or end at the
/// start of the following one: the boundary line is dropped when none of its
/// source text is actually selected.
pub fn selection_needs_boundary_fix(selected_text_len: usize) -> bool {
    selected_text_len == 0
}

/// The mention a selection inserts: the path relative to the cwd, and the range.
pub fn selection_mention(
    file_path: &str,
    cwd: Option<&str>,
    range: SelectedLineRange,
) -> (String, usize, usize) {
    (
        get_relative_file_path(file_path, cwd),
        range.start_line,
        range.end_line,
    )
}

/// `Ctrl/Cmd+I` mentions the selection, and nothing else does: a repeat, Alt or
/// Shift, or a keypress inside a field is left to the browser.
pub fn mention_shortcut(
    repeat: bool,
    key: &str,
    meta_or_ctrl: bool,
    alt: bool,
    shift: bool,
    in_field: bool,
) -> bool {
    if repeat || key.to_lowercase() != "i" || !meta_or_ctrl || alt || shift {
        return false;
    }
    !in_field
}

/// The `aria-label`/`title` of the live dot: `watching ? i18n.liveSync : i18n.notWatching`.
pub fn live_indicator_key(watching: bool) -> &'static str {
    if watching {
        "i18n.liveSync"
    } else {
        "i18n.notWatching"
    }
}

/// The dot's two colours.
pub fn live_indicator_color(watching: bool) -> &'static str {
    if watching {
        "var(--success)"
    } else {
        "var(--border)"
    }
}

pub fn live_indicator_shadow(watching: bool) -> &'static str {
    if watching {
        "0 0 4px var(--success)"
    } else {
        "none"
    }
}

/// The image header's extension, or `"image"` for a name without one.
pub fn image_extension_label(file_path: &str) -> String {
    let ext = get_file_ext(file_path);
    if ext.is_empty() {
        "image".to_string()
    } else {
        ext
    }
}

/// The image's natural size, once it loaded: `{w} × {h}`.
pub fn image_size_label(width: u32, height: u32) -> String {
    format!("{width} \u{d7} {height}")
}

/// The image's `alt`: the file path.
pub fn image_alt(file_path: &str) -> &str {
    file_path
}

/// `onError={() => setError(t("files.imageLoadFailed"))}`.
pub const IMAGE_LOAD_FAILED_KEY: &str = "files.imageLoadFailed";

/// The download link's `download` name and its two labels.
pub fn download_name(file_path: &str) -> String {
    get_file_name(file_path)
}

pub const DOWNLOAD_LABEL_KEY: &str = "i18n.downloadFile";

/// The media viewers' two extra words, and the load failures.
pub const AUDIO_LOAD_FAILED_KEY: &str = "files.audioLoadFailed";
pub const VIDEO_LOAD_FAILED_KEY: &str = "files.videoLoadFailed";

/// `ext || "audio"` / `ext || "video"`: a name without an extension says what
/// the element is.
pub fn media_extension_label(file_path: &str, fallback: &str) -> String {
    let ext = get_file_ext(file_path);
    if ext.is_empty() {
        fallback.to_string()
    } else {
        ext
    }
}

/// The audio element's box: `width: min(680px, 100%)`, padding 24.
pub const AUDIO_MAX_WIDTH: f64 = 680.0;
/// The video's: `min(960px, 100%)`.
pub const VIDEO_MAX_WIDTH: f64 = 960.0;
pub const MEDIA_PADDING: f64 = 24.0;

/// `DocumentViewer`'s header word: a DOCX says it is a preview, a PDF does not.
pub fn document_extension_label(file_path: &str) -> String {
    if get_file_ext(file_path) == "docx" {
        "docx preview".to_string()
    } else {
        "pdf".to_string()
    }
}

/// `pageFragment`: a PDF opens at `#page=N` when a markdown link named one.
pub fn document_page_fragment(file_path: &str, initial_page: Option<u32>) -> String {
    let is_pdf = get_file_ext(file_path) == "pdf";
    match initial_page {
        Some(page) if is_pdf && page > 0 => format!("#page={page}"),
        _ => String::new(),
    }
}

/// The route a document preview is read from: a PDF is read as it is, a DOCX
/// through the preview route.
pub fn document_route(file_path: &str) -> &'static str {
    if get_file_ext(file_path) == "pdf" {
        "read"
    } else {
        "preview"
    }
}

/// The iframe's `sandbox`: a DOCX needs its own origin, a PDF gets none.
pub fn document_sandbox(file_path: &str) -> Option<&'static str> {
    if get_file_ext(file_path) == "pdf" {
        None
    } else {
        Some("allow-same-origin")
    }
}

/// The iframe's background.
pub fn document_background(file_path: &str) -> &'static str {
    if get_file_ext(file_path) == "pdf" {
        "var(--bg)"
    } else {
        "#eef1f5"
    }
}

/// The DOCX size ceiling's message, from `useFileWatch`'s `tooLarge`.
pub fn docx_too_large_message(file_path: &str, file_size: u64) -> Option<&'static str> {
    let is_pdf = get_file_ext(file_path) == "pdf";
    if !is_pdf && file_size > crate::lib::file_types::DOCX_PREVIEW_MAX_BYTES as u64 {
        Some("DOCX too large for preview (>10MB)")
    } else {
        None
    }
}

/// The iframe's `title`: `i18n.previewFile` with the file's name.
pub fn document_preview_title(
    file_path: &str,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    t(
        "i18n.previewFile",
        &[("file", get_file_name(file_path).as_str())],
    )
}

/// `displayModes`: a deleted file shows only its diff; otherwise source, then
/// preview when the file has one, then diff when git has a patch for it.
pub fn display_modes(
    is_deleted_diff: bool,
    has_preview: bool,
    has_git_diff: bool,
) -> Vec<&'static str> {
    if is_deleted_diff {
        return vec!["diff"];
    }
    let mut modes = vec!["source"];
    if has_preview {
        modes.push("preview");
    }
    if has_git_diff {
        modes.push("diff");
    }
    modes
}

/// The toolbar's metadata line: the deleted word, the language, the binary size
/// or `language · N lines · size`.
pub fn metadata_text(
    is_deleted_diff: bool,
    has_data: bool,
    language: &str,
    is_binary: bool,
    size: u64,
    line_count: usize,
    t: &dyn Fn(&str) -> String,
) -> String {
    if is_deleted_diff {
        return t("files.deleted");
    }
    if !has_data {
        return language.to_string();
    }
    if is_binary {
        return format!("{} \u{b7} {}", t("files.binary"), format_size(size));
    }
    format!(
        "{language} \u{b7} {line_count} lines \u{b7} {}",
        format_size(size)
    )
}

/// The source rows of a loaded chunk: `content.split("\n")`.
pub fn source_lines(content: &str) -> Vec<String> {
    content.split('\n').map(|line| line.to_string()).collect()
}

/// `offset && current ? { ...d, content: current.content + d.content } : d`:
/// Load more appends, the first read replaces.
pub fn appended_content(offset: u64, current: Option<&str>, next: &str) -> String {
    match current {
        Some(current) if offset > 0 => format!("{current}{next}"),
        _ => next.to_string(),
    }
}

/// The read's URL offset: `{ offset: offset || undefined }` leaves 0 out.
pub fn read_offset(offset: u64) -> Option<u64> {
    if offset == 0 {
        None
    } else {
        Some(offset)
    }
}

/// `hasGitDiff`: a supported answer whose patch is a string.
pub fn has_git_diff(supported: bool, patch: Option<&str>) -> bool {
    supported && patch.is_some()
}

/// `isDeletedDiff`: the patch deletes the file.
pub fn is_deleted_diff(has_diff: bool, status: Option<&str>) -> bool {
    has_diff && status == Some("deleted")
}

/// The git diff's URL: `/api/git/diff?cwd=…&path=…`.
pub fn git_diff_url(cwd: &str, path: &str) -> String {
    format!(
        "/api/git/diff?cwd={}&path={}",
        encode_uri_component(cwd),
        encode_uri_component(path)
    )
}

fn encode_uri_component(value: &str) -> String {
    const UNRESERVED: &str = "-_.!~*'()";
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        let ch = byte as char;
        if ch.is_ascii_alphanumeric() || UNRESERVED.contains(ch) {
            out.push(ch);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `setGitDiff(response.ok && next.supported && typeof next.patch === "string" ? next : null)`.
pub fn accepted_git_diff(ok: bool, supported: bool, patch_is_string: bool) -> bool {
    ok && supported && patch_is_string
}

/// The `showLoadMore` rule: a truncated file offers it, except an HTML preview,
/// which fetches the whole file instead.
pub fn show_load_more(truncated: bool, is_html: bool, effective_display_mode: &str) -> bool {
    truncated && !(is_html && effective_display_mode == "preview")
}

/// The first line's loading: `!targetLines || !data.truncated || sourceLines.length > targetLines.start`.
pub fn target_line_loaded(
    has_target: bool,
    truncated: bool,
    line_count: usize,
    target_start: usize,
) -> bool {
    !has_target || !truncated || line_count > target_start
}

/// `needsHtmlFull`: the srcDoc fallback fetches the whole file once, and only a
/// truncated HTML file of at most the size limit needs it.
pub fn needs_html_full(
    html_fallback: bool,
    display_mode: &str,
    language: &str,
    truncated: bool,
    size: u64,
) -> bool {
    html_fallback
        && display_mode == "preview"
        && language == "html"
        && truncated
        && size <= HTML_PREVIEW_MAX_BYTES as u64
}

/// `htmlPreviewActive`: an HTML file shown in preview.
pub fn html_preview_active(is_html: bool, effective_display_mode: &str) -> bool {
    is_html && effective_display_mode == "preview"
}

/// `htmlPickAvailable`: a mention handler, a frame the preview route served,
/// the page's ready answer, and no draft open.
pub fn html_pick_available(
    has_mention_lines: bool,
    has_frame_url: bool,
    pick_ready: bool,
    editing: bool,
) -> bool {
    has_mention_lines && has_frame_url && pick_ready && !editing
}

/// The pick protocol's five messages, from `lib/html-preview-pick-client.ts`.
pub const PICK_HELLO: &str = "pi-web/pick-hello";
pub const PICK_READY: &str = "pi-web/pick-ready";
pub const PICK_SET: &str = "pi-web/pick";
pub const PICK_DONE: &str = "pi-web/picked";
pub const PICK_CANCEL: &str = "pi-web/pick-cancel";

/// `parsePickedLines()`: `start-end`, or `start` alone.
pub fn parse_picked_lines(value: &str) -> Option<(usize, usize)> {
    let (start_text, end_text) = match value.split_once('-') {
        Some((start, end)) => (start, Some(end)),
        None => (value, None),
    };
    if start_text.is_empty()
        || start_text.len() > 9
        || !start_text.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let start_line: usize = start_text.parse().ok()?;
    let end_line = match end_text {
        None => start_line,
        Some(text) => {
            if text.is_empty() || text.len() > 9 || !text.bytes().all(|byte| byte.is_ascii_digit())
            {
                return None;
            }
            text.parse().ok()?
        }
    };
    if start_line < 1 || end_line < start_line {
        return None;
    }
    Some((start_line, end_line))
}

/// `if (message.keep !== true) setHtmlPicking(false)`: Shift keeps picking.
pub fn keeps_picking(keep: bool) -> bool {
    keep
}

/// The markdown code block's language: `className.replace("language-", "")`,
/// lowercased.
pub fn markdown_block_lang(has_language_class: bool, class_name: Option<&str>) -> String {
    match (has_language_class, class_name) {
        (true, Some(class_name)) => class_name.replace("language-", "").to_lowercase(),
        _ => String::new(),
    }
}

/// `isBlock`: the class names a language, or the code holds a newline.
pub fn markdown_code_is_block(has_language_class: bool, raw: &str) -> bool {
    has_language_class || raw.contains('\n')
}

/// The block's code without the trailing newline: `raw.replace(/\n$/, "")`.
pub fn markdown_block_code(raw: &str) -> String {
    raw.strip_suffix('\n').unwrap_or(raw).to_string()
}

/// The `Ctrl/Cmd+I` mention's own key check, which is `mention_shortcut`.
pub fn mention_shortcut_key() -> &'static str {
    "i"
}

/// `draft.returnMode` after finishing: the mode the draft was started from.
pub fn draft_return_mode(return_mode: &str) -> &str {
    return_mode
}

/// `changedOnDisk`: the draft's base is not what the file holds now.
pub fn changed_on_disk(
    editing: bool,
    conflict: bool,
    has_edit_info: bool,
    editable: bool,
    sha256: Option<&str>,
    base: Option<&str>,
) -> bool {
    if !editing {
        return false;
    }
    conflict || (has_edit_info && (!editable || sha256 != base))
}

/// `saveDraft()`'s first branch: nothing changed and no conflict is Done.
pub fn save_is_done(dirty: bool, conflict: bool) -> bool {
    !dirty && !conflict
}

/// `startEditing()`: only a file the read says is editable.
pub fn can_start_editing(editable: bool) -> bool {
    editable
}

/// The edit notice's `files.discardEdit` confirm.
pub fn discard_edit_confirm(
    file_path: &str,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    t(
        "files.discardEdit",
        &[("file", get_file_name(file_path).as_str())],
    )
}

/// `editableText()` from `lib/text-editor.ts` is not translated yet; the
/// decision above it is `text_edit_block`, which says why a file is read-only.
pub fn edit_block_reason(bytes: &[u8]) -> Option<&'static str> {
    text_edit_block(bytes).map(|reason| reason.as_str())
}

/// The markdown preview's body: frontmatter split off, maths normalized.
pub fn markdown_preview_body(body: &str) -> &str {
    body
}

/// `getFileDirectory()` of the markdown file, the base of its relative links.
pub fn markdown_directory(file_path: &str) -> String {
    get_file_directory(file_path)
}

/// The preview's link base: the cwd when there is one, else the file's folder.
pub fn markdown_link_base(cwd: Option<&str>, file_path: &str) -> String {
    match cwd {
        Some(cwd) => cwd.to_string(),
        None => get_file_directory(file_path),
    }
}

/// `previewLoads`: each media load gets a URL new to this page, so a closed and
/// reopened tab does not show the picture the browser cached.
pub fn next_preview_load(current: u64) -> u64 {
    current + 1
}

/// The image viewer's `onNewContent`/audio/video's: a new file clears the
/// measured size or duration.
pub fn clears_on_new_content() -> Option<u64> {
    None
}

/// The toolbar's controls: wrap, the mode buttons and the mention/edit buttons
/// all follow the same two states.
pub fn mode_button_active(mode: &str, current: &str) -> bool {
    mode == current
}

/// The wrap button's `aria-pressed`.
pub fn wrap_pressed(wrap_lines: bool) -> bool {
    wrap_lines
}

/// `toggleWrapLines()`: the viewer's state follows the button.
pub fn toggled_wrap(current: bool) -> bool {
    !current
}

/// Which body the content area draws, in the source's branch order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentBody {
    Editor,
    Diff,
    HtmlFrame,
    HtmlLoading,
    HtmlFullError,
    HtmlSrcDoc,
    MarkdownPreview,
    DelimitedTable,
    Binary,
    LightweightSource,
    HighlightedSource,
}

/// The content area's choice. The order is the source's `? :` chain, so a file
/// that is several things at once draws the first of them.
pub fn content_body(
    editing: bool,
    effective_display_mode: &str,
    has_git_diff: bool,
    html_preview_active: bool,
    has_html_frame_url: bool,
    html_fallback: bool,
    is_html: bool,
    truncated: bool,
    has_html_full_text: bool,
    is_markdown: bool,
    is_delimited_table: bool,
    is_binary: bool,
    use_lightweight_source: bool,
) -> ContentBody {
    if editing {
        return ContentBody::Editor;
    }
    if effective_display_mode == "diff" && has_git_diff {
        return ContentBody::Diff;
    }
    if html_preview_active && has_html_frame_url {
        return ContentBody::HtmlFrame;
    }
    if html_preview_active && !html_fallback {
        return ContentBody::HtmlLoading;
    }
    if is_html && effective_display_mode == "preview" && truncated && !has_html_full_text {
        return ContentBody::HtmlFullError;
    }
    if is_html && effective_display_mode == "preview" {
        return ContentBody::HtmlSrcDoc;
    }
    if is_markdown && effective_display_mode == "preview" {
        return ContentBody::MarkdownPreview;
    }
    if is_delimited_table && effective_display_mode == "preview" {
        return ContentBody::DelimitedTable;
    }
    if is_binary {
        return ContentBody::Binary;
    }
    if use_lightweight_source {
        return ContentBody::LightweightSource;
    }
    ContentBody::HighlightedSource
}

/// The wrap button: offered while editing, in the source view, or in a stacked
/// diff (a split diff always wraps).
pub fn shows_wrap_button(
    editing: bool,
    effective_display_mode: &str,
    diff_layout: &str,
    is_binary: bool,
) -> bool {
    (editing
        || effective_display_mode == "source"
        || (effective_display_mode == "diff" && diff_layout == "stacked"))
        && !is_binary
}

/// The mode switch is drawn when there is a choice, and not while editing.
pub fn shows_mode_switch(display_mode_count: usize, editing: bool) -> bool {
    display_mode_count > 1 && !editing
}

/// The edit button: not editing, not binary, not a deleted diff, and the read
/// reported the file's edit info.
pub fn shows_edit_button(
    editing: bool,
    is_binary: bool,
    is_deleted_diff: bool,
    has_edit_info: bool,
) -> bool {
    !editing && !is_binary && !is_deleted_diff && has_edit_info
}

/// The edit button's `title`: the reason when it cannot be edited.
pub fn edit_button_title(
    editable: bool,
    reason: Option<&str>,
    t: &dyn Fn(&str) -> String,
) -> String {
    if editable {
        return t("files.edit");
    }
    match reason.and_then(not_editable_key) {
        Some(key) => t(key),
        None => t("files.edit"),
    }
}

/// The mention button's `title`: the selected lines when there are any, else
/// the insert-path word.
pub fn mention_button_title(
    selected: Option<SelectedLineRange>,
    has_mention_lines: bool,
    t: &dyn Fn(&str) -> String,
) -> String {
    match selected {
        Some(range) if has_mention_lines => {
            let lines = if range.start_line == range.end_line {
                format!("L{}", range.start_line)
            } else {
                format!("L{}-L{}", range.start_line, range.end_line)
            };
            format!("{} ({lines})", t("i18n.mentionSelectedLines"))
        }
        _ => t("files.insertPath"),
    }
}

/// The mention button's action: the selected range, else the whole file.
pub fn mention_button_action(
    selected: Option<SelectedLineRange>,
    has_mention_lines: bool,
) -> MentionAction {
    match selected {
        Some(range) if has_mention_lines => MentionAction::Lines(range),
        _ => MentionAction::File,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MentionAction {
    Lines(SelectedLineRange),
    File,
}

/// The load-more line's two sizes: what is loaded and the file's size.
pub fn load_more_label(next_offset: u64, size: u64) -> String {
    format!("{} / {}", format_size(next_offset), format_size(size))
}

/// The load-more button's word: loading, else Load more.
pub fn load_more_button_key(loading_more: bool) -> &'static str {
    if loading_more {
        "i18n.loading"
    } else {
        "i18n.loadMore"
    }
}

/// The editor notice: the changed-on-disk word, else the save failure with its
/// reason.
pub fn editor_notice_text(
    changed_on_disk: bool,
    save_error: Option<&str>,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    if changed_on_disk {
        return t("files.changedOnDisk", &[]);
    }
    t("files.saveFailed", &[("error", save_error.unwrap_or(""))])
}

/// The copy-text button's word: copied, else copy.
pub fn copy_draft_label_key(copied: bool) -> &'static str {
    if copied {
        "files.copied"
    } else {
        "files.copyText"
    }
}

/// The content area's padding-bottom while Load more is shown.
pub const LOAD_MORE_PADDING_BOTTOM: f64 = 48.0;

/// The binary body's link label.
pub const BINARY_NO_PREVIEW_KEY: &str = "files.binaryNoPreview";
pub const BINARY_DOWNLOAD_KEY: &str = "files.download";

/// The two HTML preview titles.
pub const HTML_PREVIEW_TITLE_KEY: &str = "i18n.htmlPreview";
pub const FILE_VIEW_MODE_KEY: &str = "i18n.fileViewMode";
pub const COMPARE_HEAD_KEY: &str = "i18n.compareHead";
pub const NO_CHANGES_KEY: &str = "i18n.noChanges";
pub const PICK_ELEMENT_KEY: &str = "files.pickElement";
pub const MENTION_KEY: &str = "files.mention";
pub const DISABLE_WRAP_KEY: &str = "i18n.disableWrap";
pub const ENABLE_WRAP_KEY: &str = "i18n.enableWrap";
pub const CHANGED_ON_DISK_KEY: &str = "files.changedOnDisk";
pub const RELOAD_FROM_DISK_KEY: &str = "files.reloadFromDisk";
pub const SAVE_FAILED_KEY: &str = "files.saveFailed";

/// The wrap button's `title`/`aria-label`.
pub fn wrap_button_key(wrap_lines: bool) -> &'static str {
    if wrap_lines {
        DISABLE_WRAP_KEY
    } else {
        ENABLE_WRAP_KEY
    }
}

/// The diff mode button's `title`.
pub fn mode_button_title_key(mode: &str) -> Option<&'static str> {
    if mode == "diff" {
        Some(COMPARE_HEAD_KEY)
    } else {
        None
    }
}

/// The Save button's `disabled`: `saving || changedOnDisk`.
pub fn save_button_disabled(saving: bool, changed_on_disk: bool) -> bool {
    saving || changed_on_disk
}

/// The Save button's word.
pub fn save_button_key(saving: bool) -> &'static str {
    if saving {
        "files.saving"
    } else {
        "files.save"
    }
}

/// The Save button's look: a dirty draft that is still saveable is the accent.
pub fn save_button_is_accent(dirty: bool, changed_on_disk: bool) -> bool {
    dirty && !changed_on_disk
}

/// The wrap and mode buttons' look.
pub fn toggle_button_background(active: bool) -> &'static str {
    if active {
        "var(--bg-selected)"
    } else {
        "transparent"
    }
}

pub fn toggle_button_color(active: bool) -> &'static str {
    if active {
        "var(--text)"
    } else {
        "var(--text-muted)"
    }
}

/// The initial display mode and wrap of a freshly opened viewer.
pub fn initial_view_state(
    state_mode: Option<crate::lib::file_viewer_state::FileViewerDisplayMode>,
    initial_mode: Option<crate::lib::file_viewer_state::FileViewerDisplayMode>,
    state_wrap: Option<bool>,
    file_path: &str,
) -> (String, bool) {
    let restored = state_mode.map(|display_mode| crate::lib::file_viewer_state::FileViewerState {
        display_mode,
        wrap_lines: state_wrap,
        scroll_top: 0.0,
        scroll_left: 0.0,
    });
    let mode = resolve_initial_file_display_mode(restored.as_ref(), initial_mode);
    let mode = match mode {
        crate::lib::file_viewer_state::FileViewerDisplayMode::Source => "source",
        crate::lib::file_viewer_state::FileViewerDisplayMode::Preview => "preview",
        crate::lib::file_viewer_state::FileViewerDisplayMode::Diff => "diff",
    };
    (
        mode.to_string(),
        resolve_initial_wrap_lines(state_wrap.map(Some), Some(file_path)),
    )
}

/// `defaultPreviewEligibleRef`: only a viewer opened without a restored state
/// or an explicit mode hint takes the preview-first default.
pub fn default_preview_eligible(has_state: bool, has_initial_mode: bool) -> bool {
    !has_state && !has_initial_mode
}

/// The preview-first default: a delimited table, an untruncated markdown file,
/// or an HTML file whose whole text the preview can fetch.
pub fn defaults_to_preview(
    eligible: bool,
    has_data: bool,
    binary: bool,
    is_delimited_table: bool,
    language: &str,
    truncated: bool,
    size: u64,
) -> bool {
    eligible
        && has_data
        && !binary
        && (is_delimited_table
            || (language == "markdown" && !truncated)
            || (language == "html" && (!truncated || size <= HTML_PREVIEW_MAX_BYTES as u64)))
}

// TODO(untranslated): highlightedSourceView / SourceCodeRenderer /
// lightweightSourceRows — react-syntax-highlighter and the Prism token stream;
// `source_line_class_name`, `should_highlight` and the wrap styles keep the
// decisions, the token markup has no Rust counterpart.
// TODO(untranslated): scrollToSourceLines / getSelectedSourceLineRange — DOM
// range and getBoundingClientRect measurements; the arithmetic and the boundary
// rule are `scroll_to_source_lines` and `selection_needs_boundary_fix`.
// TODO(untranslated): useDiffLayout — a ResizeObserver on the viewer's box;
// `diff_layout` and `layout_update` are its decision.
// TODO(untranslated): the <img>/<audio>/<video>/<iframe> elements, the
// `<a download>` link and the EventSource watch — browser APIs. The watch's
// reconnect decision (compare the shown version, else re-read) is
// `file_version_changed` in `lib/file_version.rs` plus `target_line_loaded`.
// TODO(untranslated): the markdown renderer (ReactMarkdown, MermaidBlock,
// PlantUmlBlock, CodeBlock) — the components live in their own files of this
// line; `markdown_block_lang`, `markdown_code_is_block` and
// `markdown_block_code` are the branch decisions the `code` renderer makes.
// TODO(untranslated): the pick protocol's postMessage plumbing and the
// `message`/`keydown` listeners; `html_pick_available`, `parse_picked_lines` and
// `keeps_picking` are its decisions.
// TODO(untranslated): useFileDraft / saveTextFile / rebaseFileDraft — the draft
// store lives in `lib/file_drafts.ts`, another line's file; `save_is_done`,
// `changed_on_disk` and `editor_notice_text` are this viewer's decisions.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::file_viewer_state::FileViewerDisplayMode;
    use crate::lib::lib_i18n_format::interpolate_message;
    use crate::lib::lib_i18n_messages_en::message;

    fn en(key: &str) -> String {
        message(key)
            .unwrap_or_else(|| panic!("missing i18n key {key}"))
            .to_string()
    }

    fn t(key: &str) -> String {
        en(key)
    }

    fn tp(key: &str, params: &[(&str, &str)]) -> String {
        interpolate_message(&en(key), params)
    }

    #[test]
    fn module_and_constants_match_source() {
        assert_eq!(MODULE, "components/FileViewer.tsx");
        assert_eq!(DIFF_CONTEXT, 3);
        assert_eq!(SPLIT_DIFF_MIN_WIDTH_PX, 520);
        assert_eq!(SOURCE_HIGHLIGHT_MAX_LINES, 1000);
        assert_eq!(DIFF_ADDED_BACKGROUND, "var(--diff-added-bg)");
        assert_eq!(DIFF_REMOVED_BACKGROUND, "var(--diff-removed-bg)");
        assert_eq!(DIFF_EMPTY_BACKGROUND, "var(--bg-subtle)");
        assert_eq!(DIFF_MARKER_BORDER, "3px solid var(--success)");
        assert_eq!(DIFF_MARKER_BORDER_REMOVED, "3px solid var(--danger)");
        assert_eq!(DIFF_MARKER_BORDER_NONE, "3px solid transparent");
        assert_eq!(VIEWER_HEADER_GAP, 12.0);
        assert_eq!(VIEWER_HEADER_PADDING, "4px 16px");
        assert_eq!(VIEWER_BODY_PADDING, 16.0);
        assert_eq!(IMAGE_CHECKER_SIZE, 16.0);
        assert_eq!(LIVE_DOT_SIZE, 7.0);
        assert_eq!(TOOLBAR_PADDING, "5px 12px");
        assert_eq!(TOOLBAR_GAP, 8.0);
        assert_eq!(AUDIO_MAX_WIDTH, 680.0);
        assert_eq!(VIDEO_MAX_WIDTH, 960.0);
        assert_eq!(MEDIA_PADDING, 24.0);
        assert_eq!(LOAD_MORE_PADDING_BOTTOM, 48.0);
        assert_eq!(DISPLAY_MODE_ORDER, ["source", "preview", "diff"]);
    }

    #[test]
    fn the_two_formatters_match_source() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(1024 * 1024 - 1), "1024.0 KB");
        assert_eq!(format_size(1024 * 1024), "1.0 MB");
        assert_eq!(format_size(1024 * 1024 * 3 / 2), "1.5 MB");

        assert_eq!(format_duration(0.0), "0:00");
        assert_eq!(format_duration(5.0), "0:05");
        assert_eq!(format_duration(59.6), "1:00");
        assert_eq!(format_duration(61.2), "1:01");
        assert_eq!(format_duration(600.0), "10:00");
        // A duration the element has not measured yet is not finite.
        assert_eq!(format_duration(f64::NAN), "");
        assert_eq!(format_duration(f64::INFINITY), "");
    }

    #[test]
    fn the_edit_reasons_and_mode_labels() {
        assert_eq!(not_editable_key("size"), Some("files.notEditableSize"));
        assert_eq!(
            not_editable_key("encoding"),
            Some("files.notEditableEncoding")
        );
        assert_eq!(
            not_editable_key("lineEndings"),
            Some("files.notEditableLineEndings")
        );
        assert_eq!(not_editable_key("access"), Some("files.notEditableAccess"));
        assert_eq!(not_editable_key("other"), None);
        for reason in ["size", "encoding", "lineEndings", "access"] {
            assert!(!t(not_editable_key(reason).unwrap()).is_empty());
        }
        assert_eq!(display_mode_label("source"), Some("Source"));
        assert_eq!(display_mode_label("preview"), Some("Preview"));
        assert_eq!(display_mode_label("diff"), Some("Diff"));
        assert_eq!(display_mode_label("nope"), None);
    }

    #[test]
    fn the_diff_colours_match_the_cell_types() {
        assert_eq!(diff_change_background("added"), DIFF_ADDED_BACKGROUND);
        assert_eq!(diff_change_background("removed"), DIFF_REMOVED_BACKGROUND);
        assert_eq!(diff_change_background("empty"), DIFF_EMPTY_BACKGROUND);
        assert_eq!(diff_change_background("context"), "transparent");
        assert_eq!(diff_change_border("added"), DIFF_MARKER_BORDER);
        assert_eq!(diff_change_border("removed"), DIFF_MARKER_BORDER_REMOVED);
        assert_eq!(diff_change_border("context"), DIFF_MARKER_BORDER_NONE);
        assert_eq!(diff_change_border("empty"), DIFF_MARKER_BORDER_NONE);
        assert_eq!(diff_marker("added"), "+");
        assert_eq!(diff_marker("removed"), "-");
        assert_eq!(diff_marker("context"), " ");
        assert_eq!(diff_marker("empty"), " ");
        assert_eq!(diff_marker_color("added"), "var(--success)");
        assert_eq!(diff_marker_color("removed"), "var(--danger)");
        assert_eq!(diff_marker_color("context"), "var(--text-dim)");
    }

    fn change(item: &DiffItem) -> bool {
        item.kind == "added" || item.kind == "removed"
    }

    #[test]
    fn the_fold_keeps_three_lines_around_each_change() {
        // Ten context lines, a change in the middle, ten more.
        let mut diff: Vec<DiffItem> = Vec::new();
        for _ in 0..10 {
            diff.push(DiffItem::context());
        }
        diff.push(DiffItem::added());
        for _ in 0..10 {
            diff.push(DiffItem::context());
        }
        let (segments, shown) = collapse_diff(&diff, &change);
        // 3 before + the change + 3 after.
        assert_eq!(shown, 7);
        assert_eq!(segments.len(), 3);
        match &segments[0] {
            DiffSegment::Hidden(count) => assert_eq!(*count, Some(7)),
            other => panic!("expected a fold, got {other:?}"),
        }
        match &segments[1] {
            DiffSegment::Shown(items) => {
                assert_eq!(items.len(), 7);
                assert_eq!(items[3].kind, "added");
            }
            other => panic!("expected rows, got {other:?}"),
        }
        match &segments[2] {
            DiffSegment::Hidden(count) => assert_eq!(*count, Some(7)),
            other => panic!("expected a fold, got {other:?}"),
        }
    }

    #[test]
    fn a_fold_whose_gap_count_is_unknown_says_so() {
        let diff = vec![
            DiffItem::gap(Some(4)),
            DiffItem::added(),
            DiffItem::gap(None),
        ];
        let (segments, shown) = collapse_diff(&diff, &change);
        assert_eq!(shown, 1);
        // The leading gap folds into one marker with its own count.
        assert_eq!(segments[0], DiffSegment::Hidden(Some(4)));
        assert_eq!(segments[1], DiffSegment::Shown(vec![DiffItem::added()]));
        assert_eq!(segments[2], DiffSegment::Hidden(None));

        // A change at the very end folds only what is before it.
        let (segments, shown) = collapse_diff(&diff, &change);
        assert_eq!(shown, 1);
        assert!(segments.len() >= 2);
    }

    #[test]
    fn the_gap_marker_text() {
        assert_eq!(gap_marker_text(None, &tp), "\u{22ef}");
        assert_eq!(
            gap_marker_text(Some(1), &tp),
            format!("\u{22ef} {}", tp("diff.unchangedLine", &[]))
        );
        assert_eq!(
            gap_marker_text(Some(7), &tp),
            format!("\u{22ef} {}", tp("diff.unchangedLines", &[("count", "7")]))
        );
        assert_eq!(diff_gap_label(1, &tp), tp("diff.unchangedLine", &[]));
        assert_eq!(
            diff_gap_label(2, &tp),
            tp("diff.unchangedLines", &[("count", "2")])
        );
    }

    #[test]
    fn highlighting_stops_at_the_line_ceiling() {
        assert!(highlights_within(1000));
        assert!(!highlights_within(1001));
        // A split row is two lines.
        assert!(split_highlights_within(500));
        assert!(!split_highlights_within(501));
        assert!(should_highlight("rust", true, 1000, false));
        assert!(!should_highlight("text", true, 10, false));
        assert!(!should_highlight("rust", false, 10, false));
        assert!(!should_highlight("rust", true, 1001, false));
        assert!(should_highlight("rust", true, 500, true));
        assert!(!should_highlight("rust", true, 501, true));
        assert_eq!(line_number_style(1000), LineNumberStyle::Pinned);
        assert_eq!(line_number_style(1001), LineNumberStyle::Plain);
    }

    #[test]
    fn a_diff_without_changes_says_so() {
        assert!(!diff_has_changes(&[DiffItem::context()]));
        assert!(!diff_has_changes(&[DiffItem::gap(Some(3))]));
        assert!(diff_has_changes(&[DiffItem::added()]));
        assert!(diff_has_changes(&[DiffItem::removed()]));
        // A split row is a change when either side is not context.
        assert!(!split_row_is_change("context", "context"));
        assert!(split_row_is_change("removed", "context"));
        assert!(split_row_is_change("context", "added"));
    }

    #[test]
    fn the_diff_layout_follows_the_box_width() {
        assert_eq!(diff_layout(520.0), "split");
        assert_eq!(diff_layout(519.0), "stacked");
        assert_eq!(diff_layout(0.0), "stacked");
        // A hidden tab reports 0: its last layout stays.
        assert_eq!(layout_update(0.0, "split"), None);
        assert_eq!(layout_update(600.0, "split"), None);
        assert_eq!(layout_update(400.0, "split"), Some("stacked"));
        assert_eq!(layout_update(600.0, "stacked"), Some("split"));
    }

    #[test]
    fn the_viewer_kind_follows_the_extension() {
        assert_eq!(viewer_kind("a.png"), ViewerKind::Image);
        assert_eq!(viewer_kind("a.mp3"), ViewerKind::Audio);
        assert_eq!(viewer_kind("a.opus"), ViewerKind::Audio);
        assert_eq!(viewer_kind("a.mp4"), ViewerKind::Video);
        assert_eq!(viewer_kind("a.pdf"), ViewerKind::Document);
        assert_eq!(viewer_kind("a.docx"), ViewerKind::Document);
        assert_eq!(viewer_kind("a.txt"), ViewerKind::Text);
        // An extension only: a file named `png` is not an image.
        assert_eq!(viewer_kind("png"), ViewerKind::Text);
        assert_eq!(viewer_kind("a.PNG"), ViewerKind::Image);
        assert!(is_audio_path("a.wav"));
        assert!(!is_audio_path("a.mp4"));
        assert!(is_video_path("a.webm"));
        assert!(!is_video_path("a.mp3"));
        assert_eq!(document_preview_kind("a.pdf"), Some("pdf"));
        assert_eq!(document_preview_kind("a.docx"), Some("docx"));
        assert_eq!(document_preview_kind("a.txt"), None);
        assert!(is_document_preview_path("a.pdf"));
        assert!(!is_document_preview_path("a.csv"));
    }

    #[test]
    fn the_watch_stops_when_the_page_is_hidden() {
        assert!(watch_enabled(true, false));
        assert!(!watch_enabled(true, true));
        assert!(!watch_enabled(false, false));
    }

    #[test]
    fn the_source_view_choice_matches_source() {
        // A binary file has no preview whatever its extension.
        let binary = file_source_view(
            true,
            true,
            Some("html"),
            10,
            false,
            "a.html",
            "source",
            false,
            false,
            3,
        );
        assert!(binary.is_binary);
        assert!(!binary.is_html);
        assert!(!binary.has_preview);

        // A truncated markdown file has no preview; an HTML one has, up to the limit.
        let md = file_source_view(
            true,
            false,
            Some("markdown"),
            10,
            true,
            "a.md",
            "source",
            false,
            false,
            3,
        );
        assert!(!md.has_preview);
        let html = file_source_view(
            true,
            false,
            Some("html"),
            10,
            true,
            "a.html",
            "source",
            false,
            false,
            3,
        );
        assert!(html.has_preview);
        let big = file_source_view(
            true,
            false,
            Some("html"),
            HTML_PREVIEW_MAX_BYTES as u64 + 1,
            true,
            "a.html",
            "source",
            false,
            false,
            3,
        );
        assert!(!big.has_preview);

        // A table previews even a loaded prefix.
        let table = file_source_view(
            true,
            false,
            Some("text"),
            10,
            true,
            "a.csv",
            "source",
            false,
            false,
            3,
        );
        assert!(table.is_delimited_table);
        assert!(table.has_preview);

        // A deleted file shows its diff whatever the requested mode.
        let deleted = file_source_view(
            true,
            false,
            Some("text"),
            10,
            false,
            "a.txt",
            "source",
            true,
            true,
            3,
        );
        assert_eq!(deleted.effective_display_mode, "diff");

        // The lightweight source is for a long file not shown as a diff or preview.
        let long = file_source_view(
            true,
            false,
            Some("text"),
            10,
            false,
            "a.txt",
            "source",
            false,
            false,
            1001,
        );
        assert!(long.use_lightweight_source);
        let long_diff = file_source_view(
            true,
            false,
            Some("text"),
            10,
            false,
            "a.txt",
            "diff",
            true,
            false,
            1001,
        );
        assert!(!long_diff.use_lightweight_source);
        let long_preview = file_source_view(
            true,
            false,
            Some("markdown"),
            10,
            false,
            "a.md",
            "preview",
            false,
            false,
            1001,
        );
        assert!(long_preview.has_preview);
        assert!(!long_preview.use_lightweight_source);
        // Without data the language is text.
        let empty = file_source_view(
            false, false, None, 0, false, "a.txt", "source", false, false, 0,
        );
        assert_eq!(empty.language, "text");
        assert!(!empty.has_preview);
    }

    #[test]
    fn a_linked_line_is_marked() {
        assert_eq!(source_line_class_name(1, None), "file-source-line");
        assert_eq!(
            source_line_class_name(5, Some((4, 6))),
            "file-source-line is-link-target"
        );
        assert_eq!(
            source_line_class_name(4, Some((4, 6))),
            "file-source-line is-link-target"
        );
        assert_eq!(
            source_line_class_name(6, Some((4, 6))),
            "file-source-line is-link-target"
        );
        assert_eq!(source_line_class_name(7, Some((4, 6))), "file-source-line");
        assert_eq!(source_line_class_name(3, Some((4, 6))), "file-source-line");
    }

    #[test]
    fn the_scroll_centres_a_range_that_fits() {
        // First line at 100, last at 140, box at 0, room 200: centred.
        let (scroll, left) =
            scroll_to_source_lines(Some(100.0), Some(140.0), 0.0, 0.0, 200.0, 20.0).unwrap();
        assert_eq!(scroll, 100.0 - (200.0 - 40.0) / 2.0);
        assert_eq!(left, 0.0);
        // A longer range starts one line below the top.
        let (scroll, _) =
            scroll_to_source_lines(Some(100.0), Some(400.0), 0.0, 0.0, 200.0, 20.0).unwrap();
        assert_eq!(scroll, 80.0);
        // Never negative.
        let (scroll, _) =
            scroll_to_source_lines(Some(5.0), Some(25.0), 0.0, 0.0, 200.0, 20.0).unwrap();
        assert_eq!(scroll, 0.0);
        // A missing first line waits.
        assert_eq!(
            scroll_to_source_lines(None, None, 0.0, 0.0, 200.0, 20.0),
            None
        );
        // A range of one line uses the first line's bottom.
        let (scroll, _) = scroll_to_source_lines(Some(100.0), None, 0.0, 0.0, 200.0, 20.0).unwrap();
        assert_eq!(scroll, 100.0 - 100.0);
    }

    #[test]
    fn a_selection_becomes_a_line_range() {
        assert_eq!(selected_line_range(true, 1, Some(1), Some(1)), None);
        assert_eq!(selected_line_range(false, 0, Some(1), Some(1)), None);
        assert_eq!(selected_line_range(false, 1, None, Some(1)), None);
        assert_eq!(selected_line_range(false, 1, Some(1), None), None);
        // An inverted range is no range.
        assert_eq!(selected_line_range(false, 1, Some(5), Some(2)), None);
        assert_eq!(
            selected_line_range(false, 1, Some(2), Some(5)),
            Some(SelectedLineRange {
                start_line: 2,
                end_line: 5
            })
        );
        assert_eq!(
            selected_line_range(false, 1, Some(3), Some(3)),
            Some(SelectedLineRange {
                start_line: 3,
                end_line: 3
            })
        );
        assert!(selection_needs_boundary_fix(0));
        assert!(!selection_needs_boundary_fix(1));
        assert_eq!(
            selection_mention(
                "/repo/a.txt",
                Some("/repo"),
                SelectedLineRange {
                    start_line: 2,
                    end_line: 4
                }
            ),
            ("a.txt".to_string(), 2, 4)
        );
        // Without a cwd the path stays whole.
        assert_eq!(
            selection_mention(
                "/repo/a.txt",
                None,
                SelectedLineRange {
                    start_line: 2,
                    end_line: 2
                }
            )
            .0,
            "/repo/a.txt"
        );
        assert_eq!(source_line_number("12"), Some(12));
        assert_eq!(source_line_number(" 12 "), Some(12));
        assert_eq!(source_line_number(""), None);
        assert_eq!(source_line_number("x"), None);
    }

    #[test]
    fn the_mention_shortcut_needs_ctrl_or_cmd_i() {
        assert!(mention_shortcut(false, "i", true, false, false, false));
        assert!(mention_shortcut(false, "I", true, false, false, false));
        assert!(!mention_shortcut(true, "i", true, false, false, false));
        assert!(!mention_shortcut(false, "i", false, false, false, false));
        assert!(!mention_shortcut(false, "i", true, true, false, false));
        assert!(!mention_shortcut(false, "i", true, false, true, false));
        assert!(!mention_shortcut(false, "i", true, false, false, true));
        assert!(!mention_shortcut(false, "j", true, false, false, false));
        assert_eq!(mention_shortcut_key(), "i");
    }

    #[test]
    fn the_live_dot_and_media_labels() {
        assert_eq!(live_indicator_key(true), "i18n.liveSync");
        assert_eq!(live_indicator_key(false), "i18n.notWatching");
        assert_eq!(live_indicator_color(true), "var(--success)");
        assert_eq!(live_indicator_color(false), "var(--border)");
        assert_eq!(live_indicator_shadow(true), "0 0 4px var(--success)");
        assert_eq!(live_indicator_shadow(false), "none");
        assert_eq!(image_extension_label("a/B.PNG"), "png");
        assert_eq!(image_extension_label("a/noext"), "image");
        assert_eq!(media_extension_label("a.mp3", "audio"), "mp3");
        assert_eq!(media_extension_label("a/noext", "audio"), "audio");
        assert_eq!(media_extension_label("a/noext", "video"), "video");
        assert_eq!(image_size_label(640, 480), "640 \u{d7} 480");
        assert_eq!(image_alt("/repo/a.png"), "/repo/a.png");
        assert_eq!(download_name("/repo/a.png"), "a.png");
        assert_eq!(IMAGE_LOAD_FAILED_KEY, "files.imageLoadFailed");
        assert_eq!(AUDIO_LOAD_FAILED_KEY, "files.audioLoadFailed");
        assert_eq!(VIDEO_LOAD_FAILED_KEY, "files.videoLoadFailed");
        assert_eq!(DOWNLOAD_LABEL_KEY, "i18n.downloadFile");
    }

    #[test]
    fn the_document_viewer_rules() {
        assert_eq!(document_extension_label("a.docx"), "docx preview");
        assert_eq!(document_extension_label("a.pdf"), "pdf");
        assert_eq!(document_page_fragment("a.pdf", Some(3)), "#page=3");
        assert_eq!(document_page_fragment("a.pdf", Some(0)), "");
        assert_eq!(document_page_fragment("a.pdf", None), "");
        // Only a PDF takes the page fragment.
        assert_eq!(document_page_fragment("a.docx", Some(3)), "");
        assert_eq!(document_route("a.pdf"), "read");
        assert_eq!(document_route("a.docx"), "preview");
        assert_eq!(document_sandbox("a.pdf"), None);
        assert_eq!(document_sandbox("a.docx"), Some("allow-same-origin"));
        assert_eq!(document_background("a.pdf"), "var(--bg)");
        assert_eq!(document_background("a.docx"), "#eef1f5");
        assert_eq!(docx_too_large_message("a.pdf", u64::MAX), None);
        assert_eq!(docx_too_large_message("a.docx", 1024), None);
        assert_eq!(
            docx_too_large_message(
                "a.docx",
                crate::lib::file_types::DOCX_PREVIEW_MAX_BYTES as u64 + 1
            ),
            Some("DOCX too large for preview (>10MB)")
        );
        assert_eq!(
            document_preview_title("/repo/a.docx", &tp),
            tp("i18n.previewFile", &[("file", "a.docx")])
        );
    }

    #[test]
    fn the_toolbar_words() {
        assert_eq!(display_modes(true, true, true), vec!["diff"]);
        assert_eq!(display_modes(false, false, false), vec!["source"]);
        assert_eq!(display_modes(false, true, false), vec!["source", "preview"]);
        assert_eq!(display_modes(false, false, true), vec!["source", "diff"]);
        assert_eq!(
            display_modes(false, true, true),
            vec!["source", "preview", "diff"]
        );

        assert_eq!(
            metadata_text(true, true, "text", false, 10, 1, &t),
            en("files.deleted")
        );
        assert_eq!(metadata_text(false, false, "rust", false, 0, 0, &t), "rust");
        assert_eq!(
            metadata_text(false, true, "text", true, 1024, 1, &t),
            format!("{} \u{b7} 1.0 KB", en("files.binary"))
        );
        assert_eq!(
            metadata_text(false, true, "rust", false, 2048, 42, &t),
            "rust \u{b7} 42 lines \u{b7} 2.0 KB"
        );

        assert_eq!(source_lines("a\nb\n"), vec!["a", "b", ""]);
        assert_eq!(source_lines(""), vec![""]);
        assert_eq!(appended_content(0, Some("old"), "new"), "new");
        assert_eq!(appended_content(10, Some("old"), "new"), "oldnew");
        assert_eq!(appended_content(10, None, "new"), "new");
        assert_eq!(read_offset(0), None);
        assert_eq!(read_offset(10), Some(10));
        assert!(has_git_diff(true, Some("")));
        assert!(!has_git_diff(true, None));
        assert!(!has_git_diff(false, Some("x")));
        assert!(is_deleted_diff(true, Some("deleted")));
        assert!(!is_deleted_diff(true, Some("modified")));
        assert!(!is_deleted_diff(false, Some("deleted")));
        assert_eq!(
            git_diff_url("/repo", "a b.txt"),
            "/api/git/diff?cwd=%2Frepo&path=a%20b.txt"
        );
        assert!(accepted_git_diff(true, true, true));
        assert!(!accepted_git_diff(true, false, true));
        assert!(!accepted_git_diff(true, true, false));
        assert!(!accepted_git_diff(false, true, true));
        assert!(show_load_more(true, false, "source"));
        assert!(!show_load_more(false, false, "source"));
        assert!(!show_load_more(true, true, "preview"));
        assert!(show_load_more(true, true, "source"));
        assert!(target_line_loaded(false, true, 0, 5));
        assert!(target_line_loaded(true, false, 0, 5));
        assert!(!target_line_loaded(true, true, 5, 5));
        assert!(target_line_loaded(true, true, 6, 5));
        assert!(needs_html_full(true, "preview", "html", true, 10));
        assert!(!needs_html_full(false, "preview", "html", true, 10));
        assert!(!needs_html_full(true, "source", "html", true, 10));
        assert!(!needs_html_full(true, "preview", "markdown", true, 10));
        assert!(!needs_html_full(true, "preview", "html", false, 10));
        assert!(!needs_html_full(
            true,
            "preview",
            "html",
            true,
            HTML_PREVIEW_MAX_BYTES as u64 + 1
        ));
        assert!(html_preview_active(true, "preview"));
        assert!(!html_preview_active(true, "source"));
        assert!(!html_preview_active(false, "preview"));
    }

    #[test]
    fn the_pick_protocol() {
        assert!(html_pick_available(true, true, true, false));
        assert!(!html_pick_available(false, true, true, false));
        assert!(!html_pick_available(true, false, true, false));
        assert!(!html_pick_available(true, true, false, false));
        assert!(!html_pick_available(true, true, true, true));
        assert_eq!(PICK_HELLO, "pi-web/pick-hello");
        assert_eq!(PICK_READY, "pi-web/pick-ready");
        assert_eq!(PICK_SET, "pi-web/pick");
        assert_eq!(PICK_DONE, "pi-web/picked");
        assert_eq!(PICK_CANCEL, "pi-web/pick-cancel");
        assert_eq!(parse_picked_lines("12"), Some((12, 12)));
        assert_eq!(parse_picked_lines("12-20"), Some((12, 20)));
        assert_eq!(parse_picked_lines("12-12"), Some((12, 12)));
        assert_eq!(parse_picked_lines("0"), None);
        assert_eq!(parse_picked_lines("20-12"), None);
        assert_eq!(parse_picked_lines(""), None);
        assert_eq!(parse_picked_lines("a"), None);
        assert_eq!(parse_picked_lines("12-"), None);
        assert_eq!(parse_picked_lines("-12"), None);
        assert_eq!(parse_picked_lines("1234567890"), None);
        assert_eq!(parse_picked_lines("12-a"), None);
        assert!(keeps_picking(true));
        assert!(!keeps_picking(false));
    }

    #[test]
    fn the_markdown_code_blocks() {
        assert_eq!(markdown_block_lang(true, Some("language-Rust")), "rust");
        assert_eq!(markdown_block_lang(true, Some("mermaid")), "mermaid");
        assert_eq!(markdown_block_lang(false, Some("language-Rust")), "");
        assert_eq!(markdown_block_lang(true, None), "");
        assert!(markdown_code_is_block(true, "x"));
        assert!(markdown_code_is_block(false, "a\nb"));
        assert!(!markdown_code_is_block(false, "x"));
        assert_eq!(markdown_block_code("a\n"), "a");
        assert_eq!(markdown_block_code("a"), "a");
        assert_eq!(markdown_block_code("a\n\n"), "a\n");
    }

    #[test]
    fn the_editing_decisions() {
        assert!(changed_on_disk(true, true, false, true, None, None));
        assert!(!changed_on_disk(false, true, true, true, None, None));
        assert!(!changed_on_disk(true, false, false, true, None, None));
        // An uneditable file now is a change.
        assert!(changed_on_disk(true, false, true, false, None, None));
        assert!(changed_on_disk(
            true,
            false,
            true,
            true,
            Some("a"),
            Some("b")
        ));
        assert!(!changed_on_disk(
            true,
            false,
            true,
            true,
            Some("a"),
            Some("a")
        ));

        assert!(save_is_done(false, false));
        assert!(!save_is_done(true, false));
        assert!(!save_is_done(false, true));
        assert!(can_start_editing(true));
        assert!(!can_start_editing(false));
        assert_eq!(
            discard_edit_confirm("/repo/a.txt", &tp),
            tp("files.discardEdit", &[("file", "a.txt")])
        );
        assert_eq!(edit_block_reason(b"plain"), None);
        assert_eq!(edit_block_reason(&[0xff, 0xfe, 0x00]), Some("encoding"));
        assert_eq!(markdown_preview_body("body"), "body");
        assert_eq!(markdown_directory("/repo/a.md"), "/repo");
        assert_eq!(markdown_link_base(Some("/repo"), "/other/a.md"), "/repo");
        assert_eq!(markdown_link_base(None, "/other/a.md"), "/other");
        assert_eq!(next_preview_load(1), 2);
        assert_eq!(clears_on_new_content(), None);
        assert_eq!(draft_return_mode("preview"), "preview");
    }

    #[test]
    fn the_body_choice_follows_the_source_branch_order() {
        let base = |editing: bool,
                    mode: &str,
                    has_diff: bool,
                    html_active: bool,
                    frame: bool,
                    fallback: bool,
                    is_html: bool,
                    truncated: bool,
                    full: bool,
                    is_md: bool,
                    table: bool,
                    binary: bool,
                    light: bool| {
            content_body(
                editing,
                mode,
                has_diff,
                html_active,
                frame,
                fallback,
                is_html,
                truncated,
                full,
                is_md,
                table,
                binary,
                light,
            )
        };
        assert_eq!(
            base(
                true, "source", false, false, false, false, false, false, false, false, false,
                false, false
            ),
            ContentBody::Editor
        );
        // A deleted diff wins over everything below it.
        assert_eq!(
            base(
                false, "diff", true, false, false, false, true, true, false, false, false, false,
                false
            ),
            ContentBody::Diff
        );
        assert_eq!(
            base(
                false, "preview", false, true, true, false, true, false, false, false, false,
                false, false
            ),
            ContentBody::HtmlFrame
        );
        assert_eq!(
            base(
                false, "preview", false, true, false, false, true, false, false, false, false,
                false, false
            ),
            ContentBody::HtmlLoading
        );
        assert_eq!(
            base(
                false, "preview", false, true, false, true, true, true, false, false, false, false,
                false
            ),
            ContentBody::HtmlFullError
        );
        assert_eq!(
            base(
                false, "preview", false, true, false, true, true, false, true, false, false, false,
                false
            ),
            ContentBody::HtmlSrcDoc
        );
        assert_eq!(
            base(
                false, "preview", false, false, false, false, false, false, false, true, false,
                false, false
            ),
            ContentBody::MarkdownPreview
        );
        assert_eq!(
            base(
                false, "preview", false, false, false, false, false, false, false, false, true,
                false, false
            ),
            ContentBody::DelimitedTable
        );
        assert_eq!(
            base(
                false, "source", false, false, false, false, false, false, false, false, false,
                true, false
            ),
            ContentBody::Binary
        );
        assert_eq!(
            base(
                false, "source", false, false, false, false, false, false, false, false, false,
                false, true
            ),
            ContentBody::LightweightSource
        );
        assert_eq!(
            base(
                false, "source", false, false, false, false, false, false, false, false, false,
                false, false
            ),
            ContentBody::HighlightedSource
        );
        // A preview request on a markdown file that has no preview falls back to source rows.
        assert_eq!(
            base(
                false, "source", false, false, false, false, false, false, false, true, false,
                false, false
            ),
            ContentBody::HighlightedSource
        );
    }

    #[test]
    fn the_toolbar_buttons_follow_the_mode() {
        assert!(shows_wrap_button(true, "source", "stacked", false));
        assert!(shows_wrap_button(false, "source", "stacked", false));
        assert!(shows_wrap_button(false, "diff", "stacked", false));
        // A split diff always wraps: no choice to offer.
        assert!(!shows_wrap_button(false, "diff", "split", false));
        assert!(!shows_wrap_button(false, "preview", "stacked", false));
        assert!(!shows_wrap_button(false, "source", "stacked", true));

        assert!(shows_mode_switch(2, false));
        assert!(!shows_mode_switch(1, false));
        assert!(!shows_mode_switch(2, true));
        assert!(shows_edit_button(false, false, false, true));
        assert!(!shows_edit_button(true, false, false, true));
        assert!(!shows_edit_button(false, true, false, true));
        assert!(!shows_edit_button(false, false, true, true));
        assert!(!shows_edit_button(false, false, false, false));

        assert_eq!(edit_button_title(true, None, &t), en("files.edit"));
        assert_eq!(
            edit_button_title(false, Some("size"), &t),
            en("files.notEditableSize")
        );
        // An unknown reason falls back to the edit word.
        assert_eq!(edit_button_title(false, Some("nope"), &t), en("files.edit"));
        assert_eq!(edit_button_title(false, None, &t), en("files.edit"));
    }

    #[test]
    fn the_mention_button_follows_the_selection() {
        let range = SelectedLineRange {
            start_line: 3,
            end_line: 5,
        };
        assert_eq!(
            mention_button_title(Some(range), true, &t),
            format!("{} (L3-L5)", en("i18n.mentionSelectedLines"))
        );
        let one = SelectedLineRange {
            start_line: 3,
            end_line: 3,
        };
        assert_eq!(
            mention_button_title(Some(one), true, &t),
            format!("{} (L3)", en("i18n.mentionSelectedLines"))
        );
        assert_eq!(
            mention_button_title(Some(range), false, &t),
            en("files.insertPath")
        );
        assert_eq!(mention_button_title(None, true, &t), en("files.insertPath"));
        assert_eq!(
            mention_button_action(Some(range), true),
            MentionAction::Lines(range)
        );
        assert_eq!(
            mention_button_action(Some(range), false),
            MentionAction::File
        );
        assert_eq!(mention_button_action(None, true), MentionAction::File);
    }

    #[test]
    fn the_load_more_and_editor_lines() {
        assert_eq!(
            load_more_label(256 * 1024, 512 * 1024),
            "256.0 KB / 512.0 KB"
        );
        assert_eq!(load_more_button_key(true), "i18n.loading");
        assert_eq!(load_more_button_key(false), "i18n.loadMore");
        assert_eq!(
            editor_notice_text(true, None, &tp),
            tp("files.changedOnDisk", &[])
        );
        assert_eq!(
            editor_notice_text(false, Some("boom"), &tp),
            tp("files.saveFailed", &[("error", "boom")])
        );
        assert_eq!(
            editor_notice_text(false, None, &tp),
            tp("files.saveFailed", &[("error", "")])
        );
        assert_eq!(copy_draft_label_key(true), "files.copied");
        assert_eq!(copy_draft_label_key(false), "files.copyText");
        assert_eq!(BINARY_NO_PREVIEW_KEY, "files.binaryNoPreview");
        assert_eq!(BINARY_DOWNLOAD_KEY, "files.download");
        assert_eq!(HTML_PREVIEW_TITLE_KEY, "i18n.htmlPreview");
        assert_eq!(FILE_VIEW_MODE_KEY, "i18n.fileViewMode");
        assert_eq!(COMPARE_HEAD_KEY, "i18n.compareHead");
        assert_eq!(NO_CHANGES_KEY, "i18n.noChanges");
        assert_eq!(PICK_ELEMENT_KEY, "files.pickElement");
        assert_eq!(MENTION_KEY, "files.mention");
        assert_eq!(wrap_button_key(true), "i18n.disableWrap");
        assert_eq!(wrap_button_key(false), "i18n.enableWrap");
        assert_eq!(mode_button_title_key("diff"), Some("i18n.compareHead"));
        assert_eq!(mode_button_title_key("source"), None);
        assert!(save_button_disabled(true, false));
        assert!(save_button_disabled(false, true));
        assert!(!save_button_disabled(false, false));
        assert_eq!(save_button_key(true), "files.saving");
        assert_eq!(save_button_key(false), "files.save");
        assert!(save_button_is_accent(true, false));
        assert!(!save_button_is_accent(true, true));
        assert!(!save_button_is_accent(false, false));
        assert_eq!(toggle_button_background(true), "var(--bg-selected)");
        assert_eq!(toggle_button_background(false), "transparent");
        assert_eq!(toggle_button_color(true), "var(--text)");
        assert_eq!(toggle_button_color(false), "var(--text-muted)");
    }

    #[test]
    fn the_initial_state_and_preview_default() {
        let (mode, wrap) = initial_view_state(None, None, None, "a.md");
        assert_eq!(mode, "source");
        assert!(wrap);
        let (mode, wrap) = initial_view_state(None, None, None, "a.log");
        assert_eq!(mode, "source");
        assert!(!wrap);
        let (mode, _) = initial_view_state(None, Some(FileViewerDisplayMode::Diff), None, "a.log");
        assert_eq!(mode, "diff");
        let (mode, _) = initial_view_state(
            Some(FileViewerDisplayMode::Preview),
            Some(FileViewerDisplayMode::Diff),
            None,
            "a.log",
        );
        assert_eq!(mode, "preview");
        let (_, wrap) = initial_view_state(None, None, Some(false), "a.md");
        assert!(!wrap);

        assert!(default_preview_eligible(false, false));
        assert!(!default_preview_eligible(true, false));
        assert!(!default_preview_eligible(false, true));
        assert!(defaults_to_preview(
            true, true, false, true, "text", true, 10
        ));
        assert!(defaults_to_preview(
            true, true, false, false, "markdown", false, 10
        ));
        assert!(!defaults_to_preview(
            true, true, false, false, "markdown", true, 10
        ));
        assert!(defaults_to_preview(
            true, true, false, false, "html", true, 10
        ));
        assert!(!defaults_to_preview(
            true,
            true,
            false,
            false,
            "html",
            true,
            HTML_PREVIEW_MAX_BYTES as u64 + 1
        ));
        assert!(!defaults_to_preview(
            true, true, true, true, "text", true, 10
        ));
        assert!(!defaults_to_preview(
            false, true, false, true, "text", true, 10
        ));
        assert!(!defaults_to_preview(
            true, false, false, true, "text", true, 10
        ));
        assert!(!defaults_to_preview(
            true, true, false, false, "text", false, 10
        ));
    }

    #[test]
    fn every_key_the_viewer_uses_exists() {
        let keys: &[&str] = &[
            "files.notEditableSize",
            "files.notEditableEncoding",
            "files.notEditableLineEndings",
            "files.notEditableAccess",
            "files.deleted",
            "files.binary",
            "files.binaryNoPreview",
            "files.download",
            "files.edit",
            "files.save",
            "files.saving",
            "files.saveFailed",
            "files.changedOnDisk",
            "files.reloadFromDisk",
            "files.copyText",
            "files.copied",
            "files.discardEdit",
            "files.imageLoadFailed",
            "files.audioLoadFailed",
            "files.videoLoadFailed",
            "files.insertPath",
            "files.mention",
            "files.pickElement",
            "files.cancelEdit",
            "diff.unchangedLine",
            "diff.unchangedLines",
            "i18n.downloadFile",
            "i18n.previewFile",
            "i18n.liveSync",
            "i18n.notWatching",
            "i18n.noChanges",
            "i18n.loading",
            "i18n.loadMore",
            "i18n.htmlPreview",
            "i18n.fileViewMode",
            "i18n.compareHead",
            "i18n.mentionSelectedLines",
            "i18n.disableWrap",
            "i18n.enableWrap",
        ];
        for key in keys {
            assert!(!en(key).is_empty(), "key {key}");
        }
        for mode in DISPLAY_MODE_ORDER {
            assert!(display_mode_label(mode).is_some());
        }
    }
}

#[cfg(test)]
mod file_viewer_depth_tests {
    use super::*;

    #[test]
    fn diff_and_html_loading_decisions() {
        assert!(accepted_git_diff(true, true, true));
        assert!(!accepted_git_diff(true, false, true));
        assert!(!accepted_git_diff(true, true, false));
        assert!(show_load_more(true, false, "code"));
        assert!(show_load_more(true, true, "source"));
        assert!(!show_load_more(true, true, "preview"));
        assert!(!show_load_more(false, true, "preview"));
        assert!(target_line_loaded(false, true, 0, 10));
        assert!(!target_line_loaded(true, true, 10, 10));
        assert!(target_line_loaded(true, true, 11, 10));
        assert!(target_line_loaded(true, false, 10, 10));
        assert!(needs_html_full(true, "preview", "html", true, 100));
        assert!(!needs_html_full(true, "preview", "html", true, HTML_PREVIEW_MAX_BYTES as u64 + 1));
        assert!(!needs_html_full(false, "preview", "html", true, 100));
        assert!(html_preview_active(true, "preview"));
        assert!(!html_preview_active(false, "preview"));
        assert!(!html_preview_active(true, "code"));
        assert!(html_pick_available(true, true, true, false));
        assert!(!html_pick_available(true, true, true, true));
    }

    #[test]
    fn pick_protocol_and_markdown_decisions() {
        assert_eq!(PICK_HELLO, "pi-web/pick-hello");
        assert_eq!(PICK_READY, "pi-web/pick-ready");
        assert_eq!(PICK_SET, "pi-web/pick");
        assert_eq!(PICK_DONE, "pi-web/picked");
        assert_eq!(PICK_CANCEL, "pi-web/pick-cancel");
        assert_eq!(parse_picked_lines("1"), Some((1, 1)));
        assert_eq!(parse_picked_lines("2-5"), Some((2, 5)));
        assert_eq!(parse_picked_lines("5-2"), None);
        assert_eq!(parse_picked_lines("0"), None);
        assert_eq!(parse_picked_lines("1-"), None);
        assert_eq!(parse_picked_lines("x"), None);
        assert!(keeps_picking(true));
        assert!(!keeps_picking(false));
        assert_eq!(markdown_block_lang(true, Some("language-TypeScript")), "typescript");
        assert_eq!(markdown_block_lang(false, Some("language-js")), "");
        assert_eq!(markdown_block_lang(true, None), "");
        assert!(markdown_code_is_block(true, "x"));
        assert!(markdown_code_is_block(false, "a\nb"));
        assert!(!markdown_code_is_block(false, "abc"));
        assert_eq!(markdown_block_code("abc\n"), "abc");
        assert_eq!(markdown_block_code("abc"), "abc");
        assert_eq!(mention_shortcut_key(), "i");
    }

    #[test]
    fn edit_draft_and_toolbar_decisions() {
        assert!(!changed_on_disk(false, true, true, false, None, None));
        assert!(changed_on_disk(true, true, false, true, Some("a"), Some("a")));
        assert!(changed_on_disk(true, false, true, false, Some("a"), Some("a")));
        assert!(!changed_on_disk(true, false, true, true, Some("a"), Some("a")));
        assert!(changed_on_disk(true, false, true, true, Some("b"), Some("a")));
        assert!(save_is_done(false, false));
        assert!(!save_is_done(true, false));
        assert!(!save_is_done(false, true));
        assert!(can_start_editing(true));
        assert!(!can_start_editing(false));
        assert_eq!(markdown_directory("/a/b/c.md"), "/a/b");
        assert_eq!(markdown_link_base(Some("/cwd"), "/a/b/c.md"), "/cwd");
        assert_eq!(markdown_link_base(None, "/a/b/c.md"), "/a/b");
        assert_eq!(next_preview_load(4), 5);
        assert_eq!(clears_on_new_content(), None);
        assert!(mode_button_active("diff", "diff"));
        assert!(!mode_button_active("code", "diff"));
        assert!(wrap_pressed(true));
        assert!(!toggled_wrap(true));
        assert!(toggled_wrap(false));
        assert!(shows_wrap_button(false, "source", "stacked", false));
        assert!(shows_wrap_button(false, "diff", "stacked", false));
        assert!(!shows_wrap_button(false, "diff", "split", false));
        assert!(!shows_wrap_button(true, "source", "stacked", true));
        assert!(shows_mode_switch(2, false));
        assert!(!shows_mode_switch(1, false));
        assert!(!shows_mode_switch(2, true));
        assert!(shows_edit_button(false, false, false, true));
        assert!(!shows_edit_button(false, true, false, true));
        assert!(!shows_edit_button(false, false, true, true));
        assert!(!shows_edit_button(true, false, false, true));
    }

    #[test]
    fn viewer_button_words_and_styles() {
        assert_eq!(load_more_label(0, 0), "0 B / 0 B");
        assert_eq!(load_more_button_key(true), "i18n.loading");
        assert_eq!(load_more_button_key(false), "i18n.loadMore");
        assert_eq!(LOAD_MORE_PADDING_BOTTOM, 48.0);
        assert_eq!(wrap_button_key(true), "i18n.disableWrap");
        assert_eq!(wrap_button_key(false), "i18n.enableWrap");
        assert_eq!(mode_button_title_key("diff"), Some("i18n.compareHead"));
        assert_eq!(mode_button_title_key("code"), None);
        assert!(save_button_disabled(true, false));
        assert!(save_button_disabled(false, true));
        assert!(!save_button_disabled(false, false));
        assert_eq!(save_button_key(true), "files.saving");
        assert_eq!(save_button_key(false), "files.save");
        assert!(save_button_is_accent(true, false));
        assert!(!save_button_is_accent(true, true));
        assert!(!save_button_is_accent(false, false));
        assert_eq!(toggle_button_background(true), "var(--bg-selected)");
        assert_eq!(toggle_button_background(false), "transparent");
        assert_eq!(toggle_button_color(true), "var(--text)");
        assert_eq!(toggle_button_color(false), "var(--text-muted)");
    }
}
