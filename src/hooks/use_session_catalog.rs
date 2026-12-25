//! Translated from pi-web hooks/useSessionCatalog.ts, function by function:
//! `RUNNING_SESSIONS_POLL_MS = 2500`, `SESSION_DETAILS_HYDRATION_DELAY_MS =
//! 750` and `INITIAL_SUMMARY_WAIT_MS = 15_000`, `sessionListUrl(summary,
//! force)` (`?summary=1`, else `?force=1`, else plain), `sameIdsOr(previous,
//! ids)` (a new `Set` only when the ids differ in size or membership — "a new
//! Set every 2.5 s poll would rebuild every tree row"), `loadSessions` (bump
//! the load id, `GET` with `cache: "no-store"`, drop the answer when a newer
//! load started, store the version, `setAllSessions`, run `alongside()`, mark
//! the details loaded unless the list is a summary with `detailsPending`
//! rows, treat the fetched running sets as an initial fallback only when the
//! poll is not yet authoritative, call `onSessionsLoaded`, clear the error,
//! and return `needsDetails`), the first-load effect (summary first, then
//! after the hydration delay a forced full load when the summary still owes
//! details; every later `refreshKey` bump reloads without forcing, because
//! forcing would bump the version and make every other tab reload again), and
//! the visible-tab poll (abort the previous request, record the start time,
//! apply the running sets only together with the session list of the same
//! moment, `noteUiRevision`, reload on a moved version unless the first
//! summary is still in flight within `INITIAL_SUMMARY_WAIT_MS`, re-schedule,
//! and `noteRunningPoll`).
//!
//! TODO(untranslated): `fetch`, `AbortController`, `setTimeout`/`setInterval`,
//! `document.visibilityState` — network, timers and DOM; the URLs, the id and
//! version guards, the poll state machine and all four time constants are
//! below.
//! TODO(untranslated): `useState`/`useRef`/`useEffect` — React; the state is
//! `SessionCatalogState`.
//! Integration: `noteRunningPoll` (lib/page-debug.ts), `createServerClock`
//! (lib/unread-markers.ts) and `SessionInfo` (lib/types.ts) are other lines'
//! files.

pub const MODULE: &str = "hooks/useSessionCatalog.ts";

/// The running poll's cadence.
pub const RUNNING_SESSIONS_POLL_MS: u64 = 2500;
/// How long after the summary the full details are asked for.
pub const SESSION_DETAILS_HYDRATION_DELAY_MS: u64 = 750;
/// How long the running poll leaves an unknown list version to the first
/// summary (a cold disk).
pub const INITIAL_SUMMARY_WAIT_MS: u64 = 15_000;

/// The three list URLs, in `sessionListUrl`'s own order: a summary wins over
/// `force`.
pub fn session_list_url(summary: bool, force: bool) -> &'static str {
    if summary {
        "/api/sessions?summary=1"
    } else if force {
        "/api/sessions?force=1"
    } else {
        "/api/sessions"
    }
}

/// `loadSessions`'s non-ok error: `HTTP ${res.status}`.
pub fn session_list_http_error(status: u16) -> String {
    format!("HTTP {status}")
}

/// The visible-tab poll's scheduler state: visibility gates arming and polling,
/// and hiding clears the timer and aborts the in-flight request.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PollSchedulerState {
    pub stopped: bool,
    pub visible: bool,
    pub timer_armed: bool,
    pub controller_active: bool,
}

impl PollSchedulerState {
    pub fn new(visible: bool) -> Self {
        Self {
            stopped: false,
            visible,
            timer_armed: false,
            controller_active: false,
        }
    }

    /// `schedule()`: `clearTimer(); if (stopped || visibilityState !==
    /// "visible") return; timer = setTimeout(poll, 2500)`.
    pub fn schedule(&mut self) -> bool {
        self.timer_armed = false;
        if self.stopped || !self.visible {
            return false;
        }
        self.timer_armed = true;
        true
    }

    /// `poll()`'s entry: a stopped or hidden page does not start a request.
    pub fn may_poll(&mut self) -> bool {
        if self.stopped || !self.visible {
            return false;
        }
        // A new controller aborts the previous one; only one is active.
        self.controller_active = true;
        true
    }

