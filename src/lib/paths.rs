//! Translated from pi-web lib/paths.ts, the path primitives, function by
//! function: the two canonical forms the header comment names —
//! `toNativePath` (native separators, for anything reaching fs/path APIs,
//! compared against a session cwd, or shown to the user; the form pi records
//! cwds in) and `toSlashPath` (forward slashes, only for internal
//! never-displayed bookkeeping — the allowed-roots set and separator-
//! insensitive text matching; containment checks re-normalize anyway),
//! `isWindowsAbsolutePath` (`isWindowsPathSyntax(p) || p.startsWith("//")`),
//! `filePathFromApiSegments` (join the segments with `/`, slash-normalize,
//! `^[a-zA-Z]:$` becomes `${joined}/`, a Windows absolute path is returned
//! slash-normalized, else `"/" + joined` with leading slashes stripped),
//! `toNativePath` (`!p || platform !== "win32"` → `p`, else `normalize(p)`),
//! `toSlashPath` (every `\` to `/`), `normalizeForComparison` (`normalize(
//! toNativePath(p))`, then trailing separators trimmed down to the root's
//! length as reported by `parse().root`), `samePath` (identical strings first;
//! empty is false; both normalized; lowercased on win32 only — the drive
//! letter with them; compared lexically, so symlink resolution is the caller's
//! job), `resolveExistingPath` (resolve, then walk up until `realpathSync`
//! succeeds: `join(realpath(candidate), relative(candidate, absolute))`, the
//! root being the end of the walk — so a deleted file's nearest existing
//! ancestor is what gets resolved) and `realPathOrResolved` (the resolved path
//! when `realpathSync` throws).
//!
//! `fs.realpathSync` and `path.resolve` are translated
//! with `std::fs`/`std::path` (`resolve_existing_path_std`,
//! `real_path_or_resolved_std`); the win32 resolver's
//! case folding stays a parameter, as the port's
//! separator is `/`. Every string rule, the separator
//! trimming and the ancestor walk are below.

pub const MODULE: &str = "lib/paths.ts";

/// `toSlashPath`'s forward slash.
pub const SLASH: char = '/';
/// The platform separator this port assumes (`path.sep`).
pub const SEP: char = '/';

/// `isWindowsAbsolutePath`: `C:\`, `C:/`, `\\host\share` or `//host/share`.
/// The first two come from `isWindowsPathSyntax`; the last two from the `//`
/// prefix.
pub fn is_windows_absolute_path(file_path: &str, _is_windows_path_syntax: bool) -> bool {
    let bytes = file_path.as_bytes();
    let drive = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/');
    drive || file_path.starts_with("//")
}

/// `toSlashPath`: every backslash becomes a forward slash.
pub fn to_slash_path(path: &str) -> String {
    path.replace('\\', "/")
}

/// `toNativePath`: on Windows the normalized path, elsewhere (and for an empty
/// string) the input unchanged. Only paths may be passed — a branch name like
/// `feature/x` would become `feature\x`.
pub fn to_native_path(path: &str, platform_windows: bool, normalize: impl Fn(&str) -> String) -> String {
    if path.is_empty() || !platform_windows {
        return path.to_string();
    }
    normalize(path)
}

/// `filePathFromApiSegments`: rebuild an absolute path from the route's
/// catch-all segments.
pub fn file_path_from_api_segments(segments: &[String], is_windows_path_syntax: bool) -> String {
    let joined = segments.join("/");
    let slash_joined = to_slash_path(&joined);
    // /^[a-zA-Z]:$/ — a bare drive like `C:` is a root.
    let bytes = slash_joined.as_bytes();
    if bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return format!("{slash_joined}/");
    }
    if is_windows_absolute_path(&slash_joined, is_windows_path_syntax) {
        return slash_joined;
    }
    let trimmed = joined.trim_start_matches('/');
    format!("/{trimmed}")
}

/// `normalizeForComparison`: the normalized path with trailing separators
/// trimmed, but never below the root's own length (`parse(normalized).root
/// .length`).
pub fn normalize_for_comparison(
    path: &str,
    root_length: usize,
    platform_windows: bool,
    normalize: impl Fn(&str) -> String,
) -> String {
    let normalized = normalize(&to_native_path(path, platform_windows, &normalize));
    let bytes = normalized.as_bytes();
    let mut end = bytes.len();
    while end > root_length && (bytes[end - 1] == SEP as u8 || bytes[end - 1] == b'\\') {
        end -= 1;
    }
    normalized[..end].to_string()
}

/// `samePath`: identical strings are the same location at once; an empty side
/// is false; otherwise both are normalized for comparison and lowercased on
/// win32 (the drive letter's case with them).
pub fn same_path(
    a: &str,
    b: &str,
    platform_windows: bool,
    root_length: impl Fn(&str) -> usize,
    normalize: impl Fn(&str) -> String,
) -> bool {
    if a == b {
        return true;
    }
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let normalized_a = normalize_for_comparison(a, root_length(a), platform_windows, &normalize);
    let normalized_b = normalize_for_comparison(b, root_length(b), platform_windows, &normalize);
    if platform_windows {
        normalized_a.to_lowercase() == normalized_b.to_lowercase()
    } else {
        normalized_a == normalized_b
    }
}

