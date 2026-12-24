//! Translated from pi-web lib/session-stats.ts, function by function.
//!
//! Usage and message totals for one session file: the stats popover's numbers and
//! the agent switcher's per-agent rows. `AgentMessage`/`SessionEntry` become the
//! structs below (the fields these totals read).

/// `SessionFileStats["tokens"]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TokenCounts {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub total: f64,
}

/// `interface SessionFileStats`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SessionFileStats {
    pub user_messages: f64,
    pub assistant_messages: f64,
    pub tool_calls: f64,
    pub tool_results: f64,
    pub total_messages: f64,
    pub tokens: TokenCounts,
    pub cost: f64,
}

/// Most session ids one `POST /api/sessions/stats` takes; the agent switcher sends
/// a larger family in batches.
pub const MAX_SESSION_STATS_IDS: usize = 200;

/// Sessions the stats route reads before it yields the event loop to other
/// requests.
pub const SESSION_STATS_BATCH_SIZE: usize = 20;

/// `AgentUsage`: what one call was billed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AgentUsage {
    pub input: Option<f64>,
    pub output: Option<f64>,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
    /// `usage.cost?.total`.
    pub cost_total: Option<f64>,
}

/// A content block of a message, as far as the tool-call count reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatsContentBlock {
    pub block_type: Option<String>,
}

/// A message as pi stores it (`SessionMessageEntry["message"]` / `AgentMessage`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatsMessage {
    pub role: String,
    /// `content` when it is an array of blocks; `None` for a plain string or absent.
    pub content: Option<Vec<StatsContentBlock>>,
    pub usage: Option<AgentUsage>,
}

/// A session entry as these totals read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatsEntry {
    pub entry_type: String,
    pub usage: Option<AgentUsage>,
    pub message: Option<StatsMessage>,
}

fn empty_stats() -> SessionFileStats {
    SessionFileStats::default()
}

fn add_usage(stats: &mut SessionFileStats, usage: Option<&AgentUsage>) {
    let Some(usage) = usage else { return };
    stats.tokens.input += usage.input.unwrap_or(0.0);
    stats.tokens.output += usage.output.unwrap_or(0.0);
    stats.tokens.cache_read += usage.cache_read.unwrap_or(0.0);
    stats.tokens.cache_write += usage.cache_write.unwrap_or(0.0);
    stats.cost += usage.cost_total.unwrap_or(0.0);
}

/// `addMessage()`: like the SDK, every message entry counts toward the total,
/// including the transcript system messages that hold the prompt and tool loadout.
fn add_message(stats: &mut SessionFileStats, message: &StatsMessage) {
    stats.total_messages += 1.0;
    match message.role.as_str() {
        "user" => {
            stats.user_messages += 1.0;
        }
        "toolResult" => {
            stats.tool_results += 1.0;
            add_usage(stats, message.usage.as_ref());
        }
        "assistant" => {
            stats.assistant_messages += 1.0;
            if let Some(content) = &message.content {
                stats.tool_calls += content
                    .iter()
                    .filter(|block| block.block_type.as_deref() == Some("toolCall"))
                    .count() as f64;
            }
            add_usage(stats, message.usage.as_ref());
        }
        _ => {}
    }
}

fn finish_stats(mut stats: SessionFileStats) -> SessionFileStats {
    stats.tokens.total = stats.tokens.input
        + stats.tokens.output
        + stats.tokens.cache_read
        + stats.tokens.cache_write;
    stats
}

fn compute_message_stats(messages: &[StatsMessage]) -> SessionFileStats {
    let mut stats = empty_stats();
    for message in messages {
        if message.role != "custom" {
            add_message(&mut stats, message);
        }
    }
    finish_stats(stats)
}

fn delta(now: f64, before: f64) -> f64 {
    (now - before).max(0.0)
}

/// `mergeSessionStats()`: the file's totals plus whatever the loaded window grew
/// by since it was read.
pub fn merge_session_stats(
    file_stats: Option<&SessionFileStats>,
    loaded_messages: &[StatsMessage],
    current_messages: &[StatsMessage],
) -> SessionFileStats {
    let current = compute_message_stats(current_messages);
    let Some(file_stats) = file_stats else {
        return current;
    };
    let loaded = compute_message_stats(loaded_messages);
    let tokens = TokenCounts {
        input: file_stats.tokens.input + delta(current.tokens.input, loaded.tokens.input),
        output: file_stats.tokens.output + delta(current.tokens.output, loaded.tokens.output),
        cache_read: file_stats.tokens.cache_read
            + delta(current.tokens.cache_read, loaded.tokens.cache_read),
        cache_write: file_stats.tokens.cache_write
            + delta(current.tokens.cache_write, loaded.tokens.cache_write),
        total: 0.0,
    };
    let tokens = TokenCounts {
        total: tokens.input + tokens.output + tokens.cache_read + tokens.cache_write,
        ..tokens
    };
    SessionFileStats {
        user_messages: file_stats.user_messages
            + delta(current.user_messages, loaded.user_messages),
        assistant_messages: file_stats.assistant_messages
            + delta(current.assistant_messages, loaded.assistant_messages),
        tool_calls: file_stats.tool_calls + delta(current.tool_calls, loaded.tool_calls),
        tool_results: file_stats.tool_results + delta(current.tool_results, loaded.tool_results),
        total_messages: file_stats.total_messages
            + delta(current.total_messages, loaded.total_messages),
        tokens,
        cost: file_stats.cost + delta(current.cost, loaded.cost),
    }
}

