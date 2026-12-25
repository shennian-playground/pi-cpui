//! Translated from pi-web lib/path-security.ts, function by function:
//! `isPathWithinRoots` (any root containing the target),
//! `isPathWithinRoot` (the Windows rules apply when **either** side is a
//! Windows absolute path: resolve through the win32/posix resolver, `\` as the
//! separator on Windows and `/` elsewhere, lowercase both sides on Windows,
//! append the separator to the root when it lacks one, then `comparable ===
//! root || comparable.startsWith(rootWithSep)`),
//! `resolveRealRoot` (`realpathSync`, a throw — a stale root from a removed
//! session or worktree — is `undefined`), `resolveRealRoots` (the roots after
//! resolving symbolic links), `hasParentDirectorySegment` (on Windows or a
//! Windows absolute path both `/` and `\` separate segments; elsewhere only
//! `/`, a backslash being part of a file name — the `#748` `root/link/..` hole,
//! where `realpathSync` collapses `..` before following links while the
//! filesystem applies it after), `hasWindowsStreamSegment` (only on Windows or
//! a Windows absolute path; strips an extended-length/device prefix
//! `^[\\/]{2}[?.][\\/]` and a leading drive specifier, then any remaining `:`
//! is a stream/attribute selector such as `::$INDEX_ALLOCATION` or
//! `::$DATA`), and `isExistingPathWithinRoots` (a `..` segment is false at
//! once; `realpathSync(target)` a throw is false; the lexically-matching roots
//! are tried first and the first canonical match ends the walk, and the rest
//! are still tried because a link can land in another root).
//!
//! `fs.realpathSync` is translated with
//! `std::fs::canonicalize` (`resolve_real_root_std`);
//! the platform's `sep` stays a parameter, as the
//! port's separator is `/`. The resolver selection,
//! the case folding, the two prefix rules and the
//! root walk order are below.

pub const MODULE: &str = "lib/path-security.ts";

/// `hasParentDirectorySegment`'s `..`.
pub const PARENT_SEGMENT: &str = "..";

fn is_windows_absolute_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    (bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/'))
        || path.starts_with("\\\\")
}

fn normalize_lexical(path: &str, windows: bool) -> String {
    let replaced = if windows { path.replace('/', "\\") } else { path.to_string() };
    let sep = if windows { '\\' } else { '/' };
    let mut parts: Vec<&str> = Vec::new();
    for part in replaced.split(sep) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    if windows {
        let prefix = if replaced.len() >= 2 && replaced.as_bytes()[1] == b':' {
            &replaced[..2]
        } else {
            ""
        };
        format!("{prefix}\\{}", parts.join("\\"))
    } else {
        format!("/{}", parts.join("/"))
    }
}

/// `isPathWithinRoot(target, root)`: lexical containment.
pub fn is_path_within_root(target: &str, root: &str) -> bool {
    let windows = is_windows_absolute_path(target) || is_windows_absolute_path(root);
    let sep = if windows { '\\' } else { '/' };
    let normalized = normalize_lexical(target, windows);
    let normalized_root = normalize_lexical(root, windows);
    let comparable = if windows { normalized.to_lowercase() } else { normalized };
    let comparable_root = if windows { normalized_root.to_lowercase() } else { normalized_root };
    comparable == comparable_root || comparable.starts_with(&format!("{comparable_root}{sep}"))
}

/// `isPathWithinRoots(target, roots)`: true when any root holds the target.
pub fn is_path_within_roots(target: &str, roots: &[&str]) -> bool {
    roots.iter().any(|root| is_path_within_root(target, root))
}

