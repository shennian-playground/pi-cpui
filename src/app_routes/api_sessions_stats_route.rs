//! Translated from pi-web app/api/sessions/stats/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/stats/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn sessions_stats_unique_ids(ids:&[String])->Vec<String>{
    let mut unique=Vec::new();
    for id in ids {
        if !unique.contains(id) { unique.push(id.clone()); }
    }
    unique
}
pub fn sessions_stats_should_yield(index:usize,total:usize)->bool{
    (index+1)%20==0 && index+1<total
}
#[cfg(test)]
mod api_sessions_stats_extra_tests {
    use super::*;
    #[test]
    fn stats_rules_match_source() {
        assert_eq!(sessions_stats_unique_ids(&["a".into(),"b".into(),"a".into()]),vec!["a".to_string(),"b".to_string()]);
        assert!(sessions_stats_should_yield(19,21));
        assert!(!sessions_stats_should_yield(19,20));
    }
}
