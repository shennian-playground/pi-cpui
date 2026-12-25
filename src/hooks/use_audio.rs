//! Translated from pi-web hooks/useAudio.ts, function by function:
//! `playTone` (two sine notes 523.25/659.25 Hz, 0.18 s apart, a 0.02 s linear
//! attack to 0.18 and a 0.45 s exponential fall to 0.001), the `enabled`
//! storage read (`"pi-sound-enabled"`, absent means on, a storage throw means
//! on), `getCtx` (one context, recreated only when closed/absent),
//! `scheduleIdleSuspend` (1000 ms, then suspend only if no resume is in flight
//! and no hold is outstanding), `runBriefly` (resuming++, `onRunning`, then
//! settle: resuming-- and re-arm the idle suspend), `unlockAudio`
//! (`force` or enabled, absent or already running does nothing), `toggle`
//! (flip, unlock when enabling, suspend when disabling, persist `String(next)`),
//! `holdAudio` (holds++, clear the idle timer, resume when not running; the
//! returned release is idempotent, holds--, and re-arms the idle suspend),
//! `playDone` (enabled, then a chime dropped when sound was turned off during
//! the resume or when `Date.now() - requestedAt > AUDIO_STALE_CHIME_MS`), and
//! the prewarm effect (`AUDIO_PREWARM_QUIET_MS` quiet since the last
//! pointerdown/keydown/wheel or mount, `document.readyState === "complete"`,
//! retry in `max(100, quiet - quietFor)`, then `requestIdleCallback` with a
//! 1000 ms timeout, or synchronously without it; `prewarm` makes the context
//! once and suspends it when it came up running with nothing in flight).
//!
//! TODO(untranslated): the Web Audio graph itself (`new AudioContext()`,
//! `createOscillator`, `createGain`, `gain.gain.setValueAtTime` /
//! `linearRampToValueAtTime` / `exponentialRampToValueAtTime`, `osc.start` /
//! `osc.stop`) — no audio backend in the Rust port; the schedule and every
//! number it uses are below.
//! TODO(untranslated): `useRef`/`useCallback`/`useEffect` wiring and the
//! `window.addEventListener` registration — React/DOM; the state it drives is
//! `AudioState`.
//! TODO(untranslated): `localStorage.getItem`/`setItem` — DOM; the parse and
//! the `String(next)` encoding are `audio_enabled_from_storage` and
//! `audio_storage_value`.

pub const MODULE: &str = "hooks/useAudio.ts";

/// How long the context keeps running after a chime, an unlock or a hold. The
/// chime lasts 0.63 s; the rest leaves room for output latency.
pub const AUDIO_IDLE_SUSPEND_MS: u64 = 1000;
/// A chime whose `resume()` took longer than this is dropped.
pub const AUDIO_STALE_CHIME_MS: u64 = 3000;
/// The context is made ahead once the page has been quiet this long.
pub const AUDIO_PREWARM_QUIET_MS: u64 = 2000;
/// The prewarm retry never sleeps less than this (`Math.max(100, …)`).
pub const AUDIO_PREWARM_MIN_RETRY_MS: u64 = 100;
/// `requestIdleCallback(prewarm, { timeout: 1000 })`.
pub const AUDIO_PREWARM_IDLE_TIMEOUT_MS: u64 = 1000;
/// `localStorage.getItem("pi-sound-enabled")`.
pub const AUDIO_SOUND_STORAGE_KEY: &str = "pi-sound-enabled";
/// The three inputs that push the prewarm back, registered with
/// `{ capture: true, passive: true }`.
pub const AUDIO_PREWARM_INPUTS: [&str; 3] = ["pointerdown", "keydown", "wheel"];

/// `playTone`: `[523.25, 659.25]`, `i * 0.18`, attack 0.02 to 0.18, then
/// `exponentialRampToValueAtTime(0.001, t + 0.45)`, `osc.start(t)` and
/// `osc.stop(t + 0.45)`, type `"sine"`.
pub const AUDIO_TONE_FREQUENCIES: [f64; 2] = [523.25, 659.25];
pub const AUDIO_TONE_STAGGER_SECONDS: f64 = 0.18;
pub const AUDIO_TONE_ATTACK_SECONDS: f64 = 0.02;
pub const AUDIO_TONE_DECAY_SECONDS: f64 = 0.45;
pub const AUDIO_TONE_PEAK_GAIN: f64 = 0.18;
pub const AUDIO_TONE_START_GAIN: f64 = 0.0;
pub const AUDIO_TONE_END_GAIN: f64 = 0.001;
pub const AUDIO_TONE_WAVE: &str = "sine";

