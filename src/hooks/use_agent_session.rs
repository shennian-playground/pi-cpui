//! Translated from pi-web hooks/useAgentSession.ts (timing core).

pub const PROMPT_SETTLE_INITIAL_DELAY_MS: u64 = 800;
pub const PROMPT_SETTLE_POLL_MS: u64 = 600;
pub const PROMPT_SETTLE_MAX_MS: u64 = 20_000;
pub const AGENT_STATE_RECONCILE_MS: u64 = 15_000;
pub const BASH_STATE_RECONCILE_MS: u64 = 1_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_session_matches_source() {
        assert_eq!(PROMPT_SETTLE_POLL_MS, 600);
    }
}

pub fn normalize_queued_messages(steering:Option<Vec<String>>,follow_up:Option<Vec<String>>)->(Vec<String>,Vec<String>){
    (steering.unwrap_or_default(),follow_up.unwrap_or_default())
}
pub fn without_last_message<T:PartialEq>(messages:&[T],message:&T)->Vec<usize>{
    let last=messages.iter().rposition(|item|item==message);
    (0..messages.len()).filter(|index|Some(*index)!=last).collect()
}
#[cfg(test)]
mod use_agent_session_extra_tests {
    use super::*;
    #[test]
    fn queue_rules_match_source() {
        assert_eq!(normalize_queued_messages(None,Some(vec!["x".into()])),(Vec::<String>::new(),vec!["x".to_string()]));
        assert_eq!(without_last_message(&["a","b","a"],&"a"),vec![0,1]);
        assert_eq!(without_last_message(&["a","b"],&"z"),vec![0,1]);
    }
}
