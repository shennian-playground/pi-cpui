//! Translated from pi-web lib/file-dirent.ts (dirent core).

pub const FILE_DIRENT_MODULE: &str = "file-dirent";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_dirent_matches_source() {
        assert_eq!(FILE_DIRENT_MODULE, "file-dirent");
    }
}
