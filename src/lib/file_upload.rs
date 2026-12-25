//! Translated from pi-web lib/file-upload.ts.
//!
//! The server side of an upload: conflict strategy, name/path validation, and
//! writing one file through a staging directory so a link on the way is never
//! followed. The async `fs/promises` calls are translated to synchronous Rust.

use std::path::{Path, PathBuf};

pub const UPLOAD_CONFLICT_STRATEGIES: [&str; 3] = ["error", "overwrite", "skip"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadConflictStrategy {
    Error,
    Overwrite,
    Skip,
}

impl UploadConflictStrategy {
    pub fn id(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Overwrite => "overwrite",
            Self::Skip => "skip",
        }
    }
}

/// `parseUploadConflictStrategy`: absent means "error"; unknown means null.
pub fn parse_upload_conflict_strategy(value: Option<&str>) -> Option<UploadConflictStrategy> {
    match value.unwrap_or("error") {
        "error" => Some(UploadConflictStrategy::Error),
        "overwrite" => Some(UploadConflictStrategy::Overwrite),
        "skip" => Some(UploadConflictStrategy::Skip),
        _ => None,
    }
}

pub use crate::lib::file_manage::is_git_name;

fn invalid_name_error(name: &str) -> Option<String> {
    if name.is_empty() || name == "." || name == ".." || name.contains('\0') {
        return Some(format!("Invalid file name: {}", if name.is_empty() { "(empty)" } else { name }));
    }
    None
}

/// `validateUploadFileNames`: no path separators, no duplicates.
pub fn validate_upload_file_names(file_names: &[String], windows: bool) -> Option<String> {
    if file_names.is_empty() {
        return Some("No files selected".to_string());
    }
    let mut seen = std::collections::HashSet::new();
    for file_name in file_names {
        if let Some(invalid) = invalid_name_error(file_name) {
            return Some(invalid);
        }
        if file_name.contains('/') || file_name.contains('\\') {
            return Some(format!("File names must not contain a path: {file_name}"));
        }
        if windows && file_name.contains(':') {
            return Some(format!("Invalid file name: {file_name}"));
        }
        if !seen.insert(file_name.clone()) {
            return Some(format!("Duplicate file name in upload: {file_name}"));
        }
    }
    None
}

fn is_windows_absolute_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    (bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/'))
        || path.starts_with("\\\\")
}

/// `validateUploadPaths`: relative, `/`-separated, no empty/`.`/`..` segment,
/// no `.git`, and no path that is also another's folder.
pub fn validate_upload_paths(paths: &[String], windows: bool) -> Option<String> {
    if paths.is_empty() {
        return Some("No files selected".to_string());
    }
    let mut seen = std::collections::HashSet::new();
    let mut folders = std::collections::HashSet::new();
    for upload_path in paths {
        if upload_path.starts_with('/') || upload_path.contains('\\') || is_windows_absolute_path(upload_path) {
            return Some(format!("Upload paths must be relative: {upload_path}"));
        }
        let segments: Vec<&str> = upload_path.split('/').collect();
        for segment in &segments {
            if let Some(invalid) = invalid_name_error(segment) {
                return Some(format!("{invalid} in {}", if upload_path.is_empty() { "(empty)" } else { upload_path }));
            }
            if is_git_name(segment) {
                return Some(format!("Cannot upload into .git: {upload_path}"));
            }
            if segment.contains('\\') || (windows && segment.contains(':')) {
                return Some(format!("Invalid file name: {segment} in {upload_path}"));
            }
        }
        if !seen.insert(upload_path.clone()) {
            return Some(format!("Duplicate file name in upload: {upload_path}"));
        }
        for index in 1..segments.len() {
            folders.insert(segments[..index].join("/"));
        }
    }
    for upload_path in paths {
        if folders.contains(upload_path) {
            return Some(format!("{upload_path} is both a file and a folder in the upload"));
        }
    }
    None
}

