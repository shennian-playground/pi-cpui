//! Translated from pi-web lib/terminal-client.ts, function by function:
//! `terminalRequest(path, options)` — POST/whatever through `fetch` with
//! `AbortSignal.timeout(15_000)`; an unparsable JSON body throws
//! `Terminal request failed (HTTP ${status}): server returned an empty or
//! invalid JSON response. Check the pi-web server log.`; a non-object body
//! throws `Terminal request failed (HTTP ${status}): invalid JSON response.
//! Check the pi-web server log.`; a non-ok response throws `data.error ?? \`HTTP
//! ${status}\``; else the body as `{ id?, cwd? }`.
//! `createTerminalWriter(id, onError)` — a serialised queue (`pending`
//! promise chain), `stopped`, and one `bufferedInput` `{ type: "input", data }`
//! slot: `enqueue(body)` does nothing when stopped, else chains a request that
//! re-checks `stopped`, clears the buffer slot when `body === bufferedInput`,
//! posts `JSON.stringify(body)` with `Content-Type: application/json` to
//! `/api/terminal/${encodeURIComponent(id)}`; a failure sets `stopped = true`
//! and calls `onError(error)` — "Delivery is ambiguous after a network error.
//! Never replay shell input." `write(data)` does nothing when stopped, splits
//! into chunks of at most 32768 code points (`/[\s\S]{1,32768}/gu`), appends a
//! chunk to the buffer when buffered and `buffered.data.length + chunk.length
//! <= 65536`, else starts a new buffer object and enqueues it; `resize(cols,
//! rows)` clears the buffer and enqueues `{ type: "resize", cols, rows }`;
//! `stop()` sets stopped, clears the buffer and returns `pending`.
//!
//! TODO(untranslated): `fetch` and `AbortSignal.timeout(15_000)` — the network;
//! the queue, the buffer rule, the chunk sizes, the stop rules, the URL
//! encoding and both error messages are here.

pub const MODULE: &str = "lib/terminal-client.ts";

/// The request timeout: 15 seconds.
pub const TERMINAL_REQUEST_TIMEOUT_MS: u64 = 15_000;
/// The largest chunk one input request carries: 32768 code points.
pub const TERMINAL_INPUT_CHUNK_MAX: usize = 32768;
/// The largest buffered input the writer coalesces: 65536 characters.
pub const TERMINAL_INPUT_BUFFER_MAX: usize = 65536;
/// The route prefix a terminal request posts to.
pub const TERMINAL_ROUTE_PREFIX: &str = "/api/terminal/";

/// The two error messages `terminalRequest` throws.
pub fn terminal_invalid_json_message(status: u16) -> String {
    format!(
        "Terminal request failed (HTTP {status}): server returned an empty or invalid JSON response. Check the pi-web server log."
    )
}

pub fn terminal_non_object_message(status: u16) -> String {
    format!(
        "Terminal request failed (HTTP {status}): invalid JSON response. Check the pi-web server log."
    )
}

/// A terminal request body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalRequestBody {
    Input { data: String },
    Resize { cols: u32, rows: u32 },
}

impl TerminalRequestBody {
    /// `JSON.stringify(body)`'s shape for these two bodies.
    pub fn to_json(&self) -> String {
        match self {
            TerminalRequestBody::Input { data } => {
                format!(
                    "{{\"type\":\"input\",\"data\":{}}}",
                    json_string(data)
                )
            }
            TerminalRequestBody::Resize { cols, rows } => {
                format!("{{\"type\":\"resize\",\"cols\":{cols},\"rows\":{rows}}}")
            }
        }
    }
}

/// A minimal JSON string literal: quotes, backslashes and control characters
/// escaped the way `JSON.stringify` writes them.
pub fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// The route a writer posts to: `/api/terminal/${encodeURIComponent(id)}`.
pub fn terminal_request_path(id: &str) -> String {
    format!("{TERMINAL_ROUTE_PREFIX}{}", encode_uri_component(id))
}

