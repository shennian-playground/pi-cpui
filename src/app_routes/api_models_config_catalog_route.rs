//! Translated from pi-web app/api/models-config/catalog/route.ts
//! (route core).
//!
//! GET /api/models-config/catalog — the
//! cached models.dev catalog, searched
//! and trimmed by the panel's filters.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/models-config/catalog/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const CATALOG_DYNAMIC: &str = "force-dynamic";

/// `const MODELS_DEV_URL`.
pub const MODELS_DEV_URL: &str = "https://models.dev/api.json";

/// `const CATALOG_TTL_MS = 60 * 60 * 1000`.
pub const CATALOG_TTL_MS: u64 = 60 * 60 * 1000;

/// `const FETCH_TIMEOUT_MS = 15_000`.
pub const FETCH_TIMEOUT_MS: u64 = 15_000;

/// The query caps, in source order.
pub const QUERY_MAX: usize = 120;
pub const PROVIDER_MAX: usize = 120;
pub const BASE_URL_MAX: usize = 500;
pub const LIMIT_DEFAULT: u32 = 50;

/// The error bodies.
pub const CATALOG_HTTP_ERROR: &str = "models.dev returned HTTP ";
pub const CATALOG_EMPTY_ERROR: &str = "models.dev returned an empty catalog";
pub const CATALOG_ERROR_STATUS: u16 = 502;

/// `(searchParams.get("q") ?? "").slice(0, 120)`.
pub fn catalog_query(raw: Option<&str>) -> String {
    raw.unwrap_or("").chars().take(QUERY_MAX).collect()
}

/// `(searchParams.get("provider") ?? "").slice(0, 120)`.
pub fn catalog_provider(raw: Option<&str>) -> String {
    raw.unwrap_or("").chars().take(PROVIDER_MAX).collect()
}

/// `(searchParams.get("baseUrl") ?? "").slice(0, 500)`.
pub fn catalog_base_url(raw: Option<&str>) -> String {
    raw.unwrap_or("").chars().take(BASE_URL_MAX).collect()
}

/// `Number.parseInt(searchParams.get("limit") ?? "50", 10)`
/// with the `Number.isFinite` fallback.
pub fn catalog_limit(raw: Option<&str>) -> u32 {
    let parsed = raw.unwrap_or("50").parse::<u32>();
    match parsed {
        Ok(limit) => limit,
        Err(_) => LIMIT_DEFAULT,
    }
}

/// The GET answer: `{ models,
/// recommendation, source }`.
pub fn catalog_response(
    models: Vec<String>,
    recommendation: Option<String>,
) -> (Vec<String>, Option<String>, &'static str) {
    (models, recommendation, MODELS_DEV_URL)
}

/// `fetchCatalog`'s decisions:
/// the HTTP error, the empty-catalog
/// error, or the flattened entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogFetch {
    HttpError,
    EmptyCatalog,
    Ok,
}

pub fn catalog_fetch_decision(ok: bool, entry_count: usize) -> CatalogFetch {
    if !ok {
        return CatalogFetch::HttpError;
    }
    if entry_count == 0 {
        return CatalogFetch::EmptyCatalog;
    }
    CatalogFetch::Ok
}

// TODO(untranslated): fetchCatalog (fetch,
// AbortSignal.timeout), createRefreshingCache
// (lib/refreshing-cache.ts),
// flattenModelsDevCatalog/searchModelCatalog/
// recommendModelCatalogPreset
// (lib/model-catalog.ts), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn query_caps() {
        assert_eq!(catalog_query(Some(&"q".repeat(200))), "q".repeat(QUERY_MAX));
        assert_eq!(catalog_query(None), "");
        assert_eq!(catalog_provider(Some("openai")), "openai");
        assert_eq!(catalog_base_url(Some(&"u".repeat(600))).len(), BASE_URL_MAX);
        assert_eq!(catalog_limit(None), LIMIT_DEFAULT);
        assert_eq!(catalog_limit(Some("7")), 7);
        assert_eq!(catalog_limit(Some("nope")), LIMIT_DEFAULT);
    }
    #[test]
    fn fetch_decision() {
        assert_eq!(catalog_fetch_decision(false, 3), CatalogFetch::HttpError);
        assert_eq!(catalog_fetch_decision(true, 0), CatalogFetch::EmptyCatalog);
        assert_eq!(catalog_fetch_decision(true, 3), CatalogFetch::Ok);
    }
    #[test]
    fn response_and_constants() {
        let (models, recommendation, source) = catalog_response(vec!["m".into()], Some("r".into()));
        assert_eq!(models, vec!["m".to_string()]);
        assert_eq!(recommendation.as_deref(), Some("r"));
        assert_eq!(source, MODELS_DEV_URL);
        assert_eq!(MODELS_DEV_URL, "https://models.dev/api.json");
        assert_eq!(CATALOG_TTL_MS, 60 * 60 * 1000);
        assert_eq!(FETCH_TIMEOUT_MS, 15_000);
        assert_eq!(CATALOG_HTTP_ERROR, "models.dev returned HTTP ");
        assert_eq!(CATALOG_EMPTY_ERROR, "models.dev returned an empty catalog");
        assert_eq!(CATALOG_ERROR_STATUS, 502);
        assert_eq!(CATALOG_DYNAMIC, "force-dynamic");
    }
}
