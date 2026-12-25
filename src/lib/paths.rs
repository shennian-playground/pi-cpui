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

/// `path.win32.sep`.
pub const WIN32_SEP: char = '\\';

/// Whether a path uses Windows syntax: a drive letter (`C:`) or a UNC
/// prefix (`\\server\share`), with either separator.
pub fn is_windows_path_syntax(path: &str) -> bool {
    let bytes = path.as_bytes();
    (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
        || path.starts_with("\\\\")
}

/// `path.win32.isAbsolute`: rooted (`\x`, `/x`), drive-absolute (`C:\x`),
/// or UNC. A drive-relative `C:x` is not absolute.
pub fn win32_is_absolute(path: &str) -> bool {
    if path.starts_with('\\') || path.starts_with('/') {
        return true;
    }
    let bytes = path.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// Split a Windows path into its root (`C:\`, `\\server\share\`, `\`, `C:`)
/// and the rest.
fn win32_split_root(path: &str) -> (String, &str) {
    let bytes = path.as_bytes();
    if path.starts_with("\\\\") {
        // UNC: \\server\share\rest
        let after = &path[2..];
        let mut parts = after.splitn(3, ['\\', '/']);
        let server = parts.next().unwrap_or("");
        let share = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("");
        if server.is_empty() {
            return ("\\\\".to_string(), after);
        }
        return (format!("\\\\{server}\\{share}\\"), rest);
    }
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        if bytes.len() >= 3 && (bytes[2] == b'\\' || bytes[2] == b'/') {
            return (format!("{}:\\", &path[..1]), &path[3..]);
        }
        return (format!("{}:", &path[..1]), &path[2..]);
    }
    if path.starts_with('\\') || path.starts_with('/') {
        return ("\\".to_string(), &path[1..]);
    }
    (String::new(), path)
}

/// `path.win32.normalize`: fold `.`/`..`, unify separators to `\`, keep the
/// root. `..` above a rooted path is dropped; above a relative path kept.
pub fn win32_normalize(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let (root, rest) = win32_split_root(path);
    let rooted = root.ends_with('\\');
    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split(['\\', '/']) {
        match part {
            "" | "." => continue,
            ".." => {
                if parts.last().is_some_and(|last| *last != "..") {
                    parts.pop();
                } else if !rooted {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("\\");
    if root.is_empty() {
        if joined.is_empty() {
            ".".to_string()
        } else {
            joined
        }
    } else if joined.is_empty() {
        root
    } else if root.ends_with('\\') || root.ends_with(':') {
        format!("{root}{joined}")
    } else {
        format!("{root}\\{joined}")
    }
}

/// `path.win32.resolve` for absolute inputs (drive/UNC/rooted): normalize.
/// A drive-relative or relative path resolves against `cwd` when given.
pub fn win32_resolve(path: &str, cwd: Option<&str>) -> String {
    if win32_is_absolute(path) {
        // Rooted without a drive takes the cwd's drive.
        if (path.starts_with('\\') || path.starts_with('/')) && !path.starts_with("\\\\") {
            if let Some(cwd) = cwd {
                let (cwd_root, _) = win32_split_root(cwd);
                if cwd_root.len() == 3 && cwd_root.ends_with(":\\") {
                    return win32_normalize(&format!("{}{}", &cwd_root[..2], path));
                }
            }
        }
        return win32_normalize(path);
    }
    match cwd {
        Some(cwd) => win32_normalize(&format!("{}\\{}", cwd.trim_end_matches(['\\', '/']), path)),
        None => win32_normalize(path),
    }
}

/// `path.win32.relative`: from one absolute path to another on the same
/// drive/share; a different drive answers the target itself.
pub fn win32_relative(from: &str, to: &str) -> String {
    let from = win32_normalize(from);
    let to = win32_normalize(to);
    let (from_root, from_rest) = win32_split_root(&from);
    let (to_root, to_rest) = win32_split_root(&to);
    if !from_root.eq_ignore_ascii_case(&to_root) {
        return to;
    }
    let from_parts: Vec<&str> = from_rest.split('\\').filter(|part| !part.is_empty()).collect();
    let to_parts: Vec<&str> = to_rest.split('\\').filter(|part| !part.is_empty()).collect();
    let mut common = 0;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common].eq_ignore_ascii_case(to_parts[common])
    {
        common += 1;
    }
    let mut result: Vec<&str> = vec![".."; from_parts.len() - common];
    result.extend(&to_parts[common..]);
    result.join("\\")
}

/// `path.win32.join`: join with `\` and normalize; empty parts skipped.
pub fn win32_join(parts: &[&str]) -> String {
    let joined = parts
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("\\");
    if joined.is_empty() {
        ".".to_string()
    } else {
        win32_normalize(&joined)
    }
}

/// `path.win32.parse`'s pieces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Win32ParsedPath {
    pub root: String,
    pub dir: String,
    pub base: String,
    pub ext: String,
    pub name: String,
}

pub fn win32_parse(path: &str) -> Win32ParsedPath {
    let (root, rest) = win32_split_root(path);
    let rest = rest.trim_end_matches(['\\', '/']);
    let (dir_rest, base) = match rest.rfind(['\\', '/']) {
        Some(at) => (&rest[..at], &rest[at + 1..]),
        None => ("", rest),
    };
    let dir = if dir_rest.is_empty() {
        root.trim_end_matches('\\').to_string()
    } else if root.is_empty() {
        dir_rest.replace('/', "\\")
    } else {
        format!("{}{}", root, dir_rest.replace('/', "\\"))
    };
    let (name, ext) = match base.rfind('.') {
        Some(at) if at > 0 => (&base[..at], &base[at..]),
        _ => (base, ""),
    };
    Win32ParsedPath {
        root,
        dir,
        base: base.to_string(),
        ext: ext.to_string(),
        name: name.to_string(),
    }
}

/// `path.posix.normalize`, for completeness beside win32.
pub fn posix_normalize(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let rooted = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => continue,
            ".." => {
                if parts.last().is_some_and(|last| *last != "..") {
                    parts.pop();
                } else if !rooted {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if rooted {
        format!("/{joined}")
    } else if joined.is_empty() {
        ".".to_string()
    } else {
        joined
    }
}

#[cfg(test)]
mod paths_win32_depth_tests {
    use super::*;

    #[test]
    fn win32_absolute_and_syntax() {
        assert!(is_windows_path_syntax(r"C:\x"));
        assert!(is_windows_path_syntax(r"\\srv\share"));
        assert!(!is_windows_path_syntax("/x"));
        assert!(win32_is_absolute(r"C:\x"));
        assert!(win32_is_absolute(r"\x"));
        assert!(!win32_is_absolute("C:x"));
        assert!(!win32_is_absolute("x"));
    }

    #[test]
    fn win32_normalize_resolve_relative() {
        assert_eq!(win32_normalize(r"C:\a\b\..\c"), r"C:\a\c");
        assert_eq!(win32_normalize(r"C:/a//b/./c"), r"C:\a\b\c");
        assert_eq!(win32_normalize(r"\\srv\share\a\..\b"), r"\\srv\share\b");
        assert_eq!(win32_normalize(r"a\..\..\b"), r"..\b");
        assert_eq!(win32_normalize(""), ".");
        assert_eq!(win32_resolve(r"\x\y", Some(r"D:\work")), r"D:\x\y");
        assert_eq!(win32_resolve(r"sub\f", Some(r"C:\work")), r"C:\work\sub\f");
        assert_eq!(win32_relative(r"C:\a\b", r"C:\a\c\d"), r"..\c\d");
        assert_eq!(win32_relative(r"C:\a", r"D:\a"), r"D:\a");
        assert_eq!(win32_join(&[r"C:\a", "b", "..", "c"]), r"C:\a\c");
    }

    #[test]
    fn win32_parse_pieces() {
        let parsed = win32_parse(r"C:\a\b\file.txt");
        assert_eq!(parsed.root, r"C:\");
        assert_eq!(parsed.dir, r"C:\a\b");
        assert_eq!(parsed.base, "file.txt");
        assert_eq!(parsed.ext, ".txt");
        assert_eq!(parsed.name, "file");
        assert_eq!(posix_normalize("/a/b/../c"), "/a/c");
        assert_eq!(posix_normalize("a/../../b"), "../b");
    }
}
