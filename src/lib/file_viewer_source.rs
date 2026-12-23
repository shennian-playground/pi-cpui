//! Translated from pi-web lib/file-viewer-source.ts (viewer core).

pub const SOURCE_HIGHLIGHT_MAX_LINES: usize = 1_000;
pub const SPLIT_DIFF_MIN_WIDTH: u32 = 520;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_viewer_source_matches_source() {
        assert_eq!(SOURCE_HIGHLIGHT_MAX_LINES, 1_000);
        assert_eq!(SPLIT_DIFF_MIN_WIDTH, 520);
    }
}
