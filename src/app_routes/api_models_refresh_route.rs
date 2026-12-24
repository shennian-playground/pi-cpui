//! Translated from pi-web app/api/models/refresh/route.ts
//! (route core).
//!
//! POST /api/models/refresh — fetch
//! the remote provider catalogs now.
//!
//! Body: `{ provider?: string }`.
//! Without one every refreshable
//! provider is passed over, which is
//! what the panel-wide button sends.
//!
//! The response says only whether the
//! pass completed and whether anything
//! moved. The refreshed catalog itself
//! reaches the browser through the
//! /api/models and /api/models/enabled
//! reloads the caller does next, so
//! there is no second shape of the
//! model list to keep in agreement.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/models/refresh/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const MODELS_REFRESH_DYNAMIC: &str = "force-dynamic";

/// The body's `provider` key.
pub const PROVIDER_KEY: &str = "provider";

/// `typeof body?.provider === "string"
/// && body.provider.trim()` — a blank
/// provider means every provider.
pub fn refresh_provider(raw: Option<&str>) -> Option<String> {
    raw.map(|provider| provider.trim().to_string())
        .filter(|provider| !provider.is_empty())
}

/// The refresh request:
/// `provider ? { providers: [provider] }
/// : {}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshRequest {
    pub providers: Vec<String>,
}

pub fn refresh_request(provider: Option<&str>) -> RefreshRequest {
    match provider {
        Some(provider) => RefreshRequest { providers: vec![provider.to_string()] },
        None => RefreshRequest { providers: Vec::new() },
    }
}

// TODO(untranslated): shareModelCatalogRefresh
// (lib/model-catalog-refresh.ts) and
// Response.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn provider_rules() {
        assert_eq!(refresh_provider(None), None);
        assert_eq!(refresh_provider(Some("  ")), None);
        assert_eq!(refresh_provider(Some(" openai ")), Some("openai".to_string()));
        let request = refresh_request(Some("openai"));
        assert_eq!(request.providers, vec!["openai".to_string()]);
        assert_eq!(refresh_request(None).providers, Vec::<String>::new());
    }
    #[test]
    fn constants() {
        assert_eq!(PROVIDER_KEY, "provider");
        assert_eq!(MODELS_REFRESH_DYNAMIC, "force-dynamic");
    }
}
