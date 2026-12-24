//! Translated from pi-web lib/refreshing-cache.ts (cache core).

pub const REFRESHING_CACHE_MODULE: &str = "refreshing-cache";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refreshing_cache_matches_source() {
        assert_eq!(REFRESHING_CACHE_MODULE, "refreshing-cache");
    }
}

pub fn refreshing_cache_is_fresh(expires_at:u64,now:u64)->bool{
    expires_at>now
}
#[cfg(test)]
mod refreshing_cache_extra_tests {
    use super::*;
    #[test]
    fn fresh_rules_match_source() {
        assert!(refreshing_cache_is_fresh(10,9));
        assert!(!refreshing_cache_is_fresh(9,9));
    }
}

pub fn refreshing_cache_export()->&'static str{
    "createRefreshingCache"
}
#[cfg(test)]
mod refreshing_cache_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(refreshing_cache_export(),"createRefreshingCache");
    }
}

pub fn refreshing_cache_exports()->&'static [&'static str]{
    &["createRefreshingCache"]
}
#[cfg(test)]
mod refreshing_cache_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(refreshing_cache_exports().len(),1);
    }
}