    /// `poll()`'s finally: clear the controller if it is still current, then
    /// schedule the next tick (which checks visibility and stopped).
    pub fn finish_poll(&mut self) -> bool {
        self.controller_active = false;
        self.schedule()
    }

    /// `visibilitychange`: visible polls now; hidden clears the timer and
    /// aborts the in-flight request.
    pub fn visibility_changed(&mut self, visible: bool) -> bool {
        self.visible = visible;
        if visible {
            return self.may_poll();
        }
        self.timer_armed = false;
        self.controller_active = false;
        false
    }

    /// Cleanup: stopped, timer cleared, request aborted.
    pub fn stop(&mut self) {
        self.stopped = true;
        self.timer_armed = false;
        self.controller_active = false;
    }
}

/// `sameIdsOr(previous, ids)`: returns the previous set when it holds exactly
/// the same ids, so `setRunningSessionIds((previous) => sameIdsOr(...))`
/// leaves the identity alone.
pub fn same_ids_or<'a>(previous: &'a [String], ids: &[String]) -> std::borrow::Cow<'a, [String]> {
    if previous.len() != ids.len() {
        return std::borrow::Cow::Owned(ids.to_vec());
    }
    for id in ids {
        if !previous.iter().any(|known| known == id) {
            return std::borrow::Cow::Owned(ids.to_vec());
        }
    }
    std::borrow::Cow::Borrowed(previous)
}

/// `loadSessions`'s answer check: only the newest load may write anything.
pub fn load_answer_is_current(answer_id: u64, load_id: u64) -> bool {
    answer_id == load_id
}

/// Whether a summary list still owes a full scan: `detailsPending === true` on
/// any row.
pub fn summary_needs_details(summary: bool, any_details_pending: bool) -> bool {
    summary && any_details_pending
}

/// Whether the details-hydration flag flips to loaded: anything but a summary
/// that still owes details.
pub fn details_loaded_after_load(summary: bool, any_details_pending: bool) -> bool {
    !summary_needs_details(summary, any_details_pending)
}

/// The poll's version decision: reload when the polled version differs and the
/// first summary is not still in flight (its version is unknown, not stale).
pub fn poll_should_reload_list(
    polled_version: u64,
    known_version: Option<u64>,
    summary_started_at: Option<u64>,
    now: u64,
) -> bool {
    let summary_in_flight = match summary_started_at {
        Some(started) => now.saturating_sub(started) < INITIAL_SUMMARY_WAIT_MS,
        None => false,
    };
    !summary_in_flight && known_version != Some(polled_version)
}

/// The poll's own state: whether it is authoritative for the running sets, and
/// when the sets were last observed (`latest`/`before` on this page's clock).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PollObservation {
    pub authoritative: bool,
    pub latest: Option<u64>,
    pub before: Option<u64>,
}

impl PollObservation {
    /// A poll's answer: the request's start time is the observation
    /// ("the server saw this set no earlier, so a marker dated by it is never
    /// late").
    pub fn note_poll(&mut self, started_at: u64) {
        self.authoritative = true;
        self.before = self.latest;
        self.latest = Some(started_at);
    }

    /// The session-list fallback: only while the poll is not authoritative, and
    /// then the observation is the answer time.
    pub fn note_list_fallback(&mut self, now: u64) -> bool {
        if self.authoritative {
            return false;
        }
        self.before = self.latest;
        self.latest = Some(now);
        true
    }
}

/// The catalog's state.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SessionCatalogState {
    pub sessions: usize,
    pub session_list_version: Option<u64>,
    pub load_id: u64,
    pub initial_summary_started_at: Option<u64>,
    pub loading: bool,
    pub details_loaded: bool,
    pub error: Option<String>,
    pub running: Vec<String>,
    pub awaiting_input: Vec<String>,
    pub subagents_active: Vec<String>,
    /// The sessions the last answer said finish without a notice.
    pub suppressed_completion: Vec<String>,
    pub poll: PollObservation,
    pub initial_load_done: bool,
}

impl SessionCatalogState {
    pub fn new() -> Self {
        Self {
            loading: true,
            ..Default::default()
        }
    }

