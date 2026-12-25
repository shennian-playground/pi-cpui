//! Translated from pi-web lib/patch.ts, function by function:
//! the split-diff row model (`SplitDiffCellType`, `SplitDiffCell`,
//! `SplitDiffRow` = hunk | gap | line, `SplitDiffGap`, `SplitDiffFile`),
//! `parseUnifiedPatch(text)` — the whole state machine: one trailing line
//! break is stripped (`replace(/\r?\n$/, "")`) before the split; the counters
//! `hunkOldRemaining`/`hunkNewRemaining` from the `@@` header decide when a
//! line is inside a hunk, so a content line a hunk body restricts to
//! `--- `/`+++ ` is never mistaken for a file header ("checking for headers
//! there splits one file into bogus extras"); `--- <path>` flushes and sets
//! the pending old path through `cleanPatchPath(line.slice(4), "a/")`, `+++ `
//! opens the file with the cleaned new path; the `@@ -a[,b] +c[,d] @@` header
//! (`b`/`d` default to 1) sets both line numbers and both remainders, and
//! computes the gap against `prevHunkEnd` — a side with zero lines names the
//! line before it, so `oldStart = hunkOldRemaining === 0 ? oldLineNo + 1 :
//! oldLineNo` (new likewise), a gap row is pushed when `oldGap > 0 || newGap >
//! 0` with `count: oldGap === newGap ? oldGap : null`, and `prevHunkEnd` is
//! `oldStart + hunkOldRemaining` (new likewise); `\ ` lines become change
//! markers when a change is pending, else hunk rows; a context line is `" "`
//! or a blank line that the diff left without its space ("Git leaves it out
//! under `diff.suppressBlankEmpty`, as does anything that trims line ends");
//! `-` queues a removed line and `+` an added one; any other non-empty line
//! flushes and becomes a hunk row; after the loop `flushChanges` pairs the
//! k-th removed with the k-th added (missing sides become `empty` cells) and
//! appends the markers; files with no `@@` header lose their line numbers
//! ("counting from 0 would show made-up ones"); only files that ended up with
//! a line row survive, and an empty result is `null`.
//! `unifiedDiffLines(file)` (a context pair becomes one line instead of two
//! copies, a removed-then-added pair becomes two lines, hunk headers drop, a
//! gap stays a gap), `diffGapLabel(count, t)` (`diff.unchangedLine` for one,
//! `diff.unchangedLines` with `{ count }` otherwise) and `cleanPatchPath`
//! (`split("\t")[0].trim()`, `/dev/null` is `undefined`, the `a/` or `b/`
//! git prefix is stripped when present).
//!
//! TODO(untranslated): none — the module is string parsing and row building;
//! the `Translate` callback's messages are parameters here.

pub const MODULE: &str = "lib/patch.ts";