/// The `enabled` initialiser: `typeof window === "undefined"` → true, a
/// storage throw → true, `null` → true, otherwise `stored === "true"`.
pub fn audio_enabled_from_storage(stored: Option<&str>) -> bool {
    match stored {
        None => true,
        Some(value) => value == "true",
    }
}

/// `toggle` writes `String(next)`; the only values ever written are these two.
pub fn audio_storage_value(enabled: bool) -> &'static str {
    if enabled {
        "true"
    } else {
        "false"
    }
}

/// The idle suspend fires only when both counters are zero.
pub fn audio_should_idle_suspend(resuming: u64, holds: u64) -> bool {
    resuming == 0 && holds == 0
}

/// `Date.now() - requestedAt > AUDIO_STALE_CHIME_MS` — strictly greater.
pub fn audio_chime_stale(elapsed_ms: u64) -> bool {
    elapsed_ms > AUDIO_STALE_CHIME_MS
}

/// `unlockAudio(force)`: returns early when `!force && !enabled`.
pub fn audio_unlock_requested(force: bool, enabled: bool) -> bool {
    force || enabled
}

/// `unlockAudio`: returns early when the context is absent or already running.
pub fn audio_unlock_needs_resume(ctx_exists: bool, ctx_state: &str) -> bool {
    ctx_exists && ctx_state != "running"
}

/// `holdAudio`'s resume: only when enabled and the context is not running.
pub fn audio_hold_needs_resume(enabled: bool, ctx_exists: bool, ctx_state: &str) -> bool {
    enabled && ctx_exists && ctx_state != "running"
}

/// `prewarm`: only when enabled and no context exists yet.
pub fn audio_should_prewarm(enabled: bool, ctx_exists: bool) -> bool {
    enabled && !ctx_exists
}

/// `prewarm` suspends a context that came up running when nothing is in
/// flight: `ctx.state === "running" && resuming === 0 && holds === 0`.
pub fn audio_prewarm_should_suspend(ctx_state: &str, resuming: u64, holds: u64) -> bool {
    ctx_state == "running" && audio_should_idle_suspend(resuming, holds)
}

/// `attempt`: `quietFor < AUDIO_PREWARM_QUIET_MS || !loaded` means retry later.
/// `loaded` is `typeof document === "undefined" || document.readyState === "complete"`.
pub fn audio_prewarm_should_wait(quiet_for_ms: u64, document_loaded: bool) -> bool {
    quiet_for_ms < AUDIO_PREWARM_QUIET_MS || !document_loaded
}

/// `Math.max(100, AUDIO_PREWARM_QUIET_MS - quietFor)`.
pub fn audio_prewarm_retry_ms(quiet_for_ms: u64) -> u64 {
    let remaining = AUDIO_PREWARM_QUIET_MS.saturating_sub(quiet_for_ms);
    remaining.max(AUDIO_PREWARM_MIN_RETRY_MS)
}

/// `playDone`'s guard when the resume settled: sound still on and not stale.
pub fn audio_play_done_allowed(enabled: bool, elapsed_ms: u64) -> bool {
    enabled && !audio_chime_stale(elapsed_ms)
}

/// When each note of `playTone` starts, for a context whose clock reads 0:
/// `[0.0, 0.18]`. Each note stops 0.45 s after it starts, so the chime ends at
/// 0.63 s — the number the `AUDIO_IDLE_SUSPEND_MS` comment names.
pub fn audio_tone_starts() -> [f64; 2] {
    [
        AUDIO_TONE_STAGGER_SECONDS * 0.0,
        AUDIO_TONE_STAGGER_SECONDS * 1.0,
    ]
}

