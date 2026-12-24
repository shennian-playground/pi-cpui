//! Translated from pi-web lib/html-preview-pick-client.ts.
//!
//! The viewer's side of picking an element in the HTML preview: message names,
//! line parsing, and turning the frame's page path into the mention path.

use crate::lib::file_paths::{get_relative_file_path, normalize_file_path_slashes};
use crate::lib::html_preview_sandbox::HTML_PREVIEW_PATH_PREFIX;

pub const PICK_HELLO: &str = "pi-web/pick-hello";
pub const PICK_READY: &str = "pi-web/pick-ready";
pub const PICK_SET: &str = "pi-web/pick";
pub const PICK_DONE: &str = "pi-web/picked";
pub const PICK_CANCEL: &str = "pi-web/pick-cancel";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickedLines {
    pub start_line: u32,
    pub end_line: u32,
}

/// `parsePickedLines`: `start` or `start-end`, 1-based, end not before start.
pub fn parse_picked_lines(value: Option<&str>) -> Option<PickedLines> {
    let value = value?;
    let mut parts = value.split('-');
    let start_text = parts.next()?;
    if start_text.is_empty() || start_text.len() > 9 || !start_text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let start_line: u32 = start_text.parse().ok()?;
    let end_line = match parts.next() {
        None => start_line,
        Some(end_text) => {
            if end_text.is_empty() || end_text.len() > 9 || !end_text.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            end_text.parse().ok()?
        }
    };
    if parts.next().is_some() || start_line < 1 || end_line < start_line {
        return None;
    }
    Some(PickedLines { start_line, end_line })
}

fn percent_decode(segment: &str) -> Option<String> {
    let bytes = segment.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }
            let byte = u8::from_str_radix(&segment[index + 1..index + 3], 16).ok()?;
            out.push(byte);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn url_segments(pathname: &str) -> Option<Vec<String>> {
    pathname.split('/').map(percent_decode).collect()
}

/// `pickedPagePath`: the file the picked page belongs to, under the opened
/// file's token; null for a page outside it or an unsafe segment/name.
pub fn picked_page_path(entry_file: &str, entry_url: &str, page_pathname: Option<&str>) -> Option<String> {
    let page_pathname = page_pathname?;
    if !entry_url.starts_with(HTML_PREVIEW_PATH_PREFIX) {
        return None;
    }
    let token_end = entry_url[HTML_PREVIEW_PATH_PREFIX.len()..].find('/')? + HTML_PREVIEW_PATH_PREFIX.len();
    let prefix = &entry_url[..=token_end];
    if !page_pathname.starts_with(prefix) {
        return None;
    }
    let entry = url_segments(&entry_url[prefix.len()..])?;
    let page = url_segments(&page_pathname[prefix.len()..])?;
    if page.iter().any(|segment| {
        segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.chars().any(|character| character == '\0' || character == '"' || (character as u32) < 0x20 || character == '\u{7f}')
    }) {
        return None;
    }
    let last = page.last()?;
    let lower = last.to_lowercase();
    if !(lower.ends_with(".html") || lower.ends_with(".htm")) {
        return None;
    }
    let entry_dir = &entry[..entry.len() - 1];
    let mut shared = 0usize;
    while shared < entry_dir.len() && shared < page.len() - 1 && entry_dir[shared] == page[shared] {
        shared += 1;
    }
    let mut file_dir: Vec<String> = normalize_file_path_slashes(entry_file)
        .split('/')
        .map(str::to_string)
        .collect();
    file_dir.pop();
    let ups = entry_dir.len() - shared;
    if ups > file_dir.len().saturating_sub(1) {
        return None;
    }
    let mut parts: Vec<String> = file_dir[..file_dir.len() - ups].to_vec();
    parts.extend(page[shared..].iter().cloned());
    Some(parts.join("/"))
}

/// `pickedMentionPath`: the picked page's path as the mention names it.
pub fn picked_mention_path(
    entry_file: &str,
    entry_url: &str,
    page_pathname: Option<&str>,
    cwd: Option<&str>,
) -> Option<String> {
    picked_page_path(entry_file, entry_url, page_pathname).map(|page| get_relative_file_path(&page, cwd))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_names_match_source() {
        assert_eq!(PICK_HELLO, "pi-web/pick-hello");
        assert_eq!(PICK_READY, "pi-web/pick-ready");
        assert_eq!(PICK_SET, "pi-web/pick");
        assert_eq!(PICK_DONE, "pi-web/picked");
        assert_eq!(PICK_CANCEL, "pi-web/pick-cancel");
    }

    #[test]
    fn picked_lines_parse_ranges() {
        assert_eq!(parse_picked_lines(Some("12")), Some(PickedLines { start_line: 12, end_line: 12 }));
        assert_eq!(parse_picked_lines(Some("12-18")), Some(PickedLines { start_line: 12, end_line: 18 }));
        assert_eq!(parse_picked_lines(Some("0")), None);
        assert_eq!(parse_picked_lines(Some("5-4")), None);
        assert_eq!(parse_picked_lines(Some("1-2-3")), None);
        assert_eq!(parse_picked_lines(Some("x")), None);
        assert_eq!(parse_picked_lines(Some("1234567890")), None);
        assert_eq!(parse_picked_lines(None), None);
    }

    #[test]
    fn page_paths_resolve_relative_to_the_opened_file() {
        let entry_url = "/api/html-preview/tok/site/index.html";
        assert_eq!(
            picked_page_path("/repo/site/index.html", entry_url, Some("/api/html-preview/tok/site/other.html")).as_deref(),
            Some("/repo/site/other.html")
        );
        assert_eq!(
            picked_page_path("/repo/site/index.html", entry_url, Some("/api/html-preview/tok/site/sub/a.htm")).as_deref(),
            Some("/repo/site/sub/a.htm")
        );
        // A link that goes up from the entry's folder.
        assert_eq!(
            picked_page_path("/repo/site/index.html", entry_url, Some("/api/html-preview/tok/up.html")).as_deref(),
            Some("/repo/up.html")
        );
    }

    #[test]
    fn unsafe_or_foreign_pages_are_refused() {
        let entry_url = "/api/html-preview/tok/site/index.html";
        assert_eq!(picked_page_path("/repo/site/index.html", entry_url, Some("/api/html-preview/other/site/x.html")), None);
        assert_eq!(picked_page_path("/repo/site/index.html", entry_url, Some("/api/html-preview/tok/site/x.txt")), None);
        assert_eq!(picked_page_path("/repo/site/index.html", entry_url, Some("/api/html-preview/tok/site/.env")), None);
        assert_eq!(
            picked_page_path("/repo/site/index.html", entry_url, Some("/api/html-preview/tok/site/%2e%2e/secret.html")),
            None
        );
        assert_eq!(picked_page_path("/repo/site/index.html", entry_url, Some("/api/html-preview/tok/site/a%22b.html")), None);
        assert_eq!(picked_page_path("/repo/site/index.html", entry_url, None), None);
        assert_eq!(picked_page_path("/repo/site/index.html", "https://x/y", Some("https://x/y")), None);
    }

    #[test]
    fn mention_path_is_relative_to_the_cwd() {
        let entry_url = "/api/html-preview/tok/site/index.html";
        assert_eq!(
            picked_mention_path("/repo/site/index.html", entry_url, Some("/api/html-preview/tok/site/other.html"), Some("/repo")).as_deref(),
            Some("site/other.html")
        );
        assert_eq!(
            picked_mention_path("/repo/site/index.html", entry_url, Some("/api/html-preview/tok/site/other.html"), None).as_deref(),
            Some("/repo/site/other.html")
        );
    }
}