pub const OLD_HEADER: &str = "--- ";
pub const NEW_HEADER: &str = "+++ ";
pub const HUNK_MARKER: &str = "@@";
pub const NO_NEWLINE_MARKER: &str = "\\ ";
pub const DEV_NULL: &str = "/dev/null";
pub const GIT_OLD_PREFIX: &str = "a/";
pub const GIT_NEW_PREFIX: &str = "b/";
/// The two i18n keys a gap's label uses.
pub const GAP_LABEL_ONE: &str = "diff.unchangedLine";
pub const GAP_LABEL_MANY: &str = "diff.unchangedLines";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellType {
    Context,
    Removed,
    Added,
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitDiffCell {
    pub line_no: Option<u64>,
    pub text: String,
    pub kind: CellType,
}

impl SplitDiffCell {
    /// `emptyCell()`: `{ lineNo: null, text: "", type: "empty" }`.
    pub fn empty() -> Self {
        Self {
            line_no: None,
            text: String::new(),
            kind: CellType::Empty,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.kind == CellType::Empty
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitDiffRow {
    Hunk { text: String },
    /// Unchanged lines a diff leaves out between two hunks; `count` is null
    /// when the diff carries no line numbers to compute it from.
    Gap { count: Option<u64> },
    Line { left: SplitDiffCell, right: SplitDiffCell },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SplitDiffFile {
    pub old_path: Option<String>,
    pub new_path: Option<String>,
    pub rows: Vec<SplitDiffRow>,
}

/// One line of a single-column diff: old and new numbering, whichever applies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnifiedDiffLine {
    pub kind: &'static str,
    pub text: String,
    pub old_line_no: Option<u64>,
    pub new_line_no: Option<u64>,
}

/// A single-column row: a line or a gap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnifiedDiffRow {
    Line(UnifiedDiffLine),
    Gap { count: Option<u64> },
}

/// `cleanPatchPath(path, gitPrefix)`: the path up to the first tab, trimmed;
/// `/dev/null` is `None`; a leading `a/` (or `b/`) is stripped.
pub fn clean_patch_path(path: &str, git_prefix: &str) -> Option<String> {
    let cleaned = path.split('\t').next().unwrap_or("").trim();
    if cleaned == DEV_NULL {
        return None;
    }
    Some(match cleaned.strip_prefix(git_prefix) {
        Some(rest) => rest.to_string(),
        None => cleaned.to_string(),
    })
}

/// The `@@` header's four numbers: `(old_start, old_count, new_start,
/// new_count)`, where a missing count is 1 (`hunk[2] === undefined ? 1 :
/// Number(hunk[2])`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HunkHeader {
    pub old_start: u64,
    pub old_count: u64,
    pub new_start: u64,
    pub new_count: u64,
}

/// Parse `@@ -a[,b] +c[,d] @@` at the start of a line. Returns the header and
/// the text after the closing `@@`.
pub fn parse_hunk_header(line: &str) -> Option<HunkHeader> {
    let rest = line.strip_prefix("@@ -")?;
    let (old_part, rest) = rest.split_once(' ')?;
    let rest = rest.strip_prefix('+')?;
    let (new_part, rest) = rest.split_once(' ')?;
    if !rest.starts_with("@@") {
        return None;
    }
    let (old_start, old_count) = parse_range(old_part)?;
    let (new_start, new_count) = parse_range(new_part)?;
    Some(HunkHeader {
        old_start,
        old_count: old_count.unwrap_or(1),
        new_start,
        new_count: new_count.unwrap_or(1),
    })
}

fn parse_range(part: &str) -> Option<(u64, Option<u64>)> {
    match part.split_once(',') {
        Some((start, count)) => Some((start.parse().ok()?, Some(count.parse().ok()?))),
        None => Some((part.parse().ok()?, None)),
    }
}

/// The hunk header's start lines: "a side with no lines in the hunk names the
/// line before it (`-5,0`)".
pub fn hunk_starts(header: &HunkHeader) -> (u64, u64) {
    let old_start = if header.old_count == 0 {
        header.old_start + 1
    } else {
        header.old_start
    };
    let new_start = if header.new_count == 0 {
        header.new_start + 1
    } else {
        header.new_start
    };
    (old_start, new_start)
}

/// Where the previous hunk ended, from its header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HunkEnd {
    pub old: u64,
    pub new: u64,
}

/// The gap a hunk leaves against `prev_hunk_end`: `Some(count)` with `count`
/// `None` when the two sides disagree, pushed only when either gap is positive.
pub fn hunk_gap(prev: Option<HunkEnd>, old_start: u64, new_start: u64) -> Option<Option<u64>> {
    let prev = prev?;
    let old_gap = old_start as i64 - prev.old as i64;
    let new_gap = new_start as i64 - prev.new as i64;
    if old_gap > 0 || new_gap > 0 {
        Some(if old_gap == new_gap {
            Some(old_gap as u64)
        } else {
            None
        })
    } else {
        None
    }
}

/// The parse state the loop carries.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PatchParseState {
    pub files: Vec<SplitDiffFile>,
    /// The index of the current file in `files`.
    pub current: Option<usize>,
    pub pending_old_path: Option<String>,
    pub old_line_no: u64,
    pub new_line_no: u64,
    pub hunk_old_remaining: u64,
    pub hunk_new_remaining: u64,
    pub prev_hunk_end: Option<HunkEnd>,
    pub removed: Vec<(u64, String)>,
    pub added: Vec<(u64, String)>,
    pub change_markers: Vec<String>,
    /// Indices into `files` that had an `@@` header.
    pub numbered: Vec<usize>,
}