/// The total chime length: the last start plus its decay, 0.63 s.
pub fn audio_chime_duration_seconds() -> f64 {
    AUDIO_TONE_STAGGER_SECONDS + AUDIO_TONE_DECAY_SECONDS
}

/// One note of `playTone`: oscillator frequency and the four gain automation
/// points, all relative to the context's `now`.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioToneNote {
    pub frequency: f64,
    pub start: f64,
    pub attack_end: f64,
    pub decay_end: f64,
    pub stop: f64,
    pub peak_gain: f64,
    pub end_gain: f64,
    pub start_gain: f64,
    pub wave: &'static str,
}

/// `playTone`'s schedule with `ctx.currentTime` as `now`: for each frequency
/// `i`, `t = now + i * 0.18`, `setValueAtTime(0, t)`,
/// `linearRampToValueAtTime(0.18, t + 0.02)`,
/// `exponentialRampToValueAtTime(0.001, t + 0.45)`, `start(t)`,
/// `stop(t + 0.45)` and type `"sine"`.
pub fn audio_tone_schedule(now: f64) -> [AudioToneNote; 2] {
    [
        audio_tone_note(now, 0),
        audio_tone_note(now, 1),
    ]
}

fn audio_tone_note(now: f64, index: i32) -> AudioToneNote {
    let start = now + (index as f64) * AUDIO_TONE_STAGGER_SECONDS;
    AudioToneNote {
        frequency: AUDIO_TONE_FREQUENCIES[index as usize],
        start,
        attack_end: start + AUDIO_TONE_ATTACK_SECONDS,
        decay_end: start + AUDIO_TONE_DECAY_SECONDS,
        stop: start + AUDIO_TONE_DECAY_SECONDS,
        peak_gain: AUDIO_TONE_PEAK_GAIN,
        end_gain: AUDIO_TONE_END_GAIN,
        start_gain: AUDIO_TONE_START_GAIN,
        wave: AUDIO_TONE_WAVE,
    }
}

/// The prewarm attempt's next step: `quietFor < 2000 || !loaded` waits again
/// for `max(100, 2000 - quietFor)`; otherwise use `requestIdleCallback` when
/// available (`timeout: 1000`), else call `prewarm` synchronously.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrewarmAttempt {
    RetryAfter(u64),
    ScheduleIdle { timeout_ms: u64 },
    PrewarmNow,
}

pub fn audio_prewarm_attempt(
    quiet_for_ms: u64,
    document_loaded: bool,
    has_idle_callback: bool,
) -> PrewarmAttempt {
    if audio_prewarm_should_wait(quiet_for_ms, document_loaded) {
        PrewarmAttempt::RetryAfter(audio_prewarm_retry_ms(quiet_for_ms))
    } else if has_idle_callback {
        PrewarmAttempt::ScheduleIdle {
            timeout_ms: AUDIO_PREWARM_IDLE_TIMEOUT_MS,
        }
    } else {
        PrewarmAttempt::PrewarmNow
    }
}

/// The decision record the hook carries across renders: `enabled` (the React
/// state and the mirroring ref), `resuming` (settled-pending `resume()` calls),
/// `holds` (outstanding `holdAudio` holds) and whether the idle timer is armed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioState {
    pub enabled: bool,
    pub resuming: u64,
    pub holds: u64,
    pub idle_timer_armed: bool,
}

impl Default for AudioState {
    fn default() -> Self {
        Self {
            enabled: true,
            resuming: 0,
            holds: 0,
            idle_timer_armed: false,
        }
    }
}

impl AudioState {
    pub fn from_storage(stored: Option<&str>) -> Self {
        Self {
            enabled: audio_enabled_from_storage(stored),
            ..Self::default()
        }
    }

    /// `runBriefly` before the resume settles: `resumingRef.current++`.
    pub fn begin_brief_resume(&mut self) {
        self.resuming += 1;
    }

    /// `settled`: `resumingRef.current--` then `scheduleIdleSuspend(ctx)`.
    pub fn settle_brief_resume(&mut self) {
        self.resuming = self.resuming.saturating_sub(1);
        self.idle_timer_armed = true;
    }

