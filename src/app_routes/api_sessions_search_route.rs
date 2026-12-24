//! Translated from pi-web app/api/sessions/search/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/search/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub const SEARCH_QUERY_MAX_LENGTH: usize = 200;
pub const SEARCH_QUERY_TOO_LONG_ERROR: &str = "Search query exceeds 200 characters";
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SearchQueryDecision { TooLong, Empty, Search }
pub fn search_query_decision(query:&str)->SearchQueryDecision{
    let query=query.trim();
    if query.chars().count()>SEARCH_QUERY_MAX_LENGTH { SearchQueryDecision::TooLong }
    else if query.is_empty() { SearchQueryDecision::Empty }
    else { SearchQueryDecision::Search }
}
#[cfg(test)]
mod api_sessions_search_extra_tests {
    use super::*;
    #[test]
    fn query_limits() {
        assert_eq!(search_query_decision("  "),SearchQueryDecision::Empty);
        assert_eq!(search_query_decision("hello"),SearchQueryDecision::Search);
        assert_eq!(search_query_decision(&"x".repeat(201)),SearchQueryDecision::TooLong);
    }
}
