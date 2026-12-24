//! Translated from pi-web lib/file-links.ts.
//!
//! Local Markdown file links: in-app click rule, shell-style Windows drive
//! paths, line suffixes/fragments, PDF page fragments, safe path resolution.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalFileClickEvent {
    pub default_prevented: bool,
    pub button: i32,
    pub meta_key: bool,
    pub ctrl_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
}

pub fn should_open_local_file_in_app(event: &LocalFileClickEvent) -> bool {
    !event.default_prevented && event.button == 0 && !event.shift_key && !event.alt_key
}

fn safe_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&value[index + 1..index + 3], 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn is_windows_style(file_path: &str) -> bool {
    let bytes = file_path.as_bytes();
    (bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/'))
        || file_path.starts_with("\\\\")
}

fn normalize_file_path_slashes(file_path: &str) -> String {
    if is_windows_style(file_path) { file_path.replace('\\', "/") } else { file_path.to_string() }
}

pub fn is_windows_path(file_path: Option<&str>) -> bool {
    file_path.map(is_windows_style).unwrap_or(false)
}

/// `/d/work` -> `D:/work`; `/mnt/d/...` and `/cygdrive/d/...` map the drive.
pub fn normalize_shell_drive_path(file_path: &str) -> String {
    if !file_path.starts_with('/') || file_path.starts_with("//") {
        return file_path.to_string();
    }
    let rest = file_path.strip_prefix("/mnt/")
        .or_else(|| file_path.strip_prefix("/cygdrive/"))
        .unwrap_or(&file_path[1..]);
    let mut parts = rest.splitn(2, '/');
    let Some(drive) = parts.next() else { return file_path.to_string() };
    if drive.len() != 1 || !drive.as_bytes()[0].is_ascii_alphabetic() {
        return file_path.to_string();
    }
    format!("{}:/{}", drive.to_uppercase(), parts.next().unwrap_or(""))
}

/// `/^[^\s/:?#]+\.[a-zA-Z0-9]+:\d+(?:[:-]\d+)?(?:[?#]|$)/`.
pub fn is_bare_file_line_href(href: &str) -> bool {
    let Some(colon) = href.find(':') else { return false };
    let name = &href[..colon];
    if name.is_empty() || name.chars().any(|c| matches!(c, ' ' | '/' | '?' | '#')) {
        return false;
    }
    let Some(dot) = name.rfind('.') else { return false };
    if dot == 0 || dot + 1 == name.len() || !name[dot + 1..].chars().all(|c| c.is_ascii_alphanumeric()) {
        return false;
    }
    let mut rest = &href[colon + 1..];
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 { return false; }
    rest = &rest[digits..];
    if let Some(after) = rest.strip_prefix(':').or_else(|| rest.strip_prefix('-')) {
        let more = after.chars().take_while(char::is_ascii_digit).count();
        if more == 0 { return false; }
        rest = &after[more..];
    }
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileLineRange { pub start: u32, pub end: u32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileLinkTarget { pub page: Option<u32>, pub lines: Option<FileLineRange> }

fn parse_positive(text: &str) -> Option<u32> {
    text.parse::<u32>().ok().filter(|value| *value >= 1)
}

fn parse_file_line_range(start_text: &str, end_text: Option<&str>) -> Option<FileLineRange> {
    let start = parse_positive(start_text)?;
    let end = end_text.and_then(parse_positive).unwrap_or(start);
    Some(FileLineRange { start, end: if end > start { end } else { start } })
}

/// `splitLineSuffix`: `:42`, `:42:7` (column) or `:10-20` at the end.
pub fn split_line_suffix(file_path: &str) -> (String, Option<FileLineRange>) {
    let bytes = file_path.as_bytes();
    let end = bytes.len();
    let mut num_start = end;
    while num_start > 0 && bytes[num_start - 1].is_ascii_digit() { num_start -= 1; }
    if num_start == end { return (file_path.to_string(), None); }
    let sep = num_start - 1;
    if num_start >= 1 && bytes[sep] == b':' {
        // :line:column
        let line_end = sep;
        let mut line_start = line_end;
        while line_start > 0 && bytes[line_start - 1].is_ascii_digit() { line_start -= 1; }
        if line_start < line_end && line_start > 0 && bytes[line_start - 1] == b':' {
            if let Some(range) = parse_file_line_range(&file_path[line_start..line_end], None) {
                return (file_path[..line_start - 1].to_string(), Some(range));
            }
        }
        // :line
        if let Some(range) = parse_file_line_range(&file_path[num_start..end], None) {
            return (file_path[..sep].to_string(), Some(range));
        }
    }
    if num_start >= 1 && bytes[sep] == b'-' {
        let start_end = sep;
        let mut start_at = start_end;
        while start_at > 0 && bytes[start_at - 1].is_ascii_digit() { start_at -= 1; }
        if start_at < start_end && start_at > 0 && bytes[start_at - 1] == b':' {
            if let Some(range) = parse_file_line_range(&file_path[start_at..start_end], Some(&file_path[num_start..end])) {
                return (file_path[..start_at - 1].to_string(), Some(range));
            }
        }
    }
    (file_path.to_string(), None)
}
fn href_fragment(href: &str) -> &str {
    match href.find('#') { Some(index) => href[index + 1..].trim(), None => "" }
}

fn parse_line_fragment(href: &str) -> Option<FileLineRange> {
    let fragment = href_fragment(href);
    let rest = fragment.strip_prefix('L').or_else(|| fragment.strip_prefix('l'))?;
    let mut parts = rest.splitn(2, '-');
    let start = parts.next()?;
    if !start.chars().all(|c| c.is_ascii_digit()) { return None; }
    match parts.next() {
        None => parse_file_line_range(start, None),
        Some(end) => {
            let end = end.strip_prefix('L').or_else(|| end.strip_prefix('l')).unwrap_or(end);
            if end.is_empty() || !end.chars().all(|c| c.is_ascii_digit()) { return None; }
            parse_file_line_range(start, Some(end))
        }
    }
}

/// `normalizeLocalPath`: collapse `.`/`..` while respecting roots and UNC.
pub fn normalize_local_path(file_path: &str) -> String {
    let normalized = normalize_file_path_slashes(file_path);
    let bytes = normalized.as_bytes();
    let is_windows_drive = bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/';
    let is_unc = normalized.starts_with("//");
    let leading_slash = normalized.starts_with('/') && !is_windows_drive && !is_unc;
    let root_parts = if is_windows_drive { 1 } else if is_unc { 1 } else { 0 };
    let mut parts: Vec<&str> = Vec::new();
    for part in normalized.split('/') {
        if part.is_empty() || part == "." { continue; }
        if part == ".." {
            if parts.len() > root_parts && parts.last() != Some(&"..") { parts.pop(); }
            else if !leading_slash && !is_windows_drive && !is_unc { parts.push(part); }
            continue;
        }
        parts.push(part);
    }
    let joined = parts.join("/");
    if is_windows_drive { if parts.len() == 1 { format!("{joined}/") } else { joined } }
    else if is_unc { format!("//{joined}") }
    else if leading_slash { format!("/{joined}") }
    else { joined }
}

fn is_path_inside(candidate: &str, root: &str) -> bool {
    let normalized_candidate = normalize_local_path(candidate).trim_end_matches('/').to_string();
    let normalized_root = normalize_local_path(root).trim_end_matches('/').to_string();
    let case_insensitive = normalized_candidate.as_bytes().get(1) == Some(&b':')
        || normalized_root.as_bytes().get(1) == Some(&b':');
    let (file_path, root_path) = if case_insensitive {
        (normalized_candidate.to_lowercase(), normalized_root.to_lowercase())
    } else { (normalized_candidate, normalized_root) };
    file_path == root_path || file_path.starts_with(&format!("{root_path}/"))
}

fn looks_like_relative_file_href(href: &str) -> bool {
    if href.starts_with('#') || href.starts_with('?') { return false; }
    if href.starts_with("./") || href.starts_with("../") { return true; }
    if href.contains('/') { return true; }
    let last = href.rsplit('/').next().unwrap_or(href);
    match last.rfind('.') { Some(dot) => dot > 0 && dot + 1 < last.len(), None => false }
}

fn file_url_to_path(href: &str) -> Option<String> {
    if !href.to_lowercase().starts_with("file:") { return None; }
    let after = &href[5..];
    let after = after.strip_prefix("//").unwrap_or(after);
    let (host, pathname) = if let Some(rest) = after.strip_prefix('/') {
        ("", format!("/{rest}"))
    } else {
        match after.find('/') {
            Some(index) => (&after[..index], after[index..].to_string()),
            None => (after, String::new()),
        }
    };
    let pathname = safe_decode(&pathname);
    if !host.is_empty() {
        return Some(format!("//{host}{}", if pathname.starts_with('/') { pathname } else { format!("/{pathname}") }));
    }
    let bytes = pathname.as_bytes();
    if bytes.len() >= 4 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' && bytes[3] == b'/' {
        return Some(pathname[1..].to_string());
    }
    Some(pathname)
}

/// `resolveLocalFileLink`: a local file's path and target.
pub fn resolve_local_file_link(
    href: Option<&str>,
    base_dir: Option<&str>,
    relative_root: Option<&str>,
) -> Option<(String, Option<FileLinkTarget>)> {
    let href = href?;
    let clean_href = href.split('#').next().unwrap_or("").split('?').next().unwrap_or("").trim();
    if clean_href.is_empty() { return None; }
    let decoded_href = safe_decode(clean_href);
    let is_backslash_unc = decoded_href.starts_with("\\\\");
    let normalized_href = normalize_file_path_slashes(&decoded_href);
    let lower_href = normalized_href.to_lowercase();

    if lower_href.starts_with("/api/") || lower_href.starts_with("/_next/") { return None; }
    if !is_backslash_unc && normalized_href.starts_with("//") { return None; }
    let has_scheme = normalized_href.find(':').map(|colon| {
        let scheme = &normalized_href[..colon];
        !scheme.is_empty() && scheme.as_bytes()[0].is_ascii_alphabetic()
            && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    }).unwrap_or(false);
    let drive_absolute = normalized_href.len() >= 3 && normalized_href.as_bytes()[0].is_ascii_alphabetic()
        && normalized_href.as_bytes()[1] == b':' && normalized_href.as_bytes()[2] == b'/';
    if has_scheme && !lower_href.starts_with("file:") && !drive_absolute && !is_bare_file_line_href(&normalized_href) {
        return None;
    }

    let mut candidate: Option<String> = None;
    let mut candidate_kind: Option<&'static str> = None;
    if lower_href.starts_with("file:") {
        candidate = file_url_to_path(clean_href);
        candidate_kind = candidate.as_ref().map(|_| "absolute");
    } else if drive_absolute {
        candidate = Some(normalized_href.clone());
        candidate_kind = Some("absolute");
    } else if normalized_href.starts_with('/') {
        candidate = Some(if is_windows_path(base_dir) { normalize_shell_drive_path(&normalized_href) } else { normalized_href.clone() });
        candidate_kind = Some("absolute");
    } else if base_dir.is_some() && looks_like_relative_file_href(&normalized_href) {
        let base = normalize_file_path_slashes(base_dir.unwrap()).trim_end_matches('/').to_string();
        candidate = Some(format!("{base}/{normalized_href}"));
        candidate_kind = Some("relative");
    }

    let candidate = candidate?;
    let (file_path, suffix_lines) = split_line_suffix(&normalize_local_path(&candidate));
    if candidate_kind == Some("relative") {
        if normalized_href.starts_with("../") && relative_root.is_some() {
            return None;
        }
        if let Some(root) = relative_root {
            if !is_path_inside(&file_path, root) { return None; }
        }
    }
    let lines = suffix_lines.or_else(|| parse_line_fragment(href));
    let page = parse_pdf_page_fragment(Some(href));
    let target = if page.is_some() || lines.is_some() { Some(FileLinkTarget { page, lines }) } else { None };
    Some((file_path, target))
}

pub fn resolve_local_file_href(
    href: Option<&str>,
    base_dir: Option<&str>,
    relative_root: Option<&str>,
) -> Option<String> {
    resolve_local_file_link(href, base_dir, relative_root).map(|(path, _)| path)
}

/// `PDF_PAGE_FRAGMENT = /^page=(\d+)$/i`.
pub fn parse_pdf_page_fragment(href: Option<&str>) -> Option<u32> {
    let fragment = href_fragment(href?);
    let rest = fragment.strip_prefix("page=").or_else(|| fragment.strip_prefix("PAGE="))?;
    if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_digit()) { return None; }
    parse_positive(rest)
}

/// `resolveLocalFilePath`: resolve a filesystem path without URL syntax.
pub fn resolve_local_file_path(file_path: Option<&str>, base_dir: Option<&str>) -> Option<String> {
    let file_path = file_path?;
    let windows_style = is_windows_path(Some(file_path)) || is_windows_path(base_dir);
    let normalize_slashes = |value: &str| if windows_style { value.replace('\\', "/") } else { value.to_string() };
    let normalized_path = normalize_slashes(file_path);
    let normalized_base = base_dir.map(|base| normalize_slashes(base).trim_end_matches('/').to_string());
    let drive_absolute = normalized_path.len() >= 3 && normalized_path.as_bytes()[0].is_ascii_alphabetic()
        && normalized_path.as_bytes()[1] == b':' && normalized_path.as_bytes()[2] == b'/';
    let unc_absolute = normalized_path.starts_with("//");
    let shell_drive_path = if windows_style && !(normalized_path.starts_with("/a/") && normalized_base.as_deref().map(|base| base.starts_with("C:")).unwrap_or(false)) {
        normalize_shell_drive_path(&normalized_path)
    } else {
        normalized_path.clone()
    };
    let candidate = if drive_absolute || unc_absolute || shell_drive_path != normalized_path {
        shell_drive_path
    } else if normalized_path.starts_with('/') {
        let windows_root = normalized_base.as_ref().and_then(|base| {
            let bytes = base.as_bytes();
            if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
                return Some(base[..2].to_string());
            }
            if base.starts_with("//") {
                let mut parts = base[2..].splitn(3, '/');
                let host = parts.next().unwrap_or("");
                let share = parts.next().unwrap_or("");
                if !host.is_empty() && !share.is_empty() { return Some(format!("//{host}/{share}")); }
            }
            None
        });
        match windows_root { Some(root) => format!("{root}{normalized_path}"), None => normalized_path.clone() }
    } else {
        let base = normalized_base?;
        format!("{base}/{normalized_path}")
    };
    Some(normalize_local_path(&candidate))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event() -> LocalFileClickEvent {
        LocalFileClickEvent { default_prevented: false, button: 0, meta_key: false, ctrl_key: false, shift_key: false, alt_key: false }
    }

    #[test]
    fn primary_unmodified_click_opens_in_app() {
        assert!(should_open_local_file_in_app(&event()));
        assert!(!should_open_local_file_in_app(&LocalFileClickEvent { default_prevented: true, ..event() }));
        assert!(!should_open_local_file_in_app(&LocalFileClickEvent { button: 1, ..event() }));
        assert!(!should_open_local_file_in_app(&LocalFileClickEvent { shift_key: true, ..event() }));
        assert!(!should_open_local_file_in_app(&LocalFileClickEvent { alt_key: true, ..event() }));
        assert!(should_open_local_file_in_app(&LocalFileClickEvent { meta_key: true, ctrl_key: true, ..event() }));
    }

    #[test]
    fn shell_drive_paths_are_uppercased() {
        assert_eq!(normalize_shell_drive_path("/d/work"), "D:/work");
        assert_eq!(normalize_shell_drive_path("/mnt/d/work"), "D:/work");
        assert_eq!(normalize_shell_drive_path("/cygdrive/c/x"), "C:/x");
        assert_eq!(normalize_shell_drive_path("/d"), "D:/");
        assert_eq!(normalize_shell_drive_path("/data/x"), "/data/x");
        assert_eq!(normalize_shell_drive_path("//host/x"), "//host/x");
    }

    #[test]
    fn bare_file_line_hrefs_are_recognised() {
        assert!(is_bare_file_line_href("app.ts:42"));
        assert!(is_bare_file_line_href("README.md:3:7"));
        assert!(is_bare_file_line_href("app.ts:10-20?x"));
        assert!(!is_bare_file_line_href("app:42"));
        assert!(!is_bare_file_line_href("dir/app.ts:42"));
        assert!(!is_bare_file_line_href("app.ts:"));
        assert!(!is_bare_file_line_href("a.b:x"));
    }

    #[test]
    fn line_suffixes_parse_ranges_and_columns() {
        assert_eq!(split_line_suffix("app.ts:42").0, "app.ts");
        assert_eq!(split_line_suffix("app.ts:42").1, Some(FileLineRange { start: 42, end: 42 }));
        assert_eq!(split_line_suffix("app.ts:42:7").1, Some(FileLineRange { start: 42, end: 42 }));
        assert_eq!(split_line_suffix("app.ts:10-20").1, Some(FileLineRange { start: 10, end: 20 }));
        assert_eq!(split_line_suffix("app.ts:20-10").1, Some(FileLineRange { start: 20, end: 20 }));
        assert_eq!(split_line_suffix("C:/a:12"), ("C:/a".to_string(), Some(FileLineRange { start: 12, end: 12 })));
        assert_eq!(split_line_suffix("plain.txt"), ("plain.txt".to_string(), None));
        assert_eq!(split_line_suffix("a:0"), ("a:0".to_string(), None));
    }

    #[test]
    fn line_fragments_parse() {
        assert_eq!(parse_line_fragment("x#L42"), Some(FileLineRange { start: 42, end: 42 }));
        assert_eq!(parse_line_fragment("x#L10-L20"), Some(FileLineRange { start: 10, end: 20 }));
        assert_eq!(parse_line_fragment("x#L10-20"), Some(FileLineRange { start: 10, end: 20 }));
        assert_eq!(parse_line_fragment("x#l42"), Some(FileLineRange { start: 42, end: 42 }));
        assert_eq!(parse_line_fragment("x#page=2"), None);
    }

    #[test]
    fn local_paths_collapse_dots() {
        assert_eq!(normalize_local_path("/a/./b/../c"), "/a/c");
        assert_eq!(normalize_local_path("a/../b"), "b");
        assert_eq!(normalize_local_path("../a"), "../a");
        assert_eq!(normalize_local_path("C:/a/../b"), "C:/b");
        assert_eq!(normalize_local_path("C:/"), "C:/");
        assert_eq!(normalize_local_path("//host/share/../x"), "//host/x");
        assert_eq!(normalize_local_path("/../../x"), "/x");
    }

    #[test]
    fn relative_resolution_joins_the_base_and_checks_the_root() {
        let (path, target) = resolve_local_file_link(Some("src/a.ts:3"), Some("/repo"), Some("/repo")).unwrap();
        assert_eq!(path, "/repo/src/a.ts");
        assert_eq!(target, Some(FileLinkTarget { page: None, lines: Some(FileLineRange { start: 3, end: 3 }) }));
        assert_eq!(resolve_local_file_link(Some("../outside/a.ts"), Some("/repo/sub"), Some("/repo")), None);
        assert_eq!(resolve_local_file_link(Some("plain"), Some("/repo"), Some("/repo")), None);
    }

    #[test]
    fn non_local_hrefs_are_refused() {
        assert_eq!(resolve_local_file_link(Some("https://x/y"), Some("/repo"), Some("/repo")), None);
        assert_eq!(resolve_local_file_link(Some("/api/files/x"), Some("/repo"), Some("/repo")), None);
        assert_eq!(resolve_local_file_link(Some("/_next/x.js"), None, None), None);
        assert_eq!(resolve_local_file_link(Some("//host/share"), None, None), None);
        assert_eq!(resolve_local_file_link(None, None, None), None);
        assert_eq!(resolve_local_file_link(Some("#anchor"), None, None), None);
    }

    #[test]
    fn absolute_hrefs_do_not_need_a_base() {
        assert_eq!(resolve_local_file_link(Some("C:/a/b.ts"), None, None).unwrap().0, "C:/a/b.ts");
        assert_eq!(resolve_local_file_link(Some("/repo/a.ts"), None, None).unwrap().0, "/repo/a.ts");
    }

    #[test]
    fn windows_base_turns_slash_drives_into_letter_drives() {
        assert_eq!(resolve_local_file_link(Some("/d/work/a.ts"), Some("C:/repo"), None).unwrap().0, "D:/work/a.ts");
        assert_eq!(resolve_local_file_link(Some("/d/a.ts"), Some("D:/repo"), None).unwrap().0, "D:/a.ts");
    }

    #[test]
    fn a_pdf_page_fragment_is_parsed() {
        assert_eq!(parse_pdf_page_fragment(Some("x.pdf#page=12")), Some(12));
        assert_eq!(parse_pdf_page_fragment(Some("x.pdf#page=0")), None);
        assert_eq!(parse_pdf_page_fragment(Some("x.pdf#page=x")), None);
        assert_eq!(parse_pdf_page_fragment(None), None);
    }

    #[test]
    fn file_urls_become_paths() {
        assert_eq!(file_url_to_path("file:///home/me/a.ts").as_deref(), Some("/home/me/a.ts"));
        assert_eq!(file_url_to_path("file:///C:/a/b.ts").as_deref(), Some("C:/a/b.ts"));
        assert_eq!(file_url_to_path("file://host/share/a").as_deref(), Some("//host/share/a"));
        assert_eq!(file_url_to_path("https://x"), None);
    }

    #[test]
    fn filesystem_paths_resolve_against_the_base() {
        assert_eq!(resolve_local_file_path(Some("a/b.ts"), Some("/repo")).as_deref(), Some("/repo/a/b.ts"));
        assert_eq!(resolve_local_file_path(Some("/a/b.ts"), Some("C:/repo")).as_deref(), Some("C:/a/b.ts"));
        assert_eq!(resolve_local_file_path(Some("C:\\a\\b.ts"), Some("C:/repo")).as_deref(), Some("C:/a/b.ts"));
        assert_eq!(resolve_local_file_path(Some("plain"), None), None);
        assert_eq!(resolve_local_file_path(Some("/d/x"), Some("C:/repo")).as_deref(), Some("D:/x"));
        assert_eq!(resolve_local_file_path(None, Some("/repo")), None);
    }
}
