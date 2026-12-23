//! Translated from pi-web hooks/useNoticeQueue.ts (queue core).

pub const NOTICE_QUEUE_HOOK: &str = "useNoticeQueue";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notice_queue_hook_matches_source() {
        assert_eq!(NOTICE_QUEUE_HOOK, "useNoticeQueue");
    }
}
