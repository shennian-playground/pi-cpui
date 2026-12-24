//! Translated from pi-web app/api/mcp/sign-in/route.ts (route core).
//!
//! Settings › MCP's sign-in (ADR 0006):
//! starts signing in to one OAuth server
//! of the global `mcp.json` or the
//! panel's project `.pi/mcp.json`, or
//! joins the sign-in already under way
//! for its URL, and answers at once with
//! the flow (`lib/mcp-sign-in.ts`). The
//! browser then polls, pastes and cancels
//! through /api/mcp/sign-in/[flowId];
//! the flow is never tied to this
//! request. Connecting may run a
//! `!command` value (a header,
//! `oauth.clientSecret`), so the entry
//! passes every check a Test makes, and
//! only an HTTP server without an
//! Authorization header signs in with
//! OAuth.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/mcp/sign-in/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const MCP_SIGN_IN_DYNAMIC: &str = "force-dynamic";

/// The 409 answer when the entry is not
/// an OAuth HTTP server.
pub const NOT_OAUTH_ERROR: &str = "MCP server \"{name}\" does not use OAuth: only an HTTP server without an Authorization header does";
pub const NOT_OAUTH_REASON: &str = "sign-in-not-oauth";

/// `mcpOAuthUrl(config)`'s answer:
/// the URL or None.
/// TODO(untranslated): mcpOAuthUrl from
/// lib/mcp-sign-in.ts (another line's
/// file).
pub fn oauth_url(config_is_oauth: bool, http_without_authorization: bool) -> Option<&'static str> {
    if config_is_oauth && http_without_authorization {
        Some("url")
    } else {
        None
    }
}

/// `mayConnect`: the operator's MCP
/// switch and, for a project entry, the
/// folder's trust.
pub fn may_connect(operator_disabled: bool, project_trusted: bool) -> bool {
    !operator_disabled && project_trusted
}

/// The POST flow decision, in source
/// order: RefusedEntry (the entry checks),
/// NotOAuth (409), Started (the flow,
/// joined or not).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignInDecision {
    RefusedEntry,
    NotOAuth,
    Started,
}

pub fn sign_in_decision(entry_refused: bool, url_found: bool) -> SignInDecision {
    if entry_refused {
        return SignInDecision::RefusedEntry;
    }
    if !url_found {
        return SignInDecision::NotOAuth;
    }
    SignInDecision::Started
}

/// The success answer: `{ ...flow,
/// ...(joined ? { joined: true } : {}) }`.
pub fn sign_in_joined(joined: bool) -> Option<bool> {
    joined.then_some(true)
}

/// The catch branch: `{ error, reason:
/// "internal" }` with status 500.
pub const SIGN_IN_INTERNAL_REASON: &str = "internal";
pub const SIGN_IN_ERROR_STATUS: u16 = 500;

// TODO(untranslated): readConnectableMcpEntry
// and isMcpEntryRefusal/mcpProjectTrustRefusal
// (lib/mcp-entry-request.ts),
// isMcpDisabledByOperator (lib/builtin-extensions.ts),
// startMcpSignIn/createMcpSignInDeps
// (lib/mcp-sign-in.ts), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_and_may_connect() {
        assert_eq!(sign_in_decision(true, true), SignInDecision::RefusedEntry);
        assert_eq!(sign_in_decision(false, false), SignInDecision::NotOAuth);
        assert_eq!(sign_in_decision(false, true), SignInDecision::Started);
        assert!(may_connect(false, true));
        assert!(!may_connect(true, true));
        assert!(!may_connect(false, false));
        assert_eq!(sign_in_joined(true), Some(true));
        assert_eq!(sign_in_joined(false), None);
    }
    #[test]
    fn texts_and_constants() {
        assert!(NOT_OAUTH_ERROR.contains("does not use OAuth"));
        assert_eq!(NOT_OAUTH_REASON, "sign-in-not-oauth");
        assert_eq!(SIGN_IN_INTERNAL_REASON, "internal");
        assert_eq!(SIGN_IN_ERROR_STATUS, 500);
        assert_eq!(MCP_SIGN_IN_DYNAMIC, "force-dynamic");
    }
}
