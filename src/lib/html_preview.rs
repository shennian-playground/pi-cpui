//! Translated from pi-web lib/html-preview.ts.
//!
//! The HTML preview's folder grants. A token grants reading one folder: the
//! deepest allowed root holding the HTML file, with dot entries below the root
//! excluded and the page's own folder exempt.
//!
//! TODO(untranslated): grantHtmlPreview's `crypto.randomBytes` token — random
//! token generation is host code; `grant_html_preview_with_token` takes one.
//! TODO(untranslated): declaredCharset — parse5 finds the `<meta>`; this scan
//! looks for it in the first 1,024 bytes without building a tree.
//! TODO(untranslated): htmlPreviewPage — the storage shim and the picker are
//! DOM JavaScript injected by `inject_sandboxed_html_polyfill`/`tagHtmlSourceLines`;
//! the latin1 transformation and BOM handling are translated.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::lib::path_security::{has_windows_stream_segment, is_path_within_root};

pub const GRANT_IDLE_MS: u64 = 30 * 60_000;
pub const MAX_GRANTS: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HtmlPreviewGrant {
    pub token: String,
    /// Canonical folder the token may read.
    pub root: String,
    /// Canonical folder of the HTML file the grant was made for.
    pub entry_dir: String,
    pub expires_at: u64,
}

fn grants() -> &'static Mutex<Vec<HtmlPreviewGrant>> {
    static GRANTS: OnceLock<Mutex<Vec<HtmlPreviewGrant>>> = OnceLock::new();
    GRANTS.get_or_init(|| Mutex::new(Vec::new()))
}

/// `touch(grant, now)`: the expiry moves, and the
/// grant moves to the map's end, so reuse keeps
/// it from being evicted first.
fn touch(grants: &mut Vec<HtmlPreviewGrant>, token: &str, now: u64) {
    let Some(index) = grants.iter().position(|grant| grant.token == token) else {
        return;
    };
    grants[index].expires_at = now + GRANT_IDLE_MS;
    let grant = grants.remove(index);
    grants.push(grant);
}

/// `grantHtmlPreview`: reuse a matching grant, else add one; the oldest is
/// evicted past MAX_GRANTS.
pub fn grant_html_preview_with_token(
    root: &str,
    entry_dir: &str,
    token: String,
    now: u64,
) -> String {
    let mut grants = grants().lock().expect("html preview grants poisoned");
    grants.retain(|grant| grant.expires_at > now);
    if let Some(grant) = grants.iter().find(|grant| grant.root == root && grant.entry_dir == entry_dir) {
        let token = grant.token.clone();
        touch(&mut grants, &token, now);
        return token;
    }
    while grants.len() >= MAX_GRANTS {
        grants.remove(0);
    }
    let grant = HtmlPreviewGrant {
        token: token.clone(),
        root: root.to_string(),
        entry_dir: entry_dir.to_string(),
        expires_at: now + GRANT_IDLE_MS,
    };
    grants.push(grant);
    token
}

pub fn lookup_html_preview(token: &str, now: u64) -> Option<HtmlPreviewGrant> {
    let mut grants = grants().lock().expect("html preview grants poisoned");
    let Some(index) = grants.iter().position(|grant| grant.token == token) else {
        return None;
    };
    if grants[index].expires_at <= now {
        grants.remove(index);
        return None;
    }
    let grant = grants[index].clone();
    touch(&mut grants, &grant.token, now);
    Some(grant)
}

/// `htmlPreviewRoot`: the deepest allowed root holding the file; a root holding
/// home gives way to the file's own folder, and to no grant when that holds
/// home too.
pub fn html_preview_root(real_file: &str, allowed_roots: &[String], home: Option<&str>) -> Option<String> {
    let mut best: Option<String> = None;
    for real_root in resolve_real_roots(allowed_roots) {
        if !is_path_within_root(real_file, &real_root) {
            continue;
        }
        if best.as_ref().map(|current| real_root.len() > current.len()).unwrap_or(true) {
            best = Some(real_root);
        }
    }
    let holds_home = |folder: &str| home.map(|home| is_path_within_root(home, folder)).unwrap_or(false);
    let best = best?;
    if !holds_home(&best) {
        return Some(best);
    }
    let own = std::path::Path::new(real_file)
        .parent()
        .map(|parent| parent.to_string_lossy().into_owned())
        .unwrap_or_default();
    if holds_home(&own) { None } else { Some(own) }
}

