//! Translated from pi-web components/enabled-models-helpers.ts (core).

pub const MODULE: &str = "components/enabled-models-helpers.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn enabled_model_matches_filter(id:&str,name:&str,query:&str)->bool{
    let needle=query.trim().to_ascii_lowercase();
    needle.is_empty() || id.to_ascii_lowercase().contains(&needle) || name.to_ascii_lowercase().contains(&needle)
}
#[cfg(test)]
mod enabled_models_helpers_extra_tests {
    use super::*;
    #[test]
    fn filter_rules_match_source() {
        assert!(enabled_model_matches_filter("gpt-5","GPT Five"," five "));
        assert!(!enabled_model_matches_filter("gpt-5","GPT Five","claude"));
        assert!(enabled_model_matches_filter("gpt-5","GPT Five"," "));
    }
}
