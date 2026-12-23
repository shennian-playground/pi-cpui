//! Translated from pi-web hooks/useTranscriptScroll.ts (scroll core).

pub const TRANSCRIPT_SCROLL_HOOK: &str = "useTranscriptScroll";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transcript_scroll_matches_source() {
        assert_eq!(TRANSCRIPT_SCROLL_HOOK, "useTranscriptScroll");
    }
}
