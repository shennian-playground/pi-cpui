//! Translated from pi-web hooks/useDebouncedQuery.ts, function by function:
//! the `settled` state (`{ url, data }` or `{ url, failed: true }` or null),
//! the effect keyed on `[url, delayMs]` (a null `url` disables it; an
//! `AbortController`; a `setTimeout(delayMs)` that fetches with
//! `{ signal }`, throws `request failed: ${res.status}` on a non-ok answer,
//! parses `res.json()`, and settles `{ url, data }`; the catch settles
//! `{ url, failed: true }` only when `!controller.signal.aborted`, so a
//! request a newer URL replaced never shows as failed; the cleanup aborts the
//! controller and clears the timer), the `current` selector (`settled !== null
//! && settled.url === url`), and the three returned flags: `data` only from a
//! matching settled answer, `failed` only from a matching failure, `loading`
//! exactly `url !== null && current === null` (so a null URL is never loading
//! and a failure is never loading).
//!
//! TODO(untranslated): `fetch`, `AbortController`/`AbortSignal` and the
//! `setTimeout` timer — no network or timers in the Rust port; the request
//! shape, the abort rule and the flagged state are below.
//! TODO(untranslated): `useState`/`useEffect` — React; the transitions are
//! `DebouncedQueryState`.

pub const MODULE: &str = "hooks/useDebouncedQuery.ts";

/// `useDebouncedQuery(url, delayMs = 150)`.
pub const DEBOUNCED_QUERY_DELAY_MS: u64 = 150;
pub const DEBOUNCED_QUERY_DEFAULT_MS: u64 = 150;
/// The thrown message for a non-ok answer: `` `request failed: ${res.status}` ``.
pub const DEBOUNCED_QUERY_ERROR_PREFIX: &str = "request failed: ";

/// The status word the old surface exposed; kept for callers that matched on
/// it. `Idle` is "settled with data for the current URL", `Loading` is
/// `loading`, `Failed` is `failed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DebouncedState {
    Idle,
    Loading,
    Failed,
}

pub fn debounced_state(has_url: bool, settled_for_current: bool, failed: bool) -> DebouncedState {
    if !has_url {
        DebouncedState::Idle
    } else if settled_for_current && failed {
        DebouncedState::Failed
    } else if settled_for_current {
        DebouncedState::Idle
    } else {
        DebouncedState::Loading
    }
}

/// The thrown error text for a status.
pub fn debounced_query_error(status: u16) -> String {
    format!("{DEBOUNCED_QUERY_ERROR_PREFIX}{status}")
}

/// The effect's first guard: a null URL disables the request entirely; any
/// other URL arms one after `delay_ms` (`setTimeout(..., delayMs)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DebouncedQueryEffect {
    Disabled,
    FetchAfter { url: String, delay_ms: u64 },
}

pub fn debounced_query_effect(url: Option<&str>, delay_ms: u64) -> DebouncedQueryEffect {
    match url {
        None => DebouncedQueryEffect::Disabled,
        Some(url) => DebouncedQueryEffect::FetchAfter {
            url: url.to_string(),
            delay_ms,
        },
    }
}

/// The response branch of the fetch chain: a non-ok answer throws
/// `request failed: ${status}`, an ok answer parses JSON and settles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebouncedResponseAction {
    ParseJson,
    Fail(u16),
}

pub fn debounced_response_action(ok: bool, status: u16) -> DebouncedResponseAction {
    if ok {
        DebouncedResponseAction::ParseJson
    } else {
        DebouncedResponseAction::Fail(status)
    }
}

/// What one settled answer holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settled<T> {
    pub url: String,
    pub data: Option<T>,
    pub failed: bool,
}

/// The hook's state: the last settled answer (tagged with the URL it answered)
/// and the URL currently asked for.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DebouncedQueryState<T> {
    pub url: Option<String>,
    pub settled: Option<Settled<T>>,
}

/// The three values the hook returns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebouncedQueryView<T> {
    pub data: Option<T>,
    pub failed: bool,
    pub loading: bool,
}

impl<T: Clone> DebouncedQueryState<T> {
    /// A new `url` (or `delayMs`): the previous request is aborted and nothing
    /// is settled yet for the new one.
    pub fn set_url(&mut self, url: Option<String>) {
        self.url = url;
    }

    /// A successful answer for `url`.
    pub fn settle_data(&mut self, url: &str, data: T) {
        self.settled = Some(Settled {
            url: url.to_string(),
            data: Some(data),
            failed: false,
        });
    }

    /// The catch branch. An aborted request is ignored: a request the next
    /// URL replaced lands there aborted, and the next URL's answer is the one
    /// that matters.
    pub fn settle_failure(&mut self, url: &str, aborted: bool) {
        if aborted {
            return;
        }
        self.settled = Some(Settled {
            url: url.to_string(),
            data: None,
            failed: true,
        });
    }

    /// `const current = settled !== null && settled.url === url ? settled : null`
    pub fn current(&self) -> Option<&Settled<T>> {
        let url = self.url.as_deref()?;
        self.settled.as_ref().filter(|settled| settled.url == url)
    }

