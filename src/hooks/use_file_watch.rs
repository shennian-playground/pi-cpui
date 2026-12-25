//! Translated from pi-web hooks/useFileWatch.ts, function by function:
//! `getFileApiUrl` (`encodeFilePathForApi(filePath)`, `URLSearchParams({type})`,
//! `sessionId` when a source session is given, `holder = pageId()` when
//! `type === "watch"`, then every `params` entry whose value is not
//! `undefined` as `String(value)`; the result is
//! `` `/api/files/${encoded}?${params}` ``), `useWatchRecovery`'s `supervise`
//! (`alive()` re-arms a `stale` timer for `FILE_WATCH_HEARTBEAT_MS * 2.5`;
//! `"connected"` resets `failures` to 0; `"connected"`, `"change"` and
//! `"ping"` all call `alive()`; `"error"` calls `reopen()` only when
//! `readyState === EventSource.CLOSED`; `reopen` clears `stale`, closes the
//! source and — only once, via `retry ??=` — bumps `attempt` after
//! `Math.min(1000 * 2 ** failures++, FILE_WATCH_HEARTBEAT_MS)`), `acceptSize`
//! (record the size, then `tooLarge(size)` and an error when it answers),
//! the meta effect (reset the view, then optionally read meta at once with a
//! `syncRequestRef` guard so a stale answer is dropped), and the watch effect
//! (close the old source, stop when `!enabled`, `synchronize()` on
//! `"connected"`, the `"change"` branch that bumps the sync id, clears the
//! shown version, re-derives the version from the event body and busts the
//! preview, and `markDisconnected` on both `"error"` and `onerror`).
//!
//! TODO(untranslated): `EventSource`, `fetch`, `setTimeout`, `requestIdle*`
//! and the DOM — no network or streams in the Rust port; the URL shape, the
//! backoff, the staleness timer and every guard are below.
//! TODO(untranslated): `useState`/`useRef`/`useEffect` — React; the state
//! machine is `FileWatchState`.
//! Integration: `encodeFilePathForApi` (lib/file-paths.ts),
//! `FILE_WATCH_HEARTBEAT_MS`, `fileVersion`, `fileVersionChanged`
//! (lib/file-version.ts), `pageId`, `trackEventSource` (lib/page-debug.ts) are
//! other lines' files; the heartbeat constant is a parameter here, not
//! restated.

pub const MODULE: &str = "hooks/useFileWatch.ts";

/// The six `type` values the endpoint takes.
pub const FILE_API_TYPES: [&str; 6] = ["read", "download", "meta", "preview", "watch", "html-preview"];
/// The prefix `getFileApiUrl` builds: `` `/api/files/${encoded}` ``.
pub const FILE_API_PREFIX: &str = "/api/files/";
/// The query parameter naming the page that holds a watch.
pub const FILE_API_HOLDER_PARAM: &str = "holder";
/// The query parameter naming the source session.
pub const FILE_API_SESSION_PARAM: &str = "sessionId";
/// The debug panel's label for a file watch source.
pub const FILE_WATCH_DEBUG_LABEL: &str = "file-watch";
/// The three stream events that keep a watch alive.
pub const FILE_WATCH_ALIVE_EVENTS: [&str; 3] = ["connected", "change", "ping"];

/// The backoff base: `1000 * 2 ** failures`.
pub const FILE_WATCH_RETRY_BASE_MS: u64 = 1000;
/// The stale multiplier: `FILE_WATCH_HEARTBEAT_MS * 2.5`.
pub const FILE_WATCH_STALE_MULTIPLIER: f64 = 2.5;

