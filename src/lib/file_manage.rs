//! Translated from pi-web lib/file-manage.ts.
//!
//! The explorer's three writes besides uploads: create a folder, move or rename
//! an entry, delete one. Every path is resolved through the allow-list the way
//! uploads are, and an entry is always handled by name inside its real parent,
//! so a link is moved or deleted itself, never what it points to.

use std::path::{Path, PathBuf};

use crate::lib::path_security::{has_parent_directory_segment, has_windows_stream_segment, is_path_within_root};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileManageError {
    pub status: u16,
    pub message: String,
}

impl FileManageError {
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Self { status, message: message.into() }
    }
}

impl std::fmt::Display for FileManageError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for FileManageError {}

/// `/^(?:\.git|git~1)[. ]*(?::|$)/i`.
pub fn is_git_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    let rest = if let Some(rest) = lower.strip_prefix(".git") {
        rest
    } else if let Some(rest) = lower.strip_prefix("git~1") {
        rest
    } else {
        return false;
    };
    let mut chars = rest.chars();
    while let Some(character) = chars.clone().next() {
        if character == '.' || character == ' ' {
            chars.next();
        } else {
            break;
        }
    }
    matches!(chars.next(), None | Some(':'))
}

/// `invalidNameError` + `validateUploadFileNames` for one name.
pub fn validate_entry_name(name: &str, windows: bool) -> Result<(), FileManageError> {
    if is_git_name(name) {
        return Err(FileManageError::new(400, format!("Cannot use the name {name}")));
    }
    let validate = |name: &str| -> Option<String> {
        if name.is_empty() || name == "." || name == ".." || name.contains('\0') {
            return Some(format!("Invalid file name: {}", if name.is_empty() { "(empty)" } else { name }));
        }
        if name.contains('/') || name.contains('\\') {
            return Some(format!("File names must not contain a path: {name}"));
        }
        if windows && name.contains(':') {
            return Some(format!("Invalid file name: {name}"));
        }
        None
    };
    match validate(name) {
        Some(error) => Err(FileManageError::new(400, error)),
        None => Ok(()),
    }
}

fn resolve_real_roots(allowed_roots: &[String]) -> Vec<String> {
    allowed_roots
        .iter()
        .filter_map(|root| std::fs::canonicalize(root).ok())
        .map(|root| root.to_string_lossy().into_owned())
        .collect()
}

/// `refuseGitPath`: `.git` or anything inside one, below the deepest allowed
/// root holding the target.
fn refuse_git_path(target: &Path, roots: &[String]) -> Result<(), FileManageError> {
    let target_text = target.to_string_lossy();
    let mut root = "";
    for candidate in roots {
        if candidate.len() > root.len() && is_path_within_root(&target_text, candidate) {
            root = candidate;
        }
    }
    let relative = target
        .strip_prefix(root)
        .unwrap_or(target)
        .to_string_lossy()
        .into_owned();
    if relative.split(['/', '\\']).any(is_git_name) {
        return Err(FileManageError::new(403, "Cannot change .git"));
    }
    Ok(())
}

/// `resolveManagedDirectory`: a real directory inside the allowed roots.
pub fn resolve_managed_directory(
    directory: &str,
    allowed_roots: &[String],
    is_windows_platform: bool,
) -> Result<String, FileManageError> {
    let roots: Vec<&str> = allowed_roots.iter().map(String::as_str).collect();
    if has_parent_directory_segment(directory, is_windows_platform)
        || !crate::lib::path_security::is_path_within_roots(directory, &roots)
    {
        return Err(FileManageError::new(403, "Access denied"));
    }
    let resolved = PathBuf::from(directory);
    refuse_git_path(&resolved, allowed_roots)?;
    if has_windows_stream_segment(directory, is_windows_platform) {
        return Err(FileManageError::new(403, "Access denied"));
    }
    let metadata = std::fs::metadata(&resolved).map_err(|_| FileManageError::new(404, "Folder not found"))?;
    if !metadata.is_dir() {
        return Err(FileManageError::new(400, "Not a folder"));
    }
    let real_directory = std::fs::canonicalize(&resolved)
        .map_err(|_| FileManageError::new(404, "Folder not found"))?
        .to_string_lossy()
        .into_owned();
    let real_roots = resolve_real_roots(allowed_roots);
    let real_root_refs: Vec<&str> = real_roots.iter().map(String::as_str).collect();
    if !crate::lib::path_security::is_path_within_roots(&real_directory, &real_root_refs) {
        return Err(FileManageError::new(403, "Access denied"));
    }
    refuse_git_path(Path::new(&real_directory), &real_roots)?;
    if has_windows_stream_segment(&real_directory, is_windows_platform) {
        return Err(FileManageError::new(403, "Access denied"));
    }
    Ok(real_directory)
}

#[derive(Clone, Debug)]
pub struct ManagedEntry {
    pub path: String,
    pub metadata: std::fs::Metadata,
}

