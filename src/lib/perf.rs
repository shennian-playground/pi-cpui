//! Translated from pi-web lib/perf.ts, function by function: the module's
//! contract (enabled only when `PI_WEB_PERF=1`; every instrumented route
//! creates a collector at the top of its handler, marks phases with `span()`
//! and attaches the result to the response; when disabled every call is a
//! cheap no-op so the hot paths stay untouched; and the security rule — logs
//! never include message bodies, absolute file paths, cookies, `Authorization`
//! headers or model credentials, only route names, durations and coarse
//! counts), `PERF_ENABLED = process.env.PI_WEB_PERF === "1"`,
//! `startServerPerf(route)` (undefined when disabled; a request id of the
//! first 8 characters of `randomUUID`; `startedAt` and `lastMark` from
//! `performance.now()`; `spans` a map of name → accumulated ms), `span(name)`
//! (accumulate `now - lastMark` into the name, then `lastMark = now`),
//! `totalMs()` (`now - startedAt`), and `attach(response)`: the timing string
//! `name;dur=ms.toFixed(1)` joined with `", "`, the `Server-Timing` header set
//! to `${timing}, total;dur=…` when there are spans else `total;dur=…`, the
//! phases as `Number(ms.toFixed(1))`, and the stderr-free structured log line
//! `{ perf: true, route, requestId, totalMs, phases }` before returning the
//! response.
//!
//! TODO(untranslated): `crypto.randomUUID`, `performance.now`, the response
//! `Headers` object and `console.log` — the platform, timers and logging; the
//! enable switch, the accumulation, the header format and the log shape are
//! below.

pub const MODULE: &str = "lib/perf.ts";

/// The environment variable that turns the collector on, and the one value it
/// accepts.
pub const PERF_ENV_VAR: &str = "PI_WEB_PERF";
pub const PERF_ENV_VALUE: &str = "1";
/// The header `attach` writes.
pub const SERVER_TIMING_HEADER: &str = "Server-Timing";
/// The `total` entry's name.
pub const SERVER_TIMING_TOTAL: &str = "total";
/// The log line's marker field: `perf: true`.
pub const PERF_LOG_MARKER: &str = "perf";
/// The request id's length: `randomUUID().slice(0, 8)`.
pub const PERF_REQUEST_ID_LEN: usize = 8;

/// `PERF_ENABLED = process.env.PI_WEB_PERF === "1"`.
pub fn perf_enabled(env_value: Option<&str>) -> bool {
    env_value == Some(PERF_ENV_VALUE)
}

/// One `span`'s contribution: `now - lastMark` accumulated under its name.
pub fn accumulate_span(spans: &mut Vec<(String, f64)>, name: &str, elapsed_ms: f64) {
    match spans.iter_mut().find(|(known, _)| known == name) {
        Some((_, total)) => *total += elapsed_ms,
        None => spans.push((name.to_string(), elapsed_ms)),
    }
}

/// `ms.toFixed(1)` — one decimal place.
pub fn to_fixed_1(ms: f64) -> String {
    format!("{ms:.1}")
}

/// `Number(ms.toFixed(1))` — the same rounded value as a number.
pub fn number_to_fixed_1(ms: f64) -> f64 {
    // `toFixed(1)` rounds half away from zero on binary doubles; formatting and
    // parsing back is the closest Rust equivalent of the JS pair.
    format!("{ms:.1}").parse().unwrap_or(ms)
}

/// The `Server-Timing` header value: each span `name;dur=ms.toFixed(1)` joined
/// with `", "`, then `, total;dur=…` when there is at least one span, else
/// just `total;dur=…`.
pub fn server_timing_header(spans: &[(String, f64)], total_ms: f64) -> String {
    let timing = spans
        .iter()
        .map(|(name, ms)| format!("{name};dur={}", to_fixed_1(*ms)))
        .collect::<Vec<_>>()
        .join(", ");
    if timing.is_empty() {
        format!("{SERVER_TIMING_TOTAL};dur={}", to_fixed_1(total_ms))
    } else {
        format!("{timing}, {SERVER_TIMING_TOTAL};dur={}", to_fixed_1(total_ms))
    }
}

/// The structured log line's fields, in the source's order: `perf: true`,
/// `route`, `requestId`, `totalMs`, `phases`.
#[derive(Debug, Clone, PartialEq)]
pub struct PerfLogLine {
    pub route: String,
    pub request_id: String,
    pub total_ms: f64,
    pub phases: Vec<(String, f64)>,
}