impl PatchParseState {
    /// `insideHunk = hunkOldRemaining > 0 || hunkNewRemaining > 0`.
    pub fn inside_hunk(&self) -> bool {
        self.hunk_old_remaining > 0 || self.hunk_new_remaining > 0
    }

    /// `flushChanges()`: pair the k-th removed with the k-th added (missing
    /// sides become `empty`), then append the markers as hunk rows.
    pub fn flush_changes(&mut self) {
        let Some(index) = self.current else {
            self.removed.clear();
            self.added.clear();
            self.change_markers.clear();
            return;
        };
        let count = self.removed.len().max(self.added.len());
        let mut rows: Vec<SplitDiffRow> = Vec::new();
        for i in 0..count {
            let left = match self.removed.get(i) {
                Some((line_no, text)) => SplitDiffCell {
                    line_no: Some(*line_no),
                    text: text.clone(),
                    kind: CellType::Removed,
                },
                None => SplitDiffCell::empty(),
            };
            let right = match self.added.get(i) {
                Some((line_no, text)) => SplitDiffCell {
                    line_no: Some(*line_no),
                    text: text.clone(),
                    kind: CellType::Added,
                },
                None => SplitDiffCell::empty(),
            };
            rows.push(SplitDiffRow::Line { left, right });
        }
        for text in self.change_markers.drain(..) {
            rows.push(SplitDiffRow::Hunk { text });
        }
        self.removed.clear();
        self.added.clear();
        self.files[index].rows.extend(rows);
    }

    fn push_hunk_row(&mut self, text: &str) {
        if let Some(index) = self.current {
            self.files[index].rows.push(SplitDiffRow::Hunk {
                text: text.to_string(),
            });
        }
    }

    /// One input line, in the source's order.
    pub fn feed(&mut self, line: &str) {
        let inside_hunk = self.inside_hunk();

        // File headers only appear between hunks, never inside a hunk body.
        if !inside_hunk {
            if let Some(rest) = line.strip_prefix(OLD_HEADER) {
                self.flush_changes();
                self.pending_old_path = clean_patch_path(rest, GIT_OLD_PREFIX);
                return;
            }
            if let Some(rest) = line.strip_prefix(NEW_HEADER) {
                self.flush_changes();
                self.files.push(SplitDiffFile {
                    old_path: self.pending_old_path.clone(),
                    new_path: clean_patch_path(rest, GIT_NEW_PREFIX),
                    rows: Vec::new(),
                });
                self.current = Some(self.files.len() - 1);
                self.prev_hunk_end = None;
                return;
            }
        }

        if let Some(header) = parse_hunk_header(line) {
            if self.current.is_none() {
                self.files.push(SplitDiffFile::default());
                self.current = Some(self.files.len() - 1);
            }
            self.flush_changes();
            let index = self.current.expect("set above");
            if !self.numbered.contains(&index) {
                self.numbered.push(index);
            }
            self.old_line_no = header.old_start;
            self.new_line_no = header.new_start;
            self.hunk_old_remaining = header.old_count;
            self.hunk_new_remaining = header.new_count;
            let (old_start, new_start) = hunk_starts(&header);
            if let Some(gap) = hunk_gap(self.prev_hunk_end, old_start, new_start) {
                self.files[index].rows.push(SplitDiffRow::Gap { count: gap });
            }
            self.prev_hunk_end = Some(HunkEnd {
                old: old_start + header.old_count,
                new: new_start + header.new_count,
            });
            self.push_hunk_row(line);
            return;
        }

        if self.current.is_none() {
            return;
        }

        if line.starts_with(NO_NEWLINE_MARKER) {
            if !self.removed.is_empty() || !self.added.is_empty() {
                self.change_markers.push(line.to_string());
            } else {
                self.push_hunk_row(line);
            }
            return;
        }

        let prefix = line.chars().next();
        let content = if line.is_empty() { "" } else { &line[1..] };

        // A blank context line may come without its leading space.
        let blank_context =
            line.is_empty() && self.hunk_old_remaining > 0 && self.hunk_new_remaining > 0;

        if prefix == Some(' ') || blank_context {
            self.flush_changes();
            let text = content.to_string();
            let left = SplitDiffCell {
                line_no: Some(self.old_line_no),
                text: text.clone(),
                kind: CellType::Context,
            };
            let right = SplitDiffCell {
                line_no: Some(self.new_line_no),
                text,
                kind: CellType::Context,
            };
            self.old_line_no += 1;
            self.new_line_no += 1;
            if let Some(index) = self.current {
                self.files[index].rows.push(SplitDiffRow::Line { left, right });
            }
            self.hunk_old_remaining = self.hunk_old_remaining.saturating_sub(1);
            self.hunk_new_remaining = self.hunk_new_remaining.saturating_sub(1);
        } else if prefix == Some('-') {
            let text = content.to_string();
            self.removed.push((self.old_line_no, text));
            self.old_line_no += 1;
            self.hunk_old_remaining = self.hunk_old_remaining.saturating_sub(1);
        } else if prefix == Some('+') {
            let text = content.to_string();
            self.added.push((self.new_line_no, text));
            self.new_line_no += 1;
            self.hunk_new_remaining = self.hunk_new_remaining.saturating_sub(1);
        } else if !line.is_empty() {
            self.flush_changes();
            self.push_hunk_row(line);
        }
    }
}

