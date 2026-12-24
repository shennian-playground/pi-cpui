//! Translated from pi-web lib/linked-directory.ts.
//!
//! Directory links (symlinks, Windows junctions) whose target lies outside the
//! allowed roots: listed, but refused until the operator explicitly allows the
//! target.

use std::path::Path;

use crate::lib::path_security::is_path_within_root;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryEntry {
    pub name: String,
    pub is_dir: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirentLike {
    pub name: String,
    pub is_directory: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedEntry {
    pub entry: DirectoryEntry,
    pub outside_link_target: Option<String>,
    pub outside_link_encloses: bool,
}

pub fn same_path(left: &str, right: &str) -> bool {
    let normalize = |value: &str| value.replace('\\', "/").trim_end_matches('/').to_string();
    normalize(left) == normalize(right)
}

/// `getOutsideLinkTarget`: the canonical target when it resolves outside the
/// roots, else None.
pub fn get_outside_link_target(link_path: &str, real_roots: &[String]) -> Option<String> {
    let target = std::fs::canonicalize(link_path).ok()?.to_string_lossy().into_owned();
    let inside = real_roots.iter().any(|root| is_path_within_root(&target, root));
    if inside { None } else { Some(target) }
}

fn encloses_project_or_home(target: &str, real_roots: &[String], home: Option<&str>) -> bool {
    let mut enclosed: Vec<&str> = real_roots.iter().map(String::as_str).collect();
    if let Some(home) = home {
        enclosed.push(home);
    }
    enclosed.iter().any(|candidate| is_path_within_root(candidate, target))
}

/// `withOutsideLinkTargets`: mark directory entries that are links leading
/// outside the roots, flagging targets that enclose the project or home.
pub fn with_outside_link_targets(
    directory: &str,
    entries: &[DirectoryEntry],
    dirents: &[DirentLike],
    roots: &[String],
    home: Option<&str>,
) -> Vec<LinkedEntry> {
    let stat_directories: Vec<&str> = dirents
        .iter()
        .filter(|dirent| !dirent.is_directory)
        .map(|dirent| dirent.name.as_str())
        .collect();
    let real_roots: Vec<String> = roots
        .iter()
        .filter_map(|root| std::fs::canonicalize(root).ok())
        .map(|root| root.to_string_lossy().into_owned())
        .collect();
    entries
        .iter()
        .map(|entry| {
            if !entry.is_dir || !stat_directories.contains(&entry.name.as_str()) {
                return LinkedEntry { entry: entry.clone(), outside_link_target: None, outside_link_encloses: false };
            }
            let link_path = Path::new(directory).join(&entry.name);
            let outside_link_target = get_outside_link_target(&link_path.to_string_lossy(), &real_roots);
            match outside_link_target {
                None => LinkedEntry { entry: entry.clone(), outside_link_target: None, outside_link_encloses: false },
                Some(target) => {
                    let encloses = encloses_project_or_home(&target, &real_roots, home);
                    LinkedEntry { entry: entry.clone(), outside_link_target: Some(target), outside_link_encloses: encloses }
                }
            }
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkedDirectoryApproval {
    Ok { target: String, already_allowed: bool },
    Err { status: u16, error: &'static str },
}

/// `checkLinkedDirectoryApproval`: the link must sit inside the roots, be a
/// symlink, still point at the expected target, and the target must be a real
/// directory.
pub fn check_linked_directory_approval(
    requested_path: &str,
    expected_target: &str,
    roots: &[String],
) -> LinkedDirectoryApproval {
    let root_refs: Vec<&str> = roots.iter().map(String::as_str).collect();
    let link_path = Path::new(requested_path);
    if !crate::lib::path_security::is_path_within_roots(requested_path, &root_refs) {
        return LinkedDirectoryApproval::Err { status: 403, error: "Access denied" };
    }
    let link_metadata = match std::fs::symlink_metadata(link_path) {
        Ok(metadata) => metadata,
        Err(_) => return LinkedDirectoryApproval::Err { status: 404, error: "Not found" },
    };
    if !link_metadata.file_type().is_symlink() {
        return LinkedDirectoryApproval::Err { status: 400, error: "Not a linked directory" };
    }
    let parent = link_path.parent().map(|parent| parent.to_string_lossy().into_owned()).unwrap_or_default();
    let existing_parent_ok = std::fs::canonicalize(&parent)
        .ok()
        .map(|parent| {
            let real_roots: Vec<String> = roots
                .iter()
                .filter_map(|root| std::fs::canonicalize(root).ok())
                .map(|root| root.to_string_lossy().into_owned())
                .collect();
            real_roots.iter().any(|root| is_path_within_root(&parent.to_string_lossy(), root))
        })
        .unwrap_or(false);
    if !existing_parent_ok {
        return LinkedDirectoryApproval::Err { status: 403, error: "Access denied" };
    }
    let target = match std::fs::canonicalize(link_path) {
        Ok(target) => target.to_string_lossy().into_owned(),
        Err(_) => return LinkedDirectoryApproval::Err { status: 404, error: "Link target not found" },
    };
    match std::fs::metadata(&target) {
        Ok(metadata) if metadata.is_dir() => {}
        _ => return LinkedDirectoryApproval::Err { status: 400, error: "Not a linked directory" },
    }
    if !same_path(&target, expected_target) {
        return LinkedDirectoryApproval::Err { status: 409, error: "Link target changed; refresh the file list" };
    }
    let real_roots: Vec<String> = roots
        .iter()
        .filter_map(|root| std::fs::canonicalize(root).ok())
        .map(|root| root.to_string_lossy().into_owned())
        .collect();
    let already_allowed = real_roots.iter().any(|root| is_path_within_root(&target, root));
    LinkedDirectoryApproval::Ok { target, already_allowed }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("pi-cpui-link-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::canonicalize(&dir).unwrap()
    }

    #[test]
    fn outside_targets_are_reported_only_outside_the_roots() {
        let dir = temp_dir("outside");
        let root = dir.join("root");
        let outside = dir.join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        let link = root.join("link");
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        let roots = vec![root.to_string_lossy().into_owned()];
        assert_eq!(get_outside_link_target(&link.to_string_lossy(), &roots).as_deref(), Some(outside.to_string_lossy().as_ref()));
        assert_eq!(get_outside_link_target(&outside.to_string_lossy(), &roots).as_deref(), Some(outside.to_string_lossy().as_ref()));
        let inside_link = root.join("inside");
        std::os::unix::fs::symlink(&root, &inside_link).unwrap();
        assert_eq!(get_outside_link_target(&inside_link.to_string_lossy(), &roots), None);
        assert_eq!(get_outside_link_target("/definitely/missing", &roots), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn listing_marks_only_stat_directories() {
        let dir = temp_dir("listing");
        let root = dir.join("root");
        let outside = dir.join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("link")).unwrap();
        let entries = vec![
            DirectoryEntry { name: "link".into(), is_dir: true },
            DirectoryEntry { name: "real".into(), is_dir: true },
        ];
        let dirents = vec![
            DirentLike { name: "link".into(), is_directory: false },
            DirentLike { name: "real".into(), is_directory: true },
        ];
        let roots = vec![root.to_string_lossy().into_owned()];
        let linked = with_outside_link_targets(&root.to_string_lossy(), &entries, &dirents, &roots, None);
        assert!(linked[0].outside_link_target.is_some());
        assert!(linked[1].outside_link_target.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn enclosing_targets_are_flagged() {
        let dir = temp_dir("encloses");
        let root = dir.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let roots = vec![root.to_string_lossy().into_owned()];
        let entries = vec![DirectoryEntry { name: "up".into(), is_dir: true }];
        let dirents = vec![DirentLike { name: "up".into(), is_directory: false }];
        std::os::unix::fs::symlink(&dir, root.join("up")).unwrap();
        let linked = with_outside_link_targets(&root.to_string_lossy(), &entries, &dirents, &roots, None);
        assert!(linked[0].outside_link_target.is_some());
        assert!(linked[0].outside_link_encloses);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn approval_validates_the_link_and_target() {
        let dir = temp_dir("approval");
        let root = dir.join("root");
        let outside = dir.join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        let link = root.join("link");
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        let roots = vec![root.to_string_lossy().into_owned()];
        let target = std::fs::canonicalize(&outside).unwrap().to_string_lossy().into_owned();
        assert_eq!(
            check_linked_directory_approval(&link.to_string_lossy(), &target, &roots),
            LinkedDirectoryApproval::Ok { target: target.clone(), already_allowed: false }
        );
        assert!(matches!(
            check_linked_directory_approval(&link.to_string_lossy(), "/different", &roots),
            LinkedDirectoryApproval::Err { status: 409, .. }
        ));
        assert!(matches!(
            check_linked_directory_approval(&root.to_string_lossy(), &target, &roots),
            LinkedDirectoryApproval::Err { status: 400, .. }
        ));
        assert!(matches!(
            check_linked_directory_approval("/definitely/missing", &target, &roots),
            LinkedDirectoryApproval::Err { status: 403, .. }
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn same_path_normalizes_slashes() {
        assert!(same_path("/a/b/", "/a/b"));
        assert!(same_path("C:\\a\\b", "C:/a/b"));
        assert!(!same_path("/a/b", "/a/c"));
    }
}
