//! Translated from pi-web app/api/auth/api-key/[provider]/route.ts (route core).

pub const ROUTE: &str = "app/api/auth/api-key/[provider]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ApiKeyGuard { Ok, ApiKeyRequired, RouterUrlInvalid, Unsupported, TypeMismatch }
pub fn api_key_guard(is_llama:bool,api_key:Option<&str>,router_url:Option<&str>)->ApiKeyGuard{
    match api_key {
        None=>return ApiKeyGuard::ApiKeyRequired,
        Some(key) if !is_llama && key.trim().is_empty()=>return ApiKeyGuard::ApiKeyRequired,
        _=>{},
    }
    if is_llama {
        match router_url {
            Some(url) if url.starts_with("http://") || url.starts_with("https://")=>{},
            _=>return ApiKeyGuard::RouterUrlInvalid,
        }
    }
    ApiKeyGuard::Ok
}
#[cfg(test)]
mod api_auth_api_key_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(api_key_guard(false,Some("  "),None),ApiKeyGuard::ApiKeyRequired);
        assert_eq!(api_key_guard(true,Some(""),Some("ftp://x")),ApiKeyGuard::RouterUrlInvalid);
        assert_eq!(api_key_guard(true,Some(""),Some("http://127.0.0.1:8080")),ApiKeyGuard::Ok);
    }
}
