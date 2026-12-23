//! Translated from pi-web lib/at-path.ts.

pub fn is_windows_path_syntax(value: &str) -> bool {
    let bytes = value.as_bytes();
    (bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/'))
        || value.starts_with("\\\\")
}

pub fn is_outside_cwd_path_query(query: &str) -> bool {
    if query == "~" || query.starts_with("~/") {
        return true;
    }
    if query.starts_with('/') || is_windows_path_syntax(query) {
        return true;
    }
    query.split('/').any(|segment| segment == "." || segment == "..")
}

pub fn last_path_separator(value: &str) -> Option<usize> {
    let slash = value.rfind('/');
    if is_windows_path_syntax(value) {
        match (slash, value.rfind('\\')) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        }
    } else {
        slash
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AtPathPrefix {
    pub display_base: String,
    pub name_prefix: String,
}

pub fn split_at_path(raw: &str) -> Option<AtPathPrefix> {
    match raw {
        "~" => return Some(AtPathPrefix { display_base: "~/".into(), name_prefix: String::new() }),
        "." => return Some(AtPathPrefix { display_base: "./".into(), name_prefix: String::new() }),
        ".." => return Some(AtPathPrefix { display_base: "../".into(), name_prefix: String::new() }),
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
    fn at_path_matches_source() {
        assert!(is_outside_cwd_path_query("~/x"));
        assert!(is_outside_cwd_path_query("./src/"));
        assert_eq!(split_at_path("~/Dev/ap").unwrap().name_prefix, "ap");
        assert!(split_at_path("src").is_none());
    }
}
