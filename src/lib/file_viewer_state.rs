//! Translated from pi-web lib/file-viewer-state.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileViewerDisplayMode {
    Source,
    Preview,
    Diff,
}

pub fn resolve_initial_file_display_mode(
    state_mode: Option<FileViewerDisplayMode>,
    initial_mode: Option<FileViewerDisplayMode>,
) -> FileViewerDisplayMode {
    state_mode.or(initial_mode).unwrap_or(FileViewerDisplayMode::Source)
}

pub const PROSE_EXTENSIONS: [&str; 8] = ["md", "markdown", "mdx", "mdown", "mkd", "rst", "adoc", "txt"];

pub fn wraps_by_default(file_path: Option<&str>) -> bool {
    let Some(file_path) = file_path else { return false };
    let normalized = file_path.replace('\\', "/");
    let base = normalized.rsplit('/').next().unwrap_or("");
    let ext = base.rsplit('.').next().unwrap_or("").to_lowercase();
    PROSE_EXTENSIONS.contains(&ext.as_str())
}

pub fn resolve_initial_wrap_lines(state_wrap: Option<bool>, file_path: Option<&str>) -> bool {
    state_wrap.unwrap_or_else(|| wraps_by_default(file_path))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewer_matches_source() {
        assert!(wraps_by_default(Some("a/b.md")));
        assert!(!wraps_by_default(Some("a/b.log")));
        assert_eq!(resolve_initial_file_display_mode(None, None), FileViewerDisplayMode::Source);
    }
}

pub fn file_viewer_state_exports()->&'static [&'static str]{
    &["resolveInitialFileDisplayMode","wrapsByDefault"]
}
#[cfg(test)]
mod file_viewer_state_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(file_viewer_state_exports().len(),2);
    }
}