/// `getFileApiUrl`, given the already-encoded path, the page id and the
/// params in insertion order. A `None` param value is skipped, matching
/// `value !== undefined`.
pub fn get_file_api_url(
    encoded_path: &str,
    kind: &str,
    source_session_id: Option<&str>,
    page_id: Option<&str>,
    params: &[(&str, Option<String>)],
) -> String {
    let mut query: Vec<String> = Vec::new();
    query.push(format!("type={}", form_encode(kind)));
    if let Some(session_id) = source_session_id {
        if !session_id.is_empty() {
            query.push(format!(
                "{FILE_API_SESSION_PARAM}={}",
                form_encode(session_id)
            ));
        }
    }
    if kind == "watch" {
        if let Some(page_id) = page_id {
            query.push(format!(
                "{FILE_API_HOLDER_PARAM}={}",
                form_encode(page_id)
            ));
        }
    }
    for (key, value) in params {
        if let Some(value) = value {
            query.push(format!("{}={}", form_encode(key), form_encode(value)));
        }
    }
    format!("{FILE_API_PREFIX}{encoded_path}?{}", query.join("&"))
}

/// `URLSearchParams.toString()` (the WHATWG `application/x-www-form-urlencoded`
/// serializer): spaces become `+`, `* - . _` stay literal, everything else is
/// percent-encoded with uppercase hex. `encodeURIComponent` differs (spaces
/// `%20`, `! ' ( ) ~` unescaped), so the query goes through this rule.
pub fn form_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// `Math.min(1000 * 2 ** failures, FILE_WATCH_HEARTBEAT_MS)` — the retry
/// delay, with `failures` the count before the bump.
pub fn file_watch_retry_delay_ms(failures: u32, heartbeat_ms: u64) -> u64 {
    let exponential = FILE_WATCH_RETRY_BASE_MS.saturating_mul(1u64 << failures.min(32));
    exponential.min(heartbeat_ms)
}

/// `stale = setTimeout(reopen, FILE_WATCH_HEARTBEAT_MS * 2.5)`.
pub fn file_watch_stale_ms(heartbeat_ms: u64) -> u64 {
    (heartbeat_ms as f64 * FILE_WATCH_STALE_MULTIPLIER) as u64
}

/// The `"error"` listener's guard: only a source the browser closed is
/// reopened; a transient error is left to the browser's own reconnect.
pub fn file_watch_should_reopen(ready_state_closed: bool) -> bool {
    ready_state_closed
}

/// The `"change"` branch: `typeof d.size === "number" && !acceptSize(d.size)`
/// returns before the view is busted — a file that is now too large stops
/// where it is.
pub fn file_watch_change_should_bust(size: Option<u64>, too_large: impl Fn(u64) -> Option<String>) -> bool {
    match size {
        Some(size) => too_large(size).is_none(),
        None => true,
    }
}

/// `acceptSize`: returns the reason when the file is too large to preview
/// (`null`/`None` means it is fine and the preview continues).
pub fn file_watch_accept_size(size: u64, too_large: impl Fn(u64) -> Option<String>) -> Option<String> {
    too_large(size)
}

/// The watch's state: `watching` (stream connected), `bust` (bumped per new
/// content, so a preview URL keyed on it reloads), `size`/`error` from the
/// meta, the recovery attempt counter, and the sync-request id that drops
/// stale answers.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FileWatchState {
    pub watching: bool,
    pub bust: u64,
    pub size: Option<u64>,
    pub error: Option<String>,
    pub failures: u32,
    /// `syncRequestRef.current`.
    pub sync_request: u64,
    /// `shownVersionRef.current`.
    pub shown_version: Option<String>,
}

impl FileWatchState {
    /// The meta effect's reset for a new `filePath`/`sourceSessionId`:
    /// `bust` 0, `size` null, `error` null, `watching` false, version
    /// cleared — and `onNewContent` fires once.
    pub fn reset(&mut self) {
        self.bust = 0;
        self.size = None;
        self.error = None;
        self.watching = false;
        self.shown_version = None;
    }

    /// Start a sync: `const requestId = ++syncRequestRef.current`.
    pub fn begin_sync(&mut self) -> u64 {
        self.sync_request += 1;
        self.sync_request
    }

    /// Whether an answer for `request_id` still matters: `active && requestId
    /// === syncRequestRef.current`.
    pub fn answer_is_current(&self, active: bool, request_id: u64) -> bool {
        active && request_id == self.sync_request
    }

    /// The `"connected"` stream event: watching turns on and a sync starts.
    pub fn connected(&mut self) -> u64 {
        self.watching = true;
        self.failures = 0;
        self.begin_sync()
    }

