//! Translated from pi-web lib/file-paths.ts.

fn is_windows_style(file_path: &str) -> bool {
    let bytes = file_path.as_bytes();
    (bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/'))
        || file_path.starts_with("\\\\")
}

/// `normalizeFilePathSlashes`: Windows-style paths use forward slashes.
pub fn normalize_file_path_slashes(file_path: &str) -> String {
    if is_windows_style(file_path) {
        file_path.replace('\\', "/")
    } else {
        file_path.to_string()
    }
}

/// `encodeURIComponent`: everything but `A-Z a-z 0-9 - _ . ! ~ * ' ( )`.
fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' | b':') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `encodeFilePathForApi`: normalize separators, drop empty segments, keep a
/// UNC root inside the first segment so URL routing cannot collapse `//`.
pub fn encode_file_path_for_api(file_path: &str) -> String {
    let normalized = normalize_file_path_slashes(file_path);
    let mut segments: Vec<String> = normalized
        .split('/')
        .filter(|segment| !segment.is_empty())
        .map(str::to_string)
        .collect();
    if normalized.starts_with("//") {
        if let Some(first) = segments.first_mut() {
            *first = format!("//{first}");
        }
    }
    segments.iter().map(|segment| encode_uri_component(segment)).collect::<Vec<_>>().join("/")
}

/// `getFileName`: the last non-empty segment.
pub fn get_file_name(file_path: &str) -> String {
    let normalized = normalize_file_path_slashes(file_path).trim_end_matches('/').to_string();
    normalized.rsplit('/').next().unwrap_or(&normalized).to_string()
}

/// `getFileDirectory`.
pub fn get_file_directory(file_path: &str) -> String {
    let normalized = normalize_file_path_slashes(file_path).trim_end_matches('/').to_string();
    let Some(last_slash) = normalized.rfind('/') else {
        return String::new();
    };
    if last_slash == 0 {
        return "/".to_string();
    }
    let is_drive_root = last_slash == 2
        && normalized.len() >= 3
        && normalized.as_bytes()[0].is_ascii_alphabetic()
        && normalized.as_bytes()[1] == b':'
        && normalized.as_bytes()[2] == b'/';
    if is_drive_root {
        return normalized[..3].to_string();
    }
    normalized[..last_slash].to_string()
}

/// `getRelativeFilePath`: a path under `cwd` as a relative path, else the
/// original string.
pub fn get_relative_file_path(file_path: &str, cwd: Option<&str>) -> String {
    let Some(cwd) = cwd else {
        return file_path.to_string();
    };
    let normalized_file = normalize_file_path_slashes(file_path);
    let normalized_cwd = normalize_file_path_slashes(cwd).trim_end_matches('/').to_string();
    if normalized_file.starts_with(&format!("{normalized_cwd}/")) {
        return normalized_file[normalized_cwd.len() + 1..].to_string();
    }
    file_path.to_string()
}

/// `joinFilePath`: parent (one trailing slash removed) + `/` + child.
pub fn join_file_path(parent: &str, child: &str) -> String {
    let normalized = normalize_file_path_slashes(parent);
    let trimmed = normalized.strip_suffix('/').unwrap_or(&normalized);
    format!("{trimmed}/{child}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slashes_normalize_only_for_windows_style_paths() {
        assert_eq!(normalize_file_path_slashes("C:\\a\\b"), "C:/a/b");
        assert_eq!(normalize_file_path_slashes("\\\\host\\share"), "//host/share");
        assert_eq!(normalize_file_path_slashes("a\\b"), "a\\b");
        assert_eq!(normalize_file_path_slashes("/a/b"), "/a/b");
    }

    #[test]
    fn api_encoding_escapes_segments() {
        assert_eq!(encode_file_path_for_api("/a b/c#d"), "a%20b/c%23d");
        assert_eq!(encode_file_path_for_api("C:\\a\\b"), "C:/a/b");
        assert_eq!(encode_file_path_for_api("a//b/"), "a/b");
        assert_eq!(encode_file_path_for_api("//host/share"), "%2F%2Fhost/share");
    }

    #[test]
    fn names_and_directories_follow_source_rules() {
        assert_eq!(get_file_name("/a/b.txt"), "b.txt");
        assert_eq!(get_file_name("/a/b/"), "b");
        assert_eq!(get_file_name("plain"), "plain");
        assert_eq!(get_file_directory("/a/b.txt"), "/a");
        assert_eq!(get_file_directory("/b.txt"), "/");
        assert_eq!(get_file_directory("C:/b.txt"), "C:/");
        assert_eq!(get_file_directory("b.txt"), "");
        assert_eq!(get_file_directory("/a/b/"), "/a");
    }

    #[test]
    fn relative_paths_only_inside_the_cwd() {
        assert_eq!(get_relative_file_path("/repo/a/b", Some("/repo")), "a/b");
        assert_eq!(get_relative_file_path("/repo/a/b", Some("/repo/")), "a/b");
        assert_eq!(get_relative_file_path("/repo-other/a", Some("/repo")), "/repo-other/a");
        assert_eq!(get_relative_file_path("/repo/a", None), "/repo/a");
    }

    #[test]
    fn joining_removes_one_trailing_slash_from_the_parent() {
        assert_eq!(join_file_path("/a/", "b"), "/a/b");
        assert_eq!(join_file_path("C:\\a", "b"), "C:/a/b");
        assert_eq!(join_file_path("/a//", "b"), "/a//b");
    }
}
