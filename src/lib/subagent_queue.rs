//! Translated from pi-web lib/subagent-queue.ts (session core).

pub const SUBAGENT_QUEUE_MODULE: &str = "subagent-queue";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_queue_matches_source() {
        assert_eq!(SUBAGENT_QUEUE_MODULE, "subagent-queue");
    }
}
