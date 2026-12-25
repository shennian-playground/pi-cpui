//! Translated from pi-web lib/project-identity.ts, function by function:
//! `projectIdentityKey(projectRoot, platform = process.platform)` — the
//! stable internal identity for a project path. Empty stays empty (the
//! `if (!projectRoot) return projectRoot` guard). The path API is `path.win32`
//! on `"win32"` and `path.posix` otherwise; the path is normalized with it, and
//! trailing separators are trimmed down to the root's own length
//! (`pathApi.parse(normalized).root.length`) so `/repo/` and `/` work; on
//! `"win32"` the result is lowercased because the default Windows filesystem
//! is case-insensitive. The explicit platform argument keeps those semantics
//! testable on non-Windows CI. The original cwd/projectRoot is kept for display
//! and filesystem operations — this key is only for grouping and equality.
//!
//! path rules; the trimming, the root protection and the win32-only case
//! folding are below.

pub const MODULE: &str = "lib/project-identity.ts";

/// The platform whose rules the key uses: `win32` folds case, everything else
/// is posix.
pub const WINDOWS_PLATFORM: &str = "win32";

/// `projectIdentityKey`: empty stays empty; normalize, trim trailing
/// separators down to the root's length, lowercase on win32.
pub fn project_identity_key(
    project_root: &str,
    platform: &str,
    normalize: impl Fn(&str) -> String,
    root_length: impl Fn(&str) -> usize,
    sep: char,
) -> String {
    if project_root.is_empty() {
        return project_root.to_string();
    }
    let normalized = normalize(project_root);
    let root_len = root_length(&normalized);
    let bytes = normalized.as_bytes();
    let mut end = bytes.len();
    while end > root_len && bytes[end - 1] == sep as u8 {
        end -= 1;
    }
    let trimmed = &normalized[..end];
    if platform == WINDOWS_PLATFORM {
        trimmed.to_lowercase()
    } else {
        trimmed.to_string()
    }
}