/// `computeSessionStats()`: aggregate usage across ALL entries in a session file.
///
/// Mirrors the SDK's `AgentSession.getSessionStats()`: besides assistant (and
/// tool-result) messages, this also counts usage recorded on compaction,
/// branch-summary and `usage` entries (prompt-cache warming, which is billed but
/// never enters model context). Compaction only appends a summary entry — the
/// summarized history stays in the file — so these totals grow monotonically for
/// the life of the session.
pub fn compute_session_stats(entries: &[StatsEntry]) -> SessionFileStats {
    let mut stats = empty_stats();
    for entry in entries {
        if entry.entry_type == "compaction"
            || entry.entry_type == "branch_summary"
            || entry.entry_type == "usage"
        {
            add_usage(&mut stats, entry.usage.as_ref());
            continue;
        }
        if entry.entry_type != "message" {
            continue;
        }
        if let Some(message) = &entry.message {
            add_message(&mut stats, message);
        }
    }
    finish_stats(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(role: &str, usage: Option<AgentUsage>, tool_calls: usize) -> StatsMessage {
        StatsMessage {
            role: role.into(),
            content: if tool_calls == 0 && role != "assistant" {
                None
            } else {
                Some(
                    (0..tool_calls)
                        .map(|_| StatsContentBlock {
                            block_type: Some("toolCall".into()),
                        })
                        .chain(std::iter::once(StatsContentBlock {
                            block_type: Some("text".into()),
                        }))
                        .collect(),
                )
            },
            usage,
        }
    }

    fn entry(entry_type: &str, usage: Option<AgentUsage>) -> StatsEntry {
        StatsEntry {
            entry_type: entry_type.into(),
            usage,
            message: None,
        }
    }

    #[test]
    fn messages_count_by_role_and_tool_calls() {
        let messages = vec![
            message("user", None, 0),
            message(
                "assistant",
                Some(AgentUsage {
                    input: Some(100.0),
                    output: Some(20.0),
                    cache_read: Some(5.0),
                    cache_write: None,
                    cost_total: Some(0.5),
                }),
                2,
            ),
            message(
                "toolResult",
                Some(AgentUsage {
                    input: Some(10.0),
                    ..Default::default()
                }),
                0,
            ),
            message("custom", None, 0),
        ];
        let stats = compute_session_stats(
            &messages
                .iter()
                .map(|message| StatsEntry {
                    entry_type: "message".into(),
                    usage: None,
                    message: Some(message.clone()),
                })
                .collect::<Vec<_>>(),
        );
        assert_eq!(stats.user_messages, 1.0);
        assert_eq!(stats.assistant_messages, 1.0);
        assert_eq!(stats.tool_results, 1.0);
        assert_eq!(stats.tool_calls, 2.0);
        // `computeSessionStats()` counts every message entry, `custom` included
        // (`computeMessageStats()`, which mergeSessionStats() uses, is the one that
        // skips them).
        assert_eq!(stats.total_messages, 4.0);
        assert_eq!(stats.tokens.input, 110.0);
        assert_eq!(stats.tokens.output, 20.0);
        assert_eq!(stats.tokens.cache_read, 5.0);
        assert_eq!(stats.tokens.total, 135.0);
        assert_eq!(stats.cost, 0.5);
    }

    #[test]
    fn compaction_and_usage_entries_add_billed_usage_only() {
        let entries = vec![
            entry(
                "compaction",
                Some(AgentUsage {
                    input: Some(7.0),
                    cost_total: Some(0.1),
                    ..Default::default()
                }),
            ),
            entry(
                "branch_summary",
                Some(AgentUsage {
                    output: Some(3.0),
                    ..Default::default()
                }),
            ),
            entry(
                "usage",
                Some(AgentUsage {
                    cache_write: Some(2.0),
                    ..Default::default()
                }),
            ),
            entry("session", Some(AgentUsage {
                input: Some(999.0),
                ..Default::default()
            })),
        ];
        let stats = compute_session_stats(&entries);
        assert_eq!(stats.total_messages, 0.0);
        assert_eq!(stats.tokens.input, 7.0);
        assert_eq!(stats.tokens.output, 3.0);
        assert_eq!(stats.tokens.cache_write, 2.0);
        assert_eq!(stats.tokens.total, 12.0);
        assert_eq!(stats.cost, 0.1);
    }

    #[test]
    fn merging_adds_only_what_the_window_grew_by() {
        let file = SessionFileStats {
            user_messages: 2.0,
            assistant_messages: 2.0,
            tool_calls: 1.0,
            tool_results: 1.0,
            total_messages: 4.0,
            tokens: TokenCounts {
                input: 100.0,
                output: 50.0,
                cache_read: 0.0,
                cache_write: 0.0,
                total: 150.0,
            },
            cost: 1.0,
        };
        let loaded = vec![message("user", None, 0), message("assistant", None, 0)];
        let current = vec![
            message("user", None, 0),
            message("assistant", None, 0),
            message("user", None, 0),
        ];
        let merged = merge_session_stats(Some(&file), &loaded, &current);
        assert_eq!(merged.user_messages, 3.0);
        assert_eq!(merged.assistant_messages, 2.0);
        assert_eq!(merged.total_messages, 5.0);
        assert_eq!(merged.tokens.total, 150.0);

        // A shrunk window never subtracts.
        let merged = merge_session_stats(Some(&file), &current, &loaded);
        assert_eq!(merged.total_messages, 4.0);

        // No file stats: the window's own totals.
        let merged = merge_session_stats(None, &loaded, &current);
        assert_eq!(merged.total_messages, 3.0);
    }

    #[test]
    fn the_batch_sizes_match_the_source() {
        assert_eq!(MAX_SESSION_STATS_IDS, 200);
        assert_eq!(SESSION_STATS_BATCH_SIZE, 20);
    }
}
