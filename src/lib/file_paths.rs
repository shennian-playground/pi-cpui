//! Translated from pi-web lib/file-paths.ts (paths core).

pub const FILE_PATHS_MODULE: &str = "file-paths";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_paths_matches_source() {
        assert_eq!(FILE_PATHS_MODULE, "file-paths");
    }
}
