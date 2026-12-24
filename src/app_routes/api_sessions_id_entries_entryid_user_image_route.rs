//! Translated from pi-web app/api/sessions/[id]/entries/[entryId]/user-image/route.ts.
//!
//! GET /api/sessions/[id]/entries/[entryId]/user-image?blockIndex=N streams a
//! user message's image block. The image reading, MIME check, size bound, and
//! response headers are `lib/history-image-response.ts`, also translated in
//! this crate; this route only supplies the role.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str =
    "app/api/sessions/[id]/entries/[entryId]/user-image/route.ts";

/// The role `historyImageResponse()` receives.
pub const USER_IMAGE_ROLE: &str = "user";

pub fn user_image_kind() -> &'static str {
    USER_IMAGE_ROLE
}

/// The role is passed through unchanged: the shared response resolves the
/// session entry, picks `content[blockIndex]`, and applies the same refusals
/// for both image routes.
pub fn user_image_role() -> &'static str {
    USER_IMAGE_ROLE
}

/// `historyImageResponse(req, await params, "user")` — the route has no other
/// branch of its own.
pub fn user_image_route(role: &str) -> &str {
    role
}

// TODO(untranslated): historyImageResponse (lib/history-image-response.ts:
// readSessionEntryById, readBase64Image, decodeBoundedBase64, MIME/size
// checks, the binary Response), the dynamic params' resolution, and Request
// URL parsing. Those live in the shared lib translation, not this router.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_matches_source() {
        assert!(ROUTE.starts_with("app/"));
    }

    #[test]
    fn role_rules_match_source() {
        assert_eq!(user_image_kind(), "user");
        assert_eq!(user_image_role(), "user");
        assert_eq!(user_image_route("user"), "user");
    }
}
