//! Translated from pi-web lib/markdown.ts (link/transform core).
//!
//! URL filters, external-link detection and fragment-jump decisions. The math
//! normaliser and KaTeX loading are markdown/parser host work:
//!
//! TODO(untranslated): normalizeDisplayMath — the `$$`/fence/raw-HTML pass
//! over a whole Markdown document. Only the fence and inline-code rules belong
//! here; the full normaliser needs the markdown line scanner.
//! TODO(untranslated): loadKatex — dynamic `import()` of the KaTeX chunk.
//! TODO(untranslated): jumpToMarkdownFragment — `closest`, `querySelector` and
//! `scrollIntoView` are DOM APIs; `markdown_fragment_jump` is the decision.

pub const MATH_CLASSES: [&str; 3] = ["language-math", "math-display", "math-inline"];
pub const BARE_FILE_LINE_PROTECTED: &str = "file:bare-file-line:";

/// Desktop-app link schemes that may open a note, file or meeting.
pub const APP_LINK_SCHEMES: [&str; 14] = [
    "obsidian", "logseq", "notion",
    "vscode", "vscode-insiders", "cursor", "zed", "jetbrains",
    "zoommtg", "zoomus", "msteams", "slack", "file", "mailto",
];

fn scheme_of(value: &str) -> Option<&str> {
    let colon = value.find(':')?;
    let scheme = &value[..colon];
    if scheme.is_empty()
        || !scheme.as_bytes()[0].is_ascii_alphabetic()
        || !scheme.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.'))
    {
        return None;
    }
    Some(scheme)
}

fn is_app_link(value: &str) -> bool {
    scheme_of(value)
        .map(|scheme| APP_LINK_SCHEMES.iter().any(|allowed| scheme.eq_ignore_ascii_case(allowed) && *allowed != "file" && *allowed != "mailto"))
        .unwrap_or(false)
}

fn default_url_transform(value: &str) -> Option<String> {
    let Some(scheme) = scheme_of(value) else {
        return Some(value.to_string());
    };
    let lower = scheme.to_lowercase();
    if matches!(lower.as_str(), "http" | "https" | "mailto" | "tel" | "irc" | "ircs" | "xmpp") {
        Some(value.to_string())
    } else {
        None
    }
}

/// `markdownAppUrlTransform`: app schemes pass; an image `file:` source passes;
/// otherwise react-markdown's own filter, with a refused URL left absent.
pub fn markdown_app_url_transform(value: &str, key: Option<&str>) -> Option<String> {
    if is_app_link(value) {
        return Some(value.to_string());
    }
    if key == Some("src") && value.to_lowercase().starts_with("file:") {
        return Some(value.to_string());
    }
    if !value.is_empty() && matches!(default_url_transform(value), None) {
        None
    } else {
        default_url_transform(value)
    }
}

/// `BARE_FILE_LINE_HREF = /^[^\s/:?#]+\.[a-zA-Z0-9]+:\d+(?:[:-]\d+)?(?:[?#]|$)/`.
pub fn is_bare_file_line_href(value: &str) -> bool {
    let Some(colon) = value.find(':') else { return false };
    let name = &value[..colon];
    if name.is_empty() || name.chars().any(|character| matches!(character, ' ' | '/' | '?' | '#')) {
        return false;
    }
    let Some(dot) = name.rfind('.') else { return false };
    if dot == 0 || dot + 1 == name.len() || !name[dot + 1..].chars().all(|character| character.is_ascii_alphanumeric()) {
        return false;
    }
    let mut rest = &value[colon + 1..];
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return false;
    }
    rest = &rest[digits..];
    if let Some(after) = rest.strip_prefix(':').or_else(|| rest.strip_prefix('-')) {
        let more = after.chars().take_while(char::is_ascii_digit).count();
        if more == 0 {
            return false;
        }
        rest = &after[more..];
    }
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

/// `markdownUrlTransform`: `file:` and bare file-line links pass first.
pub fn markdown_url_transform(value: &str, key: Option<&str>) -> Option<String> {
    if value.to_lowercase().starts_with("file:") || is_bare_file_line_href(value) {
        Some(value.to_string())
    } else {
        markdown_app_url_transform(value, key)
    }
}

