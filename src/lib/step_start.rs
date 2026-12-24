//! Translated from pi-web lib/step-start.ts, function by function:
//! `toolCallStartTimes(message, toolResults)` — when each of a message's tool
//! calls started (#2134), from what the session file keeps: a result's
//! `timestamp` (when pi created it) and `durationMs` (its `execute()`, pi 1.1).
//! Calls that run in parallel (pi's default `toolExecution`) all start
//! together, but pi creates their result messages only once the whole batch
//! ends, so `timestamp - durationMs` is right only for the slowest call, and
//! puts every other one later by the difference; a sequential call's result is
//! created as it ends, so it cannot follow the previous result sooner than its
//! own run took; a result that does is part of the previous one's batch, and
//! the batch's calls share its earliest start. A result without `durationMs`
//! (older pi) falls back to the message's `timestamp`, when its request
//! started, and closes the batch. A call without a result has no start here.
//! `formatStepStart(ms, now)` — a step's start as its duration label's title:
//! to the second (`hour: "2-digit", minute: "2-digit", second: "2-digit"`,
//! empty locale list), with the date (`month: "short", day: "numeric"`, and
//! `year: "numeric"` only when the year differs) on another day.
//!
//! TODO(untranslated): `Date`/`toLocaleTimeString`/`toLocaleDateString` — the
//! locale formatting; the `today` comparison (same year, month and day), the
//! option shapes and the date + " " + time join are here.

pub const MODULE: &str = "lib/step-start.ts";

/// `recordedMs(value)` (lib/turn-duration.ts): a time pi recorded, or `None`
/// when it is missing, negative or not finite.
pub fn recorded_ms(value: Option<f64>) -> Option<f64> {
    match value {
        Some(value) if value.is_finite() && value >= 0.0 => Some(value),
        _ => None,
    }
}

/// A content block as `toolCallStartTimes` reads it: only tool calls matter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentBlock {
    ToolCall { tool_call_id: String },
    Other,
}

/// The assistant message fields the function reads.
#[derive(Debug, Clone, PartialEq)]
pub struct StartMessage {
    pub content: Vec<ContentBlock>,
    pub timestamp: Option<f64>,
}

/// The tool result fields the function reads.
#[derive(Debug, Clone, PartialEq)]
pub struct StartToolResult {
    pub timestamp: Option<f64>,
    pub duration_ms: Option<f64>,
}

/// `toolCallStartTimes(message, toolResults)`: each tool call's start time,
/// in call order, keyed by tool-call id.
pub fn tool_call_start_times(
    message: &StartMessage,
    tool_results: Option<&[(String, StartToolResult)]>,
) -> Vec<(String, f64)> {
    let mut starts: Vec<(String, f64)> = Vec::new();
    let Some(tool_results) = tool_results else {
        return starts;
    };
    let message_start = recorded_ms(message.timestamp);
    let mut batch: Vec<String> = Vec::new();
    let mut batch_start = f64::INFINITY;
    let mut previous_end: Option<f64> = None;

    let close_batch = |batch: &mut Vec<String>, batch_start: &mut f64, starts: &mut Vec<(String, f64)>| {
        for id in batch.drain(..) {
            starts.push((id, *batch_start));
        }
        *batch_start = f64::INFINITY;
    };

    for block in &message.content {
        let ContentBlock::ToolCall { tool_call_id } = block else {
            continue;
        };
        let Some(result) = tool_results
            .iter()
            .find(|(id, _)| id == tool_call_id)
            .map(|(_, result)| result)
        else {
            continue;
        };
        let end = recorded_ms(result.timestamp);
        let duration = recorded_ms(result.duration_ms);
        match (end, duration) {
            (Some(end), Some(duration)) => {
                if previous_end.map(|prev| end - prev >= duration).unwrap_or(true) {
                    close_batch(&mut batch, &mut batch_start, &mut starts);
                }
                batch.push(tool_call_id.clone());
                batch_start = batch_start.min(end - duration);
                previous_end = Some(end);
            }
            _ => {
                close_batch(&mut batch, &mut batch_start, &mut starts);
                previous_end = None;
                if let Some(message_start) = message_start {
                    starts.push((tool_call_id.clone(), message_start));
                }
            }
        }
    }
    close_batch(&mut batch, &mut batch_start, &mut starts);
    starts
}

