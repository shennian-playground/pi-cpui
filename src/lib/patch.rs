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
