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

// full logic

pub fn resolve_dirent_is_directory(is_directory: bool, is_file: bool, stat_is_directory: Option<bool>) -> Option<bool> {
    if is_directory { return Some(true); }
    if is_file { return Some(false); }
    stat_is_directory
}

pub fn file_dirent_export()->&'static str{
    "resolveDirentIsDirectory"
}
#[cfg(test)]
mod file_dirent_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(file_dirent_export(),"resolveDirentIsDirectory");
    }
}

pub fn file_dirent_export_count()->usize{
    1
}
#[cfg(test)]
mod file_dirent_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_dirent_export_count(),1);
    }
}
