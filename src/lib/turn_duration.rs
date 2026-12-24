//! Translated from pi-web lib/turn-duration.ts, function by function:
//! `recordedMs(value)` — a number that is finite and `>= 0`, else undefined;
//! `responseEnd(message)` — for an assistant message, `timestamp +
//! durationMs`, both recorded times, else undefined; `answersTurn(message)` —
//! an assistant message whose `stopReason` is `"stop"` or `"length"` (a reply
//! that answered the turn: a run that follows it was started later, e.g. by an
//! extension's message); `getTurnDurationMs(messages, anchorIdx, endIdx)` —
//! the start is the anchor's timestamp (undefined → undefined), raised to the
//! last recorded timestamp of the `custom` messages right after the anchor
//! (they opened the run with it); then over `(anchorIdx, endIdx)`: an
//! assistant message first settles a pending wait (`idle += max(0, nextRunAt -
//! answeredAt)` when both exist) and resets them, ends at its `responseEnd`
//! (`end` is the max, `lastResponseTimed` its definedness), and when it timed
//! and `answersTurn` sets `answeredAt = end`; a tool result raises `end` by its
//! timestamp; any other message while `answeredAt` is set raises `nextRunAt` by
//! its timestamp. Undefined when the last response was untimed or no end
//! exists; else `max(0, end - start - idle)`. `formatTurnDuration(ms)` — whole
//! seconds: `< 60` → `${s}s`; `< 60` minutes → `${m}m ${s}s`; else `${h}h
//! ${m % 60}m ${s}s` (14s, 3m 5s, 1h 2m 5s).

pub const MODULE: &str = "lib/turn-duration.ts";

/// The message roles the duration walk distinguishes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageRole {
    User,
    Assistant,
    ToolResult,
    Custom,
    Other,
}

/// The message fields the walk reads.
#[derive(Debug, Clone, PartialEq)]
pub struct DurationMessage {
    pub role: MessageRole,
    pub timestamp: Option<f64>,
    pub duration_ms: Option<f64>,
    pub stop_reason: Option<String>,
}

/// `recordedMs(value)`: a time pi recorded, or `None` when it is missing,
/// negative or not a finite number.
pub fn recorded_ms(value: Option<f64>) -> Option<f64> {
    match value {
        Some(value) if value.is_finite() && value >= 0.0 => Some(value),
        _ => None,
    }
}

fn role_is(role: &MessageRole, expected: &MessageRole) -> bool {
    std::mem::discriminant(role) == std::mem::discriminant(expected)
}

/// `responseEnd(message)`: an assistant message's request start plus the time
/// pi recorded for it (pi 1.1), else `None`.
pub fn response_end(message: &DurationMessage) -> Option<f64> {
    if !role_is(&message.role, &MessageRole::Assistant) {
        return None;
    }
    let start = recorded_ms(message.timestamp)?;
    let duration = recorded_ms(message.duration_ms)?;
    Some(start + duration)
}

/// `answersTurn(message)`: an assistant message whose `stopReason` is `stop` or
/// `length`.
pub fn answers_turn(message: &DurationMessage) -> bool {
    role_is(&message.role, &MessageRole::Assistant)
        && matches!(message.stop_reason.as_deref(), Some("stop") | Some("length"))
}