    /// A `"connected"`/`"change"`/`"ping"` event: the failure count resets.
    pub fn mark_alive(&mut self) {
        self.failures = 0;
    }

    /// The `"change"` event's prefix: `syncRequestRef.current += 1` (which
    /// makes any in-flight meta answer stale) and `shownVersionRef.current =
    /// null`, then the version is taken from the event body. Returns the new
    /// version, or `None` when the event body had nothing to derive (the
    /// source's `catch { /* ignore */ }`).
    pub fn change_event(&mut self, version: Option<String>) -> bool {
        self.sync_request += 1;
        self.shown_version = None;
        match version {
            Some(version) => {
                self.shown_version = Some(version);
                true
            }
            None => false,
        }
    }

    /// `synchronize`'s meta answer, after the staleness guard: an
    /// `error` field is shown and stops there; a size that `acceptSize`
    /// rejects stops before bumping; a version unchanged from the shown one
    /// loads nothing. Returns whether the preview was busted.
    pub fn meta_answer(
        &mut self,
        error: Option<String>,
        size: Option<u64>,
        version: Option<String>,
        too_large: impl Fn(u64) -> Option<String>,
    ) -> bool {
        if let Some(error) = error {
            self.error = Some(error);
            return false;
        }
        if let Some(size) = size {
            self.size = Some(size);
            if let Some(reason) = file_watch_accept_size(size, too_large) {
                self.error = Some(reason);
                return false;
            }
        }
        self.error = None;
        // `fileVersionChanged(shown, next)`: `shown === null || next === null
        // || shown !== next` — a missing size/mtime always counts as a change.
        let changed = self.shown_version.is_none()
            || version.is_none()
            || self.shown_version != version;
        self.shown_version = version;
        if !changed {
            return false;
        }
        self.bust += 1;
        true
    }

    /// `markDisconnected`.
    pub fn mark_disconnected(&mut self) {
        self.watching = false;
    }

    /// `reopen`: close the source and arm one retry timer for the current
    /// failure count, bumping `failures` afterwards (`failures.current++`).
    /// Returns the delay the retry waits, and whether a timer was armed
    /// (`retry ??=` means only the first call arms one).
    pub fn reopen(&mut self, retry_already_armed: bool, heartbeat_ms: u64) -> Option<u64> {
        // `retry ??= setTimeout(..., Math.min(1000 * 2 ** failures.current++, ...))`:
        // the RHS (including the post-increment) is only evaluated when the
        // timer is actually armed.
        if retry_already_armed {
            return None;
        }
        let delay = file_watch_retry_delay_ms(self.failures, heartbeat_ms);
        self.failures = self.failures.saturating_add(1);
        Some(delay)
    }

    /// `"change"` with the parsed body's size and version: sync id bumps,
    /// shown version clears, a rejected size sets the error and stops before
    /// the bust; otherwise the version is stored, the error clears and the
    /// bust increments. `parsed === false` is the parse `catch { /* ignore */ }`
    /// branch: it still clears the error and busts.
    pub fn change_event_payload(
        &mut self,
        parsed: bool,
        size: Option<u64>,
        version: Option<String>,
        too_large: impl Fn(u64) -> Option<String>,
    ) -> bool {
        self.sync_request += 1;
        self.shown_version = None;
        if parsed {
            if let Some(size) = size {
                self.size = Some(size);
                if let Some(reason) = file_watch_accept_size(size, too_large) {
                    self.error = Some(reason);
                    return false;
                }
            }
            self.shown_version = version;
        }
        self.error = None;
        self.bust += 1;
        true
    }

        /// The stale timer: a live source re-arms it after every alive event.
    pub fn stale_timeout(&mut self, heartbeat_ms: u64) -> u64 {
        file_watch_stale_ms(heartbeat_ms)
    }
}

/// `useWatchRecovery`'s supervise state: `attempt`, `failures`, whether the
/// stale timer is armed and whether a retry timer is already outstanding.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct WatchRecoveryState {
    pub attempt: u32,
    pub failures: u32,
    pub stale_armed: bool,
    pub retry_armed: bool,
}

