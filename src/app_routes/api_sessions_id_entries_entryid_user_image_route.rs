//! Translated from pi-web
//! app/api/sessions/[id]
//! /entries/[entryId]
//! /user-image/route.ts
//! (route core).
//!
//! GET one user message's
//! image: the shared
//! history-image response,
//! for the "user" role.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str =
    "app/api/sessions/[id]/entries/[entryId]/user-image/route.ts";

/// The block role
/// `historyImageResponse(req,
/// await params, "user")`
/// reads.
pub const USER_IMAGE_ROLE: &str = "user";

/// The role the shared
/// helper is called with.
pub fn user_image_role() -> &'static str {
    USER_IMAGE_ROLE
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
    fn role() { assert_eq!(user_image_role(), "user"); }
}
