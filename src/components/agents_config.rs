//! Translated from pi-web components/AgentsConfig.tsx (numeric layout).

pub const AGENTS_FIELD_HEIGHT: f32 = 34.0;
pub const AGENTS_FIELD_RADIUS: f32 = 5.0;
pub const AGENTS_FIELD_SIZE: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agents_config_matches_source() {
        assert_eq!(AGENTS_FIELD_HEIGHT, 34.0);
    }
}