fn resolve_real_roots(allowed_roots: &[String]) -> Vec<String> {
    allowed_roots
        .iter()
        .filter_map(|root| std::fs::canonicalize(root).ok())
        .map(|root| root.to_string_lossy().into_owned())
        .collect()
}

fn relative_segments(root: &str, target: &str) -> Vec<String> {
    let root_path = std::path::Path::new(root);
    let target_path = std::path::Path::new(target);
    match target_path.strip_prefix(root_path) {
        Ok(rest) => rest
            .components()
            .map(|component| component.as_os_str().to_string_lossy().into_owned())
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn same_segment(a: &str, b: &str) -> bool {
    if cfg!(windows) { a.to_lowercase() == b.to_lowercase() } else { a == b }
}

/// `isHiddenBelowRoot`: dot segments outside the entry's own folder are hidden;
/// `.git` is always hidden.
pub fn is_hidden_below_root(segments: &[String], entry_segments: &[String]) -> bool {
    let mut shared = 0usize;
    while shared < segments.len() && shared < entry_segments.len() && same_segment(&segments[shared], &entry_segments[shared]) {
        shared += 1;
    }
    let in_entry_dir = shared == entry_segments.len();
    segments.iter().enumerate().any(|(index, segment)| {
        segment.to_lowercase() == ".git" || (segment.starts_with('.') && !(in_entry_dir && index < shared))
    })
}

/// `resolveHtmlPreviewFile`: the canonical file a request names, or null when
/// the grant does not cover it.
pub fn resolve_html_preview_file(grant: &HtmlPreviewGrant, segments: &[String]) -> Option<String> {
    if segments.is_empty() {
        return None;
    }
    for segment in segments {
        if segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.contains(['\\', '/', '\0'])
        {
            return None;
        }
    }
    let lexical = std::path::Path::new(&grant.root).join(segments.iter().collect::<std::path::PathBuf>());
    let lexical_text = lexical.to_string_lossy();
    if has_windows_stream_segment(&lexical_text, cfg!(windows)) {
        return None;
    }
    let entry_segments = relative_segments(&grant.root, &grant.entry_dir);
    if is_hidden_below_root(segments, &entry_segments) {
        return None;
    }
    let real = std::fs::canonicalize(&lexical).ok()?.to_string_lossy().into_owned();
    if !is_path_within_root(&real, &grant.root) {
        return None;
    }
    if is_hidden_below_root(&relative_segments(&grant.root, &real), &entry_segments) {
        return None;
    }
    Some(real)
}

/// `htmlPreviewUrl`: the preview URL of a file inside a grant's root.
pub fn html_preview_url(token: &str, root: &str, real_file: &str) -> String {
    let segments: Vec<String> = relative_segments(root, real_file).iter().map(|segment| encode_uri_component(segment)).collect();
    format!("{}{token}/{}", crate::lib::html_preview_sandbox::HTML_PREVIEW_PATH_PREFIX, segments.join("/"))
}

fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `headerCharset`: `x-user-defined` is windows-1252, UTF-16 labels become
/// UTF-8 (the tag was read as ASCII).
pub fn header_charset(label: &str) -> String {
    if label.to_lowercase() == "x-user-defined" {
        return "windows-1252".to_string();
    }
    let lower = label.to_lowercase();
    if lower.starts_with("utf-16") { "utf-8".to_string() } else { label.to_string() }
}

/// `declaredCharset` for a latin1 head: find a `<meta charset=…>` or a
/// `http-equiv="content-type"` with a charset in `content`.
pub fn declared_charset(head: &str) -> Option<String> {
    let lower = head.to_lowercase();
    let mut index = 0usize;
    while let Some(offset) = lower[index..].find("<meta") {
        let start = index + offset;
        let end = lower[start..].find('>').map(|end| start + end).unwrap_or(lower.len());
        let tag = &lower[start..end];
        // Parse attributes at top level of the tag.
        let mut attrs: Vec<(String, String)> = Vec::new();
        let mut cursor = 5usize; // after <meta
        let bytes = tag.as_bytes();
        while cursor < bytes.len() {
            while cursor < bytes.len() && (bytes[cursor].is_ascii_whitespace() || bytes[cursor] == b'/') { cursor += 1; }
            let name_start = cursor;
            while cursor < bytes.len() && bytes[cursor] != b'=' && !bytes[cursor].is_ascii_whitespace() { cursor += 1; }
            let name: String = tag[name_start..cursor].trim().to_string();
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
            if cursor >= bytes.len() || bytes[cursor] != b'=' { continue; }
            cursor += 1;
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
            let value = if cursor < bytes.len() && (bytes[cursor] == b'"' || bytes[cursor] == b'\'') {
                let quote = bytes[cursor] as char;
                cursor += 1;
                let val_start = cursor;
                while cursor < bytes.len() && bytes[cursor] as char != quote { cursor += 1; }
                let val = tag[val_start..cursor.min(tag.len())].to_string();
                if cursor < bytes.len() { cursor += 1; }
                val
            } else {
                let val_start = cursor;
                while cursor < bytes.len() && !bytes[cursor].is_ascii_whitespace() { cursor += 1; }
                tag[val_start..cursor].to_string()
            };
            if !name.is_empty() { attrs.push((name, value)); }
        }
        let get = |name: &str| attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone());
        let mut label = get("charset");
        if label.is_none() && get("http-equiv").map(|value| value.trim() == "content-type").unwrap_or(false) {
            if let Some(content) = get("content") {
                if let Some(at) = content.find("charset") {
                    let rest = content[at + 7..].trim_start();
                    if let Some(rest) = rest.strip_prefix('=') {
                        let rest = rest.trim_start();
                        let value = rest.trim_matches(['"', '\'']).split(|ch: char| ch.is_whitespace() || ch == ';').next().unwrap_or("");
                        label = Some(value.to_string());
                    }
                }
            }
        }
        if let Some(label) = label.filter(|label| {
            !label.is_empty() && label.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | ':' | '-'))
        }) {
            let original_label = head
                .to_lowercase()
                .find(&label)
                .and_then(|pos| head.get(pos..pos + label.len()))
                .unwrap_or(&label);
            return Some(header_charset(original_label));
        }
        index = end;
        if index >= lower.len() { break; }
    }
    None
}
fn is_valid_utf8(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok()
}

