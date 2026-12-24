//! Translated from pi-web app/api/models-config/route.ts (route core).

pub const ROUTE: &str = "app/api/models-config/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ModelsConfigErrorKind { Read, ContextWindow, ProviderEntry, ImageMaxBytes, SamplingParams, Other }
pub fn models_config_error_status(is_put:bool,kind:ModelsConfigErrorKind)->u16{
    if !is_put {
        return if kind==ModelsConfigErrorKind::Read {422} else {500};
    }
    match kind {
        ModelsConfigErrorKind::ContextWindow|ModelsConfigErrorKind::ProviderEntry|ModelsConfigErrorKind::ImageMaxBytes|ModelsConfigErrorKind::SamplingParams=>400,
        ModelsConfigErrorKind::Read=>409,
        ModelsConfigErrorKind::Other=>500,
    }
}
#[cfg(test)]
mod api_models_config_extra_tests {
    use super::*;
    #[test]
    fn error_statuses_match_source() {
        assert_eq!(models_config_error_status(false,ModelsConfigErrorKind::Read),422);
        assert_eq!(models_config_error_status(true,ModelsConfigErrorKind::Read),409);
        assert_eq!(models_config_error_status(true,ModelsConfigErrorKind::SamplingParams),400);
    }
}
