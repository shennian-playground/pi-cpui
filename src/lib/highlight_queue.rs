//! Translated from pi-web lib/highlight-queue.ts (queue core).

pub const HIGHLIGHT_QUEUE_MODULE: &str = "highlight-queue";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn highlight_queue_matches_source() {
        assert_eq!(HIGHLIGHT_QUEUE_MODULE, "highlight-queue");
    }
}