/// `htmlPreviewCharset`: a BOM wins (null); else the page's label, else UTF-8
/// when the bytes are valid, else none.
pub fn html_preview_charset(bytes: &[u8]) -> Option<String> {
    if bytes.starts_with(&[0xef, 0xbb, 0xbf]) || bytes.starts_with(&[0xfe, 0xff]) || bytes.starts_with(&[0xff, 0xfe]) {
        return None;
    }
    let head: String = bytes.iter().take(1024).map(|byte| *byte as char).collect();
    if let Some(declared) = declared_charset(&head) {
        return Some(declared);
    }
    if is_valid_utf8(bytes) { Some("utf-8".to_string()) } else { None }
}

fn latin1_to_string(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| *byte as char).collect()
}

fn string_to_latin1(text: &str) -> Vec<u8> {
    text.chars().map(|character| character as u32 as u8).collect()
}

/// `htmlPreviewPage`: the page's bytes with the shim and picker injected,
/// preserving any ASCII-compatible encoding; UTF-16 is returned untouched.
pub fn html_preview_page(bytes: &[u8], polyfill_script: &str, pick_script: &str) -> Vec<u8> {
    if bytes.starts_with(&[0xfe, 0xff]) || bytes.starts_with(&[0xff, 0xfe]) {
        return bytes.to_vec();
    }
    let bom = if bytes.starts_with(&[0xef, 0xbb, 0xbf]) { 3 } else { 0 };
    let html = latin1_to_string(&bytes[bom..]);
    let page = crate::lib::html_sandbox_polyfill::inject_sandboxed_html_polyfill(&html, polyfill_script, pick_script);
    if page == html {
        return bytes.to_vec();
    }
    let mut out = bytes[..bom].to_vec();
    out.extend(string_to_latin1(&page));
    out
}