impl WatchRecoveryState {
    /// `alive()`: clear the stale timer and re-arm it.
    pub fn alive(&mut self) {
        self.stale_armed = true;
    }

    /// The `"connected"` listener: `failures.current = 0`.
    pub fn connected(&mut self) {
        self.failures = 0;
    }

    /// `"connected"`, `"change"` and `"ping"` all call `alive()`.
    pub fn event(&mut self, name: &str) -> bool {
        if FILE_WATCH_ALIVE_EVENTS.contains(&name) {
            self.alive();
            true
        } else {
            false
        }
    }

    /// `"error"`: reopen only when the source is CLOSED.
    pub fn error(&mut self, ready_state_closed: bool, heartbeat_ms: u64) -> Option<u64> {
        if file_watch_should_reopen(ready_state_closed) {
            self.reopen(heartbeat_ms)
        } else {
            None
        }
    }

    /// `reopen`: clears stale, and arms `retry` only when it is not already
    /// armed; the delay uses the pre-increment failure count.
    pub fn reopen(&mut self, heartbeat_ms: u64) -> Option<u64> {
        self.stale_armed = false;
        if self.retry_armed {
            return None;
        }
        let delay = file_watch_retry_delay_ms(self.failures, heartbeat_ms);
        self.failures = self.failures.saturating_add(1);
        self.retry_armed = true;
        Some(delay)
    }

    /// The retry timer firing: `setAttempt((n) => n + 1)` and the timer slot
    /// becomes free again.
    pub fn retry_fired(&mut self) {
        self.retry_armed = false;
        self.attempt += 1;
    }

    /// The supervise cleanup: both timers cleared.
    pub fn teardown(&mut self) {
        self.stale_armed = false;
        self.retry_armed = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_url_shape_matches_source() {
        assert_eq!(
            get_file_api_url("a/b.txt", "meta", None, None, &[]),
            "/api/files/a/b.txt?type=meta"
        );
        assert_eq!(
            get_file_api_url("a/b.txt", "watch", Some("s1"), Some("p9"), &[]),
            "/api/files/a/b.txt?type=watch&sessionId=s1&holder=p9"
        );
        // A read never carries the holder, and undefined params are skipped.
        assert_eq!(
            get_file_api_url(
                "a",
                "read",
                None,
                Some("p9"),
                &[("v", Some("2".into())), ("skip", None)]
            ),
            "/api/files/a?type=read&v=2"
        );
        assert_eq!(FILE_API_TYPES.len(), 6);
        assert_eq!(FILE_WATCH_DEBUG_LABEL, "file-watch");
        assert_eq!(FILE_WATCH_ALIVE_EVENTS, ["connected", "change", "ping"]);
    }
}

#[cfg(test)]
mod use_file_watch_extra_tests {
    use super::*;

    const HEARTBEAT: u64 = 30_000;

    fn no_limit(_size: u64) -> Option<String> {
        None
    }

    #[test]
    fn retry_backs_off_up_to_the_heartbeat() {
        assert_eq!(file_watch_retry_delay_ms(0, HEARTBEAT), 1000);
        assert_eq!(file_watch_retry_delay_ms(1, HEARTBEAT), 2000);
        assert_eq!(file_watch_retry_delay_ms(2, HEARTBEAT), 4000);
        assert_eq!(file_watch_retry_delay_ms(5, HEARTBEAT), 30_000);
        assert_eq!(file_watch_retry_delay_ms(20, HEARTBEAT), 30_000);
        // A small heartbeat caps even the first retry.
        assert_eq!(file_watch_retry_delay_ms(0, 500), 500);
    }

    #[test]
    fn staleness_is_two_and_a_half_heartbeats() {
        assert_eq!(file_watch_stale_ms(HEARTBEAT), 75_000);
        assert_eq!(file_watch_stale_ms(1000), 2500);
    }

    #[test]
    fn only_a_closed_source_is_reopened() {
        assert!(file_watch_should_reopen(true));
        assert!(!file_watch_should_reopen(false));
    }

