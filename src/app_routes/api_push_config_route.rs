//! Translated from pi-web
//! app/api/push/config/route.ts
//! (route core).
//!
//! GET /api/push/config — the
//! VAPID public key for
//! client-side push
//! subscriptions. The private
//! key never leaves the server.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/push/config/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const PUSH_CONFIG_DYNAMIC: &str = "force-dynamic";

/// The answer body's key.
pub const PUSH_CONFIG_PUBLIC_KEY: &str = "publicKey";

/// `const body: PushConfigResponse
/// = { publicKey }`.
pub fn push_config_body(public_key: &str) -> Vec<(String, String)> {
    vec![(PUSH_CONFIG_PUBLIC_KEY.to_string(), public_key.to_string())]
}

// TODO(untranslated): getVapidPublicKey
// (lib/web-push.ts) and
// Response.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn body_shape() {
        assert_eq!(
            push_config_body("key"),
            vec![(PUSH_CONFIG_PUBLIC_KEY.to_string(), "key".to_string())]
        );
        assert_eq!(PUSH_CONFIG_DYNAMIC, "force-dynamic");
    }
}