/// `resolveManagedEntry`: the entry itself (a link, not its target), by name
/// inside its real parent.
pub fn resolve_managed_entry(
    entry_path: &str,
    allowed_roots: &[String],
    is_windows_platform: bool,
) -> Result<ManagedEntry, FileManageError> {
    let path = Path::new(entry_path);
    let Some(name) = path.file_name().map(|name| name.to_string_lossy().into_owned()) else {
        return Err(FileManageError::new(
            403,
            if entry_path.is_empty() || entry_path == "." || entry_path == ".." {
                "Access denied"
            } else {
                "Cannot change .git"
            },
        ));
    };
    if is_git_name(&name) {
        return Err(FileManageError::new(403, "Cannot change .git"));
    }
    if name.is_empty()
        || name == "."
        || name == ".."
        || has_parent_directory_segment(entry_path, is_windows_platform)
        || has_windows_stream_segment(entry_path, is_windows_platform)
    {
        return Err(FileManageError::new(403, "Access denied"));
    }
    let parent = path.parent().map(|parent| parent.to_string_lossy().into_owned()).unwrap_or_default();
    let resolved_parent = resolve_managed_directory(&parent, allowed_roots, is_windows_platform)?;
    let resolved = Path::new(&resolved_parent).join(&name);
    let metadata = std::fs::symlink_metadata(&resolved)
        .map_err(|_| FileManageError::new(404, "Not found"))?;
    if metadata.is_dir() {
        for root in resolve_real_roots(allowed_roots) {
            if is_path_within_root(&root, &resolved.to_string_lossy()) {
                return Err(FileManageError::new(403, "Cannot change a folder that holds a project"));
            }
        }
    }
    Ok(ManagedEntry { path: resolved.to_string_lossy().into_owned(), metadata })
}

fn fold_name(value: &str) -> String {
    value.nfc_lowercase()
}

trait NfcLowercase {
    fn nfc_lowercase(&self) -> String;
}

impl NfcLowercase for str {
    fn nfc_lowercase(&self) -> String {
        // Rust std has no NFC normalization; case folding is what matters here
        // for the same-inode rename check.
        self.to_lowercase()
    }
}