/// The date parts `formatStepStart` compares and formats (a `Date` read in
/// local time).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// `today`: same year, month and day in local time.
pub fn is_same_local_day(date: &LocalDate, now: &LocalDate) -> bool {
    date.year == now.year && date.month == now.month && date.day == now.day
}

/// The shape of `formatStepStart`'s answer: the date string when the day
/// differs (with the year only when the year differs) and the time string, or
/// `None` for "today".
pub struct StepStartLayout {
    pub same_day: bool,
    pub include_year: bool,
}

impl StepStartLayout {
    pub fn for_dates(date: &LocalDate, now: &LocalDate) -> Self {
        StepStartLayout {
            same_day: is_same_local_day(date, now),
            // `year: d.getFullYear() !== now.getFullYear() ? "numeric" : undefined`
            include_year: date.year != now.year,
        }
    }
}

/// The month abbreviations `toLocaleDateString([], { month: "short" })`
/// produces in an English locale (`Jan` … `Dec`).
pub const MONTH_ABBR: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `formatStepStart(ms, now)`: `"HH:MM:SS"` today, else `"Mon D HH:MM:SS"`,
/// with the year before the time when the year differs. The locale-dependent
/// pieces are formatted here in the English shape the source's tests read.
pub fn format_step_start(date: &LocalDate, now: &LocalDate) -> String {
    let layout = StepStartLayout::for_dates(date, now);
    let time = format!(
        "{:02}:{:02}:{:02}",
        date.hour, date.minute, date.second
    );
    if layout.same_day {
        return time;
    }
    let month = MONTH_ABBR
        .get(date.month.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("");
    let date_part = if layout.include_year {
        format!("{month} {} {}", date.day, date.year)
    } else {
        format!("{month} {}", date.day)
    };
    format!("{date_part} {time}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(id: &str) -> ContentBlock {
        ContentBlock::ToolCall {
            tool_call_id: id.to_string(),
        }
    }

    fn result(timestamp: Option<f64>, duration_ms: Option<f64>) -> StartToolResult {
        StartToolResult {
            timestamp,
            duration_ms,
        }
    }

    fn find<'a>(starts: &'a [(String, f64)], id: &str) -> Option<f64> {
        starts
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, start)| *start)
    }

    #[test]
    fn the_recorded_time_rule_matches_source() {
        assert_eq!(recorded_ms(Some(0.0)), Some(0.0));
        assert_eq!(recorded_ms(Some(1000.0)), Some(1000.0));
        assert_eq!(recorded_ms(Some(-1.0)), None);
        assert_eq!(recorded_ms(Some(f64::NAN)), None);
        assert_eq!(recorded_ms(Some(f64::INFINITY)), None);
        assert_eq!(recorded_ms(None), None);
    }

    #[test]
    fn no_results_at_all_answers_an_empty_map() {
        let message = StartMessage {
            content: vec![call("a")],
            timestamp: Some(100.0),
        };
        assert!(tool_call_start_times(&message, None).is_empty());
    }

    #[test]
    fn a_call_without_a_result_has_no_start() {
        let message = StartMessage {
            content: vec![call("a"), call("b")],
            timestamp: Some(100.0),
        };
        let results = vec![("a".to_string(), result(Some(1000.0), Some(200.0)))];
        let starts = tool_call_start_times(&message, Some(&results));
        assert_eq!(starts.len(), 1);
        assert_eq!(find(&starts, "a"), Some(800.0));
        assert_eq!(find(&starts, "b"), None);
    }

    #[test]
    fn parallel_calls_share_the_earliest_start() {
        // Both results are created at the batch end (2000): the slowest call
        // ran 800 ms (start 1200), the other 400 ms (its own start would be
        // 1600, but it shares the batch's earliest start 1200).
        let message = StartMessage {
            content: vec![call("fast"), call("slow")],
            timestamp: Some(0.0),
        };
        let results = vec![
            ("fast".to_string(), result(Some(2000.0), Some(400.0))),
            ("slow".to_string(), result(Some(2000.0), Some(800.0))),
        ];
        let starts = tool_call_start_times(&message, Some(&results));
        assert_eq!(find(&starts, "fast"), Some(1200.0));
        assert_eq!(find(&starts, "slow"), Some(1200.0));
    }

    #[test]
    fn a_sequential_call_after_a_batch_starts_its_own_batch() {
        // First call ends at 1000 after 500 (start 500). Second ends at 2000
        // after 300: 2000 - 1000 = 1000 >= 300, so it is sequential and
        // starts at 1700.
        let message = StartMessage {
            content: vec![call("one"), call("two")],
            timestamp: Some(0.0),
        };
        let results = vec![
            ("one".to_string(), result(Some(1000.0), Some(500.0))),
            ("two".to_string(), result(Some(2000.0), Some(300.0))),
        ];
        let starts = tool_call_start_times(&message, Some(&results));
        assert_eq!(find(&starts, "one"), Some(500.0));
        assert_eq!(find(&starts, "two"), Some(1700.0));
    }

    #[test]
    fn a_result_without_duration_falls_back_to_the_message_start() {
        // Older pi: no durationMs, so the call's start is the message's
        // timestamp, and the batch is closed.
        let message = StartMessage {
            content: vec![call("a"), call("b")],
            timestamp: Some(50.0),
        };
        let results = vec![
            ("a".to_string(), result(Some(1000.0), None)),
            ("b".to_string(), result(Some(1000.0), Some(100.0))),
        ];
        let starts = tool_call_start_times(&message, Some(&results));
        // The fallback uses the message start.
        assert_eq!(find(&starts, "a"), Some(50.0));
        // The batch was closed and previousEnd reset, so b starts its own.
        assert_eq!(find(&starts, "b"), Some(900.0));
    }

    #[test]
    fn the_message_start_is_optional_for_the_fallback() {
        let message = StartMessage {
            content: vec![call("a")],
            timestamp: None,
        };
        let results = vec![("a".to_string(), result(Some(1000.0), None))];
        let starts = tool_call_start_times(&message, Some(&results));
        // No message start: the call has no start at all.
        assert!(starts.is_empty());
    }

    #[test]
    fn non_tool_call_blocks_are_skipped() {
        let message = StartMessage {
            content: vec![ContentBlock::Other, call("a")],
            timestamp: Some(0.0),
        };
        let results = vec![("a".to_string(), result(Some(1000.0), Some(100.0)))];
        let starts = tool_call_start_times(&message, Some(&results));
        assert_eq!(starts.len(), 1);
        assert_eq!(find(&starts, "a"), Some(900.0));
    }

    #[test]
    fn the_step_start_title_matches_source() {
        let now = LocalDate {
            year: 2024,
            month: 6,
            day: 15,
            hour: 12,
            minute: 0,
            second: 0,
        };
        // Today: just the time, to the second.
        let today = LocalDate {
            year: 2024,
            month: 6,
            day: 15,
            hour: 9,
            minute: 5,
            second: 3,
        };
        assert_eq!(format_step_start(&today, &now), "09:05:03");
        // Another day in the same year: month, day and time.
        let other_day = LocalDate {
            year: 2024,
            month: 3,
            day: 2,
            hour: 23,
            minute: 59,
            second: 59,
        };
        assert_eq!(format_step_start(&other_day, &now), "Mar 2 23:59:59");
        // Another year: the year joins the date.
        let other_year = LocalDate {
            year: 2023,
            month: 12,
            day: 31,
            hour: 0,
            minute: 0,
            second: 1,
        };
        assert_eq!(
            format_step_start(&other_year, &now),
            "Dec 31 2023 00:00:01"
        );
        assert!(StepStartLayout::for_dates(&today, &now).same_day);
        assert!(!StepStartLayout::for_dates(&other_day, &now).include_year);
        assert!(StepStartLayout::for_dates(&other_year, &now).include_year);
    }
}

