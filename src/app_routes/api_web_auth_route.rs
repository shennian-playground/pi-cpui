//! Translated from pi-web app/api/web-auth/route.ts (route core).
//!
//! GET /api/web-auth — whether a password is required and whether the caller
//! has one.
//! POST — sign in, throttled after failures.
//! DELETE — sign out.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/web-auth/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const WEB_AUTH_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source order.
pub const WEB_AUTH_UNTRUSTED: &str = "Untrusted API request";
pub const WEB_AUTH_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const WEB_AUTH_DISABLED: &str = "Password authentication is disabled";
pub const WEB_AUTH_TOO_MANY: &str = "Too many failed attempts";
pub const WEB_AUTH_INVALID: &str = "Invalid password";

/// The statuses.
pub const WEB_AUTH_FORBIDDEN: u16 = 403;
pub const WEB_AUTH_UNSUPPORTED: u16 = 415;
pub const WEB_AUTH_NOT_FOUND: u16 = 404;
pub const WEB_AUTH_TOO_MANY_STATUS: u16 = 429;
pub const WEB_AUTH_UNAUTHORIZED: u16 = 401;

/// The environment key.
pub const WEB_AUTH_PASSWORD_ENV: &str = "PI_WEB_PASSWORD";

/// `Cache-Control: no-store` on the GET answer.
pub const WEB_AUTH_CACHE_CONTROL: &str = "no-store";

/// The GET answer keys.
pub const WEB_AUTH_ENABLED_KEY: &str = "enabled";
pub const WEB_AUTH_AUTHENTICATED_KEY: &str = "authenticated";

/// The POST answer keys.
pub const WEB_AUTH_OK_KEY: &str = "ok";
pub const WEB_AUTH_RETRY_AFTER_KEY: &str = "retryAfterMs";

/// The session cookie's name and max age, from lib/web-auth.ts
/// (`PI_WEB_SESSION_COOKIE`, `PI_WEB_SESSION_MAX_AGE`).
pub const PI_WEB_SESSION_COOKIE: &str = "pi_web_session";
pub const PI_WEB_SESSION_MAX_AGE: i64 = 60 * 60 * 24 * 30;

/// `new URL(request.url).protocol === "https:" ||
/// request.headers.get("x-forwarded-proto")?.split(",", 1)[0]?.trim() === "https"`
/// — the cookie's `secure` flag.
pub fn is_secure_request(protocol: &str, forwarded_proto: Option<&str>) -> bool {
    if protocol == "https:" {
        return true;
    }
    forwarded_proto
        .map(|value| value.split(',').next().unwrap_or("").trim() == "https")
        .unwrap_or(false)
}

/// The GET answer: `authenticated = !enabled ||
/// isValidBasicAuthorization(authorization, password) ||
/// isValidWebSessionToken(cookie, password)`.
pub fn web_auth_authenticated(
    enabled: bool,
    basic_valid: bool,
    token_valid: bool,
) -> bool {
    !enabled || basic_valid || token_valid
}

/// The GET answer body.
pub fn web_auth_status_body(enabled: bool, authenticated: bool) -> Vec<(String, String)> {
    vec![
        (WEB_AUTH_ENABLED_KEY.to_string(), enabled.to_string()),
        (WEB_AUTH_AUTHENTICATED_KEY.to_string(), authenticated.to_string()),
    ]
}

/// The 429 answer: `{ error, retryAfterMs }` with `Retry-After`.
pub fn web_auth_too_many_body(retry_after_ms: i64) -> Vec<(String, String)> {
    vec![
        ("error".to_string(), WEB_AUTH_TOO_MANY.to_string()),
        (WEB_AUTH_RETRY_AFTER_KEY.to_string(), retry_after_ms.to_string()),
    ]
}

/// The 401 answer: `{ error, retryAfterMs: delayMs }`.
pub fn web_auth_invalid_body(delay_ms: i64) -> Vec<(String, String)> {
    vec![
        ("error".to_string(), WEB_AUTH_INVALID.to_string()),
        (WEB_AUTH_RETRY_AFTER_KEY.to_string(), delay_ms.to_string()),
    ]
}

/// The cookie attributes: `httpOnly`, `sameSite: "lax"`, `secure`,
/// `path: "/"`, and the max age (0 to clear it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCookie {
    pub name: &'static str,
    pub value: String,
    pub http_only: bool,
    pub same_site: &'static str,
    pub secure: bool,
    pub path: &'static str,
    pub max_age: i64,
}

/// `response.cookies.set({ name, value, httpOnly: true, sameSite: "lax",
/// secure, path: "/", maxAge })`.
pub fn session_cookie(value: &str, secure: bool, max_age: i64) -> SessionCookie {
    SessionCookie {
        name: PI_WEB_SESSION_COOKIE,
        value: value.to_string(),
        http_only: true,
        same_site: "lax",
        secure,
        path: "/",
        max_age,
    }
}

/// `clearSessionCookie`: the same cookie with an empty value and `maxAge: 0`.
pub fn cleared_session_cookie(secure: bool) -> SessionCookie {
    session_cookie("", secure, 0)
}

/// The POST guard order: untrusted → 403, non-JSON content type → 415,
/// password auth disabled → 404, throttled → 429, bad password → 401,
/// accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebAuthPostDecision {
    Untrusted,
    ContentType,
    Disabled,
    Throttled,
    Invalid,
    Accepted,
}

