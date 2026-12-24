//! Translated from pi-web hooks/useSessionModels.ts (timing core).

pub const MODELS_RETRY_DELAYS_MS: [u64; 3] = [2_000, 5_000, 10_000];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_models_matches_source() {
        assert_eq!(MODELS_RETRY_DELAYS_MS.len(), 3);
    }
}

pub fn as_concrete_thinking_level(value:Option<&str>)->Option<&str>{
    match value {
        None|Some("")|Some("auto")=>None,
        other=>other,
    }
}
pub fn context_thinking_level(value:Option<&str>)->Option<&str>{
    match value {
        Some(level) if level!="off"=>as_concrete_thinking_level(Some(level)),
        _=>None,
    }
}
#[cfg(test)]
mod use_session_models_extra_tests {
    use super::*;
    #[test]
    fn thinking_rules_match_source() {
        assert_eq!(as_concrete_thinking_level(Some("auto")),None);
        assert_eq!(as_concrete_thinking_level(Some("high")),Some("high"));
        assert_eq!(context_thinking_level(Some("off")),None);
        assert_eq!(context_thinking_level(Some("medium")),Some("medium"));
    }
}
