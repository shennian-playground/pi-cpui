//! Translated from pi-web hooks/useSidebarMotion.ts, function by function:
//! `SIDEBAR_MOTION_MS = 180` (the duration CSS runs both motions —
//! SessionSidebar.test.mjs checks the two agree) and
//! `SIDEBAR_MOTION_GRACE_MS = 120` (a phase ends on its element's own
//! `transitionend`/`animationend`, else this long after it should have: an
//! element that never moved fires none, and an inert or mounted view would
//! wait forever), the `SidebarMotionPhase` union (`"in" | "out" | null`),
//! `prefersReducedMotion`
//! (`window.matchMedia?.("(prefers-reduced-motion: reduce)").matches === true`,
//! a throw or absent `matchMedia` is false; false on the server),
//! `useSidebarMotion`'s `start` (clear the timer; under reduced motion set the
//! phase to null and return; else set the phase and arm one timer for
//! `SIDEBAR_MOTION_MS + SIDEBAR_MOTION_GRACE_MS` that clears it), `end` (clear
//! the timer, phase null) and the unmount cleanup, `filesFoldState` (folded
//! and `out` → folding: body hidden, body inert, moving; open and `in` →
//! unfolding: moving, not open yet; still → body hidden iff folded, open iff
//! not folded) and `archiveViewState` (open and `in` → entering: main inert,
//! archive mounted, class `is-entering`; closed and `out` → leaving: main
//! shown, archive mounted and inert, class `is-leaving`; still → main hidden
//! iff open, archive mounted iff open, no class).
//!
//! TODO(untranslated): `window.matchMedia`, `transitionend`/`animationend`,
//! the class names and `setTimeout` — DOM/timers; the phase rules, the two
//! states and every class name are below.
//! TODO(untranslated): `useState`/`useRef`/`useEffect` — React; the phase
//! machine is `SidebarMotionState`.

pub const MODULE: &str = "hooks/useSidebarMotion.ts";

/// The sidebar's two motions' length, matching app/sidebar.css.
pub const SIDEBAR_MOTION_MS: u64 = 180;
/// The fallback that ends a phase whose element never fired an end event.
pub const SIDEBAR_MOTION_GRACE_MS: u64 = 120;
/// The media query `prefersReducedMotion` asks.
pub const REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";
/// The archive view's two animation classes.
pub const ARCHIVE_CLASS_ENTERING: &str = "is-entering";
pub const ARCHIVE_CLASS_LEAVING: &str = "is-leaving";
/// The files section's folding class, named in `FilesFoldState`'s comment.
pub const FILES_FOLDING_CLASS: &str = "is-files-folding";

/// "in": what moves is arriving; "out": it is leaving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarMotionPhase {
    In,
    Out,
}

pub type SidebarMotionPhaseOpt = Option<SidebarMotionPhase>;

/// `prefersReducedMotion`.
pub fn prefers_reduced_motion(matches: impl Fn(&str) -> Option<bool>) -> bool {
    matches(REDUCED_MOTION_QUERY).unwrap_or(false)
}

/// The length the grace timer waits: `SIDEBAR_MOTION_MS +
/// SIDEBAR_MOTION_GRACE_MS`.
pub fn sidebar_motion_timer_ms() -> u64 {
    SIDEBAR_MOTION_MS + SIDEBAR_MOTION_GRACE_MS
}

/// `useSidebarMotion`'s phase machine: the phase, whether a fallback timer is
/// armed, and whether the user reduced motion.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SidebarMotionState {
    pub phase: SidebarMotionPhaseOpt,
    pub timer_armed: bool,
    pub reduced_motion: bool,
}

impl SidebarMotionState {
    /// `start(next)`: under reduced motion nothing moves — the phase is
    /// cleared and no timer is armed. Otherwise the phase is replaced (a
    /// start during a phase turns back from where it is) and the fallback is
    /// re-armed.
    pub fn start(&mut self, next: SidebarMotionPhase) {
        if self.reduced_motion {
            self.phase = None;
            self.timer_armed = false;
            return;
        }
        self.phase = Some(next);
        self.timer_armed = true;
    }