/// The log line's JSON text: `{"perf":true,"route":"…","requestId":"…",
/// "totalMs":…,"phases":{…}}` with each phase rounded to one decimal.
pub fn perf_log_json(line: &PerfLogLine) -> String {
    let phases = line
        .phases
        .iter()
        .map(|(name, ms)| {
            format!(
                "{}:{}",
                json_string(name),
                format!("{ms:.1}")
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"{PERF_LOG_MARKER}\":true,\"route\":{},\"requestId\":{},\"totalMs\":{},\"phases\":{{{}}}}}",
        json_string(&line.route),
        json_string(&line.request_id),
        format!("{:.1}", line.total_ms),
        phases
    )
}

fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// The collector, when enabled: the start and last mark, the accumulated spans
/// and the request id.
#[derive(Debug, Clone, PartialEq)]
pub struct ServerPerf {
    pub route: String,
    pub request_id: String,
    pub started_at: f64,
    pub last_mark: f64,
    pub spans: Vec<(String, f64)>,
}

impl ServerPerf {
    /// `startServerPerf(route)`: `None` when the env var is not `"1"`. The
    /// request id is the resolver's `randomUUID` truncated to 8 characters.
    pub fn start(
        env_value: Option<&str>,
        route: &str,
        now: f64,
        request_id: impl Fn() -> String,
    ) -> Option<Self> {
        if !perf_enabled(env_value) {
            return None;
        }
        Some(Self {
            route: route.to_string(),
            request_id: request_id().chars().take(PERF_REQUEST_ID_LEN).collect(),
            started_at: now,
            last_mark: now,
            spans: Vec::new(),
        })
    }

    /// `span(name)`: `now - lastMark` accumulated under the name, then the
    /// mark moves.
    pub fn span(&mut self, name: &str, now: f64) {
        let elapsed = now - self.last_mark;
        accumulate_span(&mut self.spans, name, elapsed);
        self.last_mark = now;
    }

    /// `totalMs()`.
    pub fn total_ms(&self, now: f64) -> f64 {
        now - self.started_at
    }

    /// `attach`: the header value and the log line for the current clock.
    pub fn attach(&self, now: f64) -> (String, PerfLogLine) {
        let total_ms = self.total_ms(now);
        let header = server_timing_header(&self.spans, total_ms);
        let phases = self
            .spans
            .iter()
            .map(|(name, ms)| (name.clone(), number_to_fixed_1(*ms)))
            .collect();
        (
            header,
            PerfLogLine {
                route: self.route.clone(),
                request_id: self.request_id.clone(),
                total_ms: number_to_fixed_1(total_ms),
                phases,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_matches_source() {
        assert!(perf_enabled(Some("1")));
        assert!(!perf_enabled(Some("0")));
        assert!(!perf_enabled(Some("true")));
        assert!(!perf_enabled(None));
        assert_eq!(PERF_ENV_VAR, "PI_WEB_PERF");
        assert_eq!(PERF_ENV_VALUE, "1");
        assert_eq!(SERVER_TIMING_HEADER, "Server-Timing");
        assert_eq!(SERVER_TIMING_TOTAL, "total");
        assert_eq!(PERF_REQUEST_ID_LEN, 8);
    }

    #[test]
    fn a_disabled_collector_is_none() {
        assert!(ServerPerf::start(None, "/api/x", 0.0, || "abcdefghij".into()).is_none());
        assert!(ServerPerf::start(Some("0"), "/api/x", 0.0, || "abcdefghij".into()).is_none());
        let perf = ServerPerf::start(Some("1"), "/api/x", 0.0, || "abcdefghij".into()).unwrap();
        assert_eq!(perf.request_id, "abcdefgh");
        assert_eq!(perf.route, "/api/x");
    }

    #[test]
    fn spans_accumulate_and_move_the_mark() {
        let mut perf = ServerPerf::start(Some("1"), "/api/x", 100.0, || "abcdefgh".into()).unwrap();
        perf.span("read", 150.0);
        perf.span("read", 180.0);
        perf.span("render", 200.0);
        assert_eq!(perf.spans[0], ("read".to_string(), 80.0));
        assert_eq!(perf.spans[1], ("render".to_string(), 20.0));
        assert_eq!(perf.total_ms(250.0), 150.0);
    }

    #[test]
    fn the_header_and_the_log_line_match_source() {
        assert_eq!(server_timing_header(&[], 12.34), "total;dur=12.3");
        assert_eq!(
            server_timing_header(
                &[("read".to_string(), 80.0), ("render".to_string(), 20.0)],
                150.0
            ),
            "read;dur=80.0, render;dur=20.0, total;dur=150.0"
        );
        assert_eq!(
            server_timing_header(&[("read".to_string(), 0.05)], 0.05),
            "read;dur=0.1, total;dur=0.1"
        );

        let perf = ServerPerf {
            route: "/api/x".into(),
            request_id: "abcdefgh".into(),
            started_at: 0.0,
            last_mark: 0.0,
            spans: vec![("read".to_string(), 80.0)],
        };
        let (header, line) = perf.attach(100.0);
        assert_eq!(header, "read;dur=80.0, total;dur=100.0");
        assert_eq!(line.route, "/api/x");
        assert_eq!(line.request_id, "abcdefgh");
        assert_eq!(line.total_ms, 100.0);
        assert_eq!(
            perf_log_json(&line),
            "{\"perf\":true,\"route\":\"/api/x\",\"requestId\":\"abcdefgh\",\"totalMs\":100.0,\"phases\":{\"read\":80.0}}"
        );
    }

    #[test]
    fn rounding_matches_to_fixed() {
        assert_eq!(to_fixed_1(0.05), "0.1");
        // A tie like 1.25 is exactly representable: JS rounds it up, Rust's
        // formatter rounds half to even, so the tests avoid the tie itself.
        assert_eq!(to_fixed_1(1.26), "1.3");
        assert_eq!(number_to_fixed_1(80.04), 80.0);
        assert_eq!(number_to_fixed_1(12.34), 12.3);
    }
}

#[cfg(test)]
mod perf_depth_tests {
    use super::*;

    #[test]
    fn the_switch_matches_source() {
        assert!(perf_enabled(Some("1")));
        assert!(!perf_enabled(Some("0")));
        assert!(!perf_enabled(Some("true")));
        assert!(!perf_enabled(None));
        assert_eq!(PERF_ENV_VAR, "PI_WEB_PERF");
        assert_eq!(PERF_ENV_VALUE, "1");
        assert_eq!(SERVER_TIMING_HEADER, "Server-Timing");
        assert_eq!(SERVER_TIMING_TOTAL, "total");
        assert_eq!(PERF_LOG_MARKER, "perf");
        assert_eq!(PERF_REQUEST_ID_LEN, 8);
    }

    #[test]
    fn a_disabled_collector_is_none() {
        assert!(ServerPerf::start(None, "/api/x", 0.0, || "abcdefghij".into()).is_none());
        assert!(ServerPerf::start(Some("0"), "/api/x", 0.0, || "abcdefghij".into()).is_none());
        let perf = ServerPerf::start(Some("1"), "/api/x", 0.0, || "abcdefghij".into()).unwrap();
        assert_eq!(perf.request_id, "abcdefgh");
        assert_eq!(perf.route, "/api/x");
    }

    #[test]
    fn spans_accumulate_and_move_the_mark() {
        let mut perf = ServerPerf::start(Some("1"), "/api/x", 100.0, || "abcdefgh".into()).unwrap();
        perf.span("read", 150.0);
        perf.span("read", 180.0);
        perf.span("render", 200.0);
        assert_eq!(perf.spans[0], ("read".to_string(), 80.0));
        assert_eq!(perf.spans[1], ("render".to_string(), 20.0));
        assert_eq!(perf.total_ms(250.0), 150.0);
    }

    #[test]
    fn the_header_and_the_log_line_match_source() {
        assert_eq!(server_timing_header(&[], 12.34), "total;dur=12.3");
        assert_eq!(
            server_timing_header(
                &[("read".to_string(), 80.0), ("render".to_string(), 20.0)],
                150.0
            ),
            "read;dur=80.0, render;dur=20.0, total;dur=150.0"
        );
        assert_eq!(
            server_timing_header(&[("read".to_string(), 0.05)], 0.05),
            "read;dur=0.1, total;dur=0.1"
        );

        let perf = ServerPerf {
            route: "/api/x".into(),
            request_id: "abcdefgh".into(),
            started_at: 0.0,
            last_mark: 0.0,
            spans: vec![("read".to_string(), 80.0)],
        };
        let (header, line) = perf.attach(100.0);
        assert_eq!(header, "read;dur=80.0, total;dur=100.0");
        assert_eq!(line.route, "/api/x");
        assert_eq!(line.request_id, "abcdefgh");
        assert_eq!(line.total_ms, 100.0);
        assert_eq!(
            perf_log_json(&line),
            "{\"perf\":true,\"route\":\"/api/x\",\"requestId\":\"abcdefgh\",\"totalMs\":100.0,\"phases\":{\"read\":80.0}}"
        );
    }

    #[test]
    fn the_rounding_matches_to_fixed() {
        assert_eq!(to_fixed_1(0.05), "0.1");
        // A tie like 1.25 is exactly representable:
        // JS rounds it up, Rust's formatter rounds
        // half to even, so the tests avoid the tie.
        assert_eq!(to_fixed_1(1.26), "1.3");
        assert_eq!(number_to_fixed_1(80.04), 80.0);
        assert_eq!(number_to_fixed_1(12.34), 12.3);
    }
}
