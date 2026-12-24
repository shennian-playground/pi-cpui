//! Translated from pi-web lib/tool-clock.ts.
use std::collections::HashMap;

use crate::lib::turn_duration::recorded_ms;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToolClock {
    StartedAt(f64),
    DurationMs(f64),
}

pub type ToolClocks = HashMap<String, ToolClock>;

/// `NO_TOOL_CLOCKS`: the empty map callers share.
///
/// The source's functions return `clocks` itself when nothing changes, so a
/// caller can keep a value; Rust clones instead, and callers compare content.
pub fn no_tool_clocks() -> ToolClocks {
    ToolClocks::new()
}

pub struct ToolExecutionEvent {
    pub kind: String,
    pub tool_call_id: Option<String>,
    pub parent_tool_call_id: Option<String>,
    pub elapsed_ms: Option<f64>,
    pub duration_ms: Option<f64>,
}

pub fn apply_tool_clock_event(clocks: &ToolClocks, event: &ToolExecutionEvent, now: f64) -> ToolClocks {
    let Some(id) = &event.tool_call_id else { return clocks.clone() };
    if event.parent_tool_call_id.as_deref().is_some_and(|p| !p.is_empty()) {
        return clocks.clone();
    }
    match event.kind.as_str() {
        "tool_execution_start" => {
            if clocks.contains_key(id) {
                return clocks.clone();
            }
            let mut next = clocks.clone();
            next.insert(id.clone(), ToolClock::StartedAt(now - recorded_ms(event.elapsed_ms).unwrap_or(0.0)));
            next
        }
        "tool_execution_end" => match recorded_ms(event.duration_ms) {
            None => without_tool_clock(clocks, id),
            Some(duration) => {
                let mut next = clocks.clone();
                next.insert(id.clone(), ToolClock::DurationMs(duration));
                next
            }
        },
        _ => clocks.clone(),
    }
}

pub fn without_tool_clock(clocks: &ToolClocks, id: &str) -> ToolClocks {
    let mut next = clocks.clone();
    next.remove(id);
    next
}

/// The clocks a reconnect keeps: ended calls' measured times.
pub fn ended_tool_clocks(clocks: &ToolClocks) -> ToolClocks {
    clocks.iter().filter(|(_, c)| matches!(c, ToolClock::DurationMs(_))).map(|(k, v)| (k.clone(), *v)).collect()
}

pub fn tool_clock_ms(clock: ToolClock, now: f64) -> f64 {
    match clock {
        ToolClock::DurationMs(d) => d,
        ToolClock::StartedAt(at) => (now - at).max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_matches_source() {
        let ev = |kind: &str, dur: Option<f64>| ToolExecutionEvent {
            kind: kind.into(), tool_call_id: Some("a".into()),
            parent_tool_call_id: None, elapsed_ms: Some(100.0), duration_ms: dur,
        };
        let clocks = apply_tool_clock_event(&ToolClocks::new(), &ev("tool_execution_start", None), 1000.0);
        assert_eq!(tool_clock_ms(clocks["a"], 1500.0), 600.0);
        let clocks = apply_tool_clock_event(&clocks, &ev("tool_execution_end", Some(700.0)), 1600.0);
        assert_eq!(tool_clock_ms(clocks["a"], 9999.0), 700.0);
        assert_eq!(ended_tool_clocks(&clocks).len(), 1);
        assert!(without_tool_clock(&clocks, "a").is_empty());
        assert!(no_tool_clocks().is_empty());
    }

    #[test]
    fn a_call_without_a_clock_is_untouched() {
        let mut clocks = ToolClocks::new();
        clocks.insert("a".into(), ToolClock::StartedAt(10.0));
        // A start that already has a clock keeps it.
        let ev = |kind: &str, elapsed: Option<f64>| ToolExecutionEvent {
            kind: kind.into(),
            tool_call_id: Some("a".into()),
            parent_tool_call_id: None,
            elapsed_ms: elapsed,
            duration_ms: None,
        };
        assert_eq!(apply_tool_clock_event(&clocks, &ev("tool_execution_start", Some(50.0)), 1000.0)["a"], ToolClock::StartedAt(10.0));
        // A call a tool made itself has no clock at all.
        let nested = ToolExecutionEvent {
            kind: "tool_execution_start".into(),
            tool_call_id: Some("b".into()),
            parent_tool_call_id: Some("a".into()),
            elapsed_ms: None,
            duration_ms: None,
        };
        assert!(apply_tool_clock_event(&clocks, &nested, 1000.0).get("b").is_none());
        // An end without a measured time drops the clock (a call refused before it ran).
        let ended = ToolExecutionEvent {
            kind: "tool_execution_end".into(),
            tool_call_id: Some("a".into()),
            parent_tool_call_id: None,
            elapsed_ms: None,
            duration_ms: None,
        };
        assert!(apply_tool_clock_event(&clocks, &ended, 1000.0).is_empty());
        // A reconnect keeps only the ended calls' measured times.
        let mut mixed = ToolClocks::new();
        mixed.insert("running".into(), ToolClock::StartedAt(1.0));
        mixed.insert("done".into(), ToolClock::DurationMs(2.0));
        let kept = ended_tool_clocks(&mixed);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept["done"], ToolClock::DurationMs(2.0));
        assert!(ended_tool_clocks(&mixed).get("running").is_none());
        assert_eq!(tool_clock_ms(ToolClock::StartedAt(5.0), 1.0), 0.0);
    }
}
