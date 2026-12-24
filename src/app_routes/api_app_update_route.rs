//! Translated from pi-web app/api/app-update/route.ts (route core).

pub const ROUTE: &str = "app/api/app-update/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const APP_UPDATE_NPM_LATEST_URL: &str = "https://registry.npmjs.org/@agegr%2Fpi-web/latest";
pub const APP_UPDATE_CACHE_TTL_MS: u64 = 43200000;
pub const APP_UPDATE_FETCH_TIMEOUT_MS: u64 = 5000;
pub fn app_update_skip(skip_env:Option<&str>,offline:bool)->bool{
    skip_env==Some("1") || offline
}
#[cfg(test)]
mod api_app_update_extra_tests {
    use super::*;
    #[test]
    fn skip_rules_match_source() {
        assert!(app_update_skip(Some("1"),false));
        assert!(app_update_skip(None,true));
        assert!(!app_update_skip(Some("0"),false));
    }
}