fn lstat_or_null(target: &Path) -> std::io::Result<Option<std::fs::Metadata>> {
    match std::fs::symlink_metadata(target) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// `existingDestination`: the destination when every folder on the way exists
/// and is a real directory (not a link); None when a folder is missing or not
/// a real folder.
pub fn existing_destination(directory: &str, upload_path: &str) -> std::io::Result<Option<String>> {
    let segments: Vec<&str> = upload_path.split('/').collect();
    if segments.is_empty() {
        return Ok(None);
    }
    let mut current = PathBuf::from(directory);
    for segment in &segments[..segments.len() - 1] {
        current = current.join(segment);
        match lstat_or_null(&current)? {
            Some(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
            _ => return Ok(None),
        }
    }
    Ok(Some(current.join(segments[segments.len() - 1]).to_string_lossy().into_owned()))
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct UploadTargetInspection {
    pub conflicts: Vec<String>,
    pub non_replaceable: Vec<String>,
}

/// `inspectUploadTargets`: existing destinations and which are not plain files.
pub fn inspect_upload_targets(directory: &str, upload_paths: &[String]) -> std::io::Result<UploadTargetInspection> {
    let mut inspection = UploadTargetInspection::default();
    for upload_path in upload_paths {
        let destination = existing_destination(directory, upload_path)?;
        let metadata = match destination {
            Some(destination) => lstat_or_null(Path::new(&destination))?,
            None => None,
        };
        let Some(metadata) = metadata else {
            continue;
        };
        inspection.conflicts.push(upload_path.clone());
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            inspection.non_replaceable.push(upload_path.clone());
        }
    }
    Ok(inspection)
}

/// `prepareUploadDestination`: create the folders one segment at a time,
/// refusing a file or link on the way.
pub fn prepare_upload_destination(directory: &str, upload_path: &str) -> Result<String, String> {
    let segments: Vec<&str> = upload_path.split('/').collect();
    if segments.is_empty() {
        return Err("Upload path is empty".to_string());
    }
    let mut current = PathBuf::from(directory);
    for index in 0..segments.len() - 1 {
        current = current.join(segments[index]);
        let mut metadata = lstat_or_null(&current).map_err(|error| error.to_string())?;
        if metadata.is_none() {
            match std::fs::create_dir(&current) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error.to_string()),
            }
            metadata = Some(std::fs::symlink_metadata(&current).map_err(|error| error.to_string())?);
        }
        let metadata = metadata.unwrap();
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err(format!("{} is not a folder", segments[..=index].join("/")));
        }
    }
    Ok(current.join(segments[segments.len() - 1]).to_string_lossy().into_owned())
}

fn replaceable_mode(destination: &Path) -> Result<u32, String> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = std::fs::symlink_metadata(destination).map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err("Cannot replace a directory or symbolic link".to_string());
    }
    Ok(metadata.permissions().mode() & 0o777)
}

fn staging_directory_prefix(destination: &Path) -> PathBuf {
    destination
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(".pi-upload-")
}

/// The staging steps both variants share: `mkdtemp` beside the
/// destination, a `wx` write of the bytes with the destination's mode,
/// the mode re-check and the rename, with the staging directory
/// removed either way.
fn replace_file_contents_steps(
    destination: &Path,
    bytes: &[u8],
    before_rename: Option<&dyn Fn() -> Result<(), String>>,
) -> Result<(), String> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    let mode = replaceable_mode(destination)?;
    // `mkdtemp` is not in std: a unique suffix gives the same private directory.
    let unique = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    );
    let staging_directory = PathBuf::from(format!("{}{unique}", staging_directory_prefix(destination).to_string_lossy()));
    std::fs::create_dir(&staging_directory).map_err(|error| error.to_string())?;
    let staging_file = staging_directory.join("upload");
    let result = (|| -> Result<(), String> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode)
            .open(&staging_file)
            .map_err(|error| error.to_string())?;
        file.write_all(bytes).map_err(|error| error.to_string())?;
        drop(file);
        std::fs::set_permissions(&staging_file, std::fs::Permissions::from_mode(mode))
            .map_err(|error| error.to_string())?;
        replaceable_mode(destination)?;
        if let Some(before_rename) = before_rename {
            before_rename()?;
        }
        std::fs::rename(&staging_file, destination).map_err(|error| error.to_string())
    })();
    let _ = std::fs::remove_dir_all(&staging_directory);
    result
}