/// `resolveExistingPath`'s walk, given the `realpathSync` resolver (`None` on
/// a throw) and the three path helpers. Returns the first candidate whose real
/// path resolved, joined with the remainder relative to the absolute target;
/// when the walk reaches the root without a resolution, the absolute target.
pub fn resolve_existing_path(
    target: &str,
    resolve: impl Fn(&str) -> String,
    dirname: impl Fn(&str) -> String,
    join: impl Fn(&str, &str) -> String,
    relative: impl Fn(&str, &str) -> String,
    realpath: impl Fn(&str) -> Option<String>,
) -> String {
    let absolute = resolve(target);
    let mut candidate = absolute.clone();
    let _ = relative;
    loop {
        if let Some(real) = realpath(&candidate) {
            if candidate == absolute {
                return real;
            }
            let remainder = absolute
                .strip_prefix(&candidate)
                .unwrap_or("")
                .trim_start_matches('/');
            if remainder.is_empty() {
                return real;
            }
            return join(&real, remainder);
        }
        let parent = dirname(&candidate);
        if parent == candidate || parent.is_empty() {
            return absolute;
        }
        candidate = parent;
    }
}

/// `realPathOrResolved`: the resolved path's real path when it resolves, else
/// the resolved path.
pub fn real_path_or_resolved(
    path: &str,
    resolve: impl Fn(&str) -> String,
    realpath: impl Fn(&str) -> Option<String>,
) -> String {
    let resolved = resolve(path);
    realpath(&resolved).unwrap_or(resolved)
}


/// Lexical `path.resolve`: absolute, `.`/`..` folded without touching disk.
pub fn resolve_lexical(path: &str) -> std::path::PathBuf {
    let base = if std::path::Path::new(path).is_absolute() {
        std::path::PathBuf::new()
    } else {
        std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("/"))
    };
    let mut out = base;
    for part in std::path::Path::new(path).components() {
        match part {
            std::path::Component::RootDir => out = std::path::PathBuf::from("/"),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => { out.pop(); }
            std::path::Component::Normal(seg) => out.push(seg),
            std::path::Component::Prefix(_) => {}
        }
    }
    out
}

pub fn resolve_existing_path_std(target: &str) -> String {
    resolve_existing_path(
        target,
        |t| resolve_lexical(t).to_string_lossy().into_owned(),
        |t| std::path::Path::new(t).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
        |a, b| std::path::Path::new(a).join(b).to_string_lossy().into_owned(),
        |a, _b| a.to_string(),
        |t| std::fs::canonicalize(t).ok().map(|p| p.to_string_lossy().into_owned()),
    )
}

