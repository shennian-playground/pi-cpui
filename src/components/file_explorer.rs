//! Translated from pi-web components/FileExplorer.tsx (numeric layout).

pub const FILE_EXPLORER_DEPTH_INDENT: f32 = 14.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_explorer_matches_source() {
        assert_eq!(FILE_EXPLORER_DEPTH_INDENT, 14.0);
    }
}