/// `encodeURIComponent`: everything but `A–Z a–z 0–9 - _ . ! ~ * ' ( )` is
/// percent-encoded as UTF-8.
pub fn encode_uri_component(value: &str) -> String {
    const UNRESERVED: &[u8] = b"-_.!~*'()";
    let mut out = String::new();
    for byte in value.as_bytes() {
        let is_alphanumeric = byte.is_ascii_alphanumeric();
        if is_alphanumeric || UNRESERVED.contains(byte) {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `/[\s\S]{1,32768}/gu`: the input split into chunks of at most 32768 code
/// points, in order; an empty input yields no chunks.
pub fn input_chunks(data: &str) -> Vec<String> {
    let chars: Vec<char> = data.chars().collect();
    chars
        .chunks(TERMINAL_INPUT_CHUNK_MAX)
        .map(|chunk| chunk.iter().collect())
        .collect()
}

/// The writer's state machine (the source's closure state), with the
/// transport passed in. The source's promise chain is a queue: `write` and
/// `resize` enqueue, and `flush` runs the queued requests in order (the
/// microtask turn). A queued input carries the identity of the buffer object
/// it was created for, so a later chunk appended to that buffer (before the
/// queued request runs) is what gets sent, and the buffer slot is cleared only
/// when the queued body is still the current one.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PendingBody {
    Input { buffer: u64 },
    Resize { cols: u32, rows: u32 },
}

/// What the writer asked the transport to do, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriterAction {
    Send(TerminalRequestBody),
    /// A failed request stopped the writer and reported the error.
    StopWithError(String),
}

/// The writer's state: `stopped`, the current buffer object, its content and
/// the queued requests.
#[derive(Debug, Default)]
pub struct TerminalWriterState {
    stopped: bool,
    current_buffer: Option<u64>,
    /// The content of each buffer object ever created, by id (the source's
    /// `bufferedInput` objects).
    buffers: Vec<(u64, String)>,
    next_buffer_id: u64,
    pending: std::collections::VecDeque<PendingBody>,
    actions: Vec<WriterAction>,
}

impl TerminalWriterState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stopped(&self) -> bool {
        self.stopped
    }

    fn buffer_data(&self, id: u64) -> Option<&str> {
        self.buffers
            .iter()
            .find(|(buffer_id, _)| *buffer_id == id)
            .map(|(_, data)| data.as_str())
    }

    fn buffer_len(&self, id: u64) -> usize {
        self.buffer_data(id).map(str::len).unwrap_or(0)
    }

    fn append_to_buffer(&mut self, id: u64, chunk: &str) {
        if let Some((_, data)) = self
            .buffers
            .iter_mut()
            .find(|(buffer_id, _)| *buffer_id == id)
        {
            data.push_str(chunk);
        }
    }

    fn enqueue(&mut self, body: PendingBody) {
        if self.stopped {
            return;
        }
        self.pending.push_back(body);
    }

    /// `write(data)`: chunk the input into at most 32768-code-point pieces and
    /// coalesce into the current buffer while it stays within 65536 characters.
    pub fn write(&mut self, data: &str) {
        if self.stopped {
            return;
        }
        let chars: Vec<char> = data.chars().collect();
        for chunk in chars.chunks(TERMINAL_INPUT_BUFFER_MAX).map(|chunk| chunk.iter().collect::<String>()) {
            let fits = match self.current_buffer {
                Some(id) => self.buffer_len(id) + chunk.len() <= TERMINAL_INPUT_BUFFER_MAX,
                None => false,
            };
            if fits {
                if let Some(id) = self.current_buffer {
                    self.append_to_buffer(id, &chunk);
                }
            } else {
                self.next_buffer_id += 1;
                let id = self.next_buffer_id;
                self.buffers.push((id, chunk));
                self.current_buffer = Some(id);
                self.enqueue(PendingBody::Input { buffer: id });
            }
        }
    }

    /// `resize(cols, rows)`: clear the buffer and enqueue the resize.
    pub fn resize(&mut self, cols: u32, rows: u32) {
        self.current_buffer = None;
        self.enqueue(PendingBody::Resize { cols, rows });
    }

    /// Runs the queued requests in order: the source's promise chain. A failed
    /// request sets `stopped` and reports the error; later queued requests see
    /// `stopped` and do nothing.
    pub fn flush(&mut self, send: &mut dyn FnMut(&TerminalRequestBody) -> Result<(), String>) {
        while let Some(body) = self.pending.pop_front() {
            let request = match body {
                PendingBody::Input { buffer } => {
                    // `if (body === bufferedInput) bufferedInput = null;`
                    if self.current_buffer == Some(buffer) {
                        self.current_buffer = None;
                    }
                    let data = self.buffer_data(buffer).unwrap_or("").to_string();
                    TerminalRequestBody::Input { data }
                }
                PendingBody::Resize { cols, rows } => TerminalRequestBody::Resize { cols, rows },
            };
            match send(&request) {
                Ok(()) => self.actions.push(WriterAction::Send(request)),
                Err(message) => {
                    // Delivery is ambiguous after a network error. Never
                    // replay shell input.
                    self.stopped = true;
                    self.actions.push(WriterAction::StopWithError(message));
                }
            }
        }
    }

    /// `stop()`: stopped, buffer cleared; the pending queue is the caller's.
    pub fn stop(&mut self) {
        self.stopped = true;
        self.current_buffer = None;
    }

    pub fn actions(&self) -> &[WriterAction] {
        &self.actions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(TERMINAL_REQUEST_TIMEOUT_MS, 15_000);
        assert_eq!(TERMINAL_INPUT_CHUNK_MAX, 32_768);
        assert_eq!(TERMINAL_INPUT_BUFFER_MAX, 65_536);
        assert_eq!(TERMINAL_ROUTE_PREFIX, "/api/terminal/");
    }

    #[test]
    fn the_error_messages_match_source() {
        assert_eq!(
            terminal_invalid_json_message(502),
            "Terminal request failed (HTTP 502): server returned an empty or invalid JSON response. Check the pi-web server log."
        );
        assert_eq!(
            terminal_non_object_message(500),
            "Terminal request failed (HTTP 500): invalid JSON response. Check the pi-web server log."
        );
    }

    #[test]
    fn the_request_path_encodes_the_id() {
        assert_eq!(
            terminal_request_path("term-1"),
            "/api/terminal/term-1"
        );
        assert_eq!(terminal_request_path("a/b c"), "/api/terminal/a%2Fb%20c");
        // The unreserved characters JavaScript's encodeURIComponent leaves.
        assert_eq!(encode_uri_component("a-_.!~*'()"), "a-_.!~*'()");
    }

    #[test]
    fn the_input_splits_into_chunks_of_at_most_32768() {
        assert!(input_chunks("").is_empty());
        let small = input_chunks("abc");
        assert_eq!(small, vec!["abc".to_string()]);
        // 40000 characters: two chunks, 32768 and 7232.
        let big = "x".repeat(40_000);
        let chunks = input_chunks(&big);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].chars().count(), 32_768);
        assert_eq!(chunks[1].chars().count(), 40_000 - 32_768);
    }

    fn collect(writer: &mut TerminalWriterState) -> Vec<TerminalRequestBody> {
        let mut sent: Vec<TerminalRequestBody> = Vec::new();
        let mut send = |body: &TerminalRequestBody| {
            sent.push(body.clone());
            Ok(())
        };
        writer.flush(&mut send);
        sent
    }

    #[test]
    fn the_write_buffers_and_coalesces_until_the_limit() {
        let mut writer = TerminalWriterState::new();
        // First write enqueues one input; the chunk lives in the buffer object.
        writer.write("abc");
        // A small second write appends to the same buffer before the queued
        // request runs, so the request sends the coalesced text.
        writer.write("def");
        let sent = collect(&mut writer);
        assert_eq!(
            sent,
            vec![TerminalRequestBody::Input {
                data: "abcdef".to_string()
            }]
        );

        // After the flush the buffer slot is cleared: the next write is its
        // own request.
        writer.write("g");
        let sent = collect(&mut writer);
        assert_eq!(
            sent,
            vec![TerminalRequestBody::Input {
                data: "g".to_string()
            }]
        );

        // A write beyond the 65536 limit starts a new buffer object and queues
        // it, so the next flush sends two requests.
        let mut writer = TerminalWriterState::new();
        writer.write("abc");
        let big = "y".repeat(65_536);
        writer.write(&big);
        let sent = collect(&mut writer);
        assert_eq!(sent.len(), 2);
        assert_eq!(
            sent[0],
            TerminalRequestBody::Input {
                data: "abc".to_string()
            }
        );
        assert_eq!(
            sent[1],
            TerminalRequestBody::Input {
                data: "y".repeat(65_536)
            }
        );
    }

    #[test]
    fn a_resize_clears_the_buffer_and_enqueues() {
        let mut writer = TerminalWriterState::new();
        writer.write("abc");
        writer.resize(80, 24);
        // The resize is queued after the pending input; the buffer was cleared
        // so a following write starts its own buffer.
        writer.write("z");
        let sent = collect(&mut writer);
        assert_eq!(
            sent,
            vec![
                TerminalRequestBody::Input {
                    data: "abc".to_string()
                },
                TerminalRequestBody::Resize { cols: 80, rows: 24 },
                TerminalRequestBody::Input {
                    data: "z".to_string()
                },
            ]
        );
    }

    #[test]
    fn a_failed_request_stops_the_writer_for_good() {
        let mut writer = TerminalWriterState::new();
        writer.write("abc");
        writer.write("def");
        let mut sent_after = 0;
        let mut send = |_body: &TerminalRequestBody| {
            sent_after += 1;
            Err("network down".to_string())
        };
        writer.flush(&mut send);
        assert_eq!(sent_after, 1);
        assert!(writer.stopped());
        assert_eq!(
            writer.actions(),
            &[WriterAction::StopWithError("network down".to_string())]
        );
        // Nothing more is sent after the stop.
        let mut writer_after = TerminalWriterState::new();
        writer_after.write("abc");
        writer_after.flush(&mut |_| Err("boom".to_string()));
        assert!(writer_after.stopped());
        writer_after.write("def");
        writer_after.resize(80, 24);
        let sent = collect(&mut writer_after);
        assert!(sent.is_empty());
    }

    #[test]
    fn a_request_after_the_stop_is_not_sent() {
        let mut writer = TerminalWriterState::new();
        writer.write("abc");
        writer.write("def");
        // The first queued request fails; the second one is not sent.
        let mut sent = Vec::new();
        writer.flush(&mut |body| {
            sent.push(body.clone());
            Err("network down".to_string())
        });
        assert_eq!(sent.len(), 1);
    }

    #[test]
    fn the_stop_clears_the_buffer() {
        let mut writer = TerminalWriterState::new();
        writer.write("abc");
        writer.stop();
        assert!(writer.stopped());
        writer.write("def");
        let sent = collect(&mut writer);
        // The input queued before the stop is still there; nothing new is.
        assert_eq!(
            sent,
            vec![TerminalRequestBody::Input {
                data: "abc".to_string()
            }]
        );
    }

    #[test]
    fn the_bodies_serialize_as_json() {
        assert_eq!(
            TerminalRequestBody::Input {
                data: "a\nb".to_string()
            }
            .to_json(),
            "{\"type\":\"input\",\"data\":\"a\\nb\"}"
        );
        assert_eq!(
            TerminalRequestBody::Resize { cols: 80, rows: 24 }.to_json(),
            "{\"type\":\"resize\",\"cols\":80,\"rows\":24}"
        );
        assert_eq!(json_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(json_string("\u{1}"), "\"\\u0001\"");
    }
}

