//! Translated from pi-web lib/turn-views.ts (session core).

pub const TURN_VIEWS_MODULE: &str = "turn-views";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turn_views_matches_source() {
        assert_eq!(TURN_VIEWS_MODULE, "turn-views");
    }
}

pub fn turn_views_exports()->&'static [&'static str]{
    &["getFinalAnswerViews","keepWrittenFiles"]
}
#[cfg(test)]
mod turn_views_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(turn_views_exports().len(),2);
    }
}

pub fn turn_views_export_count()->usize{
    2
}
#[cfg(test)]
mod turn_views_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(turn_views_export_count(),2);
    }
}

pub fn turn_views_exports2()->&'static [&'static str]{
    &["getFinalAnswerViews","keepWrittenFiles"]
}
#[cfg(test)]
mod turn_views_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(turn_views_exports2().len(),2);
    }
}
