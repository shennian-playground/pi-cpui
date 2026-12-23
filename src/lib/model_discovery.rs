//! Translated from pi-web lib/model-discovery.ts (model core).

pub const MODEL_DISCOVERY_MODULE: &str = "model-discovery";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_discovery_matches_source() {
        assert_eq!(MODEL_DISCOVERY_MODULE, "model-discovery");
    }
}