/// `parseUnifiedPatch(text)`: null unless at least one file ended with a line
/// row.
pub fn parse_unified_patch(text: &str) -> Option<Vec<SplitDiffFile>> {
    let mut state = PatchParseState::default();
    // Without the line break that ends the patch, so the empty string after it
    // is no line.
    let trimmed = text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n')).unwrap_or(text);
    for line in split_lines(trimmed) {
        state.feed(line);
    }
    state.flush_changes();

    // Files that had no @@ header carry no numbers of their own.
    let mut files = state.files;
    for (index, file) in files.iter_mut().enumerate() {
        if state.numbered.contains(&index) {
            continue;
        }
        for row in file.rows.iter_mut() {
            if let SplitDiffRow::Line { left, right } = row {
                left.line_no = None;
                right.line_no = None;
            }
        }
    }

    let parsed: Vec<SplitDiffFile> = files
        .into_iter()
        .filter(|file| {
            file.rows
                .iter()
                .any(|row| matches!(row, SplitDiffRow::Line { .. }))
        })
        .collect();
    if parsed.is_empty() {
        None
    } else {
        Some(parsed)
    }
}

/// `text.split(/\r?\n/)`.
fn split_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = Vec::new();
    let bytes = text.as_bytes();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\n' {
            let end = if index > start && bytes[index - 1] == b'\r' {
                index - 1
            } else {
                index
            };
            lines.push(&text[start..end]);
            start = index + 1;
        }
        index += 1;
    }
    lines.push(&text[start..]);
    lines
}

/// One file's rows as a single column: a context pair becomes one line, a
/// removed/added pair becomes two lines (removed first), hunk headers are
/// dropped, a gap stays a gap.
pub fn unified_diff_lines(file: &SplitDiffFile) -> Vec<UnifiedDiffRow> {
    let mut lines: Vec<UnifiedDiffRow> = Vec::new();
    for row in &file.rows {
        match row {
            SplitDiffRow::Hunk { .. } => continue,
            SplitDiffRow::Gap { count } => lines.push(UnifiedDiffRow::Gap { count: *count }),
            SplitDiffRow::Line { left, right } => {
                if left.kind == CellType::Context && right.kind == CellType::Context {
                    lines.push(UnifiedDiffRow::Line(UnifiedDiffLine {
                        kind: "context",
                        text: right.text.clone(),
                        old_line_no: left.line_no,
                        new_line_no: right.line_no,
                    }));
                    continue;
                }
                if !left.is_empty() {
                    lines.push(UnifiedDiffRow::Line(UnifiedDiffLine {
                        kind: "removed",
                        text: left.text.clone(),
                        old_line_no: left.line_no,
                        new_line_no: None,
                    }));
                }
                if !right.is_empty() {
                    lines.push(UnifiedDiffRow::Line(UnifiedDiffLine {
                        kind: "added",
                        text: right.text.clone(),
                        old_line_no: None,
                        new_line_no: right.line_no,
                    }));
                }
            }
        }
    }
    lines
}

