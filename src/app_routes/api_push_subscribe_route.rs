//! Translated from pi-web app/api/push/subscribe/route.ts.
//!
//! POST /api/push/subscribe registers a browser push subscription and the
//! kinds of notification it wants. Upserts by endpoint, so the client can
//! safely re-send its subscription on every load and whenever a switch
//! changes. DELETE forgets it when the browser turns notifications off; an
//! endpoint not on record answers ok too.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/push/subscribe/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const PUSH_SUBSCRIBE_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source order.
pub const PUSH_INVALID_BODY: &str = "Invalid JSON body";
pub const PUSH_INVALID_SUBSCRIPTION: &str = "Invalid push subscription";

/// The answer bodies.
pub const PUSH_OK_KEY: &str = "ok";
pub const PUSH_OK: bool = true;

/// `getLocalePlugin(body.locale)?.id ?? "en"` — and `"en"` when the body has
/// no string locale.
pub const PUSH_DEFAULT_LOCALE: &str = "en";

/// The 400 status both validation branches use.
pub const PUSH_INVALID_STATUS: u16 = 400;

/// `function isValidEndpoint(endpoint): endpoint is string` —
/// `/^https:\/\//.test(endpoint)`.
pub fn is_valid_endpoint(endpoint: Option<&str>) -> bool {
    endpoint
        .map(|value| value.starts_with("https://"))
        .unwrap_or(false)
}

/// `isValidSubscription` — an object, an `https://` endpoint, a `keys` object,
/// and non-empty string `p256dh` and `auth`. Rust has no accidental `null`
/// object, so `keys_present` stands for the object/null check.
pub fn is_valid_subscription(
    endpoint: Option<&str>,
    keys_present: bool,
    p256dh: Option<&str>,
    auth: Option<&str>,
) -> bool {
    keys_present
        && is_valid_endpoint(endpoint)
        && p256dh.map(|value| !value.is_empty()).unwrap_or(false)
        && auth.map(|value| !value.is_empty()).unwrap_or(false)
}

/// The older three-argument form: a subscription with keys is valid when the
/// endpoint, p256dh, and auth pass the same checks.
pub fn push_subscription_valid(
    endpoint: Option<&str>,
    p256dh: Option<&str>,
    auth: Option<&str>,
) -> bool {
    is_valid_subscription(endpoint, true, p256dh, auth)
}

/// `turnComplete: body.turnComplete !== false` and
/// `needsInput: body.needsInput !== false` — an older page sends neither and
/// therefore gets both.
pub fn push_switch_enabled(value: Option<bool>) -> bool {
    value != Some(false)
}

/// `typeof body.locale === "string" ? getLocalePlugin(body.locale)?.id ?? "en"
/// : "en"`.
pub fn push_locale(body_locale: Option<&str>, locale_plugin_id: Option<&str>) -> String {
    match body_locale {
        Some(_) => locale_plugin_id.unwrap_or(PUSH_DEFAULT_LOCALE).to_string(),
        None => PUSH_DEFAULT_LOCALE.to_string(),
    }
}

/// `readBody<T>` — an object body, or `null` when the JSON is unparsable or
/// not an object.
pub fn push_body_object(json_valid: bool, is_object: bool) -> bool {
    json_valid && is_object
}

/// The record `addSubscription()` receives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushSubscriptionRecord {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
    pub locale: String,
    pub turn_complete: bool,
    pub needs_input: bool,
}

/// The normalized POST record once the body and subscription validate.
pub fn push_subscription_record(
    endpoint: &str,
    p256dh: &str,
    auth: &str,
    locale: String,
    turn_complete: Option<bool>,
    needs_input: Option<bool>,
) -> PushSubscriptionRecord {
    PushSubscriptionRecord {
        endpoint: endpoint.to_string(),
        p256dh: p256dh.to_string(),
        auth: auth.to_string(),
        locale,
        turn_complete: push_switch_enabled(turn_complete),
        needs_input: push_switch_enabled(needs_input),
    }
}

/// The answer body: `{ ok: true }`.
pub fn push_ok_body() -> Vec<(String, bool)> {
    vec![(PUSH_OK_KEY.to_string(), PUSH_OK)]
}

