//! Translated from pi-web app/api/models/default/route.ts (route core).

pub const ROUTE: &str = "app/api/models/default/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn models_default_edit_valid(provider:Option<&str>,model_id:Option<&str>,thinking_valid:Option<bool>)->bool{
    let model_ok=match (provider,model_id) {
        (None,None)=>false,
        (Some(provider),Some(model_id))=>!provider.is_empty() && !model_id.is_empty(),
        _=>return false,
    };
    match thinking_valid {
        Some(false)=>false,
        Some(true)=>true,
        None=>model_ok,
    }
}
#[cfg(test)]
mod api_models_default_extra_tests {
    use super::*;
    #[test]
    fn default_rules_match_source() {
        assert!(models_default_edit_valid(Some("p"),Some("m"),None));
        assert!(!models_default_edit_valid(Some("p"),None,None));
        assert!(models_default_edit_valid(None,None,Some(true)));
        assert!(!models_default_edit_valid(None,None,None));
    }
}
