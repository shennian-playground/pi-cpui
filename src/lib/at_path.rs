//! Translated from pi-web lib/at-path.ts.
//!
//! Pure string work: which @ tokens name a directory to list, and how such a
//! token splits into a display prefix and the partially typed last segment.

/// `/^[a-zA-Z]:[\\/]/` — one ASCII letter, a colon, then a slash.
fn is_windows_absolute_syntax(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
}

/// `/^\\\\/` — a UNC path begins with two backslashes.
fn is_unc_syntax(value: &str) -> bool {
    value.starts_with("\\\\")
}

/// `C:\`, `C:/`, `\\host\share`: a backslash separates inside these only.
pub fn is_windows_path_syntax(value: &str) -> bool {
    is_windows_absolute_syntax(value) || is_unc_syntax(value)
}

/// `/(?:^|\/)\.\.?(?:\/|$)/` — a `.` or `..` segment at either end or
/// between slashes. `..\x` is deliberately *not* a dot segment: a backslash
/// separates only inside a Windows-style path.
fn has_dot_segment(query: &str) -> bool {
    query.split('/').any(|segment| segment == "." || segment == "..")
}

/// True for an @ token that names a directory to list instead of a query to
/// filter the project index by.
pub fn is_outside_cwd_path_query(query: &str) -> bool {
    if query == "~" || query.starts_with("~/") {
        return true;
    }
    if query.starts_with('/') || is_windows_path_syntax(query) {
        return true;
    }
    has_dot_segment(query)
}

/// `lastPathSeparator(value)`: index of the last separator, or `None` for -1.
/// A backslash separates only inside a Windows-style path.
pub fn last_path_separator(value: &str) -> Option<usize> {
    let slash = value.rfind('/');
    if is_windows_path_syntax(value) {
        slash.max(value.rfind('\\'))
    } else {
        slash
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AtPathPrefix {
    /// Prefix every entry is displayed under, separator included.
    pub display_base: String,
    /// The part of the last segment already typed.
    pub name_prefix: String,
}

/// Splits a typed @ path into its display prefix and typed last segment.
/// `~`, `.` and `..` name a directory of their own; a token without a
/// directory part ("src") returns `None` and is a query for the index.
pub fn split_at_path(raw: &str) -> Option<AtPathPrefix> {
    match raw {
        "~" => {
            return Some(AtPathPrefix {
                display_base: "~/".to_string(),
                name_prefix: String::new(),
            })
        }
        "." => {
            return Some(AtPathPrefix {
                display_base: "./".to_string(),
                name_prefix: String::new(),
            })
        }
        ".." => {
            return Some(AtPathPrefix {
                display_base: "../".to_string(),
                name_prefix: String::new(),
            })
        }
        _ => {}
    }
    let separator = last_path_separator(raw)?;
    Some(AtPathPrefix {
        display_base: raw[..separator + 1].to_string(),
        name_prefix: raw[separator + 1..].to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_syntax_recognizes_drive_and_unc() {
        assert!(is_windows_path_syntax("C:\\"));
        assert!(is_windows_path_syntax("C:/"));
        assert!(is_windows_path_syntax("\\\\host\\share"));
        assert!(is_windows_path_syntax("Z:/x"));
        for value in ["C:", "C:x", "/x", "~\\x", "1:\\x"] {
            assert!(!is_windows_path_syntax(value), "{value}");
        }
    }

    #[test]
    fn outside_cwd_accepts_home_root_and_dot_segments() {
        for value in ["~", "~/Dev", "/abs", "C:\\x", "\\\\host\\s", ".", "..", "./src", "../x", "a/./b", "a/../b", "a/.."] {
            assert!(is_outside_cwd_path_query(value), "{value}");
        }
    }

    #[test]
    fn outside_cwd_rejects_index_queries() {
        for value in ["src", "src/ap", "a.b", "...", "..\\x", "a/.../b"] {
            assert!(!is_outside_cwd_path_query(value), "{value}");
        }
    }

    #[test]
    fn last_path_separator_is_slash_only_outside_windows_paths() {
        assert_eq!(last_path_separator("a/b\\c"), Some(1));
        assert_eq!(last_path_separator("C:\\a\\b"), Some(4));
        assert_eq!(last_path_separator("C:/a\\b"), Some(4));
        assert_eq!(last_path_separator("plain"), None);
    }

    #[test]
    fn split_special_directory_tokens() {
        assert_eq!(split_at_path("~").unwrap(), AtPathPrefix { display_base: "~/".into(), name_prefix: "".into() });
        assert_eq!(split_at_path(".").unwrap(), AtPathPrefix { display_base: "./".into(), name_prefix: "".into() });
        assert_eq!(split_at_path("..").unwrap(), AtPathPrefix { display_base: "../".into(), name_prefix: "".into() });
    }

    #[test]
    fn split_keeps_separator_in_display_base() {
        assert_eq!(
            split_at_path("~/Dev/ap").unwrap(),
            AtPathPrefix { display_base: "~/Dev/".into(), name_prefix: "ap".into() }
        );
        assert_eq!(
            split_at_path("src/").unwrap(),
            AtPathPrefix { display_base: "src/".into(), name_prefix: "".into() }
        );
        assert_eq!(
            split_at_path("C:\\a\\b").unwrap(),
            AtPathPrefix { display_base: "C:\\a\\".into(), name_prefix: "b".into() }
        );
    }

    #[test]
    fn split_returns_none_without_directory_part() {
        assert_eq!(split_at_path("src"), None);
        assert_eq!(split_at_path("a\\b"), None);
        assert_eq!(split_at_path(""), None);
    }
}
