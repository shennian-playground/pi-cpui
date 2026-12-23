//! Translated from pi-web lib/session-stats.ts.

pub const MAX_SESSION_STATS_IDS: usize = 200;
pub const SESSION_STATS_BATCH_SIZE: usize = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TokenStats {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub total: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SessionFileStats {
    pub user_messages: u64,
    pub assistant_messages: u64,
    pub tool_calls: u64,
    pub tool_results: u64,
    pub total_messages: u64,
    pub tokens: TokenStats,
    pub cost: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Usage {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub cost_total: f64,
}

#[derive(Clone, Debug)]
pub struct StatsMessage {
    pub role: String,
    pub tool_call_blocks: u64,
    pub usage: Option<Usage>,
}

fn add_usage(stats: &mut SessionFileStats, usage: Option<Usage>) {
    let Some(usage) = usage else { return };
    stats.tokens.input += usage.input;
    stats.tokens.output += usage.output;
    stats.tokens.cache_read += usage.cache_read;
    stats.tokens.cache_write += usage.cache_write;
    stats.cost += usage.cost_total;
}

fn add_message(stats: &mut SessionFileStats, message: &StatsMessage) {
    stats.total_messages += 1;
    match message.role.as_str() {
        "user" => stats.user_messages += 1,
        "toolResult" => {
            stats.tool_results += 1;
            add_usage(stats, message.usage);
        }
        "assistant" => {
            stats.assistant_messages += 1;
            stats.tool_calls += message.tool_call_blocks;
            add_usage(stats, message.usage);
        }
        _ => {}
    }
}

fn finish(mut stats: SessionFileStats) -> SessionFileStats {
    stats.tokens.total =
        stats.tokens.input + stats.tokens.output + stats.tokens.cache_read + stats.tokens.cache_write;
    stats
}

pub fn compute_message_stats(messages: &[StatsMessage]) -> SessionFileStats {
    let mut stats = SessionFileStats::default();
    for message in messages {
        if message.role != "custom" {
            add_message(&mut stats, message);
        }
    }
    finish(stats)
}

pub fn merge_session_stats(
    file_stats: Option<SessionFileStats>,
    loaded: &[StatsMessage],
    current: &[StatsMessage],
) -> SessionFileStats {
    let current = compute_message_stats(current);
    let Some(file) = file_stats else { return current };
    let loaded = compute_message_stats(loaded);
    let delta = |now: u64, before: u64| now.saturating_sub(before);
    let mut tokens = TokenStats {
        input: file.tokens.input + delta(current.tokens.input, loaded.tokens.input),
        output: file.tokens.output + delta(current.tokens.output, loaded.tokens.output),
        cache_read: file.tokens.cache_read + delta(current.tokens.cache_read, loaded.tokens.cache_read),
        cache_write: file.tokens.cache_write + delta(current.tokens.cache_write, loaded.tokens.cache_write),
        total: 0,
    };
    tokens.total = tokens.input + tokens.output + tokens.cache_read + tokens.cache_write;
    SessionFileStats {
        user_messages: file.user_messages + delta(current.user_messages, loaded.user_messages),
        assistant_messages: file.assistant_messages + delta(current.assistant_messages, loaded.assistant_messages),
        tool_calls: file.tool_calls + delta(current.tool_calls, loaded.tool_calls),
        tool_results: file.tool_results + delta(current.tool_results, loaded.tool_results),
        total_messages: file.total_messages + delta(current.total_messages, loaded.total_messages),
        tokens,
        cost: file.cost + (current.cost - loaded.cost).max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stats_match_source() {
        let messages = vec![
            StatsMessage { role: "user".into(), tool_call_blocks: 0, usage: None },
            StatsMessage {
                role: "assistant".into(),
                tool_call_blocks: 2,
                usage: Some(Usage { input: 10, output: 5, cache_read: 1, cache_write: 2, cost_total: 0.5 }),
            },
        ];
        let stats = compute_message_stats(&messages);
        assert_eq!(stats.tokens.total, 18);
        assert_eq!(stats.tool_calls, 2);
        assert_eq!(merge_session_stats(None, &[], &messages), stats);
    }
}
