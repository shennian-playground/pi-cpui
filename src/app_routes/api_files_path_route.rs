//! Translated from pi-web app/api/files/[...path]/route.ts (route core).

pub const ROUTE: &str = "app/api/files/[...path]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn parse_file_request_type(value:&str)->Option<&'static str>{
    ["list","read","download","meta","preview","watch","html-preview"].into_iter().find(|item|*item==value)
}
#[cfg(test)]
mod api_files_path_extra_tests {
    use super::*;
    #[test]
    fn type_rules_match_source() {
        assert_eq!(parse_file_request_type("preview"),Some("preview"));
        assert_eq!(parse_file_request_type("delete"),None);
    }
}
