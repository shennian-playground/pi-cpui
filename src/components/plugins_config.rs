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

pub fn plugin_source_examples()->&'static [&'static str]{
    &["npm:@scope/pi-plugin","git:https://github.com/user/repo","/absolute/path/to/plugin"]
}
#[cfg(test)]
mod plugins_config_extra_tests {
    use super::*;
    #[test]
    fn example_rules_match_source() {
        assert_eq!(plugin_source_examples().len(),3);
    }
}