/// A per-process grant map for tests/hosts that keep their own registry.
pub fn grants_snapshot(now: u64) -> HashMap<String, HtmlPreviewGrant> {
    grants()
        .lock()
        .expect("html preview grants poisoned")
        .iter()
        .filter(|grant| grant.expires_at > now)
        .map(|grant| (grant.token.clone(), grant.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("pi-cpui-html-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::canonicalize(&dir).unwrap()
    }

    fn grant(root: &str, entry_dir: &str) -> HtmlPreviewGrant {
        HtmlPreviewGrant { token: "t".into(), root: root.into(), entry_dir: entry_dir.into(), expires_at: 1_000 }
    }

    #[test]
    fn grants_are_reused_and_expire() {
        let token = grant_html_preview_with_token("/reuse-root-7", "/reuse-root-7", "tok1".into(), 0);
        assert_eq!(token, "tok1");
        let again = grant_html_preview_with_token("/reuse-root-7", "/reuse-root-7", "tok2".into(), 10);
        assert_eq!(again, "tok1");
        assert!(lookup_html_preview("tok1", 10).is_some());
        assert!(lookup_html_preview("tok1", GRANT_IDLE_MS + 11).is_none());
    }

    #[test]
    fn roots_choose_the_deepest_allowed_root() {
        let dir = temp_dir("roots");
        let nested = dir.join("project");
        std::fs::create_dir_all(nested.join("page")).unwrap();
        let page = nested.join("page").join("index.html");
        std::fs::write(&page, "<html></html>").unwrap();
        let allowed = vec![dir.to_string_lossy().into_owned(), std::fs::canonicalize(&nested).unwrap().to_string_lossy().into_owned()];
        let root = html_preview_root(page.to_str().unwrap(), &allowed, None).unwrap();
        assert_eq!(std::path::PathBuf::from(root), std::fs::canonicalize(&nested).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_root_holding_home_gives_way_to_the_pages_folder() {
        let home = temp_dir("home");
        let page_dir = home.join("report");
        std::fs::create_dir_all(&page_dir).unwrap();
        let page = page_dir.join("index.html");
        std::fs::write(&page, "x").unwrap();
        let allowed = vec![home.to_string_lossy().into_owned()];
        let root = html_preview_root(page.to_str().unwrap(), &allowed, Some(&home.to_string_lossy())).unwrap();
        assert_eq!(std::path::PathBuf::from(root), std::fs::canonicalize(&page_dir).unwrap());
        // A page directly in home has no grant.
        let direct = home.join("index.html");
        std::fs::write(&direct, "x").unwrap();
        assert_eq!(html_preview_root(direct.to_str().unwrap(), &allowed, Some(&home.to_string_lossy())), None);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn hidden_segments_exempt_the_entry_folder() {
        let entry = vec!["site".to_string()];
        assert!(!is_hidden_below_root(&["site".to_string(), "style.css".to_string()], &entry));
        assert!(is_hidden_below_root(&["site".to_string(), ".env".to_string()], &entry));
        assert!(is_hidden_below_root(&[".pi".to_string(), "x".to_string()], &entry));
        assert!(is_hidden_below_root(&["site".to_string(), ".git".to_string()], &entry));
        let entry = vec![".pi".to_string(), "out".to_string()];
        assert!(!is_hidden_below_root(&[".pi".to_string(), "out".to_string(), "style.css".to_string()], &entry));
    }

    #[test]
    fn file_resolution_rejects_escapes_and_dot_entries() {
        let dir = temp_dir("resolve");
        let page_dir = dir.join("site");
        std::fs::create_dir_all(&page_dir).unwrap();
        std::fs::write(page_dir.join("index.html"), "x").unwrap();
        std::fs::write(page_dir.join("style.css"), "x").unwrap();
        std::fs::write(dir.join("secret.txt"), "x").unwrap();
        let grant = grant(dir.to_str().unwrap(), page_dir.to_str().unwrap());
        assert!(resolve_html_preview_file(&grant, &["site".to_string(), "style.css".to_string()]).is_some());
        assert_eq!(resolve_html_preview_file(&grant, &["..".to_string(), "secret.txt".to_string()]), None);
        assert_eq!(resolve_html_preview_file(&grant, &[".env".to_string()]), None);
        assert_eq!(resolve_html_preview_file(&grant, &[]), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn url_and_charset_rules_match_source() {
        assert_eq!(html_preview_url("t", "/root", "/root/a b/c.html"), "/api/html-preview/t/a%20b/c.html");
        assert!(html_preview_charset(b"\xef\xbb\xbf{}").is_none());
        assert_eq!(html_preview_charset(b"<html></html>").as_deref(), Some("utf-8"));
        assert_eq!(html_preview_charset(&[0xff, 0xfe, 0x00]).as_deref(), None);
        assert_eq!(html_preview_charset(b"<meta charset=\"iso-8859-1\">").as_deref(), Some("iso-8859-1"));
        assert_eq!(html_preview_charset(b"<meta charset=\"x-user-defined\">").as_deref(), Some("windows-1252"));
        assert_eq!(header_charset("utf-16le"), "utf-8");
    }

    #[test]
    fn declared_charset_reads_meta_forms() {
        assert_eq!(declared_charset("<meta charset='gbk'>").as_deref(), Some("gbk"));
        assert_eq!(
            declared_charset("<meta http-equiv=\"content-type\" content=\"text/html; charset=Shift_JIS\">").as_deref(),
            Some("Shift_JIS")
        );
        assert_eq!(declared_charset("<meta name=x>"), None);
    }
}

#[cfg(test)]
mod html_preview_depth_tests {
    use super::*;

    #[test]
    fn a_reused_grant_answers_the_same_token() {
        // A grant for the same root and entry
        // directory is reused, whatever token
        // was offered for it.
        let first = grant_html_preview_with_token("/root", "/root", "tok-a".into(), 0);
        assert_eq!(first, "tok-a");
        let again = grant_html_preview_with_token("/root", "/root", "tok-b".into(), 10);
        assert_eq!(again, "tok-a");
        // A different entry directory gets its
        // own grant.
        let other = grant_html_preview_with_token("/root", "/other", "tok-c".into(), 20);
        assert_eq!(other, "tok-c");
        // A reused grant's expiry moves.
        assert!(lookup_html_preview("tok-a", 30).is_some());
    }

    #[test]
    fn the_cap_keeps_at_most_the_max_grants() {
        // Unique tokens and roots, so the
        // shared registry only grows to its
        // cap: the oldest unused grants go
        // first.
        for index in 0..MAX_GRANTS {
            grant_html_preview_with_token(
                &format!("/cap-root{index}"),
                &format!("/cap-root{index}"),
                format!("cap-tok{index}"),
                0,
            );
        }
        // One more evicts the oldest.
        grant_html_preview_with_token("/cap-new", "/cap-new", "cap-new".into(), 1);
        let snapshot = grants_snapshot(2);
        assert!(snapshot.len() <= MAX_GRANTS);
        assert!(!snapshot.contains_key("cap-tok0"));
        assert!(snapshot.contains_key("cap-new"));
    }

    #[test]
    fn the_lookup_renews_and_expires() {
        let _ = grant_html_preview_with_token("/renew", "/renew", "renew-tok".into(), 0);
        assert!(lookup_html_preview("renew-tok", GRANT_IDLE_MS - 1).is_some());
        // The expiry is `now + GRANT_IDLE_MS`.
        assert!(lookup_html_preview("renew-tok", 2 * GRANT_IDLE_MS - 1).is_none());
    }

    #[test]
    fn the_resolution_rejects_escapes_and_dot_entries() {
        let dir = std::env::temp_dir().join(format!(
            "pi-cpui-preview-resolve-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("site")).unwrap();
        std::fs::write(dir.join("site").join("index.html"), "x").unwrap();
        std::fs::write(dir.join("site").join("style.css"), "x").unwrap();
        std::fs::write(dir.join("secret.txt"), "x").unwrap();
        let grant = HtmlPreviewGrant {
            token: "t".into(),
            root: dir.to_string_lossy().into_owned(),
            entry_dir: dir.join("site").to_string_lossy().into_owned(),
            expires_at: 1_000,
        };
        assert!(resolve_html_preview_file(
            &grant,
            &["site".to_string(), "style.css".to_string()]
        )
        .is_some());
        assert_eq!(
            resolve_html_preview_file(&grant, &["..".to_string(), "secret.txt".to_string()]),
            None
        );
        assert_eq!(
            resolve_html_preview_file(&grant, &[".env".to_string()]),
            None
        );
        assert_eq!(resolve_html_preview_file(&grant, &[]), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_deepest_allowed_root_wins_over_home() {
        let home = std::env::temp_dir().join(format!(
            "pi-cpui-preview-home-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("report")).unwrap();
        let page = home.join("report").join("index.html");
        std::fs::write(&page, "x").unwrap();
        let allowed = vec![home.to_string_lossy().into_owned()];
        // A page in a folder under home gets that folder.
        assert_eq!(
            html_preview_root(page.to_str().unwrap(), &allowed, Some(&home.to_string_lossy())).as_deref(),
            Some(home.join("report").to_string_lossy().as_ref())
        );
        // A page in its own folder under home
        // gets that folder.
        let nested = home.join("report").join("page.html");
        std::fs::write(&nested, "x").unwrap();
        assert_eq!(
            html_preview_root(nested.to_str().unwrap(), &allowed, Some(&home.to_string_lossy())).as_deref(),
            Some(home.join("report").to_string_lossy().as_ref())
        );
        let _ = std::fs::remove_dir_all(&home);
    }
}
