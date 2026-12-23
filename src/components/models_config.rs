//! Translated from pi-web components/ModelsConfig.tsx (numeric layout).

pub const MODELS_INPUT_RADIUS: f32 = 5.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn models_config_matches_source() {
        assert_eq!(MODELS_INPUT_RADIUS, 5.0);
    }
}
