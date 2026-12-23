//! Translated from pi-web lib/display-path.ts.
//! Display-only path shortening; nothing reads these strings back.

/// A path with a macOS or Linux home folder shown as `~`.
pub fn shorten_path(path: &str) -> String {
    for prefix in ["/Users/", "/home/"] {
        if let Some(rest) = path.strip_prefix(prefix) {
            if let Some(slash) = rest.find('/') {
                return format!("~{}", &rest[slash..]);
            }
            return "~".to_string();
        }
    }
    path.to_string()
}

/// A path inside `root` as `./relative`, anything else as
/// `shorten_path()`. Only a whole leading folder counts.
pub fn display_path_within(path: &str, root: &str) -> String {
    let base = root.trim_end_matches(['/', '\\']);
    if !base.is_empty()
        && (path == base
            || path.starts_with(&format!("{base}/"))
            || path.starts_with(&format!("{base}\\")))
    {
        let rel = path[base.len()..].trim_start_matches(['/', '\\']);
        return format!("./{rel}");
    }
    shorten_path(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorten_matches_source() {
        assert_eq!(shorten_path("/home/a1/pi-cpui"), "~/pi-cpui");
        assert_eq!(shorten_path("/Users/bob/x"), "~/x");
        assert_eq!(shorten_path("/mnt/shared"), "/mnt/shared");
    }

    #[test]
    fn within_matches_source() {
        assert_eq!(display_path_within("/repo/src/a.rs", "/repo"), "./src/a.rs");
        assert_eq!(display_path_within("/repo-other/x", "/repo"), "/repo-other/x");
        assert_eq!(display_path_within("/home/a1/x", "/repo"), "~/x");
    }
}