    /// The element's end event, or the fallback timer firing: both clear the
    /// phase and disarm.
    pub fn end(&mut self) {
        self.phase = None;
        self.timer_armed = false;
    }

    /// The fallback timer firing.
    pub fn timer_fired(&mut self) {
        self.end();
    }
}

/// The files section's state, from the fold flag and the motion phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilesFoldState {
    /// The body under the header row: `hidden` once folded, never while it
    /// folds away.
    pub body_hidden: bool,
    /// Inert while it folds away.
    pub body_inert: bool,
    /// The height transition is on (`.is-files-folding`).
    pub moving: bool,
    /// Open and done unfolding.
    pub open: bool,
}

/// `filesFoldState(collapsed, phase)`.
pub fn files_fold_state(collapsed: bool, phase: SidebarMotionPhaseOpt) -> FilesFoldState {
    let folding = collapsed && phase == Some(SidebarMotionPhase::Out);
    let unfolding = !collapsed && phase == Some(SidebarMotionPhase::In);
    FilesFoldState {
        body_hidden: collapsed && !folding,
        body_inert: folding,
        moving: folding || unfolding,
        open: !collapsed && !unfolding,
    }
}

/// The main session tree and the archive view over it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveViewState {
    /// The main tree: hidden under the open archive once it has slid in.
    pub main_hidden: bool,
    /// Inert while the archive slides in over it.
    pub main_inert: bool,
    /// The archive view is rendered: open, or on its way out.
    pub archive_mounted: bool,
    /// Inert on its way out: nothing in it is clicked twice.
    pub archive_inert: bool,
    /// The archive view's animation class.
    pub archive_class: Option<&'static str>,
}

/// `archiveViewState(open, phase)`.
pub fn archive_view_state(open: bool, phase: SidebarMotionPhaseOpt) -> ArchiveViewState {
    let entering = open && phase == Some(SidebarMotionPhase::In);
    let leaving = !open && phase == Some(SidebarMotionPhase::Out);
    ArchiveViewState {
        main_hidden: open && !entering,
        main_inert: entering,
        archive_mounted: open || leaving,
        archive_inert: leaving,
        archive_class: if entering {
            Some(ARCHIVE_CLASS_ENTERING)
        } else if leaving {
            Some(ARCHIVE_CLASS_LEAVING)
        } else {
            None
        },
    }
}

/// A phase in progress means the element carries the moving class.
pub fn files_fold_class(state: FilesFoldState) -> Option<&'static str> {
    if state.moving {
        Some(FILES_FOLDING_CLASS)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_matches_source() {
        assert_eq!(SIDEBAR_MOTION_MS, 180);
        assert_eq!(SIDEBAR_MOTION_GRACE_MS, 120);
        assert_eq!(sidebar_motion_timer_ms(), 300);
        assert_eq!(REDUCED_MOTION_QUERY, "(prefers-reduced-motion: reduce)");
        assert_eq!(ARCHIVE_CLASS_ENTERING, "is-entering");
        assert_eq!(ARCHIVE_CLASS_LEAVING, "is-leaving");
        assert_eq!(FILES_FOLDING_CLASS, "is-files-folding");
    }

    #[test]
    fn reduced_motion_reads_the_media_query() {
        assert!(prefers_reduced_motion(|q| {
            assert_eq!(q, REDUCED_MOTION_QUERY);
            Some(true)
        }));
        assert!(!prefers_reduced_motion(|_| Some(false)));
        // A throw or a missing matchMedia is false.
        assert!(!prefers_reduced_motion(|_| None));
    }
}

#[cfg(test)]
mod use_sidebar_motion_extra_tests {
    use super::*;