    pub fn view(&self) -> DebouncedQueryView<T> {
        let current = self.current();
        DebouncedQueryView {
            data: current.and_then(|settled| settled.data.clone()),
            failed: current.map(|settled| settled.failed).unwrap_or(false),
            loading: self.url.is_some() && current.is_none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debounced_matches_source() {
        assert_eq!(debounced_state(true, false, false), DebouncedState::Loading);
        assert_eq!(DEBOUNCED_QUERY_DELAY_MS, 150);
        assert_eq!(DEBOUNCED_QUERY_DEFAULT_MS, 150);
        assert_eq!(debounced_query_error(404), "request failed: 404");
    }
}

#[cfg(test)]
mod use_debounced_query_extra_tests {
    use super::*;

    fn state_with(url: &str) -> DebouncedQueryState<u32> {
        let mut state = DebouncedQueryState::default();
        state.set_url(Some(url.to_string()));
        state
    }

    #[test]
    fn loading_until_settled_for_the_current_url() {
        let state = state_with("/api/a");
        let view = state.view();
        assert!(view.loading);
        assert_eq!(view.data, None);
        assert!(!view.failed);
    }

    #[test]
    fn data_matches_only_its_own_url() {
        let mut state = state_with("/api/a");
        state.settle_data("/api/a", 7);
        assert_eq!(
            state.view(),
            DebouncedQueryView {
                data: Some(7),
                failed: false,
                loading: false
            }
        );
        // A newer URL makes the old answer invisible and the view loading.
        state.set_url(Some("/api/b".to_string()));
        assert_eq!(
            state.view(),
            DebouncedQueryView {
                data: None,
                failed: false,
                loading: true
            }
        );
    }

    #[test]
    fn aborted_failures_are_ignored() {
        let mut state = state_with("/api/a");
        state.settle_failure("/api/a", true);
        assert_eq!(state.settled, None);
        assert!(state.view().loading);

        state.settle_failure("/api/a", false);
        assert_eq!(
            state.view(),
            DebouncedQueryView {
                data: None,
                failed: true,
                loading: false
            }
        );
    }

    #[test]
    fn null_url_is_never_loading() {
        let mut state = state_with("/api/a");
        state.settle_data("/api/a", 1);
        state.set_url(None);
        assert_eq!(
            state.view(),
            DebouncedQueryView {
                data: None,
                failed: false,
                loading: false
            }
        );
    }
}

#[cfg(test)]
mod use_debounced_query_depth_tests {
    use super::*;

    #[test]
    fn effect_disables_only_on_null() {
        assert_eq!(
            debounced_query_effect(None, 150),
            DebouncedQueryEffect::Disabled
        );
        assert_eq!(
            debounced_query_effect(Some(""), 150),
            DebouncedQueryEffect::FetchAfter {
                url: "".into(),
                delay_ms: 150
            }
        );
        assert_eq!(
            debounced_query_effect(Some("/api/x"), 0),
            DebouncedQueryEffect::FetchAfter {
                url: "/api/x".into(),
                delay_ms: 0
            }
        );
    }

    #[test]
    fn response_action_checks_ok_before_status() {
        assert_eq!(debounced_response_action(true, 200), DebouncedResponseAction::ParseJson);
        assert_eq!(debounced_response_action(true, 500), DebouncedResponseAction::ParseJson);
        assert_eq!(debounced_response_action(false, 404), DebouncedResponseAction::Fail(404));
        assert_eq!(debounced_response_action(false, 0), DebouncedResponseAction::Fail(0));
        assert_eq!(debounced_query_error(0), "request failed: 0");
        assert_eq!(debounced_query_error(503), "request failed: 503");
    }

    #[test]
    fn failure_is_cleared_by_a_new_url_and_old_answers_are_invisible() {
        let mut state = DebouncedQueryState::<u32>::default();
        state.set_url(Some("/a".into()));
        state.settle_failure("/a", false);
        assert!(state.view().failed);
        assert!(!state.view().loading);
        assert_eq!(state.view().data, None);
        // Same URL's failure remains failed until a new URL or answer.
        state.set_url(Some("/b".into()));
        assert!(state.view().loading);
        assert!(!state.view().failed);
        // A success for the old URL does not show for /b.
        state.settle_data("/a", 9);
        assert_eq!(state.view().data, None);
        assert!(state.view().loading);
        state.settle_data("/b", 2);
        assert_eq!(state.view().data, Some(2));
        assert!(!state.view().loading);
    }

    #[test]
    fn null_url_after_data_hides_the_data() {
        let mut state = DebouncedQueryState::<u32>::default();
        state.set_url(Some("/a".into()));
        state.settle_data("/a", 5);
        state.set_url(None);
        assert_eq!(
            state.view(),
            DebouncedQueryView {
                data: None,
                failed: false,
                loading: false
            }
        );
        // The settled record itself is kept tagged with its URL.
        assert_eq!(state.current(), None);
        assert_eq!(state.settled.as_ref().unwrap().url, "/a");
    }
}
