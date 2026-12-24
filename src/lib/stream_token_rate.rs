//! Translated from pi-web lib/stream-token-rate.ts, function by function.
//!
//! Where a streaming reply's tokens-per-second measurement starts: when its first
//! tokens showed, and how many there were. Kept per reply outside the message view,
//! because switching sessions remounts the chat, and a measurement started over
//! would divide every token streamed so far by the time since the remount.

use crate::lib::session_stats_format::format_js_number;

/// `interface StreamRateStart`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamRateStart {
    pub at: f64,
    pub tokens: f64,
}

/// A reply that finishes while its chat is not shown is never looked up again;
/// only the newest few are kept.
pub const MAX_TRACKED_REPLIES: usize = 32;

/// The `starts` map: insertion-ordered, as a JavaScript `Map` is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamRateStarts {
    entries: Vec<(String, StreamRateStart)>,
}

impl StreamRateStarts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<StreamRateStart> {
        self.entries
            .iter()
            .find(|(entry_key, _)| entry_key == key)
            .map(|(_, start)| *start)
    }

    /// `starts.set(key, start)`, then `starts.delete(starts.keys().next().value)`
    /// while the map is over `MAX_TRACKED_REPLIES` — the oldest key leaves first.
    pub fn set(&mut self, key: &str, start: StreamRateStart) {
        match self.entries.iter_mut().find(|(entry_key, _)| entry_key == key) {
            Some((_, existing)) => *existing = start,
            None => self.entries.push((key.to_string(), start)),
        }
        while self.entries.len() > MAX_TRACKED_REPLIES {
            self.entries.remove(0);
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(key, _)| key.as_str())
    }
}

/// `streamRateKey()`: a streaming reply's identity — pi stamps its message when
/// the request starts. `None` when the message has no numeric timestamp.
pub fn stream_rate_key(
    provider: Option<&str>,
    model: Option<&str>,
    timestamp: Option<f64>,
) -> Option<String> {
    let timestamp = timestamp?;
    Some(format!(
        "{}/{}@{}",
        provider.unwrap_or(""),
        model.unwrap_or(""),
        format_js_number(timestamp)
    ))
}

/// `streamRateStart()`: the measurement already under way for this reply, or a new
/// one starting now.
pub fn stream_rate_start(
    starts: &mut StreamRateStarts,
    key: Option<&str>,
    tokens: f64,
    now: f64,
) -> StreamRateStart {
    if let Some(key) = key {
        if let Some(known) = starts.get(key) {
            return known;
        }
    }
    // Joining a reply already under way with no record (a page reload): the tokens
    // already there took an unknown time, so only later ones count.
    let start = StreamRateStart { at: now, tokens };
    if let Some(key) = key {
        starts.set(key, start);
    }
    start
}

/// `streamTokensPerSecond()`: `None` until half a second has passed, so the first
/// numbers are not divided by a fraction of a second.
pub fn stream_tokens_per_second(start: &StreamRateStart, tokens: f64, now: f64) -> Option<f64> {
    let elapsed_seconds = (now - start.at) / 1000.0;
    if elapsed_seconds > 0.5 {
        Some((tokens - start.tokens) / elapsed_seconds)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_names_the_reply() {
        assert_eq!(
            stream_rate_key(Some("anthropic"), Some("claude"), Some(1_700_000_000_000.0)).as_deref(),
            Some("anthropic/claude@1700000000000")
        );
        assert_eq!(stream_rate_key(None, None, Some(5.0)).as_deref(), Some("/@5"));
        assert_eq!(stream_rate_key(Some("p"), Some("m"), None), None);
    }

    #[test]
    fn a_known_reply_keeps_its_start() {
        let mut starts = StreamRateStarts::new();
        let first = stream_rate_start(&mut starts, Some("p/m@1"), 10.0, 1000.0);
        assert_eq!(first, StreamRateStart { at: 1000.0, tokens: 10.0 });
        let again = stream_rate_start(&mut starts, Some("p/m@1"), 90.0, 2000.0);
        assert_eq!(again, first);
        assert_eq!(starts.len(), 1);
    }

    #[test]
    fn a_keyless_reply_is_measured_but_not_kept() {
        let mut starts = StreamRateStarts::new();
        let start = stream_rate_start(&mut starts, None, 5.0, 100.0);
        assert_eq!(start, StreamRateStart { at: 100.0, tokens: 5.0 });
        assert!(starts.is_empty());
    }

    #[test]
    fn only_the_newest_thirty_two_replies_are_kept() {
        let mut starts = StreamRateStarts::new();
        for index in 0..MAX_TRACKED_REPLIES + 3 {
            stream_rate_start(&mut starts, Some(&format!("k{}", index)), 0.0, index as f64);
        }
        assert_eq!(starts.len(), MAX_TRACKED_REPLIES);
        assert_eq!(starts.keys().next(), Some("k3"));
        assert!(starts.get("k2").is_none());
        assert!(starts.get("k34").is_some());
    }

    #[test]
    fn the_rate_needs_half_a_second() {
        let start = StreamRateStart { at: 1000.0, tokens: 10.0 };
        assert_eq!(stream_tokens_per_second(&start, 60.0, 1500.0), None);
        assert_eq!(stream_tokens_per_second(&start, 60.0, 2000.0), Some(50.0));
        assert_eq!(stream_tokens_per_second(&start, 10.0, 2000.0), Some(0.0));
        assert_eq!(stream_tokens_per_second(&start, 5.0, 2000.0), Some(-5.0));
    }
}
