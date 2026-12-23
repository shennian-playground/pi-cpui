//! Translated from pi-web hooks/useSessionModels.ts (timing core).

pub const MODELS_RETRY_DELAYS_MS: [u64; 3] = [2_000, 5_000, 10_000];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_models_matches_source() {
        assert_eq!(MODELS_RETRY_DELAYS_MS.len(), 3);
    }
}