pub fn real_path_or_resolved_std(path: &str) -> String {
    real_path_or_resolved(
        path,
        |t| resolve_lexical(t).to_string_lossy().into_owned(),
        |t| std::fs::canonicalize(t).ok().map(|p| p.to_string_lossy().into_owned()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_windows_and_slash_rules_match_source() {
        assert!(is_windows_absolute_path("C:\\x", false));
        assert!(is_windows_absolute_path("C:/x", true));
        assert!(is_windows_absolute_path("//host/share", false));
        assert!(!is_windows_absolute_path("/repo", false));
        assert_eq!(to_slash_path("D:\\repo\\sub"), "D:/repo/sub");
        assert_eq!(to_slash_path("/repo/sub"), "/repo/sub");
        assert_eq!(to_native_path("D:/repo", false, |p| p.to_string()), "D:/repo");
        assert_eq!(to_native_path("", true, |p| p.to_string()), "");
        assert_eq!(
            to_native_path("D:/repo", true, |_| "D:\\repo".to_string()),
            "D:\\repo"
        );
    }

    #[test]
    fn the_api_segments_rebuild_absolute_paths() {
        assert_eq!(
            file_path_from_api_segments(&["repo".into(), "a.rs".into()], false),
            "/repo/a.rs"
        );
        // Leading slashes are stripped before the single one is added.
        assert_eq!(
            file_path_from_api_segments(&["/".into(), "repo".into()], false),
            "//repo"
        );
        // A bare drive becomes that drive's root.
        assert_eq!(
            file_path_from_api_segments(&["C:".into()], false),
            "C:/"
        );
        // A Windows absolute path is returned slash-normalized.
        assert_eq!(
            file_path_from_api_segments(&["D:".into(), "repo".into()], true),
            "D:/repo"
        );
        // A `//` prefix is absolute too.
        assert_eq!(
            file_path_from_api_segments(&["".into(), "".into(), "host".into(), "share".into()], false),
            "//host/share"
        );
    }

    #[test]
    fn comparison_trims_and_folds_case_on_windows_only() {
        // A root's trailing slash is kept: root_length is the root's length.
        assert_eq!(normalize_for_comparison("/repo/", 1, false, |p| p.to_string()), "/repo");
        assert_eq!(normalize_for_comparison("/", 1, false, |p| p.to_string()), "/");
        assert_eq!(
            normalize_for_comparison("D:\\repo\\", 3, true, |p| p.to_string()),
            "D:\\repo"
        );
    }

    #[test]
    fn same_path_matches_source() {
        // Identical strings short-circuit.
        assert!(same_path("/a", "/a", false, |_| 1, |p| p.to_string()));
        // Empty sides are false unless both are identical (handled above).
        assert!(!same_path("/a", "", false, |_| 1, |p| p.to_string()));
        // Trailing separators are tolerated.
        assert!(same_path("/a/", "/a", false, |_| 1, |p| p.to_string()));
        // Case matters on posix…
        assert!(!same_path("/A", "/a", false, |_| 1, |p| p.to_string()));
        // …and not on win32, drive letter included.
        assert!(same_path(
            "D:\\repo",
            "d:\\repo",
            true,
            |_| 3,
            |p| p.to_string()
        ));
    }

    #[test]
    fn the_ancestor_walk_matches_source() {
        let resolve = |path: &str| path.to_string();
        let dirname = |path: &str| {
            let mut parts: Vec<&str> = path.split('/').collect();
            parts.pop();
            if parts.is_empty() {
                "/".to_string()
            } else {
                parts.join("/")
            }
        };
        let join = |base: &str, rest: &str| {
            if rest.is_empty() {
                base.to_string()
            } else {
                format!("{base}/{rest}")
            }
        };
        let relative = |from: &str, to: &str| {
            let from_parts: Vec<&str> = from.split('/').collect();
            let to_parts: Vec<&str> = to.split('/').collect();
            to_parts[from_parts.len().saturating_sub(1)..].join("/")
        };
        // The target itself resolves.
        let resolved = resolve_existing_path(
            "/repo/a.rs",
            resolve,
            dirname,
            join,
            relative,
            |candidate| (candidate == "/repo/a.rs").then(|| "/real/repo/a.rs".to_string()),
        );
        assert_eq!(resolved, "/real/repo/a.rs");

        // A deleted file resolves through its nearest existing ancestor.
        let resolved = resolve_existing_path(
            "/repo/gone.rs",
            resolve,
            dirname,
            join,
            relative,
            |candidate| (candidate == "/repo").then(|| "/real/repo".to_string()),
        );
        assert_eq!(resolved, "/real/repo/gone.rs");

        // Nothing resolves: the absolute target comes back.
        let resolved = resolve_existing_path(
            "/repo/gone.rs",
            resolve,
            dirname,
            join,
            relative,
            |_| None,
        );
        assert_eq!(resolved, "/repo/gone.rs");
    }

    #[test]
    fn real_path_or_resolved_matches_source() {
        assert_eq!(
            real_path_or_resolved(
                "/tmp/x",
                |p| p.to_string(),
                |p| (p == "/tmp/x").then(|| "/private/tmp/x".to_string())
            ),
            "/private/tmp/x"
        );
        assert_eq!(
            real_path_or_resolved("/gone/x", |p| p.to_string(), |_| None),
            "/gone/x"
        );
    }
}

#[cfg(test)]
mod paths_depth_tests {
    use super::*;
    use super::tests::*;

    #[test]
    fn resolve_lexical_makes_the_path_absolute() {
        let cwd = std::env::current_dir().unwrap();
        let resolved = resolve_lexical("a/../b");
        assert_eq!(resolved, cwd.join("b"));
        assert_eq!(resolve_lexical("/x/../y"), std::path::PathBuf::from("/y"));
        assert_eq!(resolve_lexical("/x/./y"), std::path::PathBuf::from("/x/y"));
    }

    #[test]
    fn the_existing_path_resolves_its_real_path() {
        let dir = std::env::temp_dir().join(format!(
            "pi-cpui-paths-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("file.txt");
        std::fs::write(&file, "x").unwrap();
        assert_eq!(
            resolve_existing_path_std(file.to_str().unwrap()),
            file.to_string_lossy()
        );
        // A deleted file resolves through its nearest
        // existing ancestor (canonically).
        let gone = dir.join("gone.txt");
        assert_eq!(
            resolve_existing_path_std(gone.to_str().unwrap()),
            std::fs::canonicalize(&dir)
                .unwrap()
                .join("gone.txt")
                .to_string_lossy()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn real_path_or_resolved_falls_back_to_the_resolved_path() {
        let dir = std::env::temp_dir().join(format!(
            "pi-cpui-paths-real-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("file.txt");
        std::fs::write(&file, "x").unwrap();
        assert_eq!(
            real_path_or_resolved_std(file.to_str().unwrap()),
            file.to_string_lossy()
        );
        assert_eq!(
            real_path_or_resolved_std(dir.join("missing.txt").to_str().unwrap()),
            dir.join("missing.txt").to_string_lossy()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