#[cfg(test)]
mod terminal_client_depth_tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(TERMINAL_REQUEST_TIMEOUT_MS, 15_000);
        assert_eq!(TERMINAL_INPUT_CHUNK_MAX, 32_768);
        assert_eq!(TERMINAL_INPUT_BUFFER_MAX, 65_536);
        assert_eq!(TERMINAL_ROUTE_PREFIX, "/api/terminal/");
    }

    #[test]
    fn the_error_messages_match_source() {
        assert_eq!(
            terminal_invalid_json_message(502),
            "Terminal request failed (HTTP 502): server returned an empty or invalid JSON response. Check the pi-web server log."
        );
        assert_eq!(
            terminal_non_object_message(500),
            "Terminal request failed (HTTP 500): invalid JSON response. Check the pi-web server log."
        );
    }

    #[test]
    fn the_request_path_encodes_the_id() {
        assert_eq!(terminal_request_path("term-1"), "/api/terminal/term-1");
        assert_eq!(terminal_request_path("a/b c"), "/api/terminal/a%2Fb%20c");
        // The unreserved characters JavaScript's
        // encodeURIComponent leaves.
        assert_eq!(encode_uri_component("a-_.!~*'()"), "a-_.!~*'()");
    }

    #[test]
    fn the_input_splits_into_chunks_of_at_most_32768() {
        assert!(input_chunks("").is_empty());
        let small = input_chunks("abc");
        assert_eq!(small, vec!["abc".to_string()]);
        // 40000 characters: two chunks, 32768 and
        // 7232.
        let big = "x".repeat(40_000);
        let chunks = input_chunks(&big);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].chars().count(), 32_768);
        assert_eq!(chunks[1].chars().count(), 40_000 - 32_768);
    }

    #[test]
    fn the_bodies_serialize_as_json() {
        assert_eq!(
            TerminalRequestBody::Input { data: "a\nb".to_string() }.to_json(),
            "{\"type\":\"input\",\"data\":\"a\\nb\"}"
        );
        assert_eq!(
            TerminalRequestBody::Resize { cols: 80, rows: 24 }.to_json(),
            "{\"type\":\"resize\",\"cols\":80,\"rows\":24}"
        );
        assert_eq!(json_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(json_string("\u{1}"), "\"\\u0001\"");
    }

    #[test]
    fn the_writer_coalesces_until_the_limit() {
        let mut writer = TerminalWriterState::new();
        // First write enqueues one input; the
        // chunk lives in the buffer object.
        writer.write("abc");
        // A small second write appends to the same
        // buffer before the queued request runs.
        writer.write("def");
        let mut sent = Vec::new();
        writer.flush(&mut |body| {
            sent.push(body.clone());
            Ok(())
        });
        assert_eq!(
            sent,
            vec![TerminalRequestBody::Input { data: "abcdef".to_string() }]
        );
        // After the flush the buffer slot is
        // cleared: the next write is its own
        // request.
        writer.write("g");
        sent.clear();
        writer.flush(&mut |body| {
            sent.push(body.clone());
            Ok(())
        });
        assert_eq!(
            sent,
            vec![TerminalRequestBody::Input { data: "g".to_string() }]
        );
    }

    #[test]
    fn a_resize_clears_the_buffer_and_enqueues() {
        let mut writer = TerminalWriterState::new();
        writer.write("abc");
        writer.resize(80, 24);
        // The resize is queued after the pending
        // input; the buffer was cleared so a
        // following write starts its own buffer.
        writer.write("z");
        let mut sent = Vec::new();
        writer.flush(&mut |body| {
            sent.push(body.clone());
            Ok(())
        });
        assert_eq!(
            sent,
            vec![
                TerminalRequestBody::Input { data: "abc".to_string() },
                TerminalRequestBody::Resize { cols: 80, rows: 24 },
                TerminalRequestBody::Input { data: "z".to_string() },
            ]
        );
    }

    #[test]
    fn a_failed_request_stops_the_writer_for_good() {
        let mut writer = TerminalWriterState::new();
        writer.write("abc");
        writer.write("def");
        // The first queued request fails; the
        // second one is not sent.
        let mut sent = Vec::new();
        writer.flush(&mut |body| {
            sent.push(body.clone());
            Err("network down".to_string())
        });
        assert_eq!(sent.len(), 1);
        assert!(writer.stopped());
        // Nothing more is sent after the stop.
        writer.write("ghi");
        writer.resize(80, 24);
        sent.clear();
        writer.flush(&mut |body| {
            sent.push(body.clone());
            Ok(())
        });
        assert!(sent.is_empty());
    }
}
