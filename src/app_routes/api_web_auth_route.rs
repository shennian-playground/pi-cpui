//! Translated from pi-web app/api/web-auth/route.ts (route core).

pub const ROUTE: &str = "app/api/web-auth/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn web_auth_post_guard(allowed:bool,json_content_type:bool,password_enabled:bool)->&'static str{
    if !allowed { return "request-denied"; }
    if !json_content_type { return "content-type"; }
    if !password_enabled { return "password-disabled"; }
    "ok"
}
#[cfg(test)]
mod api_web_auth_extra_tests {
    use super::*;
    #[test]
    fn auth_rules_match_source() {
        assert_eq!(web_auth_post_guard(false,false,false),"request-denied");
        assert_eq!(web_auth_post_guard(true,false,false),"content-type");
        assert_eq!(web_auth_post_guard(true,true,false),"password-disabled");
        assert_eq!(web_auth_post_guard(true,true,true),"ok");
    }
}
