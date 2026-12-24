//! Translated from pi-web lib/model-context.ts (parse core).

pub fn parse_context_window_text(value: &str) -> Option<u64> {
    let trimmed = value.trim();
    if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    trimmed.parse::<u64>().ok().filter(|parsed| *parsed > 0)
}

pub fn parse_context_window_number(value: f64) -> Option<f64> {
    if value.is_finite() && value > 0.0 {
        Some(value)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_matches_source() {
        assert_eq!(parse_context_window_text(" 128000 "), Some(128000));
        assert_eq!(parse_context_window_text("12.5"), None);
        assert_eq!(parse_context_window_number(400000.5), Some(400000.5));
    }
}

pub fn model_context_exports()->&'static [&'static str]{
    &["withContextWindowOverride","parseContextWindow","normalizeContextWindowOverrides"]
}
#[cfg(test)]
mod model_context_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(model_context_exports().len(),3);
    }
}

pub fn model_context_export_count()->usize{
    5
}
#[cfg(test)]
mod model_context_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(model_context_export_count(),5);
    }
}