/// A tiny stand-in for the platform's `normalize`: collapses repeated
/// separators and strips `.` segments, keeping a leading separator. Enough for
/// the identity rules (and the tests) without an OS path library.
pub fn normalize_like_posix(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => continue,
            ".." => {
                if let Some(last) = parts.last() {
                    if *last != ".." {
                        parts.pop();
                    } else if !absolute {
                        parts.push("..");
                    }
                    // An absolute path's `..` at the root is ignored.
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else if joined.is_empty() {
        ".".to_string()
    } else {
        joined
    }
}

/// `path.posix.parse(p).root.length`: 1 for an absolute path, 0 otherwise.
pub fn posix_root_length(path: &str) -> usize {
    if path.starts_with('/') {
        1
    } else {
        0
    }
}

/// The posix separator.
pub const POSIX_SEP: char = '/';

#[cfg(test)]
mod tests {
    use super::*;

    fn posix_key(root: &str) -> String {
        project_identity_key(
            root,
            "linux",
            normalize_like_posix,
            posix_root_length,
            POSIX_SEP,
        )
    }

    #[test]
    fn the_empty_path_stays_empty() {
        assert_eq!(posix_key(""), "");
    }

    #[test]
    fn a_trailing_separator_is_trimmed() {
        assert_eq!(posix_key("/repo/"), "/repo");
        assert_eq!(posix_key("/repo///"), "/repo");
        assert_eq!(posix_key("/repo/sub/"), "/repo/sub");
        // The root itself keeps its separator.
        assert_eq!(posix_key("/"), "/");
        assert_eq!(posix_key("//"), "/");
    }

    #[test]
    fn the_path_is_normalized_before_the_trim() {
        assert_eq!(posix_key("/repo/./sub/"), "/repo/sub");
        assert_eq!(posix_key("repo//sub"), "repo/sub");
        assert_eq!(posix_key("./repo"), "repo");
    }

    #[test]
    fn posix_keeps_case() {
        assert_eq!(posix_key("/Repo"), "/Repo");
        assert_ne!(posix_key("/Repo"), posix_key("/repo"));
    }

    #[test]
    fn windows_folds_case() {
        // With a win32 stand-in: backslashes and the drive-root length.
        let normalize = |path: &str| path.replace('/', "\\");
        let root_length = |path: &str| if path.len() >= 3 && path.as_bytes()[1] == b':' { 3 } else { 0 };
        let key = project_identity_key("D:/Repo/", "win32", normalize, root_length, '\\');
        assert_eq!(key, "d:\\repo");
        // The drive root keeps its separator.
        let key = project_identity_key("D:/", "win32", normalize, root_length, '\\');
        assert_eq!(key, "d:\\");
        // The same path on posix is not folded.
        let key = project_identity_key("D:/Repo", "linux", normalize, root_length, '\\');
        assert_eq!(key, "D:\\Repo");
    }
}

#[cfg(test)]
mod project_identity_depth_tests {
    use super::*;

    fn posix_key(root: &str) -> String {
        project_identity_key(root, "linux", normalize_like_posix, posix_root_length, POSIX_SEP)
    }

    #[test]
    fn dot_dot_segments_normalize_like_posix() {
        assert_eq!(normalize_like_posix("/repo/a/../b"), "/repo/b");
        assert_eq!(normalize_like_posix("/.."), "/");
        assert_eq!(normalize_like_posix("/repo/../../x"), "/x");
        assert_eq!(normalize_like_posix("a/../../b"), "../b");
        assert_eq!(normalize_like_posix("a/.."), ".");
        assert_eq!(normalize_like_posix("../../a"), "../../a");
        assert_eq!(posix_key("/repo/sub/../"), "/repo");
    }

    #[test]
    fn root_protection_survives_extra_separators_and_normalization() {
        assert_eq!(posix_key("///"), "/");
        // Normalized relative dot stays "." (not emptied).
        assert_eq!(posix_key("."), ".");
        // A unicode path keeps its bytes intact.
        assert_eq!(posix_key("/仓库/子目录/"), "/仓库/子目录");
        // Trailing separator trimming stops at root_length even if more slashes.
        assert_eq!(
            project_identity_key("/repo//", "linux", |p| p.to_string(), posix_root_length, POSIX_SEP),
            "/repo"
        );
    }

    #[test]
    fn windows_lowercases_and_preserves_drive_root() {
        let normalize = |path: &str| path.replace('/', "\\");
        let root_length = |path: &str| if path.len() >= 3 && path.as_bytes()[1] == b':' { 3 } else { 0 };
        assert_eq!(
            project_identity_key("C:/Users/Me/", "win32", normalize, root_length, '\\'),
            "c:\\users\\me"
        );
        assert_eq!(
            project_identity_key("C:/", "win32", normalize, root_length, '\\'),
            "c:\\"
        );
        assert_eq!(
            project_identity_key("C:/A", "linux", normalize, root_length, '\\'),
            "C:\\A"
        );
    }
}

/// `projectIdentityKey` with the real path APIs: `path.win32` on win32
/// (normalize/parse from `crate::lib::paths`), `path.posix` otherwise.
pub fn project_identity_key_platform(project_root: &str, platform: &str) -> String {
    if platform == WINDOWS_PLATFORM {
        project_identity_key(
            project_root,
            platform,
            crate::lib::paths::win32_normalize,
            |normalized| crate::lib::paths::win32_parse(normalized).root.len(),
            '\\',
        )
    } else {
        project_identity_key(
            project_root,
            platform,
            crate::lib::paths::posix_normalize,
            |normalized| if normalized.starts_with('/') { 1 } else { 0 },
            '/',
        )
    }
}

#[cfg(test)]
mod project_identity_depth2_tests {
    use super::*;

    #[test]
    fn platform_keys_use_real_path_apis() {
        assert_eq!(project_identity_key_platform("", "win32"), "");
        assert_eq!(
            project_identity_key_platform(r"C:\Repo\Sub\..\", "win32"),
            r"c:\repo"
        );
        assert_eq!(project_identity_key_platform("/repo/", "linux"), "/repo");
        assert_eq!(project_identity_key_platform("/", "linux"), "/");
        assert_eq!(project_identity_key_platform(r"C:\", "win32"), r"c:\");
    }
}