    /// The idle timer firing: suspend only if nothing is outstanding.
    pub fn idle_timer_fired(&mut self) -> bool {
        self.idle_timer_armed = false;
        audio_should_idle_suspend(self.resuming, self.holds)
    }

    /// `toggle`: flip enabled, run the unlock when enabling, return the value
    /// to persist.
    pub fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        self.enabled
    }

    /// `holdAudio`: `holdsRef.current++` and `clearTimeout(idleTimer)`.
    pub fn hold(&mut self) {
        self.holds += 1;
        self.idle_timer_armed = false;
    }

    /// The release returned by `holdAudio`: idempotent, `holds--`, and the
    /// idle suspend is re-armed when a context exists.
    pub fn release_hold(&mut self, ctx_exists: bool) -> bool {
        if self.holds == 0 {
            return false;
        }
        self.holds -= 1;
        if ctx_exists {
            self.idle_timer_armed = true;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_matches_source() {
        assert_eq!(AUDIO_IDLE_SUSPEND_MS, 1000);
        assert_eq!(AUDIO_STALE_CHIME_MS, 3000);
        assert_eq!(AUDIO_PREWARM_QUIET_MS, 2000);
        assert_eq!(AUDIO_PREWARM_MIN_RETRY_MS, 100);
        assert_eq!(AUDIO_PREWARM_IDLE_TIMEOUT_MS, 1000);
        assert_eq!(AUDIO_SOUND_STORAGE_KEY, "pi-sound-enabled");
        assert_eq!(AUDIO_PREWARM_INPUTS, ["pointerdown", "keydown", "wheel"]);
    }

    #[test]
    fn tone_schedule_matches_source() {
        assert_eq!(AUDIO_TONE_FREQUENCIES, [523.25, 659.25]);
        assert_eq!(AUDIO_TONE_WAVE, "sine");
        assert_eq!(audio_tone_starts(), [0.0, 0.18]);
        assert!((audio_chime_duration_seconds() - 0.63).abs() < 1e-9);
    }
}

#[cfg(test)]
mod use_audio_extra_tests {
    use super::*;

    #[test]
    fn audio_rules_match_source() {
        assert!(audio_enabled_from_storage(None));
        assert!(audio_enabled_from_storage(Some("true")));
        assert!(!audio_enabled_from_storage(Some("false")));
        assert!(audio_should_idle_suspend(0, 0));
        assert!(!audio_should_idle_suspend(1, 0));
        assert!(!audio_should_idle_suspend(0, 1));
        assert!(audio_chime_stale(3001));
        assert!(!audio_chime_stale(3000));
        assert_eq!(audio_storage_value(true), "true");
        assert_eq!(audio_storage_value(false), "false");
    }

    #[test]
    fn unlock_and_hold_rules_match_source() {
        assert!(audio_unlock_requested(true, false));
        assert!(audio_unlock_requested(false, true));
        assert!(!audio_unlock_requested(false, false));
        assert!(!audio_unlock_needs_resume(false, "suspended"));
        assert!(!audio_unlock_needs_resume(true, "running"));
        assert!(audio_unlock_needs_resume(true, "suspended"));
        assert!(audio_hold_needs_resume(true, true, "suspended"));
        assert!(!audio_hold_needs_resume(false, true, "suspended"));
        assert!(!audio_hold_needs_resume(true, false, "suspended"));
        assert!(!audio_hold_needs_resume(true, true, "running"));
    }

    #[test]
    fn prewarm_rules_match_source() {
        assert!(audio_should_prewarm(true, false));
        assert!(!audio_should_prewarm(true, true));
        assert!(!audio_should_prewarm(false, false));
        assert!(audio_prewarm_should_suspend("running", 0, 0));
        assert!(!audio_prewarm_should_suspend("running", 1, 0));
        assert!(!audio_prewarm_should_suspend("suspended", 0, 0));
        assert!(audio_prewarm_should_wait(1999, true));
        assert!(audio_prewarm_should_wait(5000, false));
        assert!(!audio_prewarm_should_wait(2000, true));
        assert_eq!(audio_prewarm_retry_ms(0), 2000);
        assert_eq!(audio_prewarm_retry_ms(1950), 100);
        assert_eq!(audio_prewarm_retry_ms(2500), 100);
    }

    #[test]
    fn play_done_guard_matches_source() {
        assert!(audio_play_done_allowed(true, 100));
        assert!(!audio_play_done_allowed(false, 100));
        assert!(!audio_play_done_allowed(true, 3001));
    }

    #[test]
    fn state_machine_matches_source() {
        let mut state = AudioState::from_storage(None);
        assert!(state.enabled);
        // One resume in flight: the idle timer must not suspend.
        state.begin_brief_resume();
        state.idle_timer_armed = true;
        assert!(!state.idle_timer_fired());
        assert!(!state.idle_timer_armed);
        // Settled: the idle suspend is re-armed and would now fire.
        state.settle_brief_resume();
        assert_eq!(state.resuming, 0);
        assert!(state.idle_timer_armed);
        assert!(state.idle_timer_fired());

        // A hold keeps the context alive and clears the timer.
        state.hold();
        state.settle_brief_resume();
        assert!(!state.idle_timer_fired());
        // The release is idempotent and re-arms the timer when a context is there.
        assert!(state.release_hold(true));
        assert!(!state.release_hold(true));
        assert_eq!(state.holds, 0);
        assert!(state.idle_timer_armed);

        // Toggle writes the new value.
        assert!(!state.toggle());
        assert_eq!(audio_storage_value(state.enabled), "false");
        assert!(state.toggle());
        assert_eq!(audio_storage_value(state.enabled), "true");
    }
}

#[cfg(test)]
mod use_audio_depth_tests {
    use super::*;

    #[test]
    fn tone_schedule_matches_every_automation_point() {
        let notes = audio_tone_schedule(10.0);
        assert_eq!(notes[0].frequency, 523.25);
        assert_eq!(notes[1].frequency, 659.25);
        assert_eq!(notes[0].start, 10.0);
        assert_eq!(notes[1].start, 10.18);
        assert!((notes[0].attack_end - 10.02).abs() < 1e-9);
        assert!((notes[0].decay_end - 10.45).abs() < 1e-9);
        assert_eq!(notes[0].stop, notes[0].decay_end);
        assert!((notes[1].stop - 10.63).abs() < 1e-9);
        assert_eq!(notes[0].start_gain, 0.0);
        assert_eq!(notes[1].peak_gain, 0.18);
        assert_eq!(notes[0].end_gain, 0.001);
        assert_eq!(notes[1].wave, "sine");
    }

    #[test]
    fn prewarm_attempt_waits_schedules_or_runs_now() {
        assert_eq!(
            audio_prewarm_attempt(0, true, true),
            PrewarmAttempt::RetryAfter(2000)
        );
        assert_eq!(
            audio_prewarm_attempt(1950, true, true),
            PrewarmAttempt::RetryAfter(100)
        );
        assert_eq!(
            audio_prewarm_attempt(2000, false, true),
            PrewarmAttempt::RetryAfter(100)
        );
        assert_eq!(
            audio_prewarm_attempt(2000, true, true),
            PrewarmAttempt::ScheduleIdle { timeout_ms: 1000 }
        );
        assert_eq!(
            audio_prewarm_attempt(3000, true, false),
            PrewarmAttempt::PrewarmNow
        );
    }

    #[test]
    fn storage_parse_only_treats_literal_true_as_on() {
        assert!(!audio_enabled_from_storage(Some("TRUE")));
        assert!(!audio_enabled_from_storage(Some("1")));
        assert!(!audio_enabled_from_storage(Some("")));
        assert!(audio_enabled_from_storage(Some("true")));
        // `holdAudio` release is idempotent and does not re-arm without a context.
        let mut state = AudioState::from_storage(Some("false"));
        assert!(!state.enabled);
        state.hold();
        assert_eq!(state.holds, 1);
        assert!(state.release_hold(false));
        assert!(!state.idle_timer_armed);
        assert!(!state.release_hold(false));
        // A release with a context re-arms exactly once.
        state.hold();
        assert!(state.release_hold(true));
        assert!(state.idle_timer_armed);
        assert!(!state.release_hold(true));
        assert!(state.idle_timer_armed);
    }
}