/// `isExternalMarkdownHref`: a scheme or a protocol-relative href.
pub fn is_external_markdown_href(href: Option<&str>) -> bool {
    let Some(href) = href else { return false };
    if href.starts_with("//") {
        return true;
    }
    scheme_of(href).is_some()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownFragmentClick {
    pub default_prevented: bool,
    pub button: i32,
    pub meta_key: bool,
    pub ctrl_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub href: Option<String>,
}

/// `jumpToMarkdownFragment`'s decision: the fragment id to scroll to, if the
/// click is an unmodified primary click on a non-empty `#` link.
pub fn markdown_fragment_jump(event: &MarkdownFragmentClick) -> Option<String> {
    if event.default_prevented
        || event.button != 0
        || event.meta_key
        || event.ctrl_key
        || event.shift_key
        || event.alt_key
    {
        return None;
    }
    let href = event.href.as_deref()?;
    let fragment = href.strip_prefix('#')?;
    if fragment.is_empty() {
        return None;
    }
    Some(percent_decode_lenient(fragment))
}

fn percent_decode_lenient(value: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_links_pass_but_dangerous_schemes_do_not() {
        assert_eq!(markdown_app_url_transform("obsidian://open", None).as_deref(), Some("obsidian://open"));
        assert_eq!(markdown_app_url_transform("vscode://file/x", None).as_deref(), Some("vscode://file/x"));
        assert_eq!(markdown_app_url_transform("https://x", None).as_deref(), Some("https://x"));
        assert_eq!(markdown_app_url_transform("javascript:alert(1)", None), None);
        assert_eq!(markdown_app_url_transform("data:text/html,x", None), None);
        assert_eq!(markdown_app_url_transform("/relative", None).as_deref(), Some("/relative"));
        assert_eq!(markdown_app_url_transform("file:///C:/x", Some("src")).as_deref(), Some("file:///C:/x"));
        assert_eq!(markdown_app_url_transform("file:///C:/x", Some("href")), None);
    }

    #[test]
    fn file_and_bare_line_links_pass_the_markdown_filter() {
        assert_eq!(markdown_url_transform("file:///x", None).as_deref(), Some("file:///x"));
        assert_eq!(markdown_url_transform("app.ts:42", None).as_deref(), Some("app.ts:42"));
        assert_eq!(markdown_url_transform("javascript:x", None), None);
        assert!(is_bare_file_line_href("README.md:3:7"));
        assert!(!is_bare_file_line_href("dir/app.ts:42"));
    }

    #[test]
    fn external_hrefs_have_a_scheme_or_are_protocol_relative() {
        assert!(is_external_markdown_href(Some("https://x")));
        assert!(is_external_markdown_href(Some("mailto:a@b")));
        assert!(is_external_markdown_href(Some("//host/x")));
        assert!(!is_external_markdown_href(Some("/local")));
        assert!(!is_external_markdown_href(Some("#frag")));
        assert!(!is_external_markdown_href(None));
    }

    fn click(href: &str) -> MarkdownFragmentClick {
        MarkdownFragmentClick {
            default_prevented: false,
            button: 0,
            meta_key: false,
            ctrl_key: false,
            shift_key: false,
            alt_key: false,
            href: Some(href.into()),
        }
    }

    #[test]
    fn fragment_jumps_require_an_unmodified_primary_click() {
        assert_eq!(markdown_fragment_jump(&click("#fn-1")).as_deref(), Some("fn-1"));
        assert_eq!(markdown_fragment_jump(&click("#a%20b")).as_deref(), Some("a b"));
        assert_eq!(markdown_fragment_jump(&click("#")), None);
        assert_eq!(markdown_fragment_jump(&click("/x")), None);
        assert_eq!(markdown_fragment_jump(&MarkdownFragmentClick { button: 1, ..click("#x") }), None);
        assert_eq!(markdown_fragment_jump(&MarkdownFragmentClick { ctrl_key: true, ..click("#x") }), None);
        assert_eq!(markdown_fragment_jump(&MarkdownFragmentClick { default_prevented: true, ..click("#x") }), None);
    }

    #[test]
    fn math_classes_match_source() {
        assert_eq!(MATH_CLASSES, ["language-math", "math-display", "math-inline"]);
    }
}