#[cfg(test)]
mod step_start_depth_tests {
    use super::*;

    fn call(id: &str) -> ContentBlock {
        ContentBlock::ToolCall { tool_call_id: id.to_string() }
    }

    fn result(timestamp: Option<f64>, duration_ms: Option<f64>) -> StartToolResult {
        StartToolResult { timestamp, duration_ms }
    }

    fn map(starts: &[(String, f64)]) -> std::collections::HashMap<String, f64> {
        starts.iter().cloned().collect()
    }

    #[test]
    fn three_parallel_calls_share_the_earliest_start_and_order_matches_calls() {
        let message = StartMessage {
            content: vec![call("a"), call("b"), call("c")],
            timestamp: Some(0.0),
        };
        let results = vec![
            ("a".to_string(), result(Some(3000.0), Some(1000.0))),
            ("b".to_string(), result(Some(3000.0), Some(500.0))),
            ("c".to_string(), result(Some(3000.0), Some(2000.0))),
        ];
        let starts = tool_call_start_times(&message, Some(&results));
        assert_eq!(
            starts.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(),
            vec!["a", "b", "c"]
        );
        let values = map(&starts);
        assert_eq!(values["a"], 2000.0);
        assert_eq!(values["b"], 2000.0);
        assert_eq!(values["c"], 2000.0);
    }

