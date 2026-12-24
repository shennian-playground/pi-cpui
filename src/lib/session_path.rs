//! Translated from pi-web lib/session-path.ts.
//!
//! `sessionPathKey()`: the key the session path caches use — the path as
//! `path.win32.normalize()` or `path.posix.normalize()` returns it, lowercased on
//! Windows (where the file system is case-insensitive).

/// The platform the key is computed for: `NodeJS.Platform` as far as this
/// function reads it (`win32` or anything else).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathPlatform {
    Win32,
    Posix,
}

/// `sessionPathKey(filePath, platform = process.platform)`.
pub fn session_path_key(file_path: &str, platform: PathPlatform) -> String {
    match platform {
        PathPlatform::Win32 => win32_normalize(file_path).to_lowercase(),
        PathPlatform::Posix => posix_normalize(file_path),
    }
}

/// `path.posix.normalize()`.
pub fn posix_normalize(file_path: &str) -> String {
    if file_path.is_empty() {
        return ".".to_string();
    }
    let absolute = file_path.starts_with('/');
    let trailing_separator = file_path.len() > 1 && file_path.ends_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in file_path.split('/') {
        match segment {
            "" | "." => {}
            ".." => match segments.last() {
                Some(last) if *last != ".." => {
                    segments.pop();
                }
                _ => {
                    if !absolute {
                        segments.push("..");
                    }
                }
            },
            other => segments.push(other),
        }
    }
    let mut normalized = String::new();
    if absolute {
        normalized.push('/');
    }
    normalized.push_str(&segments.join("/"));
    if normalized.is_empty() {
        return ".".to_string();
    }
    if trailing_separator && normalized != "/" && !normalized.ends_with("/..") {
        // `path.posix.normalize` drops the trailing separator except at the root.
    }
    normalized
}

/// `path.win32.normalize()`: `/` read as `\`, drive letters and UNC roots kept,
/// `.` and `..` resolved, a trailing separator dropped except at a root.
pub fn win32_normalize(file_path: &str) -> String {
    if file_path.is_empty() {
        return ".".to_string();
    }
    let unified: String = file_path.replace('/', "\\");
    let mut prefix = String::new();
    let mut rest = unified.as_str();
    if unified.starts_with("\\\\") {
        // UNC: \\server\share is the root.
        let trimmed = unified.trim_start_matches('\\');
        let mut parts = trimmed.splitn(3, '\\');
        let server = parts.next().unwrap_or("");
        let share = parts.next().unwrap_or("");
        if !server.is_empty() {
            prefix.push_str("\\\\");
            prefix.push_str(server);
            if !share.is_empty() {
                prefix.push('\\');
                prefix.push_str(share);
            }
            rest = parts.next().unwrap_or("");
        } else {
            rest = trimmed;
        }
    } else if unified.len() >= 2 && unified.as_bytes()[1] == b':' {
        prefix.push_str(&unified[..2]);
        rest = &unified[2..];
        if rest.starts_with('\\') {
            prefix.push('\\');
            rest = &rest[1..];
        }
    } else if unified.starts_with('\\') {
        prefix.push('\\');
        rest = &unified[1..];
    }
    let mut segments: Vec<&str> = Vec::new();
    for segment in rest.split('\\') {
        match segment {
            "" | "." => {}
            ".." => match segments.last() {
                Some(last) if *last != ".." => {
                    segments.pop();
                }
                _ => {
                    if prefix.is_empty() {
                        segments.push("..");
                    }
                }
            },
            other => segments.push(other),
        }
    }
    if segments.is_empty() {
        if prefix.is_empty() {
            return ".".to_string();
        }
        return prefix;
    }
    let joined = segments.join("\\");
    if prefix.is_empty() {
        joined
    } else if prefix.ends_with('\\') {
        format!("{}{}", prefix, joined)
    } else {
        format!("{}\\{}", prefix, joined)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posix_paths_normalize_like_node() {
        assert_eq!(posix_normalize(""), ".");
        assert_eq!(posix_normalize("a/b/../c"), "a/c");
        assert_eq!(posix_normalize("/a//b/"), "/a/b");
        assert_eq!(posix_normalize("../../a"), "../../a");
        assert_eq!(posix_normalize("/../a"), "/a");
        assert_eq!(posix_normalize("/"), "/");
        assert_eq!(posix_normalize("."), ".");
        assert_eq!(posix_normalize("./a/./b"), "a/b");
    }

    #[test]
    fn windows_paths_normalize_like_node() {
        assert_eq!(win32_normalize(""), ".");
        assert_eq!(win32_normalize("C:\\a\\b\\..\\c"), "C:\\a\\c");
        assert_eq!(win32_normalize("C:/a/b/"), "C:\\a\\b");
        assert_eq!(win32_normalize("C:\\"), "C:\\");
        assert_eq!(win32_normalize("\\\\server\\share\\a\\..\\b"), "\\\\server\\share\\b");
        assert_eq!(win32_normalize("..\\a"), "..\\a");
    }

    #[test]
    fn the_key_lowercases_only_on_windows() {
        assert_eq!(
            session_path_key("C:\\Users\\Me\\Session.jsonl", PathPlatform::Win32),
            "c:\\users\\me\\session.jsonl"
        );
        assert_eq!(
            session_path_key("/home/me/Session.jsonl", PathPlatform::Posix),
            "/home/me/Session.jsonl"
        );
        assert_eq!(
            session_path_key("/home/me/./Session.jsonl", PathPlatform::Posix),
            "/home/me/Session.jsonl"
        );
    }
}
