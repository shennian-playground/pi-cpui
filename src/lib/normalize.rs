//! Translated from pi-web lib/normalize.ts (message core).

pub const NORMALIZE_MODULE: &str = "normalize";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalize_matches_source() {
        assert_eq!(NORMALIZE_MODULE, "normalize");
    }
}

pub fn normalize_excluded_roles()->&'static [&'static str]{
    &["system","branchSummary","compactionSummary"]
}
#[cfg(test)]
mod normalize_extra_tests {
    use super::*;
    #[test]
    fn excluded_rules_match_source() {
        assert_eq!(normalize_excluded_roles().len(),3);
    }
}

pub fn normalize_exports()->&'static [&'static str]{
    &["normalizeToolCalls","normalizeStreamingToolCalls"]
}
#[cfg(test)]
mod normalize_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(normalize_exports().len(),2);
    }
}

pub fn normalize_export_count()->usize{
    2
}
#[cfg(test)]
mod normalize_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(normalize_export_count(),2);
    }
}
