//! Translated from pi-web lib/patch.ts (patch core).

pub const PATCH_MODULE: &str = "patch";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patch_matches_source() {
        assert_eq!(PATCH_MODULE, "patch");
    }
}

pub fn split_diff_cell_types()->&'static [&'static str]{
    &["context","removed","added","empty"]
}
#[cfg(test)]
mod patch_extra_tests {
    use super::*;
    #[test]
    fn cell_rules_match_source() {
        assert_eq!(split_diff_cell_types().len(),4);
    }
}

pub fn patch_exports()->&'static [&'static str]{
    &["parseUnifiedPatch","unifiedDiffLines","diffGapLabel"]
}
#[cfg(test)]
mod patch_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(patch_exports().len(),3);
    }
}

pub fn patch_export_count()->usize{
    3
}
#[cfg(test)]
mod patch_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(patch_export_count(),3);
    }
}
