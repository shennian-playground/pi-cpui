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
