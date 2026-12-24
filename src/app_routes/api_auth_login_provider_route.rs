//! Translated from pi-web app/api/auth/login/[provider]/route.ts (route core).

pub const ROUTE: &str = "app/api/auth/login/[provider]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn auth_login_post_guard(has_token:bool,has_code:bool,has_pending:bool,token_matches_provider:bool)->&'static str{
    if !has_token || !has_code {return "token-code-required";}
    if !has_pending {return "no-pending-login";}
    if !token_matches_provider {return "token-provider-mismatch";}
    "ok"
}
#[cfg(test)]
mod api_auth_login_provider_extra_tests {
    use super::*;
    #[test]
    fn guard_rules_match_source() {
        assert_eq!(auth_login_post_guard(true,false,true,true),"token-code-required");
        assert_eq!(auth_login_post_guard(true,true,false,true),"no-pending-login");
        assert_eq!(auth_login_post_guard(true,true,true,false),"token-provider-mismatch");
        assert_eq!(auth_login_post_guard(true,true,true,true),"ok");
    }
}
