//! Translated from pi-web hooks/useStreamingSelector.ts (selector core).

pub fn select_is_streaming(is_streaming: bool) -> bool {
    is_streaming
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streaming_selector_matches_source() {
        assert!(select_is_streaming(true));
    }
}

pub fn select_has_streaming_content(content_len:Option<usize>)->bool{
    content_len.is_some_and(|len|len>0)
}
#[cfg(test)]
mod use_streaming_selector_extra_tests {
    use super::*;
    #[test]
    fn selector_rules_match_source() {
        assert!(select_has_streaming_content(Some(1)));
        assert!(!select_has_streaming_content(Some(0)));
        assert!(!select_has_streaming_content(None));
    }
}
