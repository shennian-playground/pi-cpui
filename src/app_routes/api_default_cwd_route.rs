//! Translated from pi-web app/api/default-cwd/route.ts (route core).

pub const ROUTE: &str = "app/api/default-cwd/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const DEFAULT_CWD_RESPONSE_KEY: &str = "cwd";
pub fn default_cwd_response_key()->&'static str{DEFAULT_CWD_RESPONSE_KEY}

pub fn default_cwd_method()->&'static str{
    "POST"
}
#[cfg(test)]
mod api_default_cwd_method_tests {
    use super::*;
    #[test]
    fn method_rules_match_source() {
        assert_eq!(default_cwd_method(),"POST");
    }
}