    #[test]
    fn a_start_replaces_a_phase_and_arms_the_fallback() {
        let mut state = SidebarMotionState::default();
        state.start(SidebarMotionPhase::In);
        assert_eq!(state.phase, Some(SidebarMotionPhase::In));
        assert!(state.timer_armed);
        // A fold undone halfway turns back from where it is.
        state.start(SidebarMotionPhase::Out);
        assert_eq!(state.phase, Some(SidebarMotionPhase::Out));
        assert!(state.timer_armed);
        state.end();
        assert_eq!(state.phase, None);
        assert!(!state.timer_armed);
    }

    #[test]
    fn the_fallback_timer_ends_the_phase() {
        let mut state = SidebarMotionState::default();
        state.start(SidebarMotionPhase::In);
        state.timer_fired();
        assert_eq!(state.phase, None);
        assert!(!state.timer_armed);
    }

    #[test]
    fn reduced_motion_starts_nothing() {
        let mut state = SidebarMotionState {
            reduced_motion: true,
            ..Default::default()
        };
        state.start(SidebarMotionPhase::In);
        assert_eq!(state.phase, None);
        assert!(!state.timer_armed);
    }

    #[test]
    fn the_files_fold_states_match_source() {
        // Still folded: hidden, not moving.
        let folded = files_fold_state(true, None);
        assert_eq!(
            folded,
            FilesFoldState {
                body_hidden: true,
                body_inert: false,
                moving: false,
                open: false
            }
        );
        // Still open.
        let open = files_fold_state(false, None);
        assert_eq!(
            open,
            FilesFoldState {
                body_hidden: false,
                body_inert: false,
                moving: false,
                open: true
            }
        );
        // Folding away: the body shows while it folds, and takes no focus.
        let folding = files_fold_state(true, Some(SidebarMotionPhase::Out));
        assert!(!folding.body_hidden);
        assert!(folding.body_inert);
        assert!(folding.moving);
        assert!(!folding.open);
        // Unfolding: moving but not yet open (no separator, no focus target).
        let unfolding = files_fold_state(false, Some(SidebarMotionPhase::In));
        assert!(!unfolding.body_hidden);
        assert!(!unfolding.body_inert);
        assert!(unfolding.moving);
        assert!(!unfolding.open);
        assert_eq!(files_fold_class(folding), Some("is-files-folding"));
        assert_eq!(files_fold_class(open), None);
    }

    #[test]
    fn a_phase_for_the_other_change_does_not_move_the_files() {
        // Opening while the phase is "out": the state is still the plain open one.
        let state = files_fold_state(false, Some(SidebarMotionPhase::Out));
        assert!(!state.moving);
        assert!(state.open);
        // Collapsing while the phase is "in": plain folded.
        let state = files_fold_state(true, Some(SidebarMotionPhase::In));
        assert!(!state.moving);
        assert!(state.body_hidden);
    }

    #[test]
    fn the_archive_states_match_source() {
        // Closed and still: the tree alone.
        let closed = archive_view_state(false, None);
        assert_eq!(
            closed,
            ArchiveViewState {
                main_hidden: false,
                main_inert: false,
                archive_mounted: false,
                archive_inert: false,
                archive_class: None
            }
        );
        // Open and still: the archive alone.
        let open = archive_view_state(true, None);
        assert!(open.main_hidden);
        assert!(!open.main_inert);
        assert!(open.archive_mounted);
        assert!(!open.archive_inert);
        assert_eq!(open.archive_class, None);

        // Entering: the tree is inert though still visible.
        let entering = archive_view_state(true, Some(SidebarMotionPhase::In));
        assert!(!entering.main_hidden);
        assert!(entering.main_inert);
        assert!(entering.archive_mounted);
        assert!(!entering.archive_inert);
        assert_eq!(entering.archive_class, Some("is-entering"));

        // Leaving: the tree is visible again and the archive is inert.
        let leaving = archive_view_state(false, Some(SidebarMotionPhase::Out));
        assert!(!leaving.main_hidden);
        assert!(!leaving.main_inert);
        assert!(leaving.archive_mounted);
        assert!(leaving.archive_inert);
        assert_eq!(leaving.archive_class, Some("is-leaving"));
    }
}
