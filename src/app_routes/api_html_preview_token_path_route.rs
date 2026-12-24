//! Translated from pi-web app/api/html-preview/[token]/[...path]/route.ts
//! (route core).
//!
//! A previewed page and the files it loads
//! (lib/html-preview.ts). The frame is an
//! opaque origin, so these requests arrive
//! cross-site with no cookie and `proxy.ts`
//! lets this path through on the token alone.
//!
//! Every answer is sandboxed by its own
//! policy, so even opened outside the
//! viewer's frame (a link, a new tab) a page
//! or SVG never runs in Pi Web's origin. No
//! frame-ancestors: a page that frames
//! another of its own pages has an opaque
//! ancestor, which no source list matches.
//! The token is the secret, so the page's
//! own requests need CORS (modules, fetch)
//! and the page sends no Referer, as one
//! opened from disk sends none.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/html-preview/[token]/[...path]/route.ts";

/// `PREVIEW_HEADERS` — every answer carries them.
pub const PREVIEW_HEADERS: [(&str, &str); 5] = [
    ("Content-Security-Policy", "sandbox"),
    ("Access-Control-Allow-Origin", "*"),
    ("Referrer-Policy", "no-referrer"),
    ("X-Content-Type-Options", "nosniff"),
    ("Cache-Control", "no-store, no-transform"),
];

/// The not-found body: `new Response("Not found", { status: 404,
/// headers: PREVIEW_HEADERS })`.
pub const PREVIEW_NOT_FOUND_BODY: &str = "Not found";
pub const PREVIEW_NOT_FOUND_STATUS: u16 = 404;

/// The html page branch's threshold: an HTML
/// file up to this size is wrapped with the
/// storage shim and the element picker.
/// TODO(untranslated): `HTML_PREVIEW_MAX_BYTES`
/// lives in lib/file-types.ts (another line's
/// file); confirm the value there.
pub const HTML_PREVIEW_MAX_BYTES_PLACEHOLDER: usize = 0;

/// The GET flow, in source order:
/// NotFound (bad token), NotFound
/// (unresolvable file), NotFound (stat
/// failure), NotFound (not a file),
/// HtmlPage (an HTML file within the
/// limit), Streamed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HtmlPreviewDecision {
    NotFound,
    HtmlPage,
    Streamed,
}

pub fn html_preview_decision(
    grant_found: bool,
    file_resolved: bool,
    stat_found: bool,
    is_file: bool,
    is_html: bool,
    within_limit: bool,
) -> HtmlPreviewDecision {
    if !grant_found || !file_resolved || !stat_found || !is_file {
        return HtmlPreviewDecision::NotFound;
    }
    if is_html && within_limit {
        return HtmlPreviewDecision::HtmlPage;
    }
    HtmlPreviewDecision::Streamed
}

/// `contentType === "text/html" && stat.size <= HTML_PREVIEW_MAX_BYTES`.
pub fn html_page_branch(content_type: &str, size: usize, max_bytes: usize) -> bool {
    content_type == "text/html" && size <= max_bytes
}

/// `streamFile(filePath, stat, contentType, range, false, PREVIEW_HEADERS)`.
/// TODO(untranslated): streamFile itself
/// (lib/file-stream-response.ts, another
/// line's file).
pub fn html_preview_stream<'a>(
    content_type: &str,
    range: Option<&'a str>,
) -> (String, Option<&'a str>) {
    (content_type.to_string(), range)
}

// TODO(untranslated): `lookupHtmlPreview`/
// `resolveHtmlPreviewFile`/`htmlPreviewPage`/
// `htmlPreviewCharset` (lib/html-preview.ts),
// `getWebAssetMime` (lib/file-types.ts),
// `fs.statSync`/`fs.readFileSync`, and the
// stream plumbing.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_in_source_order() {
        assert_eq!(html_preview_decision(false, true, true, true, true, true), HtmlPreviewDecision::NotFound);
        assert_eq!(html_preview_decision(true, false, true, true, true, true), HtmlPreviewDecision::NotFound);
        assert_eq!(html_preview_decision(true, true, false, true, true, true), HtmlPreviewDecision::NotFound);
        assert_eq!(html_preview_decision(true, true, true, false, true, true), HtmlPreviewDecision::NotFound);
        assert_eq!(html_preview_decision(true, true, true, true, true, true), HtmlPreviewDecision::HtmlPage);
        assert_eq!(html_preview_decision(true, true, true, true, true, false), HtmlPreviewDecision::Streamed);
        assert_eq!(html_preview_decision(true, true, true, true, false, true), HtmlPreviewDecision::Streamed);
    }
    #[test]
    fn branch_and_headers() {
        assert!(html_page_branch("text/html", 10, 100));
        assert!(!html_page_branch("text/html", 101, 100));
        assert!(!html_page_branch("image/svg+xml", 10, 100));
        assert_eq!(PREVIEW_HEADERS[0], ("Content-Security-Policy", "sandbox"));
        assert_eq!(PREVIEW_HEADERS[1], ("Access-Control-Allow-Origin", "*"));
        assert_eq!(PREVIEW_NOT_FOUND_BODY, "Not found");
        assert_eq!(PREVIEW_NOT_FOUND_STATUS, 404);
        assert_eq!(html_preview_stream("text/plain", Some("bytes=0-1")).0, "text/plain");
    }
}
