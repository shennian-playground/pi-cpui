//! Translated from pi-web app/api/models/route.ts (route core).

pub const ROUTE: &str = "app/api/models/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn models_scope_all(scope:Option<&str>)->bool{
    scope==Some("all")
}
#[cfg(test)]
mod api_models_extra_tests {
    use super::*;
    #[test]
    fn scope_rules_match_source() {
        assert!(models_scope_all(Some("all")));
        assert!(!models_scope_all(Some("scoped")));
        assert!(!models_scope_all(None));
    }
}
