//! Translated from pi-web lib/file-viewer-state.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileViewerDisplayMode {
    Source,
    Preview,
    Diff,
}

impl FileViewerDisplayMode {
    pub fn id(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Preview => "preview",
            Self::Diff => "diff",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileViewerState {
    pub display_mode: FileViewerDisplayMode,
    /// Undefined means the reader never chose: the file's own kind decides.
    pub wrap_lines: Option<bool>,
    pub scroll_top: f64,
    pub scroll_left: f64,
}

/// `resolveInitialFileDisplayMode`: state, then the prop, then source.
pub fn resolve_initial_file_display_mode(
    initial_state: Option<&FileViewerState>,
    initial_display_mode: Option<FileViewerDisplayMode>,
) -> FileViewerDisplayMode {
    initial_state
        .map(|state| state.display_mode)
        .or(initial_display_mode)
        .unwrap_or(FileViewerDisplayMode::Source)
}

/// Prose extensions whose long lines wrap by default.
pub const PROSE_EXTENSIONS: [&str; 8] = ["md", "markdown", "mdx", "mdown", "mkd", "rst", "adoc", "txt"];

/// `wrapsByDefault`: prose wraps, source code does not.
pub fn wraps_by_default(file_path: Option<&str>) -> bool {
    let Some(file_path) = file_path else {
        return false;
    };
    let normalized = file_path.replace('\\', "/");
    let base = normalized.rsplit('/').next().unwrap_or("");
    let ext = base.to_lowercase();
    let ext = ext.rsplit('.').next().unwrap_or("");
    PROSE_EXTENSIONS.contains(&ext)
}

/// `resolveInitialWrapLines`: an explicit choice wins over the file's kind.
pub fn resolve_initial_wrap_lines(
    initial_state: Option<Option<bool>>,
    file_path: Option<&str>,
) -> bool {
    initial_state.flatten().unwrap_or_else(|| wraps_by_default(file_path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(mode: FileViewerDisplayMode) -> FileViewerState {
        FileViewerState { display_mode: mode, wrap_lines: None, scroll_top: 0.0, scroll_left: 0.0 }
    }

    #[test]
    fn display_mode_resolution_order() {
        assert_eq!(
            resolve_initial_file_display_mode(Some(&state(FileViewerDisplayMode::Diff)), Some(FileViewerDisplayMode::Preview)),
            FileViewerDisplayMode::Diff
        );
        assert_eq!(
            resolve_initial_file_display_mode(None, Some(FileViewerDisplayMode::Preview)),
            FileViewerDisplayMode::Preview
        );
        assert_eq!(resolve_initial_file_display_mode(None, None), FileViewerDisplayMode::Source);
    }

    #[test]
    fn prose_extensions_wrap() {
        for path in ["a.md", "a.markdown", "dir/A.TXT", "x.rst", "y.adoc", "z.mdx", "m.mdown", "n.mkd"] {
            assert!(wraps_by_default(Some(path)), "{path}");
        }
        for path in ["a.rs", "a.log", "Makefile", "a.md.txt.bak"] {
            assert!(!wraps_by_default(Some(path)), "{path}");
        }
        assert!(!wraps_by_default(None));
    }

    #[test]
    fn explicit_wrap_choice_wins() {
        assert!(resolve_initial_wrap_lines(Some(Some(true)), Some("a.rs")));
        assert!(!resolve_initial_wrap_lines(Some(Some(false)), Some("a.md")));
        assert!(resolve_initial_wrap_lines(None, Some("a.md")));
        assert!(resolve_initial_wrap_lines(Some(None), Some("a.md")));
    }

    #[test]
    fn display_mode_ids_match_source() {
        assert_eq!(FileViewerDisplayMode::Source.id(), "source");
        assert_eq!(FileViewerDisplayMode::Preview.id(), "preview");
        assert_eq!(FileViewerDisplayMode::Diff.id(), "diff");
    }
}
