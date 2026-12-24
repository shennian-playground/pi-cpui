//! Translated from pi-web app/api/auth/logout/[provider]/route.ts (route core).
//!
//! POST /api/auth/logout/[provider] — remove the
//! stored OAuth credential for a provider.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/auth/logout/[provider]/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const AUTH_LOGOUT_DYNAMIC: &str = "force-dynamic";

/// `Unknown provider: ${provider}` — the 400 answer
/// for a provider without an oauth login.
pub fn unknown_provider_error(provider: &str) -> String {
    format!("Unknown provider: {}", provider)
}

/// `${provider} is authenticated with an API key, not OAuth`
/// — the 409 answer for a type mismatch.
pub fn api_key_not_oauth_error(provider: &str) -> String {
    format!("{} is authenticated with an API key, not OAuth", provider)
}

/// The credential type this route removes:
/// `removeStoredCredentialIfType(provider, "oauth")`.
pub const CREDENTIAL_TYPE: &str = "oauth";

/// The removal statuses this route branches on.
pub const REMOVAL_STATUSES: [&str; 1] = ["type_mismatch"];

/// The POST decision tree, in source order:
/// UnknownProvider (400 `Unknown provider: …`),
/// TypeMismatch (409 `… authenticated with an API key,
/// not OAuth`), Removed (`{ ok: true }`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogoutDecision {
    UnknownProvider,
    TypeMismatch,
    Removed,
}

pub fn logout_decision(provider_has_oauth: bool, removal_status: Option<&str>) -> LogoutDecision {
    if !provider_has_oauth {
        return LogoutDecision::UnknownProvider;
    }
    if removal_status == Some("type_mismatch") {
        return LogoutDecision::TypeMismatch;
    }
    LogoutDecision::Removed
}

/// The success body: `{ ok: true }`.
pub fn logout_success() -> bool {
    true
}

// TODO(untranslated): `getModelRuntimeWithExtensions`
// (lib/model-runtime.ts), `removeStoredCredentialIfType`
// (lib/provider-credential-store.ts),
// `invalidateModelsCache` (lib/models-cache.ts), and
// Response.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_in_source_order() {
        assert_eq!(logout_decision(false, None), LogoutDecision::UnknownProvider);
        assert_eq!(logout_decision(true, Some("type_mismatch")), LogoutDecision::TypeMismatch);
        assert_eq!(logout_decision(true, None), LogoutDecision::Removed);
        assert_eq!(logout_decision(true, Some("removed")), LogoutDecision::Removed);
    }
    #[test]
    fn bodies_and_constants() {
        assert_eq!(unknown_provider_error("x"), "Unknown provider: x");
        assert_eq!(api_key_not_oauth_error("x"), "x is authenticated with an API key, not OAuth");
        assert!(logout_success());
        assert_eq!(CREDENTIAL_TYPE, "oauth");
        assert_eq!(REMOVAL_STATUSES, ["type_mismatch"]);
        assert_eq!(AUTH_LOGOUT_DYNAMIC, "force-dynamic");
    }
}
