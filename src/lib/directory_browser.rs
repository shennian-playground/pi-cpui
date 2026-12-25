//! Translated from pi-web lib/directory-browser.ts.
//!
//! Directory browsing for the folder picker. The async `fs/promises` calls are
//! translated to their synchronous Rust equivalents; the same names, checks and
//! ordering apply.
//!
//! TODO(untranslated): runtimeHome — `os.homedir()` is host code; the caller
//! passes the home directory (the tests use a fixed one).
//! TODO(untranslated): listWindowsDrives — probing drive letters is a Windows
//! host operation; the candidate list is translated.

use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowsableDirectory {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Win32,
    Other,
}

/// `shouldShowWindowsDrivePicker(directory, platform)`.
pub fn should_show_windows_drive_picker(directory: Option<&str>, platform: Platform) -> bool {
    platform == Platform::Win32 && directory.map(str::is_empty).unwrap_or(true)
}

/// `getBrowseStartDirectory(directory)`: the given directory or the runtime home.
pub fn get_browse_start_directory(directory: Option<&str>, home: &str) -> String {
    match directory {
        Some(directory) if !directory.is_empty() => directory.to_string(),
        _ => home.to_string(),
    }
}

/// `getWindowsDriveCandidates`: `A:\` through `Z:\`.
pub fn get_windows_drive_candidates() -> Vec<BrowsableDirectory> {
    ('A'..='Z')
        .map(|letter| BrowsableDirectory {
            name: format!("{letter}:"),
            path: format!("{letter}:\\"),
        })
        .collect()
}

/// `isHomeRelative`: `~/x`, and on Windows also `~\x`.
pub fn is_home_relative(directory: &str, platform: Platform) -> bool {
    directory.starts_with("~/") || (platform == Platform::Win32 && directory.starts_with("~\\"))
}

fn is_windows_absolute(directory: &str) -> bool {
    let bytes = directory.as_bytes();
    (bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/'))
        || directory.starts_with("\\\\")
}

/// Lexical `path.resolve` (absolute, `.`/`..` collapsed, no filesystem access).
fn resolve_lexical(path: &str) -> String {
    let path = Path::new(path);
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")).join(path)
    };
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push(Component::RootDir.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(part) => out.push(part),
        }
    }
    out.to_string_lossy().into_owned()
}

/// `normalizeDirectory`: `~` is the home folder, `~/x` resolves under it, and
/// anything else is `path.resolve`d.
pub fn normalize_directory(directory: &str, home: &str, platform: Platform) -> String {
    if directory == "~" {
        return home.to_string();
    }
    if is_home_relative(directory, platform) {
        return resolve_lexical(&format!("{}/{}", home.trim_end_matches('/'), &directory[2..]));
    }
    resolve_lexical(directory)
}

/// `getParentDirectory`: Windows syntax uses win32 rules, everything else posix.
pub fn get_parent_directory(directory: &str) -> Option<String> {
    let windows = is_windows_absolute(directory);
    let normalized = if windows {
        directory.replace('/', "\\")
    } else {
        resolve_lexical(directory)
    };
    let trimmed = if windows {
        let mut value = normalized;
        while value.len() > 3 && value.ends_with('\\') {
            value.pop();
        }
        value
    } else {
        normalized
    };
    let parent = if windows {
        let root_len = if trimmed.starts_with("\\\\") { 2 } else { 3 };
        match trimmed.rfind('\\') {
            Some(index) if index >= root_len => trimmed[..index].to_string(),
            Some(_) => trimmed[..root_len].to_string(),
            None => return None,
        }
    } else {
        if trimmed == "/" {
            return None;
        }
        match trimmed.rfind('/') {
            Some(0) => "/".to_string(),
            Some(index) => trimmed[..index].to_string(),
            None => return None,
        }
    };
    if parent == trimmed {
        None
    } else {
        Some(parent)
    }
}

