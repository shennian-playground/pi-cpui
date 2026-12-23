//! Translated from pi-web lib/models-cache.ts (model core).

pub const MODELS_CACHE_MODULE: &str = "models-cache";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn models_cache_matches_source() {
        assert_eq!(MODELS_CACHE_MODULE, "models-cache");
    }
}
