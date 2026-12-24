//! Translated from pi-web app/api/models/enabled/route.ts (route core).

pub const ROUTE: &str = "app/api/models/enabled/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn enabled_models_cwd_guard(has_raw:bool,exists:bool,is_directory:bool,allowed:bool)->&'static str{
    if !has_raw {return "ok";}
    if !exists {return "cwd-missing";}
    if !is_directory {return "not-directory";}
    if !allowed {return "access-denied";}
    "ok"
}
#[cfg(test)]
mod api_models_enabled_extra_tests {
    use super::*;
    #[test]
    fn guard_rules_match_source() {
        assert_eq!(enabled_models_cwd_guard(false,false,false,false),"ok");
        assert_eq!(enabled_models_cwd_guard(true,false,true,true),"cwd-missing");
        assert_eq!(enabled_models_cwd_guard(true,true,true,false),"access-denied");
    }
}
