//! Translated from pi-web app/api/skills/search/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/search/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn skills_search_limit(value:Option<f64>)->u32{
    match value {
        Some(value) if value.is_finite()=>(value.floor() as i64).clamp(1,50) as u32,
        _=>50,
    }
}
#[cfg(test)]
mod api_skills_search_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(skills_search_limit(None),50);
        assert_eq!(skills_search_limit(Some(0.0)),1);
        assert_eq!(skills_search_limit(Some(99.9)),50);
        assert_eq!(skills_search_limit(Some(12.9)),12);
    }
}
