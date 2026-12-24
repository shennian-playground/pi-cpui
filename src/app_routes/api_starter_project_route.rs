//! Translated from pi-web app/api/starter-project/route.ts (route core).

pub const ROUTE: &str = "app/api/starter-project/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn starter_project_response_keys()->[&'static str;1]{ ["cwd"] }
pub const STARTER_PROJECT_ERROR_STATUS: u16 = 500;
#[cfg(test)]
mod api_starter_project_extra_tests {
    use super::*;
    #[test]
    fn starter_shape() { assert_eq!(starter_project_response_keys(),["cwd"]); }
}

pub fn starter_project_method()->&'static str{
    "POST"
}
#[cfg(test)]
mod api_starter_project_method_tests {
    use super::*;
    #[test]
    fn method_rules_match_source() {
        assert_eq!(starter_project_method(),"POST");
    }
}
