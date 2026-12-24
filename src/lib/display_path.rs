//! Translated from pi-web lib/display-path.ts.
//!
//! Display-only path shortening for the settings panels and tool card headers.
//! Nothing reads these strings back: authorization and API calls always use the
//! full path.

/// `shortenPath`: a macOS or Linux home folder shown as `~`
/// (`/^\/(?:Users|home)\/[^/]+/`).
pub fn shorten_path(path: &str) -> String {
    let bytes = path.as_bytes();
    for prefix in ["/Users/", "/home/"] {
        if let Some(rest) = path.strip_prefix(prefix) {
            let end = rest.find('/').unwrap_or(rest.len());
            if end > 0 {
                let _ = bytes;
                let mut out = String::from("~");
                out.push_str(&rest[end..]);
                return out;
            }
        }
    }
    path.to_string()
}

/// `displayPathWithin`: a path inside `root` as `./relative`, anything else as
/// `shortenPath()`. Only a whole leading folder counts, so `/repo-other/x` is
/// not inside `/repo`.
pub fn display_path_within(path: &str, root: &str) -> String {
    let base = root.trim_end_matches(['/', '\\']);
    if !base.is_empty() {
        if path == base {
            return "./".to_string();
        }
        let within_slash = path.strip_prefix(base).map(|rest| rest.starts_with('/'));
        let within_backslash = path.strip_prefix(base).map(|rest| rest.starts_with('\\'));
        if within_slash == Some(true) || within_backslash == Some(true) {
            let relative = &path[base.len()..];
            let relative = relative.trim_start_matches(['/', '\\']);
            return format!("./{relative}");
        }
    }
    shorten_path(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_folders_shorten_to_tilde() {
        assert_eq!(shorten_path("/home/me/x"), "~/x");
        assert_eq!(shorten_path("/Users/me"), "~");
        assert_eq!(shorten_path("/home//x"), "/home//x");
        assert_eq!(shorten_path("/srv/pi"), "/srv/pi");
        assert_eq!(shorten_path("relative/x"), "relative/x");
        assert_eq!(shorten_path("/home/"), "/home/");
    }

    #[test]
    fn paths_within_the_root_are_relative() {
        assert_eq!(display_path_within("/repo/src/a.rs", "/repo"), "./src/a.rs");
        assert_eq!(display_path_within("/repo/src/a.rs", "/repo/"), "./src/a.rs");
        assert_eq!(display_path_within("/repo", "/repo"), "./");
        assert_eq!(display_path_within("C:\\repo\\a", "C:\\repo"), "./a");
    }

    #[test]
    fn sibling_prefixes_are_not_inside_the_root() {
        assert_eq!(display_path_within("/repo-other/x", "/repo"), "/repo-other/x");
        assert_eq!(display_path_within("/repository/x", "/repo"), "/repository/x");
    }

    #[test]
    fn outside_root_falls_back_to_home_shortening() {
        assert_eq!(display_path_within("/home/me/x", "/repo"), "~/x");
        assert_eq!(display_path_within("/repo2/x", ""), "/repo2/x");
    }
}
