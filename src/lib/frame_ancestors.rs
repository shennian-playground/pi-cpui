//! Translated from pi-web lib/frame-ancestors.ts.
//!
//! Which pages may put Pi Web's own pages in a frame. Only Pi Web's own origin
//! may frame it unless PI_WEB_FRAME_ANCESTORS names more.

fn is_scheme(text: &str) -> bool {
    let bytes = text.as_bytes();
    !bytes.is_empty()
        && bytes[0].is_ascii_alphabetic()
        && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
}

fn is_host_char(character: u8) -> bool {
    character.is_ascii_alphanumeric() || character == b'-' || character == b'.'
}

/// One CSP source expression: `*`, a scheme (`https:`), or a host with an
/// optional scheme, wildcard subdomain and port.
pub fn is_source_expression(entry: &str) -> bool {
    if entry == "*" {
        return true;
    }
    if entry.chars().any(|character| character.is_whitespace() || matches!(character, ';' | ',')) {
        return false;
    }
    if let Some(scheme) = entry.strip_suffix(':') {
        return is_scheme(scheme);
    }
    let mut rest = entry;
    if let Some(index) = rest.find("://") {
        let scheme = &rest[..index];
        if !is_scheme(scheme) {
            return false;
        }
        rest = &rest[index + 3..];
    }
    if rest.ends_with('/') {
        rest = &rest[..rest.len() - 1];
    }
    let (host, port) = match rest.rfind(':') {
        Some(index) if !rest[index..].contains(']') => {
            let port = &rest[index + 1..];
            if !(port == "*" || (!port.is_empty() && port.len() <= 5 && port.bytes().all(|byte| byte.is_ascii_digit()))) {
                return false;
            }
            (&rest[..index], Some(port))
        }
        _ => (rest, None),
    };
    let _ = port;
    if host.is_empty() {
        return false;
    }
    let host_rest = host.strip_prefix("*.").unwrap_or(host);
    if host_rest == "*" {
        return true;
    }
    if host_rest.len() >= 2 && host_rest.as_bytes()[0] == b'[' && host_rest.ends_with(']') {
        let inner = &host_rest[1..host_rest.len() - 1];
        return !inner.is_empty() && inner.bytes().all(|byte| byte.is_ascii_hexdigit() || matches!(byte, b':' | b'.'));
    }
    host_rest.split('.').all(|part| {
        !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            && !part.starts_with('-')
            && !part.ends_with('-')
    }) && !host_rest.contains(char::is_whitespace)
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct FrameAncestorSources {
    pub valid: Vec<String>,
    pub invalid: Vec<String>,
}

/// `frameAncestorSources`: trimmed comma entries that pass the expression test.
pub fn frame_ancestor_sources(value: Option<&str>) -> FrameAncestorSources {
    let mut sources = FrameAncestorSources::default();
    for entry in value.unwrap_or("").split(',') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        if is_source_expression(entry) {
            sources.valid.push(entry.to_string());
        } else {
            sources.invalid.push(entry.to_string());
        }
    }
    sources
}

/// `frameAncestorsDirective`: `frame-ancestors 'self' <sources…>`.
pub fn frame_ancestors_directive(value: Option<&str>) -> String {
    let sources = frame_ancestor_sources(value);
    let mut parts = vec!["frame-ancestors".to_string(), "'self'".to_string()];
    parts.extend(sources.valid);
    parts.join(" ")
}

/// `pageFramingHeaders`: the CSP header, plus SAMEORIGIN only when no other
/// origin is allowed through.
pub fn page_framing_headers(value: Option<&str>) -> Vec<(&'static str, String)> {
    let sources = frame_ancestor_sources(value);
    let mut headers = vec![("Content-Security-Policy", frame_ancestors_directive(value))];
    if sources.valid.is_empty() {
        headers.push(("X-Frame-Options", "SAMEORIGIN".to_string()));
    }
    headers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_expressions_match_the_csp_shape() {
        for entry in ["*", "https:", "http:", "https://portal.example", "http://localhost:*", "*.example.com", "example.com:8080/", "[::1]:3000", "*.*"] {
            assert!(is_source_expression(entry), "{entry}");
        }
        for entry in ["", "https://", "https://a b", "https://x;y", "ftp://x,y", "example.com:abc", "example.com:123456", "-bad.com", "a..b"] {
            assert!(!is_source_expression(entry), "{entry}");
        }
    }

    #[test]
    fn sources_split_and_report_invalid_entries() {
        let sources = frame_ancestor_sources(Some(" https://a.example , bad entry ,, http://b.example "));
        assert_eq!(sources.valid, vec!["https://a.example", "http://b.example"]);
        assert_eq!(sources.invalid, vec!["bad entry"]);
        assert!(frame_ancestor_sources(None).valid.is_empty());
    }

    #[test]
    fn directive_starts_with_self() {
        assert_eq!(frame_ancestors_directive(None), "frame-ancestors 'self'");
        assert_eq!(
            frame_ancestors_directive(Some("https://a.example, https://b.example")),
            "frame-ancestors 'self' https://a.example https://b.example"
        );
        assert_eq!(frame_ancestors_directive(Some("bad entry")), "frame-ancestors 'self'");
    }

    #[test]
    fn x_frame_options_only_without_other_origins() {
        let headers = page_framing_headers(None);
        assert_eq!(headers.len(), 2);
        assert_eq!(headers[1], ("X-Frame-Options", "SAMEORIGIN".to_string()));
        let headers = page_framing_headers(Some("https://portal.example"));
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].0, "Content-Security-Policy");
        // Invalid-only entries do not count as another origin.
        assert_eq!(page_framing_headers(Some("bad entry")).len(), 2);
    }
}