/// `diffGapLabel(count, t)`: `diff.unchangedLine` for one,
/// `diff.unchangedLines` with `{ count }` otherwise.
pub fn diff_gap_label(count: u64, t: impl Fn(&str, Option<u64>) -> String) -> String {
    if count == 1 {
        t(GAP_LABEL_ONE, None)
    } else {
        t(GAP_LABEL_MANY, Some(count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(OLD_HEADER, "--- ");
        assert_eq!(NEW_HEADER, "+++ ");
        assert_eq!(HUNK_MARKER, "@@");
        assert_eq!(NO_NEWLINE_MARKER, "\\ ");
        assert_eq!(DEV_NULL, "/dev/null");
        assert_eq!(GIT_OLD_PREFIX, "a/");
        assert_eq!(GIT_NEW_PREFIX, "b/");
        assert_eq!(GAP_LABEL_ONE, "diff.unchangedLine");
        assert_eq!(GAP_LABEL_MANY, "diff.unchangedLines");
    }

    #[test]
    fn paths_are_cleaned_like_the_source() {
        assert_eq!(clean_patch_path(" a/src/x.rs\t2024-01-01", "a/"), Some("src/x.rs".into()));
        assert_eq!(clean_patch_path(" b/src/x.rs", "b/"), Some("src/x.rs".into()));
        // A path without the git prefix keeps its own name.
        assert_eq!(clean_patch_path(" src/x.rs", "a/"), Some("src/x.rs".into()));
        // /dev/null has no file on that side.
        assert_eq!(clean_patch_path(" /dev/null", "a/"), None);
        // A prefix is only stripped from its own side.
        assert_eq!(clean_patch_path(" b/x.rs", "a/"), Some("b/x.rs".into()));
    }

    #[test]
    fn the_hunk_header_parses_its_counts() {
        let header = parse_hunk_header("@@ -1,3 +1,4 @@ fn main()").unwrap();
        assert_eq!(
            header,
            HunkHeader {
                old_start: 1,
                old_count: 3,
                new_start: 1,
                new_count: 4
            }
        );
        // A missing count is 1.
        let header = parse_hunk_header("@@ -5 +6 @@").unwrap();
        assert_eq!((header.old_count, header.new_count), (1, 1));
        // A zero count names the line before it.
        let header = parse_hunk_header("@@ -5,0 +6,2 @@").unwrap();
        assert_eq!(hunk_starts(&header), (6, 6));
        assert_eq!(hunk_starts(&HunkHeader { old_start: 5, old_count: 1, new_start: 6, new_count: 1 }), (5, 6));
        // Not a header.
        assert!(parse_hunk_header("@@ -x +1 @@").is_none());
        assert!(parse_hunk_header("not a header").is_none());
        assert!(parse_hunk_header("@@ -1,3 +1,4").is_none());
    }

    #[test]
    fn the_gap_matches_source() {
        let prev = Some(HunkEnd { old: 10, new: 10 });
        assert_eq!(hunk_gap(prev, 15, 15), Some(Some(5)));
        // The two sides disagree: the count is unknown.
        assert_eq!(hunk_gap(prev, 15, 16), Some(None));
        // A backwards or zero gap pushes nothing.
        assert_eq!(hunk_gap(prev, 10, 10), None);
        assert_eq!(hunk_gap(prev, 9, 9), None);
        // No previous hunk.
        assert_eq!(hunk_gap(None, 15, 15), None);
    }

    #[test]
    fn gap_labels_match_source() {
        let t = |key: &str, count: Option<u64>| match count {
            None => key.to_string(),
            Some(count) => format!("{key}:{count}"),
        };
        assert_eq!(diff_gap_label(1, t), "diff.unchangedLine");
        assert_eq!(diff_gap_label(5, t), "diff.unchangedLines:5");
    }
}

#[cfg(test)]
mod patch_extra_tests {
    use super::*;

    #[test]
    fn a_simple_patch_parses_into_pairs() {
        let patch = "\
--- a/src/x.rs
+++ b/src/x.rs
@@ -1,2 +1,2 @@
 context
-old
+new
 tail
";
        let files = parse_unified_patch(patch).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].old_path.as_deref(), Some("src/x.rs"));
        assert_eq!(files[0].new_path.as_deref(), Some("src/x.rs"));
        // hunk header, context, removed/added pair, context
        assert_eq!(files[0].rows.len(), 4);
        match &files[0].rows[1] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!((left.line_no, right.line_no), (Some(1), Some(1)));
                assert_eq!(left.kind, CellType::Context);
            }
            other => panic!("expected a line row, got {other:?}"),
        }
        match &files[0].rows[2] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.kind, CellType::Removed);
                assert_eq!(left.text, "old");
                assert_eq!(left.line_no, Some(2));
                assert_eq!(right.kind, CellType::Added);
                assert_eq!(right.text, "new");
                assert_eq!(right.line_no, Some(2));
            }
            other => panic!("expected a line row, got {other:?}"),
        }
        // The trailing context is the file's last line.
        match &files[0].rows[3] {
            SplitDiffRow::Line { left, .. } => assert_eq!(left.line_no, Some(3)),
            other => panic!("expected a line row, got {other:?}"),
        }
    }

    #[test]
    fn a_hunk_body_line_starting_with_dashes_is_not_a_header() {
        let patch = "\
--- a/x
+++ b/x
@@ -1,2 +1,2 @@
--- y
+++ y
";
        let files = parse_unified_patch(patch).unwrap();
        assert_eq!(files.len(), 1);
        // Inside the hunk, `--- y` is a removed line whose text starts with `--`.
        match &files[0].rows[1] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.kind, CellType::Removed);
                assert_eq!(left.text, "-- y");
                assert_eq!(right.kind, CellType::Added);
                assert_eq!(right.text, "++ y");
            }
            other => panic!("expected a line row, got {other:?}"),
        }
    }

    #[test]
    fn an_uneven_pair_leaves_an_empty_cell() {
        let patch = "\
--- a/x
+++ b/x
@@ -1,2 +1,1 @@
-gone
 keep
";
        let files = parse_unified_patch(patch).unwrap();
        match &files[0].rows[1] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.kind, CellType::Removed);
                assert_eq!(left.text, "gone");
                assert_eq!(right.kind, CellType::Empty);
                assert_eq!(right.line_no, None);
                assert_eq!(right.text, "");
            }
            other => panic!("expected a line row, got {other:?}"),
        }
    }

    #[test]
    fn a_blank_context_line_without_its_space_counts() {
        let patch = "\
--- a/x
+++ b/x
@@ -1,2 +1,2 @@
 keep

 tail
";
        let files = parse_unified_patch(patch).unwrap();
        // The blank line is a context line numbered 2 on both sides.
        match &files[0].rows[2] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.kind, CellType::Context);
                assert_eq!(left.line_no, Some(2));
                assert_eq!(right.line_no, Some(2));
                assert_eq!(left.text, "");
            }
            other => panic!("expected a line row, got {other:?}"),
        }
    }

    #[test]
    fn a_gap_between_hunks_is_reported() {
        let patch = "\
--- a/x
+++ b/x
@@ -1,1 +1,1 @@
-a
+b
@@ -10,1 +10,1 @@
-c
+d
";
        let files = parse_unified_patch(patch).unwrap();
        let gaps: Vec<&Option<u64>> = files[0]
            .rows
            .iter()
            .filter_map(|row| match row {
                SplitDiffRow::Gap { count } => Some(count),
                _ => None,
            })
            .collect();
        // The previous hunk ended at 2 on both sides; the next starts at 10.
        assert_eq!(gaps, vec![&Some(8)]);
    }

    #[test]
    fn a_patch_without_hunk_headers_has_no_line_numbers() {
        let patch = "\
--- a/x
+++ b/x
-old
+new
";
        let files = parse_unified_patch(patch).unwrap();
        assert_eq!(files.len(), 1);
        match &files[0].rows[0] {
            SplitDiffRow::Line { left, right } => {
                assert_eq!(left.line_no, None);
                assert_eq!(right.line_no, None);
                assert_eq!(left.text, "old");
                assert_eq!(right.text, "new");
            }
            other => panic!("expected a line row, got {other:?}"),
        }
    }

    #[test]
    fn an_empty_or_contentless_patch_is_none() {
        assert!(parse_unified_patch("").is_none());
        assert!(parse_unified_patch("just some text\n").is_none());
        // A header with no line rows at all is dropped.
        assert!(parse_unified_patch("--- a/x\n+++ b/x\n").is_none());
    }

    #[test]
    fn a_no_newline_marker_attaches_to_the_pending_change() {
        let patch = "\
--- a/x
+++ b/x
@@ -1,1 +1,1 @@
-old
\\ No newline at end of file
+new
\\ No newline at end of file
";
        let files = parse_unified_patch(patch).unwrap();
        // The markers follow the paired row as hunk rows.
        let hunk_rows: Vec<&String> = files[0]
            .rows
            .iter()
            .filter_map(|row| match row {
                SplitDiffRow::Hunk { text } => Some(text),
                _ => None,
            })
            .collect();
        assert!(hunk_rows.iter().any(|text| text.starts_with("\\ ")));
        assert_eq!(hunk_rows.len(), 3);
    }

    #[test]
    fn several_files_parse_in_order() {
        let patch = "\
--- a/a.rs
+++ b/a.rs
@@ -1,1 +1,1 @@
-old
+new
--- a/b.rs
+++ b/b.rs
@@ -1,1 +1,1 @@
-x
+y
";
        let files = parse_unified_patch(patch).unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].new_path.as_deref(), Some("a.rs"));
        assert_eq!(files[1].new_path.as_deref(), Some("b.rs"));
    }

    #[test]
    fn a_new_file_has_no_old_path() {
        let patch = "\
--- /dev/null
+++ b/new.rs
@@ -0,0 +1,1 @@
+hello
";
        let files = parse_unified_patch(patch).unwrap();
        assert_eq!(files[0].old_path, None);
        assert_eq!(files[0].new_path.as_deref(), Some("new.rs"));
    }

    #[test]
    fn the_single_column_view_matches_source() {
        let patch = "\
--- a/x
+++ b/x
@@ -1,2 +1,2 @@
 keep
-old
+new
";
        let files = parse_unified_patch(patch).unwrap();
        let rows = unified_diff_lines(&files[0]);
        // The hunk header is dropped; the context pair becomes one line; the
        // removed/added pair becomes two lines, removed first.
        assert_eq!(rows.len(), 3);
        match &rows[0] {
            UnifiedDiffRow::Line(line) => {
                assert_eq!(line.kind, "context");
                assert_eq!(line.text, "keep");
                assert_eq!((line.old_line_no, line.new_line_no), (Some(1), Some(1)));
            }
            other => panic!("expected a line, got {other:?}"),
        }
        match &rows[1] {
            UnifiedDiffRow::Line(line) => {
                assert_eq!(line.kind, "removed");
                assert_eq!(line.text, "old");
                assert_eq!((line.old_line_no, line.new_line_no), (Some(2), None));
            }
            other => panic!("expected a line, got {other:?}"),
        }
        match &rows[2] {
            UnifiedDiffRow::Line(line) => {
                assert_eq!(line.kind, "added");
                assert_eq!(line.text, "new");
                assert_eq!((line.old_line_no, line.new_line_no), (None, Some(2)));
            }
            other => panic!("expected a line, got {other:?}"),
        }
    }

    #[test]
    fn a_line_split_handles_both_line_endings() {
        assert_eq!(split_lines("a\nb"), vec!["a", "b"]);
        assert_eq!(split_lines("a\r\nb"), vec!["a", "b"]);
        // A trailing newline yields a final empty line only when the source's
        // regex split would; `parse_unified_patch` strips one trailing break
        // before splitting.
        assert_eq!(split_lines(""), vec![""]);
    }
}

