//! Translated from pi-web lib/stream-token-rate.ts.
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamRateStart {
    pub at: f64,
    pub tokens: f64,
}

const MAX_TRACKED_REPLIES: usize = 32;

#[derive(Default)]
pub struct StreamRateTracker {
    starts: HashMap<String, StreamRateStart>,
    order: Vec<String>,
}

pub fn stream_rate_key(provider: Option<&str>, model: Option<&str>, timestamp: Option<f64>) -> Option<String> {
    let ts = timestamp?;
    Some(format!("{}/{}@{}", provider.unwrap_or(""), model.unwrap_or(""), ts as i64))
}

impl StreamRateTracker {
    pub fn start(&mut self, key: Option<&str>, tokens: f64, now: f64) -> StreamRateStart {
        if let Some(k) = key {
            if let Some(known) = self.starts.get(k) {
                return *known;
            }
        }
        let start = StreamRateStart { at: now, tokens };
        if let Some(k) = key {
            self.starts.insert(k.to_string(), start);
            self.order.push(k.to_string());
            if self.starts.len() > MAX_TRACKED_REPLIES {
                let oldest = self.order.remove(0);
                self.starts.remove(&oldest);
            }
        }
        start
    }
}

pub fn stream_tokens_per_second(start: StreamRateStart, tokens: f64, now: f64) -> Option<f64> {
    let elapsed = (now - start.at) / 1000.0;
    if elapsed > 0.5 {
        Some((tokens - start.tokens) / elapsed)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rate_matches_source() {
        let mut tracker = StreamRateTracker::default();
        let start = tracker.start(Some("p/m@1"), 100.0, 1000.0);
        assert_eq!(stream_tokens_per_second(start, 200.0, 3000.0), Some(50.0));
        assert_eq!(stream_tokens_per_second(start, 200.0, 1200.0), None);
        assert_eq!(tracker.start(Some("p/m@1"), 999.0, 5000.0), start);
    }
}
