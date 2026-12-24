//! Translated from pi-web app/api/agent/[id]/bash-output/route.ts (route core).
//!
//! GET /api/agent/[id]/bash-output?path=<absPath>
//! Reads a bash output temp file referenced by this session. Inline
//! display is size-limited; download responses stream the file without
//! buffering it.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/agent/[id]/bash-output/route.ts";

use crate::lib::bash_output::MAX_INLINE_BASH_OUTPUT_BYTES;

/// Query-parameter names the route reads.
pub const BASH_OUTPUT_QUERY_PARAMS: [&str; 2] = ["path", "download"];

/// `download === "1"`.
pub fn bash_output_download(download_param: Option<&str>) -> bool {
    download_param == Some("1")
}

/// The HTTP decision for a request, from the source's control flow:
/// invalid url → 400 "invalid url"; missing path → 400 "path required";
/// unresolvable path → 400 "invalid path"; unreferenced path → 403
/// "forbidden"; a too-large inline read → 413
/// "Full output is too large to display (limit N bytes)"; a missing
/// file → 404 "full output unavailable"; otherwise a 200 inline body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BashOutputDecision {
    InvalidUrl,
    PathRequired,
    InvalidPath,
    Forbidden,
    TooLarge,
    Unavailable,
    Inline,
    Download,
}

pub fn bash_output_decision(
    url_valid: bool,
    path_present: bool,
    path_resolved: bool,
    path_referenced: bool,
    download: bool,
    too_large: bool,
) -> BashOutputDecision {
    if !url_valid {
        return BashOutputDecision::InvalidUrl;
    }
    if !path_present {
        return BashOutputDecision::PathRequired;
    }
    if !path_resolved {
        return BashOutputDecision::InvalidPath;
    }
    if !path_referenced {
        return BashOutputDecision::Forbidden;
    }
    if download {
        return BashOutputDecision::Download;
    }
    if too_large {
        return BashOutputDecision::TooLarge;
    }
    BashOutputDecision::Inline
}

/// The 413 error text: `Full output is too large to display (limit ${MAX_INLINE_BASH_OUTPUT_BYTES} bytes)`.
pub fn bash_output_too_large_message() -> String {
    format!("Full output is too large to display (limit {} bytes)", MAX_INLINE_BASH_OUTPUT_BYTES)
}

/// The download response headers: Content-Type, Content-Disposition,
/// Cache-Control.
pub fn bash_output_download_headers() -> [(&'static str, &'static str); 3] {
    [
        ("Content-Type", "text/plain; charset=utf-8"),
        ("Content-Disposition", "attachment; filename=\"bash-output.log\""),
        ("Cache-Control", "no-store"),
    ]
}

/// The inline error body for a too-large file:
/// `{ error, data: { size, maxBytes } }`.
pub fn bash_output_too_large_body(size: usize) -> (String, BashOutputLimit) {
    (
        bash_output_too_large_message(),
        BashOutputLimit { size, max_bytes: MAX_INLINE_BASH_OUTPUT_BYTES as usize },
    )
}

/// `data: { size, maxBytes }` of the 413 answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BashOutputLimit {
    pub size: usize,
    pub max_bytes: usize,
}

// TODO(untranslated): `resolveBashOutputPath`/`isBashOutputPathReferencedBySession`
// need Node's fs/lstat and the session-file registry; the download branch's
// `Readable.toWeb(handle.createReadStream())` stream and `openRegularFileNoFollow`
// are Node-only.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_matches_source_order() {
        assert_eq!(bash_output_decision(false, true, true, true, false, false), BashOutputDecision::InvalidUrl);
        assert_eq!(bash_output_decision(true, false, true, true, false, false), BashOutputDecision::PathRequired);
        assert_eq!(bash_output_decision(true, true, false, true, false, false), BashOutputDecision::InvalidPath);
        assert_eq!(bash_output_decision(true, true, true, false, false, false), BashOutputDecision::Forbidden);
        assert_eq!(bash_output_decision(true, true, true, true, true, false), BashOutputDecision::Download);
        assert_eq!(bash_output_decision(true, true, true, true, false, true), BashOutputDecision::TooLarge);
        assert_eq!(bash_output_decision(true, true, true, true, false, false), BashOutputDecision::Inline);
    }
    #[test]
    fn download_flag_only_on_1() {
        assert!(bash_output_download(Some("1")));
        assert!(!bash_output_download(Some("true")));
        assert!(!bash_output_download(None));
    }
    #[test]
    fn too_large_message_uses_limit() {
        assert_eq!(
            bash_output_too_large_message(),
            format!("Full output is too large to display (limit {} bytes)", MAX_INLINE_BASH_OUTPUT_BYTES)
        );
        assert_eq!(bash_output_download_headers()[2], ("Cache-Control", "no-store"));
        let (error, limit) = bash_output_too_large_body(12);
        assert_eq!(limit, BashOutputLimit { size: 12, max_bytes: MAX_INLINE_BASH_OUTPUT_BYTES as usize });
        assert!(error.contains("too large"));
    }
}