/// `resolveDirectory`: `realpath(normalizeDirectory(directory))`.
pub fn resolve_directory(directory: &str, home: &str, platform: Platform) -> std::io::Result<String> {
    let normalized = normalize_directory(directory, home, platform);
    Ok(std::fs::canonicalize(&normalized)?.to_string_lossy().into_owned())
}

/// `isValidDirectoryName`: non-empty, not `.`/`..`, no slash, backslash or NUL.
pub fn is_valid_directory_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['\\', '/', '\0'])
}

/// `createDirectory`: validate, resolve the parent, require a directory, then
/// create non-recursively and return the real created path.
pub fn create_directory(parent_directory: &str, name: &str, home: &str, platform: Platform) -> Result<String, String> {
    let directory_name = name.trim();
    if !is_valid_directory_name(directory_name) {
        return Err("Directory name must be a single folder name".to_string());
    }
    let resolved_parent = resolve_directory(parent_directory, home, platform).map_err(|error| error.to_string())?;
    let parent_stat = std::fs::metadata(&resolved_parent).map_err(|error| error.to_string())?;
    if !parent_stat.is_dir() {
        return Err("Parent path is not a directory".to_string());
    }
    let created_path = Path::new(&resolved_parent).join(directory_name);
    std::fs::create_dir(&created_path).map_err(|error| error.to_string())?;
    std::fs::canonicalize(&created_path)
        .map(|path| path.to_string_lossy().into_owned())
        .map_err(|error| error.to_string())
}

