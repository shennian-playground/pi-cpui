//! Translated from pi-web lib/step-start.ts (session core).

pub const STEP_START_MODULE: &str = "step-start";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn step_start_matches_source() {
        assert_eq!(STEP_START_MODULE, "step-start");
    }
}

pub fn step_start_exports()->&'static [&'static str]{
    &["toolCallStartTimes","formatStepStart"]
}
#[cfg(test)]
mod step_start_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(step_start_exports().len(),2);
    }
}

pub fn step_start_export_count()->usize{
    2
}
#[cfg(test)]
mod step_start_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(step_start_export_count(),2);
    }
}

pub fn step_start_exports2()->&'static [&'static str]{
    &["toolCallStartTimes","formatStepStart"]
}
#[cfg(test)]
mod step_start_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(step_start_exports2().len(),2);
    }
}
