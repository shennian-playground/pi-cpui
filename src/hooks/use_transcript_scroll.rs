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

pub fn transcript_follow_live_output(pending_scroll_to_user:bool,is_near_bottom:bool,frame_pending:bool)->bool{
    !pending_scroll_to_user && is_near_bottom && !frame_pending
}
pub const TRANSCRIPT_SCROLL_TO_MESSAGE_OFFSET: f64 = 16.0;
#[cfg(test)]
mod use_transcript_scroll_extra_tests {
    use super::*;
    #[test]
    fn follow_rules_match_source() {
        assert!(transcript_follow_live_output(false,true,false));
        assert!(!transcript_follow_live_output(true,true,false));
        assert!(!transcript_follow_live_output(false,false,false));
        assert!(!transcript_follow_live_output(false,true,true));
    }
}