    /// `loadSessions`: a new load id (which makes every older answer stale).
    pub fn begin_load(&mut self, show_loading: bool) -> u64 {
        self.load_id += 1;
        if show_loading {
            self.loading = true;
        }
        self.load_id
    }

    /// A successful list answer.
    pub fn list_answer(
        &mut self,
        answer_id: u64,
        version: u64,
        sessions: usize,
        summary: bool,
        any_details_pending: bool,
        running_ids: &[String],
        awaiting_ids: &[String],
        suppressed: &[String],
        now: u64,
    ) -> bool {
        if !load_answer_is_current(answer_id, self.load_id) {
            return false;
        }
        self.session_list_version = Some(version);
        self.sessions = sessions;
        if details_loaded_after_load(summary, any_details_pending) {
            self.details_loaded = true;
        }
        if self.poll.note_list_fallback(now) {
            self.suppressed_completion = suppressed.to_vec();
            self.running = same_ids_or(&self.running, running_ids).into_owned();
            self.awaiting_input = same_ids_or(&self.awaiting_input, awaiting_ids).into_owned();
        }
        self.error = None;
        true
    }

    /// A failed list answer: only the newest load shows the error.
    pub fn list_error(&mut self, answer_id: u64, message: String) {
        if load_answer_is_current(answer_id, self.load_id) {
            self.error = Some(message);
        }
    }

    /// The `finally`: only the newest load clears `loading`.
    pub fn finish_load(&mut self, answer_id: u64) {
        if load_answer_is_current(answer_id, self.load_id) {
            self.loading = false;
        }
    }

    /// `applyRunning`: the poll's running sets, applied once per answer.
    pub fn apply_running(
        &mut self,
        applied: &mut bool,
        running_ids: &[String],
        awaiting_ids: &[String],
        subagents_ids: &[String],
    ) {
        if *applied {
            return;
        }
        *applied = true;
        self.running = same_ids_or(&self.running, running_ids).into_owned();
        self.awaiting_input = same_ids_or(&self.awaiting_input, awaiting_ids).into_owned();
        self.subagents_active = same_ids_or(&self.subagents_active, subagents_ids).into_owned();
    }

    /// The poll's `noteUiRevision` call is unconditional — a null or non-finite
    /// revision is the hook's business, not this state's.
    pub fn ui_revision_to_note(&self, revision: Option<u64>) -> Option<u64> {
        revision
    }

    /// The first-load effect: the summary is asked for with `loading` shown, and
    /// the hydration timer is armed only when the summary still owes details.
    pub fn first_load(&mut self, now: u64) -> bool {
        self.initial_load_done = true;
        self.initial_summary_started_at = Some(now);
        true
    }

    /// The summary answered: the initial wait marker is cleared, and the
    /// hydration timer is needed only when details are still owed.
    pub fn summary_answered(&mut self, needs_details: bool) -> bool {
        self.initial_summary_started_at = None;
        needs_details
    }

    /// `refreshKey` bumped after the first load: a plain reload, never forced.
    pub fn refresh_key_reload(&mut self) -> (bool, bool, bool) {
        // showLoading false, force false, summary false.
        (false, false, false)
    }

    /// The poll's answer: marks the poll authoritative, records the request
    /// start as the latest observation and replaces the suppressed set.
    pub fn note_poll_answer(&mut self, started_at: u64, suppressed: &[String]) {
        self.poll.note_poll(started_at);
        self.suppressed_completion = suppressed.to_vec();
    }

    /// The details hydration timer is armed only while the effect is active
    /// and the summary still owes details.
    pub fn should_arm_hydration(active: bool, needs_details: bool) -> bool {
        active && needs_details
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_urls_match_source() {
        assert_eq!(RUNNING_SESSIONS_POLL_MS, 2500);
        assert_eq!(SESSION_DETAILS_HYDRATION_DELAY_MS, 750);
        assert_eq!(INITIAL_SUMMARY_WAIT_MS, 15_000);
        assert_eq!(session_list_url(true, true), "/api/sessions?summary=1");
        assert_eq!(session_list_url(false, true), "/api/sessions?force=1");
        assert_eq!(session_list_url(false, false), "/api/sessions");
    }
}

#[cfg(test)]
mod use_session_catalog_extra_tests {
    use super::*;