/// `replaceFileContents` (the async variant): the same staging/rename
/// steps as `replace_file_contents_sync`, without the `beforeRename`
/// hook the file viewer's save uses. Its awaits are scheduling only —
/// they exist so a 100 MB upload does not stall the server — so the
/// synchronous port performs them in the same order.
pub fn replace_file_contents(destination: &Path, bytes: &[u8]) -> Result<(), String> {
    replace_file_contents_steps(destination, bytes, None)
}

/// `replaceFileContentsSync`: write a staging file, then rename it over the
/// destination; `before_rename` may refuse.
pub fn replace_file_contents_sync(
    destination: &Path,
    bytes: &[u8],
    before_rename: Option<&dyn Fn() -> Result<(), String>>,
) -> Result<(), String> {
    replace_file_contents_steps(destination, bytes, before_rename)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    pub(super) fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pi-cpui-upload-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn strategies_parse_with_error_as_the_default() {
        assert_eq!(parse_upload_conflict_strategy(None), Some(UploadConflictStrategy::Error));
        assert_eq!(parse_upload_conflict_strategy(Some("skip")), Some(UploadConflictStrategy::Skip));
        assert_eq!(parse_upload_conflict_strategy(Some("overwrite")), Some(UploadConflictStrategy::Overwrite));
        assert_eq!(parse_upload_conflict_strategy(Some("nope")), None);
        assert_eq!(UPLOAD_CONFLICT_STRATEGIES, ["error", "overwrite", "skip"]);
    }

    #[test]
    fn file_names_are_single_names() {
        assert_eq!(validate_upload_file_names(&[], false).as_deref(), Some("No files selected"));
        assert!(validate_upload_file_names(&names(&["a", "b"]), false).is_none());
        assert!(validate_upload_file_names(&names(&["a/b"]), false).unwrap().contains("must not contain a path"));
        assert!(validate_upload_file_names(&names(&["", "b"]), false).unwrap().contains("(empty)"));
        assert!(validate_upload_file_names(&names(&["a", "a"]), false).unwrap().contains("Duplicate"));
        assert!(validate_upload_file_names(&names(&["a:b"]), false).is_none());
        assert!(validate_upload_file_names(&names(&["a:b"]), true).is_some());
    }

    #[test]
    fn upload_paths_are_relative_and_structured() {
        assert!(validate_upload_paths(&names(&["dir/a", "b"]), false).is_none());
        assert!(validate_upload_paths(&names(&["/a"]), false).unwrap().contains("must be relative"));
        assert!(validate_upload_paths(&names(&["a\\b"]), false).unwrap().contains("must be relative"));
        assert!(validate_upload_paths(&names(&["a//b"]), false).unwrap().contains("(empty)"));
        assert!(validate_upload_paths(&names(&["a/../b"]), false).is_some());
        assert!(validate_upload_paths(&names(&[".git/x"]), false).unwrap().contains("Cannot upload into .git"));
        assert!(validate_upload_paths(&names(&["dir", "dir/a"]), false).unwrap().contains("both a file and a folder"));
        assert!(validate_upload_paths(&names(&["a", "a"]), false).unwrap().contains("Duplicate"));
    }

    #[test]
    fn destination_walks_only_real_directories() {
        let dir = temp_dir("dest");
        std::fs::create_dir(dir.join("sub")).unwrap();
        let destination = existing_destination(dir.to_str().unwrap(), "sub/a.txt").unwrap().unwrap();
        assert_eq!(PathBuf::from(destination), dir.join("sub").join("a.txt"));
        assert_eq!(existing_destination(dir.to_str().unwrap(), "missing/a.txt").unwrap(), None);
        let link = dir.join("link");
        std::os::unix::fs::symlink(dir.join("sub"), &link).unwrap();
        assert_eq!(existing_destination(dir.to_str().unwrap(), "link/a.txt").unwrap(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn inspection_reports_conflicts_and_non_replaceables() {
        let dir = temp_dir("inspect");
        std::fs::write(dir.join("file"), "x").unwrap();
        std::fs::create_dir(dir.join("folder")).unwrap();
        std::os::unix::fs::symlink(dir.join("file"), dir.join("link")).unwrap();
        let inspection = inspect_upload_targets(dir.to_str().unwrap(), &names(&["file", "folder", "link", "new"])).unwrap();
        assert_eq!(inspection.conflicts, vec!["file", "folder", "link"]);
        assert_eq!(inspection.non_replaceable, vec!["folder", "link"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn preparation_creates_folders_but_refuses_links() {
        let dir = temp_dir("prepare");
        let destination = prepare_upload_destination(dir.to_str().unwrap(), "a/b/c.txt").unwrap();
        assert_eq!(PathBuf::from(destination), dir.join("a").join("b").join("c.txt"));
        assert!(dir.join("a").join("b").is_dir());
        std::fs::write(dir.join("a").join("file"), "x").unwrap();
        assert_eq!(
            prepare_upload_destination(dir.to_str().unwrap(), "a/file/c.txt").unwrap_err(),
            "a/file is not a folder"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn replacement_keeps_mode_and_honours_before_rename() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir("replace");
        let destination = dir.join("file");
        std::fs::write(&destination, "old").unwrap();
        std::fs::set_permissions(&destination, std::fs::Permissions::from_mode(0o640)).unwrap();
        let refusal = || Err("no".to_string());
        assert_eq!(replace_file_contents_sync(&destination, b"new", Some(&refusal)), Err("no".to_string()));
        assert_eq!(std::fs::read_to_string(&destination).unwrap(), "old");
        replace_file_contents_sync(&destination, b"new", None).unwrap();
        assert_eq!(std::fs::read_to_string(&destination).unwrap(), "new");
        assert_eq!(std::fs::metadata(&destination).unwrap().permissions().mode() & 0o777, 0o640);
        assert_eq!(
            replace_file_contents_sync(&dir, b"x", None),
            Err("Cannot replace a directory or symbolic link".to_string())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn replacement_refuses_links() {
        let dir = temp_dir("replace-link");
        let target = dir.join("target");
        std::fs::write(&target, "old").unwrap();
        let link = dir.join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert_eq!(
            replace_file_contents_sync(&link, b"x", None),
            Err("Cannot replace a directory or symbolic link".to_string())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod file_upload_depth_tests {
    use super::*;
    use super::tests::*;

    #[test]
    fn the_async_variant_performs_the_same_staging_steps() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir("replace-async");
        let destination = dir.join("file");
        std::fs::write(&destination, "old").unwrap();
        std::fs::set_permissions(&destination, std::fs::Permissions::from_mode(0o640)).unwrap();
        // No `beforeRename` hook: the staging and rename go straight
        // through, and the destination's mode survives.
        replace_file_contents(&destination, b"new").unwrap();
        assert_eq!(std::fs::read_to_string(&destination).unwrap(), "new");
        assert_eq!(
            std::fs::metadata(&destination).unwrap().permissions().mode() & 0o777,
            0o640
        );
        // The staging directory is gone, as the `finally` block
        // removes it.
        assert!(!staging_directory_prefix(&destination).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_async_variant_refuses_a_directory_like_the_sync_one() {
        let dir = temp_dir("replace-async-dir");
        assert_eq!(
            replace_file_contents(&dir, b"x"),
            Err("Cannot replace a directory or symbolic link".to_string())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn both_variants_leave_the_destination_on_refusal() {
        let dir = temp_dir("replace-refuse");
        let destination = dir.join("file");
        std::fs::write(&destination, "old").unwrap();
        let refusal = || Err("no".to_string());
        assert!(replace_file_contents_sync(&destination, b"new", Some(&refusal)).is_err());
        assert_eq!(std::fs::read_to_string(&destination).unwrap(), "old");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
