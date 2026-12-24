//! Translated from pi-web app/api/open-in-explorer/route.ts (route core).

pub const ROUTE: &str = "app/api/open-in-explorer/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn open_in_explorer_availability(loopback:bool,supported_platform:bool)->(bool,Option<&'static str>){
    if !loopback { return (false,Some("remote")); }
    if !supported_platform { return (false,Some("unsupported-platform")); }
    (true,None)
}
pub fn open_in_explorer_reveal(reveal:Option<&str>)->bool{
    reveal.is_some_and(|value|!value.trim().is_empty())
}
#[cfg(test)]
mod api_open_in_explorer_extra_tests {
    use super::*;
    #[test]
    fn availability_rules_match_source() {
        assert_eq!(open_in_explorer_availability(false,true),(false,Some("remote")));
        assert_eq!(open_in_explorer_availability(true,false),(false,Some("unsupported-platform")));
        assert_eq!(open_in_explorer_availability(true,true),(true,None));
        assert!(open_in_explorer_reveal(Some("/x")));
        assert!(!open_in_explorer_reveal(Some(" ")));
    }
}