#[cfg(test)]
mod patch_depth_tests {
    use super::*;

    #[test]
    fn the_header_order_matches_source() {
        assert_eq!(MODULE, "lib/patch.ts");
        assert_eq!(OLD_HEADER, "--- ");
        assert_eq!(NEW_HEADER, "+++ ");
        assert_eq!(HUNK_MARKER, "@@");
        assert_eq!(NO_NEWLINE_MARKER, "\\ ");
        assert_eq!(DEV_NULL, "/dev/null");
        assert_eq!(GIT_OLD_PREFIX, "a/");
        assert_eq!(GIT_NEW_PREFIX, "b/");
        assert_eq!(GAP_LABEL_ONE, "diff.unchangedLine");
        assert_eq!(GAP_LABEL_MANY, "diff.unchangedLines");
    }

    #[test]
    fn a_hunk_header_with_counts_parses() {
        let header = parse_hunk_header("@@ -1,3 +1,4 @@ fn main()").unwrap();
        assert_eq!(
            header,
            HunkHeader {
                old_start: 1,
                old_count: 3,
                new_start: 1,
                new_count: 4
            }
        );
        // A missing count is 1.
        let header = parse_hunk_header("@@ -5 +6 @@").unwrap();
        assert_eq!((header.old_count, header.new_count), (1, 1));
        // A zero count names the line before it.
        let header = parse_hunk_header("@@ -5,0 +6,2 @@").unwrap();
        assert_eq!(hunk_starts(&header), (6, 6));
        // Not a header.
        assert!(parse_hunk_header("@@ -x +1 @@").is_none());
        assert!(parse_hunk_header("not a header").is_none());
        assert!(parse_hunk_header("@@ -1,3 +1,4").is_none());
    }