/// The POST flow, in source order: InvalidBody (400), InvalidSubscription
/// (400), Subscribed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushPostDecision {
    InvalidBody,
    InvalidSubscription,
    Subscribed,
}

pub fn push_post_decision(body_object: bool, subscription_valid: bool) -> PushPostDecision {
    if !body_object {
        return PushPostDecision::InvalidBody;
    }
    if !subscription_valid {
        return PushPostDecision::InvalidSubscription;
    }
    PushPostDecision::Subscribed
}

/// The DELETE flow, in source order: InvalidBody (400), InvalidSubscription
/// (400), Removed (an endpoint not on record is still ok).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushDeleteDecision {
    InvalidBody,
    InvalidSubscription,
    Removed,
}

pub fn push_delete_decision(body_object: bool, endpoint_valid: bool) -> PushDeleteDecision {
    if !body_object {
        return PushDeleteDecision::InvalidBody;
    }
    if !endpoint_valid {
        return PushDeleteDecision::InvalidSubscription;
    }
    PushDeleteDecision::Removed
}

// TODO(untranslated): addSubscription/removeSubscription
// (lib/web-push.ts), getLocalePlugin (lib/i18n/registry.ts), Request.json()
// parsing, and Response.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_matches_source() {
        assert!(ROUTE.starts_with("app/"));
    }

    #[test]
    fn endpoint_and_subscription_rules() {
        assert!(is_valid_endpoint(Some("https://push.example")));
        assert!(!is_valid_endpoint(Some("http://push.example")));
        assert!(!is_valid_endpoint(None));
        assert!(is_valid_subscription(
            Some("https://push.example"),
            true,
            Some("k"),
            Some("a")
        ));
        assert!(!is_valid_subscription(
            Some("https://push.example"),
            false,
            Some("k"),
            Some("a")
        ));
        assert!(!is_valid_subscription(
            Some("https://push.example"),
            true,
            Some(""),
            Some("a")
        ));
        assert!(!is_valid_subscription(
            Some("https://push.example"),
            true,
            Some("k"),
            None
        ));
        assert!(push_subscription_valid(
            Some("https://push.example"),
            Some("k"),
            Some("a")
        ));
        assert!(!push_subscription_valid(
            Some("http://push.example"),
            Some("k"),
            Some("a")
        ));
    }

    #[test]
    fn switches_and_locale() {
        assert!(push_switch_enabled(None));
        assert!(push_switch_enabled(Some(true)));
        assert!(!push_switch_enabled(Some(false)));
        assert_eq!(push_locale(None, None), "en");
        assert_eq!(push_locale(Some("de"), None), "en");
        assert_eq!(push_locale(Some("de"), Some("de")), "de");
    }

    #[test]
    fn records_and_decisions() {
        let record = push_subscription_record(
            "https://push.example",
            "k",
            "a",
            "en".into(),
            None,
            Some(false),
        );
        assert!(record.turn_complete);
        assert!(!record.needs_input);
        assert_eq!(record.endpoint, "https://push.example");
        assert!(push_body_object(true, true));
        assert!(!push_body_object(true, false));
        assert!(!push_body_object(false, true));
        assert_eq!(
            push_post_decision(false, true),
            PushPostDecision::InvalidBody
        );
        assert_eq!(
            push_post_decision(true, false),
            PushPostDecision::InvalidSubscription
        );
        assert_eq!(
            push_post_decision(true, true),
            PushPostDecision::Subscribed
        );
        assert_eq!(
            push_delete_decision(true, false),
            PushDeleteDecision::InvalidSubscription
        );
        assert_eq!(push_delete_decision(true, true), PushDeleteDecision::Removed);
        assert_eq!(
            push_ok_body(),
            vec![("ok".to_string(), true)]
        );
        assert_eq!(PUSH_INVALID_BODY, "Invalid JSON body");
        assert_eq!(PUSH_INVALID_SUBSCRIPTION, "Invalid push subscription");
        assert_eq!(PUSH_INVALID_STATUS, 400);
        assert_eq!(PUSH_SUBSCRIBE_DYNAMIC, "force-dynamic");
    }
}