    fn ids(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn same_ids_keeps_the_identity() {
        let previous = ids(&["a", "b"]);
        let same = same_ids_or(&previous, &ids(&["b", "a"]));
        assert!(matches!(same, std::borrow::Cow::Borrowed(_)));

        let more = same_ids_or(&previous, &ids(&["a", "b", "c"]));
        assert!(matches!(more, std::borrow::Cow::Owned(_)));
        assert_eq!(more.len(), 3);

        let different = same_ids_or(&previous, &ids(&["a", "c"]));
        assert!(matches!(different, std::borrow::Cow::Owned(_)));
    }

    #[test]
    fn only_the_newest_load_writes() {
        let mut state = SessionCatalogState::new();
        let first = state.begin_load(true);
        let second = state.begin_load(false);
        assert!(load_answer_is_current(second, state.load_id));
        assert!(!load_answer_is_current(first, state.load_id));
        // A stale answer changes nothing and a stale error is not shown.
        assert!(!state.list_answer(
            first,
            1,
            10,
            false,
            false,
            &[],
            &[],
            &[],
            1000
        ));
        state.list_error(first, "boom".into());
        assert_eq!(state.error, None);
        assert!(state.list_answer(second, 2, 10, false, false, &[], &[], &[], 1000));
        assert_eq!(state.session_list_version, Some(2));
        state.finish_load(second);
        assert!(!state.loading);
    }

    #[test]
    fn a_summary_with_pending_details_keeps_the_flag_false() {
        assert!(summary_needs_details(true, true));
        assert!(!summary_needs_details(true, false));
        assert!(!summary_needs_details(false, true));
        assert!(!details_loaded_after_load(true, true));
        assert!(details_loaded_after_load(true, false));
        assert!(details_loaded_after_load(false, true));

        let mut state = SessionCatalogState::new();
        let load = state.begin_load(true);
        state.list_answer(load, 1, 3, true, true, &[], &[], &[], 1000);
        assert!(!state.details_loaded);
    }

    #[test]
    fn a_cold_summary_holds_back_the_version_reload() {
        // The summary is in flight: the unknown version must not trigger a scan.
        assert!(!poll_should_reload_list(9, None, Some(1000), 1000 + 14_999));
        // Past the wait, the poll reloads again.
        assert!(poll_should_reload_list(9, None, Some(1000), 1000 + 15_000));
        // No summary in flight: a moved version reloads.
        assert!(poll_should_reload_list(3, Some(2), None, 5000));
        assert!(!poll_should_reload_list(2, Some(2), None, 5000));
    }

    #[test]
    fn the_poll_becomes_authoritative_and_the_list_stops_writing_sets() {
        let mut state = SessionCatalogState::new();
        // Before any poll, the list answer fills the running sets.
        let load = state.begin_load(false);
        state.list_answer(
            load,
            1,
            2,
            true,
            false,
            &ids(&["s1"]),
            &[],
            &ids(&["s9"]),
            1000,
        );
        assert_eq!(state.running, ids(&["s1"]));
        assert_eq!(state.suppressed_completion, ids(&["s9"]));
        assert_eq!(state.poll.latest, Some(1000));

        // The poll answers: it becomes authoritative.
        state.poll.note_poll(2000);
        assert!(state.poll.authoritative);
        assert_eq!(state.poll.latest, Some(2000));
        assert_eq!(state.poll.before, Some(1000));

        // A late list answer no longer overwrites the sets.
        let load = state.begin_load(false);
        state.list_answer(
            load,
            2,
            2,
            true,
            false,
            &ids(&["s2"]),
            &[],
            &[],
            3000,
        );
        assert_eq!(state.running, ids(&["s1"]));
        // But it still stores the list and clears the error.
        assert_eq!(state.session_list_version, Some(2));
    }

    #[test]
    fn the_polls_sets_apply_once_per_answer() {
        let mut state = SessionCatalogState::new();
        let mut applied = false;
        state.apply_running(
            &mut applied,
            &ids(&["s1"]),
            &ids(&["s2"]),
            &ids(&["s3"]),
        );
        assert!(applied);
        assert_eq!(state.running, ids(&["s1"]));
        assert_eq!(state.awaiting_input, ids(&["s2"]));
        assert_eq!(state.subagents_active, ids(&["s3"]));
        // A second call for the same answer does nothing.
        state.apply_running(
            &mut applied,
            &ids(&["other"]),
            &[],
            &[],
        );
        assert_eq!(state.running, ids(&["s1"]));
    }

    #[test]
    fn the_first_load_and_refresh_key_paths() {
        let mut state = SessionCatalogState::new();
        assert!(state.first_load(1000));
        assert!(state.initial_load_done);
        assert_eq!(state.initial_summary_started_at, Some(1000));
        // The summary answered without pending details: no hydration timer.
        assert!(!state.summary_answered(false));
        assert_eq!(state.initial_summary_started_at, None);
        // A refreshKey bump afterwards reloads plainly (no loading, no force,
        // no summary).
        assert_eq!(state.refresh_key_reload(), (false, false, false));
        assert_eq!(state.ui_revision_to_note(Some(4)), Some(4));
        assert_eq!(state.ui_revision_to_note(None), None);
    }
}

#[cfg(test)]
mod use_session_catalog_depth_tests {
    use super::*;