    #[test]
    fn a_gap_smaller_than_duration_joins_the_previous_batch() {
        // First ends 1000 after 400 (start 600). Second ends 1200 after 300:
        // 1200 - 1000 = 200 < 300, so it is part of the batch and shares 600.
        let message = StartMessage {
            content: vec![call("one"), call("two")],
            timestamp: Some(0.0),
        };
        let results = vec![
            ("one".to_string(), result(Some(1000.0), Some(400.0))),
            ("two".to_string(), result(Some(1200.0), Some(300.0))),
        ];
        let values = map(&tool_call_start_times(&message, Some(&results)));
        assert_eq!(values["one"], 600.0);
        assert_eq!(values["two"], 600.0);
    }

    #[test]
    fn fallback_after_fallback_uses_message_start_and_resets_batch() {
        let message = StartMessage {
            content: vec![call("a"), call("b"), call("c")],
            timestamp: Some(10.0),
        };
        let results = vec![
            ("a".to_string(), result(None, None)),
            ("b".to_string(), result(Some(500.0), Some(100.0))),
            ("c".to_string(), result(Some(500.0), None)),
        ];
        let starts = tool_call_start_times(&message, Some(&results));
        let values = map(&starts);
        assert_eq!(values["a"], 10.0);
        assert_eq!(values["b"], 400.0);
        assert_eq!(values["c"], 10.0);
    }

    #[test]
    fn format_step_start_month_table_and_layout_edges() {
        let now = LocalDate { year: 2024, month: 12, day: 31, hour: 23, minute: 59, second: 59 };
        let same = LocalDate { year: 2024, month: 12, day: 31, hour: 0, minute: 0, second: 0 };
        assert_eq!(format_step_start(&same, &now), "00:00:00");
        let earlier = LocalDate { year: 2024, month: 1, day: 1, hour: 1, minute: 2, second: 3 };
        assert_eq!(format_step_start(&earlier, &now), "Jan 1 01:02:03");
        let prior_year = LocalDate { year: 2023, month: 5, day: 6, hour: 7, minute: 8, second: 9 };
        assert_eq!(format_step_start(&prior_year, &now), "May 6 2023 07:08:09");
        assert_eq!(MONTH_ABBR[0], "Jan");
        assert_eq!(MONTH_ABBR[11], "Dec");
        let layout = StepStartLayout::for_dates(&earlier, &now);
        assert!(!layout.same_day);
        assert!(!layout.include_year);
    }
}