/// `isPathWithinRoot`'s inputs, resolved by the caller:
/// `use_windows_rules` is `isWindowsAbsolutePath(target) ||
/// isWindowsAbsolutePath(root)`; `normalized`/`normalized_root` are the
/// resolver's `resolve()` answers; `sep` is `"\\"` on the Windows rules and the
/// platform separator otherwise.
pub fn is_path_within_root_parts(
    use_windows_rules: bool,
    normalized: &str,
    normalized_root: &str,
    sep: &str,
) -> bool {
    let comparable = if use_windows_rules {
        normalized.to_lowercase()
    } else {
        normalized.to_string()
    };
    let comparable_root = if use_windows_rules {
        normalized_root.to_lowercase()
    } else {
        normalized_root.to_string()
    };
    let root_with_sep = if comparable_root.ends_with(sep) {
        comparable_root.clone()
    } else {
        format!("{comparable_root}{sep}")
    };
    comparable == comparable_root || comparable.starts_with(&root_with_sep)
}

/// The two resolver names: `path.win32` under the Windows rules, `path`
/// (posix) otherwise, and the separator each uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathResolver {
    Windows,
    Posix,
}

impl PathResolver {
    pub fn for_pair(target: &str, root: &str, is_windows_absolute: impl Fn(&str) -> bool) -> Self {
        if is_windows_absolute(target) || is_windows_absolute(root) {
            PathResolver::Windows
        } else {
            PathResolver::Posix
        }
    }

    pub fn sep(self) -> &'static str {
        match self {
            PathResolver::Windows => "\\",
            PathResolver::Posix => "/",
        }
    }

    pub fn case_insensitive(self) -> bool {
        self == PathResolver::Windows
    }
}

/// `resolveRealRoot(root)`: the real path, or `None` when it could not be
/// resolved (a stale root from a removed session or worktree).
pub fn resolve_real_root(
    root: &str,
    real_path: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    real_path(root)
}

/// `resolveRealRoot(root)` with `fs.realpathSync`:
/// the canonical path, or `None` when it throws.
pub fn resolve_real_root_std(root: &str) -> Option<String> {
    std::fs::canonicalize(root)
        .ok()
        .map(|path| path.to_string_lossy().into_owned())
}

/// `resolveRealRoots`: only the roots that resolved.
pub fn resolve_real_roots(
    roots: &[String],
    real_path: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut real_roots: Vec<String> = Vec::new();
    for root in roots {
        if let Some(real_root) = real_path(root) {
            if !real_roots.contains(&real_root) {
                real_roots.push(real_root);
            }
        }
    }
    real_roots
}

/// `hasParentDirectorySegment(target)`: on Windows (the platform or a Windows
/// absolute path) both separators split segments; elsewhere only `/`.
pub fn has_parent_directory_segment(target: &str, platform_windows: bool) -> bool {
    has_parent_directory_segment_with_absolute(target, platform_windows, is_windows_absolute_path(target))
}

fn has_parent_directory_segment_with_absolute(
    target: &str,
    platform_windows: bool,
    is_windows_absolute: bool,
) -> bool {
    let separators: &[char] = if platform_windows || is_windows_absolute {
        &['\\', '/']
    } else {
        &['/']
    };
    target.split(separators).any(|segment| segment == PARENT_SEGMENT)
}

/// `hasWindowsStreamSegment(target)`: only a Windows path (the platform or a
/// Windows absolute path) can carry one; the extended-length/device prefix and
/// the drive specifier are stripped, then any `:` is a stream selector.
pub fn has_windows_stream_segment(target: &str, platform_windows: bool) -> bool {
    has_windows_stream_segment_with_absolute(target, platform_windows, is_windows_absolute_path(target))
}

fn has_windows_stream_segment_with_absolute(
    target: &str,
    platform_windows: bool,
    is_windows_absolute: bool,
) -> bool {
    if !platform_windows && !is_windows_absolute {
        return false;
    }
    let without_prefix = strip_device_prefix(target);
    let after_drive = strip_drive_specifier(without_prefix);
    after_drive.contains(':')
}

/// `target.replace(/^[\\/]{2}[?.][\\/]/, "")` — a `\\?\` or `\\.\` prefix.
fn strip_device_prefix(target: &str) -> &str {
    let bytes = target.as_bytes();
    if bytes.len() >= 4
        && (bytes[0] == b'\\' || bytes[0] == b'/')
        && (bytes[1] == b'\\' || bytes[1] == b'/')
        && (bytes[2] == b'?' || bytes[2] == b'.')
        && (bytes[3] == b'\\' || bytes[3] == b'/')
    {
        &target[4..]
    } else {
        target
    }
}