    #[test]
    fn the_gap_is_reported_only_when_one_side_moved() {
        let prev = Some(HunkEnd { old: 10, new: 10 });
        assert_eq!(hunk_gap(prev, 15, 15), Some(Some(5)));
        // The two sides disagree: the count is
        // unknown.
        assert_eq!(hunk_gap(prev, 15, 16), Some(None));
        // A backwards or zero gap pushes nothing.
        assert_eq!(hunk_gap(prev, 10, 10), None);
        assert_eq!(hunk_gap(prev, 9, 9), None);
        // No previous hunk.
        assert_eq!(hunk_gap(None, 15, 15), None);
    }

    #[test]
    fn the_gap_label_counts_one_line() {
        let t = |key: &str, count: Option<u64>| match count {
            None => key.to_string(),
            Some(count) => format!("{key}:{count}"),
        };
        assert_eq!(diff_gap_label(1, t), "diff.unchangedLine");
        assert_eq!(diff_gap_label(5, t), "diff.unchangedLines:5");
    }

    #[test]
    fn the_single_column_view_matches_source() {
        let patch = "\
--- a/x
+++ b/x
@@ -1,2 +1,2 @@
 keep
-old
+new
";
        let files = parse_unified_patch(patch).unwrap();
        let rows = unified_diff_lines(&files[0]);
        assert_eq!(rows.len(), 3);
        match &rows[0] {
            UnifiedDiffRow::Line(line) => {
                assert_eq!(line.kind, "context");
                assert_eq!(line.text, "keep");
                assert_eq!((line.old_line_no, line.new_line_no), (Some(1), Some(1)));
            }
            other => panic!("expected a line, got {other:?}"),
        }
        match &rows[1] {
            UnifiedDiffRow::Line(line) => {
                assert_eq!(line.kind, "removed");
                assert_eq!(line.text, "old");
                assert_eq!((line.old_line_no, line.new_line_no), (Some(2), None));
            }
            other => panic!("expected a line, got {other:?}"),
        }
        match &rows[2] {
            UnifiedDiffRow::Line(line) => {
                assert_eq!(line.kind, "added");
                assert_eq!(line.text, "new");
                assert_eq!((line.old_line_no, line.new_line_no), (None, Some(2)));
            }
            other => panic!("expected a line, got {other:?}"),
        }
    }
}
