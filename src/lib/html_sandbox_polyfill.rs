//! Translated from pi-web lib/html-sandbox-polyfill.ts.
//!
//! The preview's storage shim, injected before the document's own scripts.
//!
//! TODO(untranslated): SANDBOX_STORAGE_POLYFILL_SCRIPT — the shim is DOM
//! JavaScript (a Proxy-based memory Storage). The injection positions and the
//! prologue/html/head scanning are translated; the caller supplies the script.

pub const SANDBOX_STORAGE_POLYFILL_MARKER: &str = "data-pi-web-polyfill=\"storage\"";

fn skip_whitespace(html: &str, from: usize) -> usize {
    let bytes = html.as_bytes();
    let mut index = from;
    while index < bytes.len() && (bytes[index] as char).is_whitespace() {
        index += 1;
    }
    index
}

fn skip_comment(html: &str, from: usize) -> Option<usize> {
    if !html[from..].starts_with("<!--") {
        return None;
    }
    html[from + 4..].find("-->").map(|offset| from + 4 + offset + 3)
}

/// `PROLOGUE`: BOM, whitespace, comments, doctype and processing instructions.
pub fn match_prologue_end(html: &str, from: usize) -> usize {
    let mut cursor = from;
    if cursor == 0 && html.starts_with('\u{feff}') {
        cursor = '\u{feff}'.len_utf8();
    }
    loop {
        let next = skip_whitespace(html, cursor);
        cursor = next;
        if let Some(end) = skip_comment(html, cursor) {
            cursor = end;
            continue;
        }
        let lower = html[cursor..].to_ascii_lowercase();
        if lower.starts_with("<!doctype") {
            if let Some(end) = html[cursor..].find('>') {
                cursor += end + 1;
                continue;
            }
            return cursor;
        }
        if html[cursor..].starts_with("<?") {
            if let Some(end) = html[cursor..].find('>') {
                cursor += end + 1;
                continue;
            }
            return cursor;
        }
        return cursor;
    }
}

fn find_tag_end(html: &str, tag_start: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut index = tag_start;
    let mut quote: Option<u8> = None;
    while index < bytes.len() {
        let byte = bytes[index];
        match quote {
            Some(expected) => {
                if byte == expected {
                    quote = None;
                }
            }
            None => {
                if byte == b'"' || byte == b'\'' {
                    quote = Some(byte);
                } else if byte == b'>' {
                    return Some(index + 1);
                }
            }
        }
        index += 1;
    }
    None
}

/// `HTML_TAG`: `<html` plus attributes, then whitespace/comments.
pub fn match_html_tag_end(html: &str, from: usize) -> usize {
    let lower = html[from..].to_ascii_lowercase();
    if !(lower.starts_with("<html ") || lower.starts_with("<html>") || lower.starts_with("<html/") || lower.starts_with("<html\t") || lower.starts_with("<html\n") || lower.starts_with("<html\r")) {
        return from;
    }
    let Some(tag_end) = find_tag_end(html, from) else {
        return from;
    };
    let mut cursor = tag_end;
    loop {
        let next = skip_whitespace(html, cursor);
        cursor = next;
        if let Some(end) = skip_comment(html, cursor) {
            cursor = end;
            continue;
        }
        return cursor;
    }
}

/// `HEAD_TAG`: `<head` plus attributes through `>`.
pub fn match_head_tag_end(html: &str, from: usize) -> usize {
    let lower = html[from..].to_ascii_lowercase();
    if !(lower.starts_with("<head ") || lower.starts_with("<head>") || lower.starts_with("<head/") || lower.starts_with("<head\t") || lower.starts_with("<head\n") || lower.starts_with("<head\r")) {
        return from;
    }
    find_tag_end(html, from).unwrap_or(from)
}

/// `injectSandboxedHtmlPolyfill`: insert `script` (and `after` right behind it)
/// in the prologue's head, or before the prologue when there is no explicit
/// head; the doctype stays ahead of it.
pub fn inject_sandboxed_html_polyfill(html: &str, script: &str, after: &str) -> String {
    if html.is_empty() || (!script.is_empty() && html.contains(script)) {
        return html.to_string();
    }
    let prologue = match_prologue_end(html, 0);
    let after_html = match_html_tag_end(html, prologue);
    let after_head = match_head_tag_end(html, after_html);
    let position = if after_head > after_html { after_head } else { prologue };
    let mut out = String::with_capacity(html.len() + script.len() + after.len());
    out.push_str(&html[..position]);
    out.push_str(script);
    out.push_str(after);
    out.push_str(&html[position..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_html_is_unchanged() {
        assert_eq!(inject_sandboxed_html_polyfill("", "<s>", ""), "");
    }

    #[test]
    fn inserts_inside_an_explicit_head() {
        assert_eq!(
            inject_sandboxed_html_polyfill("<html><head><title>x</title>", "<s>", "<a>"),
            "<html><head><s><a><title>x</title>"
        );
    }

    #[test]
    fn keeps_the_doctype_ahead_without_a_head() {
        assert_eq!(
            inject_sandboxed_html_polyfill("<!doctype html><p>x", "<s>", ""),
            "<!doctype html><s><p>x"
        );
    }

    #[test]
    fn an_existing_shim_is_not_added_again() {
        assert_eq!(inject_sandboxed_html_polyfill("<s><p>x", "<s>", ""), "<s><p>x");
    }

    #[test]
    fn skips_comments_and_processing_instructions_before_the_head() {
        let html = "\u{feff}<!-- c --><?xml x?><!DOCTYPE html>\n<html lang=x><!-- y --><head data-x=\"a>b\">";
        let injected = inject_sandboxed_html_polyfill(html, "<s>", "");
        assert_eq!(injected, format!("{html}<s>"));
    }

    #[test]
    fn a_doctype_lookalike_in_a_comment_does_not_confuse_the_prologue() {
        let html = "<!-- <!doctype html> --><!doctype html><html><head>";
        assert_eq!(inject_sandboxed_html_polyfill(html, "<s>", ""), format!("{html}<s>"));
    }

    #[test]
    fn no_head_and_no_doctype_inserts_at_the_prologue_end() {
        assert_eq!(inject_sandboxed_html_polyfill("  <body>x", "<s>", ""), "  <s><body>x");
    }
}