    #[test]
    fn a_too_large_file_stops_before_the_bust() {
        let limit = |size: u64| if size > 10 { Some("too large".to_string()) } else { None };
        assert!(file_watch_change_should_bust(Some(5), limit));
        assert!(!file_watch_change_should_bust(Some(11), limit));
        assert!(file_watch_change_should_bust(None, limit));
        assert_eq!(file_watch_accept_size(11, limit), Some("too large".to_string()));
        assert_eq!(file_watch_accept_size(5, limit), None);
    }

    #[test]
    fn stale_meta_answers_are_dropped() {
        let mut state = FileWatchState::default();
        let first = state.begin_sync();
        assert!(state.answer_is_current(true, first));
        let second = state.begin_sync();
        assert!(!state.answer_is_current(true, first));
        assert!(state.answer_is_current(true, second));
        assert!(!state.answer_is_current(false, second));
    }

    #[test]
    fn connecting_starts_a_sync_and_watching() {
        let mut state = FileWatchState::default();
        let request = state.connected();
        assert!(state.watching);
        assert_eq!(request, 1);
        state.mark_disconnected();
        assert!(!state.watching);
        // An error event resets nothing on its own; the failure count is the
        // retry's.
        state.failures = 3;
        state.mark_alive();
        assert_eq!(state.failures, 0);
    }

    #[test]
    fn a_meta_answer_busts_only_when_the_version_changed() {
        let mut state = FileWatchState::default();
        assert!(state.meta_answer(None, Some(10), Some("v1".into()), no_limit));
        assert_eq!(state.bust, 1);
        assert_eq!(state.size, Some(10));
        // The same version on a reconnect loads nothing.
        assert!(!state.meta_answer(None, Some(10), Some("v1".into()), no_limit));
        assert_eq!(state.bust, 1);
        // A new version does.
        assert!(state.meta_answer(None, Some(12), Some("v2".into()), no_limit));
        assert_eq!(state.bust, 2);
    }

    #[test]
    fn a_meta_error_or_an_oversized_file_keeps_the_preview() {
        let mut state = FileWatchState::default();
        let limit = |size: u64| if size > 10 { Some("too large".to_string()) } else { None };
        assert!(!state.meta_answer(Some("nope".into()), None, None, limit));
        assert_eq!(state.error.as_deref(), Some("nope"));
        assert!(!state.meta_answer(None, Some(50), Some("v1".into()), limit));
        assert_eq!(state.error.as_deref(), Some("too large"));
        assert_eq!(state.bust, 0);
    }

    #[test]
    fn a_change_event_drops_the_shown_version() {
        let mut state = FileWatchState::default();
        state.shown_version = Some("v1".into());
        let request = state.sync_request;
        assert!(state.change_event(Some("v2".into())));
        assert_eq!(state.sync_request, request + 1);
        assert_eq!(state.shown_version.as_deref(), Some("v2"));
        // A body that cannot be parsed leaves the version null.
        assert!(!state.change_event(None));
        assert_eq!(state.shown_version, None);
    }

    #[test]
    fn only_the_first_reopen_arms_a_retry() {
        let mut state = FileWatchState::default();
        assert_eq!(state.reopen(false, HEARTBEAT), Some(1000));
        assert_eq!(state.failures, 1);
        // `??=` short-circuits: no timer and no post-increment while armed.
        assert_eq!(state.reopen(true, HEARTBEAT), None);
        assert_eq!(state.failures, 1);
        assert_eq!(state.reopen(false, HEARTBEAT), Some(2000));
        assert_eq!(state.failures, 2);
    }

    #[test]
    fn the_reset_clears_the_view() {
        let mut state = FileWatchState {
            watching: true,
            bust: 4,
            size: Some(10),
            error: Some("x".into()),
            shown_version: Some("v1".into()),
            ..Default::default()
        };
        state.reset();
        assert_eq!(state.bust, 0);
        assert_eq!(state.size, None);
        assert_eq!(state.error, None);
        assert!(!state.watching);
        assert_eq!(state.shown_version, None);
        assert_eq!(state.stale_timeout(HEARTBEAT), 75_000);
    }
}

#[cfg(test)]
mod use_file_watch_depth_tests {
    use super::*;

