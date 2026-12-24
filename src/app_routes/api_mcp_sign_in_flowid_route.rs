//! Translated from pi-web
//! app/api/mcp/sign-in/[flowId]/route.ts
//! (route core).
//!
//! One Settings › MCP sign-in by its id
//! (`lib/mcp-sign-in.ts`):
//!   GET     where it stands, which the
//!           panel polls about once a
//!           second;
//!   POST    { redirectUrl }: the address
//!           the browser was sent back to,
//!           for a browser that cannot
//!           reach Pi Web's loopback
//!           listener (another device, a
//!           remote server); a paste that
//!           is not this sign-in's answer
//!           is refused with 400 and the
//!           sign-in keeps waiting;
//!   DELETE  cancel it.
//!
//! The id is a random UUID that only the
//! start's answer carries. The entry was
//! checked when the sign-in started;
//! nothing here connects or reads a file.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/mcp/sign-in/[flowId]/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SIGN_IN_FLOW_DYNAMIC: &str = "force-dynamic";

/// `const UNKNOWN` — the 404 body.
pub const UNKNOWN_FLOW: &str =
    "No sign-in has that id: it ended over a minute ago, or Pi Web restarted";
pub const UNKNOWN_REASON: &str = "sign-in-unknown";

/// The guard answers, in source order.
pub const FLOW_UNTRUSTED: &str = "Untrusted API request";
pub const FLOW_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const FLOW_INVALID_JSON: &str = "Invalid JSON body";

/// The `redirectUrl` key the POST body
/// may carry.
pub const REDIRECT_URL_KEY: &str = "redirectUrl";

/// The GET/DELETE guard: only an
/// untrusted request is refused.
pub fn flow_guard(allowed: bool) -> Option<(u16, &'static str, &'static str)> {
    if !allowed {
        return Some((403, "request-denied", FLOW_UNTRUSTED));
    }
    None
}

/// The POST guard order: untrusted → 403,
/// non-JSON content type → 415,
/// unparsable body → 400.
pub fn flow_post_guard(
    allowed: bool,
    json_content_type: bool,
    json_valid: bool,
) -> Option<(u16, &'static str, &'static str)> {
    if !allowed {
        return Some((403, "request-denied", FLOW_UNTRUSTED));
    }
    if !json_content_type {
        return Some((415, "content-type", FLOW_CONTENT_TYPE));
    }
    if !json_valid {
        return Some((400, "invalid-request", FLOW_INVALID_JSON));
    }
    None
}

/// `const redirectUrl = typeof body === "object" &&
/// body !== null && !Array.isArray(body)
///   ? body.redirectUrl : undefined`
/// — the paste's redirect.
pub fn redirect_url(is_object: bool, is_null: bool, is_array: bool, value: Option<&str>) -> Option<&str> {
    if is_object && !is_null && !is_array {
        value
    } else {
        None
    }
}

/// The paste answer, in source order:
/// the paste's flow on `ok`, else the
/// refusal's status/reason/error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowPasteDecision {
    Ok,
    Refused,
}

pub fn flow_paste_decision(ok: bool) -> FlowPasteDecision {
    if ok {
        FlowPasteDecision::Ok
    } else {
        FlowPasteDecision::Refused
    }
}

/// The GET/DELETE unknown-flow answer.
pub fn unknown_flow_status() -> u16 {
    404
}

// TODO(untranslated): readMcpSignIn /
// pasteMcpSignInRedirect / cancelMcpSignIn
// (lib/mcp-sign-in.ts), isApiRequestAllowed/
// hasJsonContentType (lib/request-security.ts),
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn guards() {
        assert_eq!(flow_guard(false), Some((403, "request-denied", FLOW_UNTRUSTED)));
        assert_eq!(flow_guard(true), None);
        assert_eq!(flow_post_guard(false, true, true), Some((403, "request-denied", FLOW_UNTRUSTED)));
        assert_eq!(flow_post_guard(true, false, true), Some((415, "content-type", FLOW_CONTENT_TYPE)));
        assert_eq!(flow_post_guard(true, true, false), Some((400, "invalid-request", FLOW_INVALID_JSON)));
        assert_eq!(flow_post_guard(true, true, true), None);
    }
    #[test]
    fn redirect_and_paste() {
        assert_eq!(redirect_url(true, false, false, Some("u")), Some("u"));
        assert_eq!(redirect_url(false, false, false, Some("u")), None);
        assert_eq!(redirect_url(true, true, false, Some("u")), None);
        assert_eq!(redirect_url(true, false, true, Some("u")), None);
        assert_eq!(redirect_url(true, false, false, None), None);
        assert_eq!(flow_paste_decision(true), FlowPasteDecision::Ok);
        assert_eq!(flow_paste_decision(false), FlowPasteDecision::Refused);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(UNKNOWN_FLOW, "No sign-in has that id: it ended over a minute ago, or Pi Web restarted");
        assert_eq!(UNKNOWN_REASON, "sign-in-unknown");
        assert_eq!(unknown_flow_status(), 404);
        assert_eq!(REDIRECT_URL_KEY, "redirectUrl");
        assert_eq!(SIGN_IN_FLOW_DYNAMIC, "force-dynamic");
        assert_eq!(FLOW_UNTRUSTED, "Untrusted API request");
        assert_eq!(FLOW_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(FLOW_INVALID_JSON, "Invalid JSON body");
    }
}