/// `/^[a-zA-Z]:/` then `slice(2)`.
fn strip_drive_specifier(target: &str) -> &str {
    let bytes = target.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        &target[2..]
    } else {
        target
    }
}

/// `isExistingPathWithinRoots`'s walk, given the target's real path and the
/// two closures the source uses: the lexical containment test and the real
/// root match. Roots that hold the target lexically are tried first (the first
/// canonical match ends the walk); the rest are still tried, since a link can
/// land in another root.
pub fn is_existing_path_within_roots(
    target: &str,
    root_took_a_parent_segment: bool,
    real_target: Option<&str>,
    roots: &[String],
    within_lexically: impl Fn(&str, &str) -> bool,
    matches_real_root: impl Fn(&str) -> bool,
) -> bool {
    if root_took_a_parent_segment {
        return false;
    }
    let Some(real_target) = real_target else {
        return false;
    };
    let _ = real_target;
    let mut remaining: Vec<&String> = Vec::new();
    for root in roots {
        if !within_lexically(target, root) {
            remaining.push(root);
        } else if matches_real_root(root) {
            return true;
        }
    }
    remaining.iter().any(|root| matches_real_root(root))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_windows_rules_fold_case_and_use_a_backslash() {
        assert!(is_path_within_root_parts(
            true,
            "d:\\Repo\\Sub",
            "D:\\repo",
            "\\"
        ));
        // The target is the root itself.
        assert!(is_path_within_root_parts(
            true,
            "d:\\repo",
            "D:\\repo",
            "\\"
        ));
        // A sibling prefix is not inside.
        assert!(!is_path_within_root_parts(
            true,
            "d:\\repo2",
            "D:\\repo",
            "\\"
        ));
        // A root that already ends with the separator is not doubled.
        assert!(is_path_within_root_parts(true, "d:\\repo\\a", "D:\\REPO\\", "\\"));
    }

    #[test]
    fn the_posix_rules_are_case_sensitive() {
        assert!(is_path_within_root_parts(false, "/repo/sub", "/repo", "/"));
        assert!(!is_path_within_root_parts(false, "/Repo/sub", "/repo", "/"));
        assert!(!is_path_within_root_parts(false, "/repo2", "/repo", "/"));
        assert!(is_path_within_root_parts(false, "/repo", "/repo", "/"));
    }

    #[test]
    fn the_resolver_follows_the_two_sides() {
        let is_win = |path: &str| path.starts_with("C:");
        assert_eq!(
            PathResolver::for_pair("C:\\x", "/y", is_win),
            PathResolver::Windows
        );
        assert_eq!(
            PathResolver::for_pair("/x", "C:\\y", is_win),
            PathResolver::Windows
        );
        assert_eq!(
            PathResolver::for_pair("/x", "/y", is_win),
            PathResolver::Posix
        );
        assert_eq!(PathResolver::Windows.sep(), "\\");
        assert_eq!(PathResolver::Posix.sep(), "/");
        assert!(PathResolver::Windows.case_insensitive());
        assert!(!PathResolver::Posix.case_insensitive());
    }

    #[test]
    fn a_parent_segment_is_detected_per_platform() {
        assert!(has_parent_directory_segment_with_absolute("/repo/link/..", false, false));
        assert!(has_parent_directory_segment_with_absolute("..", false, false));
        assert!(!has_parent_directory_segment_with_absolute("/repo/..x", false, false));
        // A backslash only separates on Windows paths.
        assert!(!has_parent_directory_segment_with_absolute("C:\\repo\\..", false, false));
        assert!(has_parent_directory_segment_with_absolute("C:\\repo\\..", false, true));
        assert!(has_parent_directory_segment_with_absolute("/a\\../b", true, false));
    }

    #[test]
    fn a_windows_stream_selector_is_detected() {
        assert!(has_windows_stream_segment_with_absolute(
            "D:\\repo::$INDEX_ALLOCATION",
            true,
            false
        ));
        assert!(has_windows_stream_segment_with_absolute(
            "D:\\repo:$I30:$INDEX_ALLOCATION",
            true,
            false
        ));
        assert!(has_windows_stream_segment_with_absolute("D:\\repo::$DATA", true, false));
        // The drive letter's own colon is stripped first.
        assert!(!has_windows_stream_segment_with_absolute("D:\\repo", true, false));
        // The extended-length prefix is stripped first.
        assert!(!has_windows_stream_segment_with_absolute("\\\\?\\D:\\repo", true, false));
        assert!(has_windows_stream_segment_with_absolute(
            "\\\\?\\D:\\repo::$DATA",
            true,
            false
        ));
        // Outside Windows a colon is a normal file-name character.
        assert!(!has_windows_stream_segment_with_absolute("/repo/a:b", false, false));
        // A Windows-looking path is checked even on another platform.
        assert!(has_windows_stream_segment_with_absolute(
            "D:\\repo::$DATA",
            false,
            true
        ));
    }

    #[test]
    fn the_root_walk_tries_the_lexical_matches_first() {
        let roots = vec!["/a".to_string(), "/b".to_string()];
        // A link under /a lands in /b: /a's canonical check fails, /b's succeeds.
        let found = is_existing_path_within_roots(
            "/a/x",
            false,
            Some("/b/x"),
            &roots,
            |target, root| target.starts_with(root),
            |root| root == "/b",
        );
        assert!(found);
        // The first canonical match ends the walk.
        let found = is_existing_path_within_roots(
            "/a/x",
            false,
            Some("/a/x"),
            &roots,
            |target, root| target.starts_with(root),
            |root| root == "/a",
        );
        assert!(found);
        // Nothing matches.
        let found = is_existing_path_within_roots(
            "/a/x",
            false,
            Some("/c/x"),
            &roots,
            |target, root| target.starts_with(root),
            |_| false,
        );
        assert!(!found);
        // A `..` segment is refused before anything is resolved.
        let found = is_existing_path_within_roots(
            "/a/../a/x",
            true,
            Some("/a/x"),
            &roots,
            |_, _| true,
            |_| true,
        );
        assert!(!found);
        // A target that could not be canonicalised is refused.
        let found = is_existing_path_within_roots(
            "/a/x",
            false,
            None,
            &roots,
            |_, _| true,
            |_| true,
        );
        assert!(!found);
    }

    #[test]
    fn stale_roots_are_dropped() {
        let roots = vec!["/a".to_string(), "/gone".to_string()];
        let real = |root: &str| if root == "/gone" { None } else { Some(root.to_string()) };
        assert_eq!(resolve_real_roots(&roots, real), vec!["/a".to_string()]);
        // Duplicates collapse into the set.
        let roots = vec!["/a".to_string(), "/a".to_string()];
        assert_eq!(resolve_real_roots(&roots, |root| Some(root.to_string())), vec!["/a".to_string()]);
    }
}

#[cfg(test)]
mod path_security_depth_tests {
    use super::*;

    #[test]
    fn a_real_root_is_the_canonical_path() {
        let dir = std::env::temp_dir().join(format!(
            "pi-cpui-security-{}/",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(
            resolve_real_root_std(dir.to_str().unwrap()),
            Some(std::fs::canonicalize(&dir).unwrap().to_string_lossy().into_owned())
        );
        assert_eq!(
            resolve_real_root_std("/definitely/missing/root"),
            None
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_stale_root_is_dropped_from_the_roots() {
        let dir = std::env::temp_dir().join(format!(
            "pi-cpui-security-roots-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("real")).unwrap();
        std::fs::create_dir_all(dir.join("gone")).unwrap();
        std::fs::remove_dir_all(dir.join("gone")).unwrap();
        let roots = vec![
            dir.join("real").to_string_lossy().into_owned(),
            dir.join("gone").to_string_lossy().into_owned(),
        ];
        assert_eq!(
            resolve_real_roots(&roots, resolve_real_root_std),
            vec![dir.join("real").to_string_lossy().into_owned()]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