    const HEARTBEAT: u64 = 30_000;

    #[test]
    fn url_params_use_url_search_params_encoding() {
        assert_eq!(form_encode("a b"), "a+b");
        assert_eq!(form_encode("a/b?c=d&e"), "a%2Fb%3Fc%3Dd%26e");
        // `! ' ( ) ~` are encoded by URLSearchParams (unlike encodeURIComponent).
        assert_eq!(form_encode("!'()~"), "%21%27%28%29%7E");
        assert_eq!(
            get_file_api_url(
                "a%20b",
                "watch",
                Some("s 1"),
                Some("p 2"),
                &[("v", Some("1 2".into())), ("k k", Some("x/y".into()))]
            ),
            "/api/files/a%20b?type=watch&sessionId=s+1&holder=p+2&v=1+2&k+k=x%2Fy"
        );
    }

    #[test]
    fn a_null_version_always_counts_as_a_change() {
        let mut state = FileWatchState::default();
        // First answer with a version: shown was null, so changed.
        assert!(state.meta_answer(None, Some(10), Some("10:1".into()), |_| None));
        assert_eq!(state.bust, 1);
        // Left side non-null, next null: fileVersionChanged is true.
        assert!(state.meta_answer(None, Some(10), None, |_| None));
        assert_eq!(state.bust, 2);
        assert_eq!(state.shown_version, None);
        // Both null: `shown === null` still makes it a change.
        assert!(state.meta_answer(None, Some(10), None, |_| None));
        assert_eq!(state.bust, 3);
    }

    #[test]
    fn change_event_payload_rejects_oversized_before_busting() {
        let mut state = FileWatchState::default();
        let limit = |size: u64| if size > 100 { Some("too large".to_string()) } else { None };
        assert!(!state.change_event_payload(true, Some(200), Some("200:1".into()), limit));
        assert_eq!(state.error.as_deref(), Some("too large"));
        assert_eq!(state.size, Some(200));
        assert_eq!(state.bust, 0);
        assert_eq!(state.shown_version, None);
        // A valid change clears the error, records the version and busts.
        assert!(state.change_event_payload(true, Some(50), Some("50:1".into()), limit));
        assert_eq!(state.error, None);
        assert_eq!(state.shown_version.as_deref(), Some("50:1"));
        assert_eq!(state.bust, 1);
        // A parse failure ignores the body but still clears and busts.
        assert!(state.change_event_payload(false, None, None, limit));
        assert_eq!(state.error, None);
        assert_eq!(state.shown_version, None);
        assert_eq!(state.bust, 2);
    }

    #[test]
    fn watch_recovery_arms_one_retry_and_counts_only_on_fire() {
        let mut recovery = WatchRecoveryState::default();
        recovery.alive();
        assert!(recovery.stale_armed);
        assert!(recovery.event("ping"));
        assert!(!recovery.event("other"));
        // A non-closed error does nothing.
        recovery.error(false, HEARTBEAT);
        assert!(!recovery.retry_armed);
        assert_eq!(recovery.error(true, HEARTBEAT), Some(1000));
        assert!(recovery.retry_armed);
        assert!(!recovery.stale_armed);
        assert_eq!(recovery.failures, 1);
        // A second reopen while the timer is outstanding changes nothing.
        assert_eq!(recovery.reopen(HEARTBEAT), None);
        assert_eq!(recovery.failures, 1);
        // The timer fires: attempt bumps, then the next retry uses 2s.
        recovery.retry_fired();
        assert_eq!(recovery.attempt, 1);
        assert_eq!(recovery.reopen(HEARTBEAT), Some(2000));
        assert_eq!(recovery.failures, 2);
        recovery.connected();
        assert_eq!(recovery.failures, 0);
        recovery.teardown();
        assert!(!recovery.stale_armed);
        assert!(!recovery.retry_armed);
    }

    #[test]
    fn connected_resets_failures_and_starts_a_fresh_sync() {
        let mut state = FileWatchState::default();
        state.failures = 4;
        let request = state.connected();
        assert_eq!(state.failures, 0);
        assert_eq!(request, 1);
        assert!(state.watching);
    }
}
