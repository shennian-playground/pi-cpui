//! Translated from pi-web
//! app/api/sessions/[id]
//! /entries/[entryId]
//! /tool-result-image/route.ts
//! (route core).
//!
//! GET one tool-result
//! entry's image: the
//! shared history-image
//! response, for the
//! "toolResult" role.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str =
    "app/api/sessions/[id]/entries/[entryId]/tool-result-image/route.ts";

/// The block role
/// `historyImageResponse(req,
/// await params,
/// "toolResult")` reads.
pub const TOOL_RESULT_IMAGE_ROLE: &str = "toolResult";

/// The role the shared
/// helper is called with.
pub fn tool_result_image_role() -> &'static str {
    TOOL_RESULT_IMAGE_ROLE
}

// TODO(untranslated): historyImageResponse
// from lib/history-image-response.ts
// (another line's file), and
// the response itself.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn role() { assert_eq!(tool_result_image_role(), "toolResult"); }
}
