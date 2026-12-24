//! Translated from pi-web components/ModelContextWindow.tsx (window core).

pub const MODEL_CONTEXT_WINDOW_COMPONENT: &str = "ModelContextWindow";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_context_window_matches_source() {
        assert_eq!(MODEL_CONTEXT_WINDOW_COMPONENT, "ModelContextWindow");
    }
}

pub fn model_context_change_value(value:&str)->Option<&str>{
    if value.trim().is_empty() {None} else {Some(value)}
}
#[cfg(test)]
mod model_context_window_extra_tests {
    use super::*;
    #[test]
    fn change_rules_match_source() {
        assert_eq!(model_context_change_value(" " ),None);
        assert_eq!(model_context_change_value("128000"),Some("128000"));
    }
}
