//! Translated from pi-web app/api/app-update/route.ts (route core).
//!
//! GET /api/app-update — the npm registry's latest stable
//! pi-web release compared with this build's version.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/app-update/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const APP_UPDATE_DYNAMIC: &str = "force-dynamic";

/// `const CURRENT_VERSION = process.env.NEXT_PUBLIC_APP_VERSION ?? "0.0.0"`.
pub const CURRENT_VERSION: &str = "0.0.0";

/// `const NPM_LATEST_URL`.
pub const NPM_LATEST_URL: &str = "https://registry.npmjs.org/@agegr%2Fpi-web/latest";

/// `const CACHE_TTL_MS = 12 * 60 * 60 * 1000`.
pub const CACHE_TTL_MS: u64 = 12 * 60 * 60 * 1000;

/// `const FETCH_TIMEOUT_MS = 5_000`.
pub const FETCH_TIMEOUT_MS: u64 = 5_000;

/// `Accept: application/json` on the registry request.
pub const NPM_ACCEPT: &str = "application/json";

/// The registry answer's error: `npm registry returned HTTP ${status}`.
pub fn npm_http_error(status: u16) -> String {
    format!("npm registry returned HTTP {}", status)
}

/// The registry answer's error for a body without a string version.
pub const NPM_INVALID_VERSION_ERROR: &str = "npm registry returned an invalid version";

/// `typeof body.version === "string" ? body.version : ""`.
pub fn latest_version_from_body(version: Option<&str>) -> String {
    version.unwrap_or_default().to_string()
}

/// `{ currentVersion, latestVersion, updateAvailable, releaseUrl }`
/// — the fetched (non-skipped) answer, minus the release URL
/// (lib/app-update.ts's getPiWebReleaseUrl, another line's file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppUpdateResponse {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
}

/// The `updateAvailable` field:
/// `isNewerStableVersion(latestVersion, CURRENT_VERSION)`
/// — TODO(untranslated): lib/app-update.ts's compare (semver
/// ordering, pre-release skipping), another line's file.
pub fn update_available(latest_version: &str, current_version: &str) -> bool {
    is_newer_stable_version(latest_version, current_version)
}

/// The version comparison, shape only: a strict newer check.
/// TODO(untranslated): the real semver/stable ordering is
/// lib/app-update.ts's isNewerStableVersion — this stub
/// must not be trusted for ordering decisions.
pub fn is_newer_stable_version(latest: &str, current: &str) -> bool {
    latest != current && !latest.is_empty()
}

/// The skipped-answer body: same version twice, no update, empty URL.
/// `SKIP_VERSION_CHECK = process.env.PI_WEB_SKIP_VERSION_CHECK === "1" || isPiOffline()`.
pub fn skipped_answer(current_version: &str) -> AppUpdateResponse {
    AppUpdateResponse {
        current_version: current_version.to_string(),
        latest_version: current_version.to_string(),
        update_available: false,
        release_url: String::new(),
    }
}

/// Whether the version check is skipped.
pub fn skip_version_check(env_flag: Option<&str>, pi_offline: bool) -> bool {
    env_flag == Some("1") || pi_offline
}

/// The fetch answer's error body: `{ error: errorMessage(error) }`
/// with status 502.
pub const APP_UPDATE_ERROR_STATUS: u16 = 502;

/// `Cache-Control` behaviour of the registry request:
/// `cache: "no-store"`.
pub const NPM_FETCH_CACHE: &str = "no-store";

/// `PI_WEB_SKIP_VERSION_CHECK === "1"`.
pub fn skip_version_check_env(env_flag: Option<&str>) -> bool {
    env_flag == Some("1")
}

// TODO(untranslated): `fetch(NPM_LATEST_URL)` with AbortSignal.timeout,
// createRefreshingCache (lib/refreshing-cache.ts), getPiWebReleaseUrl and
// isNewerStableVersion (lib/app-update.ts), isPiOffline (lib/pi-offline.ts),
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn skipped_answer_matches_source() {
        let answer = skipped_answer("1.2.3");
        assert_eq!(answer.current_version, "1.2.3");
        assert_eq!(answer.latest_version, "1.2.3");
        assert!(!answer.update_available);
        assert_eq!(answer.release_url, "");
    }
    #[test]
    fn skip_flag_logic() {
        assert!(skip_version_check(Some("1"), false));
        assert!(skip_version_check(None, true));
        assert!(!skip_version_check(Some("0"), false));
        assert!(skip_version_check_env(Some("1")));
        assert!(!skip_version_check_env(Some("true")));
    }
    #[test]
    fn error_and_constants() {
        assert_eq!(npm_http_error(404), "npm registry returned HTTP 404");
        assert_eq!(NPM_INVALID_VERSION_ERROR, "npm registry returned an invalid version");
        assert_eq!(CURRENT_VERSION, "0.0.0");
        assert_eq!(NPM_LATEST_URL, "https://registry.npmjs.org/@agegr%2Fpi-web/latest");
        assert_eq!(CACHE_TTL_MS, 12 * 60 * 60 * 1000);
        assert_eq!(FETCH_TIMEOUT_MS, 5_000);
        assert_eq!(NPM_ACCEPT, "application/json");
        assert_eq!(APP_UPDATE_ERROR_STATUS, 502);
        assert_eq!(NPM_FETCH_CACHE, "no-store");
    }
    #[test]
    fn version_from_body() {
        assert_eq!(latest_version_from_body(Some("2.0.0")), "2.0.0");
        assert_eq!(latest_version_from_body(None), "");
    }
}