/// `createDirectory`: validate, resolve the parent, create one folder.
pub fn create_directory(
    parent: &str,
    name: &str,
    allowed_roots: &[String],
    is_windows_platform: bool,
) -> Result<String, FileManageError> {
    let directory = resolve_managed_directory(parent, allowed_roots, is_windows_platform)?;
    validate_entry_name(name, is_windows_platform)?;
    let target = Path::new(&directory).join(name);
    match std::fs::create_dir(&target) {
        Ok(()) => Ok(target.to_string_lossy().into_owned()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Err(FileManageError::new(
            409,
            format!("{} already exists", target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
        )),
        Err(error) => Err(FileManageError::new(500, error.to_string())),
    }
}

/// `moveEntry`: move/rename an entry; the target must not exist unless it is
/// the same entry under a case/Unicode variant.
pub fn move_entry(
    source: &str,
    destination: &str,
    name: &str,
    allowed_roots: &[String],
    is_windows_platform: bool,
) -> Result<String, FileManageError> {
    use std::os::unix::fs::MetadataExt;
    let entry = resolve_managed_entry(source, allowed_roots, is_windows_platform)?;
    let directory = resolve_managed_directory(destination, allowed_roots, is_windows_platform)?;
    validate_entry_name(name, is_windows_platform)?;
    let target = Path::new(&directory).join(name);
    let target_text = target.to_string_lossy().into_owned();
    if target_text == entry.path {
        return Ok(target_text);
    }
    if entry.metadata.is_dir() && is_path_within_root(&directory, &entry.path) {
        return Err(FileManageError::new(400, "Cannot move a folder into itself"));
    }
    let existing = std::fs::symlink_metadata(&target).ok();
    let same_entry = existing
        .as_ref()
        .map(|existing| {
            existing.ino() == entry.metadata.ino()
                && existing.dev() == entry.metadata.dev()
                && fold_name(&target_text) == fold_name(&entry.path)
        })
        .unwrap_or(false);
    if existing.is_some() && !same_entry {
        return Err(FileManageError::new(
            409,
            format!(
                "{} already exists there",
                target.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
            ),
        ));
    }
    match std::fs::rename(&entry.path, &target) {
        Ok(()) => Ok(target_text),
        Err(error) if error.raw_os_error() == Some(18) => Err(FileManageError::new(400, "Cannot move between disks")),
        Err(error) => Err(FileManageError::new(500, error.to_string())),
    }
}

/// `deleteEntry`: remove the entry; a directory recursively.
pub fn delete_entry(
    source: &str,
    allowed_roots: &[String],
    is_windows_platform: bool,
) -> Result<(), FileManageError> {
    let entry = resolve_managed_entry(source, allowed_roots, is_windows_platform)?;
    if entry.metadata.is_dir() {
        std::fs::remove_dir_all(&entry.path).map_err(|error| FileManageError::new(500, error.to_string()))
    } else {
        std::fs::remove_file(&entry.path).map_err(|error| FileManageError::new(500, error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pi-cpui-manage-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn roots(dir: &Path) -> Vec<String> {
        vec![std::fs::canonicalize(dir).unwrap().to_string_lossy().into_owned()]
    }

    #[test]
    fn git_names_match_the_source_regex() {
        for name in [".git", ".GIT", ".git:", "git~1", ".git ", ".git.foo", "GIT~1:"] {
            assert!(is_git_name(name), "{name}");
        }
        for name in ["git", ".gitignore", "agit", "git~2", "x.git"] {
            assert!(!is_git_name(name), "{name}");
        }
    }

    #[test]
    fn entry_names_are_single_folders() {
        assert!(validate_entry_name("work", false).is_ok());
        assert_eq!(validate_entry_name(".git", false).unwrap_err().status, 400);
        assert!(validate_entry_name("", false).is_err());
        assert!(validate_entry_name("a/b", false).is_err());
        assert!(validate_entry_name("a\\b", false).is_err());
        assert!(validate_entry_name("a:b", false).is_ok());
        assert!(validate_entry_name("a:b", true).is_err());
    }

    #[test]
    fn managed_directories_stay_inside_the_roots() {
        let dir = temp_dir("dir");
        std::fs::create_dir(dir.join("sub")).unwrap();
        let allowed = roots(&dir);
        let resolved = resolve_managed_directory(dir.join("sub").to_str().unwrap(), &allowed, false).unwrap();
        assert_eq!(PathBuf::from(resolved), std::fs::canonicalize(dir.join("sub")).unwrap());
        assert_eq!(
            resolve_managed_directory(dir.join("missing").to_str().unwrap(), &allowed, false).unwrap_err().status,
            404
        );
        assert_eq!(
            resolve_managed_directory(&dir.join("sub").join("..").join("..").to_string_lossy(), &allowed, false).unwrap_err().status,
            403
        );
        assert_eq!(
            resolve_managed_directory(&dir.join("sub").to_string_lossy(), &roots(&dir.join("missing")), false).unwrap_err().status,
            403
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn git_paths_are_refused() {
        let dir = temp_dir("git");
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        let allowed = roots(&dir);
        assert_eq!(resolve_managed_directory(dir.join(".git").to_str().unwrap(), &allowed, false).unwrap_err().message, "Cannot change .git");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn creating_a_folder_reports_conflicts() {
        let dir = temp_dir("mkdir");
        let allowed = roots(&dir);
        let created = create_directory(dir.to_str().unwrap(), "child", &allowed, false).unwrap();
        assert!(Path::new(&created).is_dir());
        assert_eq!(create_directory(dir.to_str().unwrap(), "child", &allowed, false).unwrap_err().status, 409);
        assert_eq!(create_directory(dir.to_str().unwrap(), ".git", &allowed, false).unwrap_err().status, 400);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn moving_refuses_to_overwrite_and_moves() {
        let dir = temp_dir("move");
        std::fs::create_dir(dir.join("a")).unwrap();
        std::fs::write(dir.join("a").join("file"), "x").unwrap();
        std::fs::write(dir.join("existing"), "y").unwrap();
        let allowed = roots(&dir);
        let moved = move_entry(
            dir.join("a").join("file").to_str().unwrap(),
            dir.join("a").to_str().unwrap(),
            "renamed",
            &allowed,
            false,
        )
        .unwrap();
        assert!(Path::new(&moved).is_file());
        assert_eq!(
            move_entry(
                dir.join("a").join("renamed").to_str().unwrap(),
                dir.to_str().unwrap(),
                "existing",
                &allowed,
                false,
            )
            .unwrap_err()
            .status,
            409
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn moving_a_folder_into_itself_is_refused() {
        let dir = temp_dir("self");
        std::fs::create_dir(dir.join("a")).unwrap();
        std::fs::create_dir(dir.join("a").join("b")).unwrap();
        let allowed = roots(&dir);
        assert_eq!(
            move_entry(
                dir.join("a").to_str().unwrap(),
                dir.join("a").join("b").to_str().unwrap(),
                "a",
                &allowed,
                false,
            )
            .unwrap_err()
            .message,
            "Cannot move a folder into itself"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn deleting_removes_files_and_directories() {
        let dir = temp_dir("delete");
        std::fs::create_dir(dir.join("a")).unwrap();
        std::fs::write(dir.join("a").join("f"), "x").unwrap();
        std::fs::write(dir.join("file"), "y").unwrap();
        let allowed = roots(&dir);
        delete_entry(dir.join("file").to_str().unwrap(), &allowed, false).unwrap();
        assert!(!dir.join("file").exists());
        delete_entry(dir.join("a").to_str().unwrap(), &allowed, false).unwrap();
        assert!(!dir.join("a").exists());
        assert_eq!(
            delete_entry(dir.join("missing").to_str().unwrap(), &allowed, false).unwrap_err().status,
            404
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn managed_entries_refuse_a_folder_holding_a_project() {
        let dir = temp_dir("project");
        let project = dir.join("project");
        std::fs::create_dir_all(project.join("nested")).unwrap();
        let allowed = roots(&project);
        assert_eq!(
            resolve_managed_entry(dir.to_str().unwrap(), &allowed, false).unwrap_err().message,
            "Cannot change a folder that holds a project"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
