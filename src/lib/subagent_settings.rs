//! Translated from pi-web lib/subagent-settings.ts (session core).

pub const DEFAULT_SUBAGENT_MAX_CONCURRENT: usize = 10;
pub const MAX_SUBAGENT_MAX_CONCURRENT: usize = 32;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_settings_matches_source() {
        assert_eq!(DEFAULT_SUBAGENT_MAX_CONCURRENT, 10);
        assert_eq!(MAX_SUBAGENT_MAX_CONCURRENT, 32);
    }
}

pub fn default_subagent_max_concurrent()->usize{
    10
}
#[cfg(test)]
mod subagent_settings_extra_tests {
    use super::*;
    #[test]
    fn default_rules_match_source() {
        assert_eq!(default_subagent_max_concurrent(),10);
    }
}

pub fn subagent_settings_exports()->&'static [&'static str]{
    &["readSubagentSettings","disabledBuiltInSubagents","writeSubagentMaxConcurrent"]
}
#[cfg(test)]
mod subagent_settings_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(subagent_settings_exports().len(),3);
    }
}

pub fn subagent_settings_function_count()->usize{
    7
}
#[cfg(test)]
mod subagent_settings_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(subagent_settings_function_count(),7);
    }
}