/// `listDirectories`: real directories plus symlinks that resolve to a
/// directory; broken/inaccessible links are skipped; sorted by name.
pub fn list_directories(directory: &str) -> std::io::Result<Vec<BrowsableDirectory>> {
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(directory)? {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        let entry_path = Path::new(directory).join(&name);
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        if file_type.is_dir() {
            entries.push(BrowsableDirectory {
                name,
                path: entry_path.to_string_lossy().into_owned(),
            });
            continue;
        }
        if !file_type.is_symlink() {
            continue;
        }
        let resolved = match std::fs::canonicalize(&entry_path) {
            Ok(resolved) => resolved,
            Err(_) => continue,
        };
        match std::fs::metadata(&resolved) {
            Ok(metadata) if metadata.is_dir() => entries.push(BrowsableDirectory {
                name,
                path: entry_path.to_string_lossy().into_owned(),
            }),
            _ => {}
        }
    }
    entries.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pi-cpui-dir-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn drive_picker_only_on_windows_without_a_directory() {
        assert!(should_show_windows_drive_picker(None, Platform::Win32));
        assert!(should_show_windows_drive_picker(Some(""), Platform::Win32));
        assert!(!should_show_windows_drive_picker(Some("C:\\x"), Platform::Win32));
        assert!(!should_show_windows_drive_picker(None, Platform::Other));
    }

    #[test]
    fn start_directory_falls_back_to_home() {
        assert_eq!(get_browse_start_directory(Some("/repo"), "/home/me"), "/repo");
        assert_eq!(get_browse_start_directory(Some(""), "/home/me"), "/home/me");
        assert_eq!(get_browse_start_directory(None, "/home/me"), "/home/me");
    }

    #[test]
    fn drive_candidates_cover_a_to_z() {
        let drives = get_windows_drive_candidates();
        assert_eq!(drives.len(), 26);
        assert_eq!(drives[0], BrowsableDirectory { name: "A:".into(), path: "A:\\".into() });
        assert_eq!(drives[25], BrowsableDirectory { name: "Z:".into(), path: "Z:\\".into() });
    }

    #[test]
    fn home_relative_matches_platform() {
        assert!(is_home_relative("~/x", Platform::Other));
        assert!(!is_home_relative("~\\x", Platform::Other));
        assert!(is_home_relative("~\\x", Platform::Win32));
        assert!(!is_home_relative("~", Platform::Win32));
        assert!(!is_home_relative("/x", Platform::Win32));
    }

    #[test]
    fn normalizing_home_paths_uses_the_home_directory() {
        assert_eq!(normalize_directory("~", "/home/me", Platform::Other), "/home/me");
        assert_eq!(normalize_directory("~/work", "/home/me", Platform::Other), "/home/me/work");
        assert_eq!(normalize_directory("~/work/../x", "/home/me/", Platform::Other), "/home/me/x");
        assert_eq!(normalize_directory("/a/./b/../c", "/home/me", Platform::Other), "/a/c");
    }

    #[test]
    fn parents_stop_at_the_root() {
        assert_eq!(get_parent_directory("/a/b").as_deref(), Some("/a"));
        assert_eq!(get_parent_directory("/a").as_deref(), Some("/"));
        assert_eq!(get_parent_directory("/"), None);
    }

    #[test]
    fn windows_parents_use_backslashes() {
        assert_eq!(get_parent_directory("C:\\a\\b").as_deref(), Some("C:\\a"));
        assert_eq!(get_parent_directory("C:\\a").as_deref(), Some("C:\\"));
        assert_eq!(get_parent_directory("C:\\"), None);
        assert_eq!(get_parent_directory("\\\\host\\share\\a").as_deref(), Some("\\\\host\\share"));
    }

    #[test]
    fn directory_names_are_single_folders() {
        assert!(is_valid_directory_name("work"));
        assert!(is_valid_directory_name("a b"));
        assert!(!is_valid_directory_name(""));
        assert!(!is_valid_directory_name("."));
        assert!(!is_valid_directory_name(".."));
        assert!(!is_valid_directory_name("a/b"));
        assert!(!is_valid_directory_name("a\\b"));
        assert!(!is_valid_directory_name("a\0b"));
    }

    #[test]
    fn creates_a_directory_and_rejects_bad_names() {
        let dir = temp_dir("create");
        let created = create_directory(dir.to_str().unwrap(), "  child  ", "/home", Platform::Other).unwrap();
        assert_eq!(PathBuf::from(&created), std::fs::canonicalize(dir.join("child")).unwrap());
        assert!(created.ends_with("child"));
        assert_eq!(
            create_directory(dir.to_str().unwrap(), "..", "/home", Platform::Other),
            Err("Directory name must be a single folder name".into())
        );
        let file = dir.join("file");
        std::fs::write(&file, "x").unwrap();
        assert_eq!(
            create_directory(file.to_str().unwrap(), "child", "/home", Platform::Other),
            Err("Parent path is not a directory".into())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lists_directories_but_not_files_and_sorts_by_name() {
        let dir = temp_dir("list");
        std::fs::create_dir(dir.join("beta")).unwrap();
        std::fs::create_dir(dir.join("Alpha")).unwrap();
        std::fs::write(dir.join("file.txt"), "x").unwrap();
        let listed = list_directories(dir.to_str().unwrap()).unwrap();
        let names: Vec<&str> = listed.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, vec!["Alpha", "beta"]);
        assert_eq!(listed[0].path, dir.join("Alpha").to_string_lossy());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn symlinks_to_directories_are_listed_and_broken_ones_are_not() {
        let dir = temp_dir("links");
        let target = dir.join("target");
        std::fs::create_dir(&target).unwrap();
        std::os::unix::fs::symlink(&target, dir.join("link")).unwrap();
        std::os::unix::fs::symlink(dir.join("missing"), dir.join("broken")).unwrap();
        let listed = list_directories(dir.to_str().unwrap()).unwrap();
        let names: Vec<&str> = listed.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, vec!["link", "target"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// `listWindowsDrives`: the drive candidates that stat as directories.
pub fn list_windows_drives(is_directory: impl Fn(&str) -> bool) -> Vec<BrowsableDirectory> {
    get_windows_drive_candidates()
        .into_iter()
        .filter(|drive| is_directory(&drive.path))
        .collect()
}