    fn ids(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn poll_scheduler_respects_visibility_stop_and_single_request() {
        let mut scheduler = PollSchedulerState::new(true);
        assert!(scheduler.schedule());
        assert!(scheduler.timer_armed);
        assert!(scheduler.may_poll());
        assert!(scheduler.controller_active);
        // Poll's finally: controller cleared, next tick armed when visible.
        assert!(scheduler.finish_poll());
        assert!(!scheduler.controller_active);
        // Hiding aborts and disarms; a hidden poll never starts.
        assert!(!scheduler.visibility_changed(false));
        assert!(!scheduler.timer_armed);
        assert!(!scheduler.controller_active);
        assert!(!scheduler.may_poll());
        // Becoming visible polls immediately.
        assert!(scheduler.visibility_changed(true));
        assert!(scheduler.controller_active);
        // A stopped scheduler never runs again.
        scheduler.stop();
        assert!(!scheduler.schedule());
        assert!(!scheduler.may_poll());
        assert!(!scheduler.finish_poll());
    }

    #[test]
    fn poll_answer_sets_suppressed_and_observations_once() {
        let mut state = SessionCatalogState::new();
        state.note_poll_answer(2000, &ids(&["s9"]));
        assert!(state.poll.authoritative);
        assert_eq!(state.poll.latest, Some(2000));
        assert_eq!(state.suppressed_completion, ids(&["s9"]));
        // The next answer moves latest to before.
        state.note_poll_answer(4500, &[]);
        assert_eq!(state.poll.latest, Some(4500));
        assert_eq!(state.poll.before, Some(2000));
        assert!(state.suppressed_completion.is_empty());
    }

    #[test]
    fn summary_errors_and_hydration_guards_match_source() {
        assert_eq!(session_list_http_error(502), "HTTP 502");
        assert!(SessionCatalogState::should_arm_hydration(true, true));
        assert!(!SessionCatalogState::should_arm_hydration(false, true));
        assert!(!SessionCatalogState::should_arm_hydration(true, false));
        // A summary that still owes details leaves details_loaded false.
        let mut state = SessionCatalogState::new();
        let load = state.begin_load(true);
        assert!(state.list_answer(load, 1, 2, true, true, &[], &[], &[], 100));
        assert!(!state.details_loaded);
        // A later non-summary answer sets it.
        let load = state.begin_load(false);
        assert!(state.list_answer(load, 2, 2, false, true, &[], &[], &[], 200));
        assert!(state.details_loaded);
    }

    #[test]
    fn a_list_error_from_an_older_load_is_ignored() {
        let mut state = SessionCatalogState::new();
        let first = state.begin_load(true);
        let second = state.begin_load(false);
        state.list_error(first, "old".into());
        assert_eq!(state.error, None);
        state.list_error(second, "new".into());
        assert_eq!(state.error.as_deref(), Some("new"));
        state.finish_load(first);
        assert!(state.loading);
        state.finish_load(second);
        assert!(!state.loading);
    }
}
