//! Translated from pi-web lib/login-destination.ts.
//!
//! Where the login page may send the browser after sign-in: a same-origin
//! location named by `next`, or `/`.

/// `safeLoginDestination(next, origin)`: resolve against the origin and require
/// it unchanged, so `/\evil.example` cannot become another host.
pub fn safe_login_destination(next: Option<&str>, origin: &str) -> String {
    let Some(next) = next.filter(|value| value.starts_with('/')) else {
        return "/".to_string();
    };
    match normalize_against_origin(next, origin) {
        Some(resolved) if resolved.origin == origin => resolved.href,
        _ => "/".to_string(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedUrl {
    pub origin: String,
    pub href: String,
}

/// A small URL resolver for the same-origin check: protocol-relative and
/// backslash/tab tricks collapse to `//host`, as the WHATWG parser does.
fn normalize_against_origin(next: &str, origin: &str) -> Option<ResolvedUrl> {
    let scheme_end = origin.find("://")?;
    let scheme = &origin[..scheme_end];
    let authority = &origin[scheme_end + 3..];
    let authority = authority.split('/').next().unwrap_or(authority);
    let mut target = next.replace('\t', "").replace('\n', "").replace('\r', "");
    // A slash or backslash followed by another is protocol-relative.
    let normalized = target.replace('\\', "/");
    if normalized.starts_with("//") {
        let rest = &normalized[2..];
        let host = rest.split('/').next().unwrap_or(rest);
        return Some(ResolvedUrl {
            origin: format!("{scheme}://{host}"),
            href: format!("{scheme}://{rest}"),
        });
    }
    if normalized.starts_with('/') {
        target = normalized;
    } else {
        // A relative destination resolves under the origin.
        target = format!("/{normalized}");
    }
    Some(ResolvedUrl {
        origin: format!("{scheme}://{authority}"),
        href: format!("{scheme}://{authority}{target}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_same_origin_paths_are_kept() {
        let origin = "https://pi.example";
        assert_eq!(safe_login_destination(Some("/chat?x=1"), origin), "https://pi.example/chat?x=1");
        assert_eq!(safe_login_destination(Some("/"), origin), "https://pi.example/");
        assert_eq!(safe_login_destination(None, origin), "/");
        assert_eq!(safe_login_destination(Some("relative"), origin), "/");
        assert_eq!(safe_login_destination(Some("https://evil.example/"), origin), "/");
        assert_eq!(safe_login_destination(Some("//evil.example/"), origin), "/");
        assert_eq!(safe_login_destination(Some("/\\evil.example/"), origin), "/");
        assert_eq!(safe_login_destination(Some("/\t/evil.example/"), origin), "/");
    }

    #[test]
    fn a_malformed_origin_falls_back_to_root() {
        assert_eq!(safe_login_destination(Some("/x"), "not an origin"), "/");
    }
}
