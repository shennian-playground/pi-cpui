//! Translated from pi-web lib/file-dirent.ts.

/// The two `fs.Dirent` predicates the helper reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirentLike {
    pub is_directory: bool,
    pub is_file: bool,
}

/// `resolveDirentIsDirectory`: directory/file answers come from the dirent;
/// anything else falls back to `statSync(fullPath).isDirectory()`, and null
/// when that fails.
pub fn resolve_dirent_is_directory(dirent: DirentLike, full_path: &std::path::Path) -> Option<bool> {
    if dirent.is_directory {
        return Some(true);
    }
    if dirent.is_file {
        return Some(false);
    }
    match std::fs::metadata(full_path) {
        Ok(metadata) => Some(metadata.is_dir()),
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(tag: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("pi-cpui-dirent-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn dirent_answers_win_without_touching_the_filesystem() {
        assert_eq!(
            resolve_dirent_is_directory(DirentLike { is_directory: true, is_file: false }, std::path::Path::new("/missing")),
            Some(true)
        );
        assert_eq!(
            resolve_dirent_is_directory(DirentLike { is_directory: false, is_file: true }, std::path::Path::new("/missing")),
            Some(false)
        );
    }

    #[test]
    fn other_dirents_fall_back_to_stat() {
        let directory = dir("stat");
        assert_eq!(
            resolve_dirent_is_directory(DirentLike { is_directory: false, is_file: false }, &directory),
            Some(true)
        );
        let file = directory.join("file");
        std::fs::write(&file, "x").unwrap();
        assert_eq!(
            resolve_dirent_is_directory(DirentLike { is_directory: false, is_file: false }, &file),
            Some(false)
        );
        assert_eq!(
            resolve_dirent_is_directory(DirentLike { is_directory: false, is_file: false }, &directory.join("missing")),
            None
        );
        let _ = std::fs::remove_dir_all(&directory);
    }
}
