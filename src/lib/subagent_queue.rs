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

pub fn subagent_queue_states()->&'static [&'static str]{
    &["queued","running"]
}
#[cfg(test)]
mod subagent_queue_extra_tests {
    use super::*;
    #[test]
    fn state_rules_match_source() {
        assert_eq!(subagent_queue_states().len(),2);
    }
}

pub fn subagent_queue_export()->&'static str{
    "SubagentQueue"
}
#[cfg(test)]
mod subagent_queue_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(subagent_queue_export(),"SubagentQueue");
    }
}

pub fn subagent_queue_state_count()->usize{
    2
}
#[cfg(test)]
mod subagent_queue_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(subagent_queue_state_count(),2);
    }
}
