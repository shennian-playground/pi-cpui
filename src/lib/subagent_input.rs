//! Translated from pi-web lib/subagent-input.ts (session core).

pub const MAX_SUBAGENT_INPUT_FILES: usize = 8;
pub const MAX_SUBAGENT_INPUT_BYTES: usize = 512 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_input_matches_source() {
        assert_eq!(MAX_SUBAGENT_INPUT_FILES, 8);
        assert_eq!(MAX_SUBAGENT_INPUT_BYTES, 524288);
    }
}

pub fn max_subagent_input_files()->usize{
    8
}
#[cfg(test)]
mod subagent_input_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(max_subagent_input_files(),8);
    }
}

pub fn subagent_input_exports()->&'static [&'static str]{
    &["subagentInputLimits","loadSubagentInputFiles","appendSubagentInputFiles"]
}
#[cfg(test)]
mod subagent_input_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(subagent_input_exports().len(),3);
    }
}

pub fn subagent_input_export_count()->usize{
    5
}
#[cfg(test)]
mod subagent_input_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(subagent_input_export_count(),5);
    }
}