/// `getTurnDurationMs(messages, anchorIdx, endIdx)`: how long the finished
/// turn took, or `None` when its end is unknown.
pub fn get_turn_duration_ms(
    messages: &[DurationMessage],
    anchor_idx: usize,
    end_idx: usize,
) -> Option<f64> {
    let mut start = recorded_ms(messages.get(anchor_idx)?.timestamp)?;
    // The custom messages right after the anchor opened the run with it, so
    // the last of them is the start.
    let mut idx = anchor_idx + 1;
    while idx < end_idx
        && messages
            .get(idx)
            .map(|message| role_is(&message.role, &MessageRole::Custom))
            .unwrap_or(false)
    {
        if let Some(at) = recorded_ms(messages[idx].timestamp) {
            start = start.max(at);
        }
        idx += 1;
    }
    let mut end: Option<f64> = None;
    let mut last_response_timed = false;
    let mut idle = 0.0;
    let mut answered_at: Option<f64> = None;
    let mut next_run_at: Option<f64> = None;
    for idx in (anchor_idx + 1)..end_idx {
        let Some(message) = messages.get(idx) else {
            break;
        };
        if role_is(&message.role, &MessageRole::Assistant) {
            if let (Some(answered), Some(next_run)) = (answered_at, next_run_at) {
                idle += (next_run - answered).max(0.0);
            }
            answered_at = None;
            next_run_at = None;
            let ended = response_end(message);
            last_response_timed = ended.is_some();
            if let Some(ended) = ended {
                end = Some(end.map(|current| current.max(ended)).unwrap_or(ended));
            }
            if ended.is_some() && answers_turn(message) {
                answered_at = end;
            }
        } else if role_is(&message.role, &MessageRole::ToolResult) {
            if let Some(ended) = recorded_ms(message.timestamp) {
                end = Some(end.map(|current| current.max(ended)).unwrap_or(ended));
            }
        } else if answered_at.is_some() {
            if let Some(at) = recorded_ms(message.timestamp) {
                next_run_at = Some(next_run_at.map(|current| current.max(at)).unwrap_or(at));
            }
        }
    }
    if !last_response_timed || end.is_none() {
        return None;
    }
    let end = end.unwrap();
    Some((end - start - idle).max(0.0))
}