pub fn web_auth_post_decision(
    allowed: bool,
    json_content_type: bool,
    password_enabled: bool,
    retry_after_ms: i64,
    password_valid: bool,
) -> WebAuthPostDecision {
    if !allowed {
        return WebAuthPostDecision::Untrusted;
    }
    if !json_content_type {
        return WebAuthPostDecision::ContentType;
    }
    if !password_enabled {
        return WebAuthPostDecision::Disabled;
    }
    if retry_after_ms > 0 {
        return WebAuthPostDecision::Throttled;
    }
    if !password_valid {
        return WebAuthPostDecision::Invalid;
    }
    WebAuthPostDecision::Accepted
}

/// `!body || typeof body.password !== "string" ||
/// !isValidWebPassword(body.password, password)` — a body that is not JSON
/// counts as no password; `valid` is the comparison's outcome.
pub fn web_auth_password_valid(body_password: Option<&str>, valid: bool) -> bool {
    body_password.is_some() && valid
}

/// The DELETE guard: only an untrusted request is refused.
pub fn web_auth_delete_guard(allowed: bool) -> Option<(u16, &'static str)> {
    if allowed {
        None
    } else {
        Some((WEB_AUTH_FORBIDDEN, WEB_AUTH_UNTRUSTED))
    }
}

// TODO(untranslated): getAuthRetryAfterMs/recordAuthFailure/recordAuthSuccess/
// retryAfterSeconds (lib/auth-throttle.ts), isValidBasicAuthorization/
// isValidWebPassword/isValidWebSessionToken/isWebPasswordEnabled/
// createWebSessionToken (lib/web-auth.ts), hasJsonContentType/
// isApiRequestAllowed (lib/request-security.ts), and cookie serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn secure_request() {
        assert!(is_secure_request("https:", None));
        assert!(is_secure_request("http:", Some("https")));
        assert!(is_secure_request("http:", Some("https, http")));
        assert!(!is_secure_request("http:", Some("http")));
        assert!(!is_secure_request("http:", None));
    }
    #[test]
    fn authenticated_rule() {
        assert!(web_auth_authenticated(false, false, false));
        assert!(web_auth_authenticated(true, true, false));
        assert!(web_auth_authenticated(true, false, true));
        assert!(!web_auth_authenticated(true, false, false));
        assert_eq!(web_auth_status_body(false, true)[0], (WEB_AUTH_ENABLED_KEY.to_string(), "false".to_string()));
    }
    #[test]
    fn post_decision_order() {
        assert_eq!(web_auth_post_decision(false, true, true, 0, true), WebAuthPostDecision::Untrusted);
        assert_eq!(web_auth_post_decision(true, false, true, 0, true), WebAuthPostDecision::ContentType);
        assert_eq!(web_auth_post_decision(true, true, false, 0, true), WebAuthPostDecision::Disabled);
        assert_eq!(web_auth_post_decision(true, true, true, 5, true), WebAuthPostDecision::Throttled);
        assert_eq!(web_auth_post_decision(true, true, true, 0, false), WebAuthPostDecision::Invalid);
        assert_eq!(web_auth_post_decision(true, true, true, 0, true), WebAuthPostDecision::Accepted);
    }
    #[test]
    fn cookies() {
        let cookie = session_cookie("tok", true, PI_WEB_SESSION_MAX_AGE);
        assert_eq!(cookie.name, PI_WEB_SESSION_COOKIE);
        assert!(cookie.http_only && cookie.secure);
        assert_eq!(cookie.same_site, "lax");
        assert_eq!(cookie.path, "/");
        assert_eq!(cookie.max_age, PI_WEB_SESSION_MAX_AGE);
        let cleared = cleared_session_cookie(false);
        assert_eq!(cleared.value, "");
        assert_eq!(cleared.max_age, 0);
        assert!(!cleared.secure);
    }
    #[test]
    fn bodies_and_guards() {
        assert_eq!(web_auth_too_many_body(1_500)[1].1, "1500");
        assert_eq!(web_auth_invalid_body(2_000)[0].1, WEB_AUTH_INVALID);
        assert_eq!(web_auth_delete_guard(false), Some((403, WEB_AUTH_UNTRUSTED)));
        assert_eq!(web_auth_delete_guard(true), None);
        assert!(web_auth_password_valid(Some("pw"), true));
        assert!(!web_auth_password_valid(None, true));
        assert!(!web_auth_password_valid(Some("pw"), false));
    }
    #[test]
    fn constants_from_source() {
        assert_eq!(WEB_AUTH_UNTRUSTED, "Untrusted API request");
        assert_eq!(WEB_AUTH_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(WEB_AUTH_DISABLED, "Password authentication is disabled");
        assert_eq!(WEB_AUTH_TOO_MANY, "Too many failed attempts");
        assert_eq!(WEB_AUTH_INVALID, "Invalid password");
        assert_eq!(WEB_AUTH_PASSWORD_ENV, "PI_WEB_PASSWORD");
        assert_eq!(WEB_AUTH_CACHE_CONTROL, "no-store");
        assert_eq!(WEB_AUTH_DYNAMIC, "force-dynamic");
    }
}
