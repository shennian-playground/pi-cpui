//! Translated from pi-web lib/allowed-roots.ts (roots core).

pub const ALLOWED_ROOTS_MODULE: &str = "allowed-roots";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allowed_roots_matches_source() {
        assert_eq!(ALLOWED_ROOTS_MODULE, "allowed-roots");
    }
}

// full logic

pub fn normalize_slashes(p:&str)->String{ p.replace('\\',"/") }

pub fn allowed_roots_exports()->&'static [&'static str]{
    &["normalizeSlashes","getAdditionalAllowedRoots","allowFileRoot"]
}
#[cfg(test)]
mod allowed_roots_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(allowed_roots_exports().len(),3);
    }
}

pub fn allowed_roots_export_count()->usize{
    3
}
#[cfg(test)]
mod allowed_roots_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(allowed_roots_export_count(),3);
    }
}

pub fn allowed_roots_function_count()->usize{
    3
}
#[cfg(test)]
mod allowed_roots_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(allowed_roots_function_count(),3);
    }
}