/// `formatTurnDuration(ms)`: 14s, then 3m 5s, then 1h 2m 5s.
pub fn format_turn_duration(ms: f64) -> String {
    let total_seconds = (ms / 1000.0).floor().max(0.0) as i64;
    if total_seconds < 60 {
        return format!("{total_seconds}s");
    }
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    if minutes < 60 {
        return format!("{minutes}m {seconds}s");
    }
    format!("{}h {}m {seconds}s", minutes / 60, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(role: MessageRole, timestamp: Option<f64>) -> DurationMessage {
        DurationMessage {
            role,
            timestamp,
            duration_ms: None,
            stop_reason: None,
        }
    }

    fn assistant(
        timestamp: Option<f64>,
        duration_ms: Option<f64>,
        stop_reason: Option<&str>,
    ) -> DurationMessage {
        DurationMessage {
            role: MessageRole::Assistant,
            timestamp,
            duration_ms,
            stop_reason: stop_reason.map(str::to_string),
        }
    }

    #[test]
    fn the_recorded_time_rule_matches_source() {
        assert_eq!(recorded_ms(Some(5.0)), Some(5.0));
        assert_eq!(recorded_ms(Some(-1.0)), None);
        assert_eq!(recorded_ms(Some(f64::NAN)), None);
        assert_eq!(recorded_ms(Some(f64::INFINITY)), None);
        assert_eq!(recorded_ms(None), None);
    }

    #[test]
    fn the_response_end_needs_an_assistant_with_both_times() {
        let msg = assistant(Some(100.0), Some(50.0), Some("stop"));
        assert_eq!(response_end(&msg), Some(150.0));
        // A user message has no end.
        assert_eq!(response_end(&message(MessageRole::User, Some(100.0))), None);
        // Missing duration: no end.
        assert_eq!(response_end(&assistant(Some(100.0), None, Some("stop"))), None);
        // Negative duration is not recorded.
        assert_eq!(
            response_end(&assistant(Some(100.0), Some(-5.0), Some("stop"))),
            None
        );
    }

    #[test]
    fn the_answers_turn_rule_matches_source() {
        assert!(answers_turn(&assistant(None, None, Some("stop"))));
        assert!(answers_turn(&assistant(None, None, Some("length"))));
        // A tool-use reply, an aborted one and a user message do not answer.
        assert!(!answers_turn(&assistant(None, None, Some("toolUse"))));
        assert!(!answers_turn(&assistant(None, None, Some("aborted"))));
        assert!(!answers_turn(&assistant(None, None, None)));
        assert!(!answers_turn(&message(MessageRole::User, None)));
    }

    #[test]
    fn a_simple_turn_runs_from_user_to_answer() {
        // User at 0, assistant starts at 100 and runs 50: the turn took 150.
        let messages = vec![
            message(MessageRole::User, Some(0.0)),
            assistant(Some(100.0), Some(50.0), Some("stop")),
        ];
        assert_eq!(get_turn_duration_ms(&messages, 0, 2), Some(150.0));
    }

    #[test]
    fn an_anchor_without_a_time_answers_none() {
        let messages = vec![
            message(MessageRole::User, None),
            assistant(Some(100.0), Some(50.0), Some("stop")),
        ];
        assert_eq!(get_turn_duration_ms(&messages, 0, 2), None);
    }

    #[test]
    fn the_custom_messages_after_the_anchor_open_the_run() {
        // The hidden custom message came at 30, later than the anchor (0).
        let messages = vec![
            message(MessageRole::User, Some(0.0)),
            message(MessageRole::Custom, Some(20.0)),
            message(MessageRole::Custom, Some(30.0)),
            assistant(Some(100.0), Some(50.0), Some("stop")),
        ];
        // Start is 30, end is 150.
        assert_eq!(get_turn_duration_ms(&messages, 0, 4), Some(120.0));
    }

    #[test]
    fn a_later_extension_run_is_subtracted_as_idle() {
        // The answer ended at 150 (answers the turn). A custom message at 200
        // started another run (the run's start is that message's time, not the
        // next request's 300); the next assistant ended at 350.
        // Idle = 200 - 150 = 50; the turn is 350 - 0 - 50 = 300.
        let messages = vec![
            message(MessageRole::User, Some(0.0)),
            assistant(Some(100.0), Some(50.0), Some("stop")),
            message(MessageRole::Custom, Some(200.0)),
            assistant(Some(300.0), Some(50.0), Some("stop")),
        ];
        assert_eq!(get_turn_duration_ms(&messages, 0, 4), Some(300.0));
    }

    #[test]
    fn a_tool_result_extends_the_end() {
        // The assistant used a tool (no answer), then the tool result ended
        // at 400: the turn ends at 400.
        let messages = vec![
            message(MessageRole::User, Some(0.0)),
            assistant(Some(100.0), Some(50.0), Some("toolUse")),
            message(MessageRole::ToolResult, Some(400.0)),
        ];
        assert_eq!(get_turn_duration_ms(&messages, 0, 3), Some(400.0));
    }

    #[test]
    fn an_untimed_last_response_answers_none() {
        // The last assistant message has no durationMs: its timestamp is when
        // it started, so the turn's end is unknown.
        let messages = vec![
            message(MessageRole::User, Some(0.0)),
            assistant(Some(100.0), Some(50.0), Some("stop")),
            message(MessageRole::ToolResult, Some(200.0)),
            assistant(Some(300.0), None, Some("stop")),
        ];
        assert_eq!(get_turn_duration_ms(&messages, 0, 4), None);
    }

    #[test]
    fn the_turn_length_formats_like_source() {
        assert_eq!(format_turn_duration(14_000.0), "14s");
        assert_eq!(format_turn_duration(14_999.0), "14s");
        assert_eq!(format_turn_duration(185_000.0), "3m 5s");
        assert_eq!(format_turn_duration(3_725_000.0), "1h 2m 5s");
        // Negative time is floored to zero seconds.
        assert_eq!(format_turn_duration(-5_000.0), "0s");
        assert_eq!(format_turn_duration(0.0), "0s");
    }
}
