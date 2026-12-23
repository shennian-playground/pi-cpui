//! Translated from pi-web components/PluginsConfig.tsx (numeric layout).

pub const PLUGINS_GROUP_GAP: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plugins_config_matches_source() {
        assert_eq!(PLUGINS_GROUP_GAP, 12.0);
    }
}
