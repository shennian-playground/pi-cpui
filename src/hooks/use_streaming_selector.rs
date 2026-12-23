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
