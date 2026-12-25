//! Translated from pi-web hooks/useResizablePanel.ts, function by function:
//! `readStoredWidth` (`getItem`, null stays null, `parseInt(stored, 10)`, a
//! non-finite or throwing read is null) and `writeStoredWidth` (`setItem(key,
//! String(width))`, throws swallowed), `effectiveMaxWidth` (`Math.min(maxWidth,
//! Math.max(minWidth, getMaxWidth()))`), `clampWidth`, `applyLiveWidth`
//! (`widthRef.current = next`, the CSS variable set to `` `${nextWidth}px` ``),
//! `commitWidth` (clamp, `changed = next !== widthRef.current`, apply, set the
//! state, then — except for a `fit` that is not persisted or did not change —
//! remember `persistClamp ? nextWidth : clampPanelWidth(candidate, minWidth,
//! maxWidth)` in `preferredRef`, write it to `sessionStorage`, and write it to
//! `localStorage` only for a `user` commit: "an untouched tab must not pick up
//! another tab's resize on reload"), `fitWidth` (a drag under way keeps the
//! size under the pointer; otherwise the preferred size when `persistClamp` is
//! off), `finishResize` (only the matching pointer id; restore the body state,
//! clear `isResizing`, and commit as `"user"` only when the width actually
//! moved, else `"fit"` — "A plain click must not publish this tab's size as a
//! new default"), `onPointerDown` (a mouse's non-primary button is ignored;
//! `preventDefault` + `stopPropagation`; a previous drag is finished first;
//! focus without scroll, pointer capture, the drag record with the axis's
//! start position and the current width, `document.body` cursor `row-resize`
//! or `col-resize` and `userSelect = "none"`), `onPointerMove` (a mouse with
//! `buttons === 0` finishes; `direction = (right|down) ? 1 : -1`; `startWidth
//! + (position - startPosition) * direction` clamped and applied live, plus
//! `aria-valuenow` and `aria-valuetext = "${n} px"`), the three finish hooks
//! (up, cancel, lost capture), `resetWidth` (`getDefaultWidth?.() ??
//! defaultWidth`, committed as `user`), `onKeyDown` (`step = shiftKey ? 32 :
//! 12`; the grow/shrink keys swap by `growthDirection`; `growFrom = persistClamp
//! ? widthRef.current : Math.max(widthRef.current, preferredRef.current)`; Home
//! → `minWidth`, End → `Math.max(growFrom, effectiveMaxWidth())`, Enter →
//! `resetWidth()`), the restore effect (`sessionStorage` → `localStorage` →
//! `getDefaultWidth?.()` → `defaultWidth`, committed as `"restore"` once), the
//! resize listener, the blur/visibility cancel while resizing, and the
//! separator's aria wiring (`role = "separator"`, `tabIndex = 0`,
//! `aria-orientation` flipped for the vertical axis, `aria-valuemax`
//! `mounted ? effectiveMaxWidth() : maxWidth`, `aria-valuemin`, `aria-valuenow`,
//! `aria-valuetext`).
//!
//! TODO(untranslated): pointer capture, `focus({ preventScroll })`,
//! `document.body.style`, `style.setProperty`/`setAttribute`,
//! `sessionStorage`/`localStorage`, `window.resize`/`blur`,
//! `visibilitychange` — DOM; every decision, bound and attribute is below.
//! TODO(untranslated): `useState`/`useRef`/`useCallback`/`useEffect` — React;
//! the width/commit machine is `ResizablePanelState`.
//! Integration: `clampPanelWidth` lives in lib/panel-layout.ts (another line);
//! it is `min(max(min, candidate), max)` and is restated here as
//! `clamp_panel_width`.

pub const MODULE: &str = "hooks/useResizablePanel.ts";

/// `Array.from`-free constants the separator exposes.
pub const SEPARATOR_ROLE: &str = "separator";
pub const SEPARATOR_TAB_INDEX: i32 = 0;
/// The two `direction` cases of `growthDirection`.
pub const GROW_LEFT: &str = "left";
pub const GROW_RIGHT: &str = "right";
pub const GROW_UP: &str = "up";
pub const GROW_DOWN: &str = "down";
/// The body cursor while a drag is under way.
pub const CURSOR_ROW_RESIZE: &str = "row-resize";
pub const CURSOR_COL_RESIZE: &str = "col-resize";
/// `userSelect = "none"` while dragging.
pub const BODY_USER_SELECT_NONE: &str = "none";
/// The keyboard step: `event.shiftKey ? 32 : 12`.
pub const KEY_STEP_PX: f64 = 12.0;
pub const KEY_STEP_SHIFT_PX: f64 = 32.0;
/// The separator's two key pairs.
pub const KEY_GROW_HORIZONTAL: &str = "ArrowRight";
pub const KEY_SHRINK_HORIZONTAL: &str = "ArrowLeft";
pub const KEY_GROW_VERTICAL: &str = "ArrowDown";
pub const KEY_SHRINK_VERTICAL: &str = "ArrowUp";
pub const KEY_MIN: &str = "Home";
pub const KEY_MAX: &str = "End";
pub const KEY_RESET: &str = "Enter";
/// The suffix of `aria-valuetext`: `` `${width} px` ``.
pub const ARIA_VALUE_TEXT_SUFFIX: &str = " px";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelAxis {
    Horizontal,
    Vertical,
}

impl PanelAxis {
    /// `aria-orientation`: the separator's orientation is the opposite of the
    /// panel's growth axis.
    pub fn aria_orientation(self) -> &'static str {
        match self {
            PanelAxis::Vertical => "horizontal",
            PanelAxis::Horizontal => "vertical",
        }
    }

    pub fn grow_key(self) -> &'static str {
        match self {
            PanelAxis::Vertical => KEY_GROW_VERTICAL,
            PanelAxis::Horizontal => KEY_GROW_HORIZONTAL,
        }
    }

    pub fn shrink_key(self) -> &'static str {
        match self {
            PanelAxis::Vertical => KEY_SHRINK_VERTICAL,
            PanelAxis::Horizontal => KEY_SHRINK_HORIZONTAL,
        }
    }
}

/// Where the panel grows from: `right`/`down` grow with a positive pointer
/// delta, `left`/`up` with a negative one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrowthDirection {
    Left,
    Right,
    Up,
    Down,
}

impl GrowthDirection {
    pub fn sign(self) -> f64 {
        match self {
            GrowthDirection::Right | GrowthDirection::Down => 1.0,
            GrowthDirection::Left | GrowthDirection::Up => -1.0,
        }
    }

    pub fn is_positive(self) -> bool {
        matches!(self, GrowthDirection::Right | GrowthDirection::Down)
    }
}

/// Which commit made a width: only a `user` commit reaches `localStorage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitSource {
    Restore,
    Fit,
    User,
}

/// `clampPanelWidth(width, min, max)` from lib/panel-layout.ts.
pub fn clamp_panel_width(width: f64, min: f64, max: f64) -> f64 {
    width.max(min).min(max)
}

/// `effectiveMaxWidth`: `Math.min(maxWidth, Math.max(minWidth, getMaxWidth()))`
/// — the caller's max never falls below the caller's min, and never exceeds
/// the configured ceiling.
pub fn effective_max_width(max_width: f64, min_width: f64, get_max_width: f64) -> f64 {
    max_width.min(min_width.max(get_max_width))
}

/// `readStoredWidth`: a missing key is null, otherwise `Number.parseInt(stored,
/// 10)` — leading whitespace and sign, then digits up to the first non-digit
/// ("320.5px" → 320, "12abc" → 12), and no digits at all is NaN. A non-finite
/// parse counts as absent.
pub fn read_stored_width(stored: Option<&str>) -> Option<f64> {
    let stored = stored?;
    let bytes = stored.as_bytes();
    let mut index = 0;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    let mut sign = 1.0;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        if bytes[index] == b'-' {
            sign = -1.0;
        }
        index += 1;
    }
    let start = index;
    let mut value = 0.0;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        value = value * 10.0 + f64::from(bytes[index] - b'0');
        index += 1;
    }
    if index == start {
        return None;
    }
    let parsed = sign * value;
    if parsed.is_finite() {
        Some(parsed)
    } else {
        None
    }
}

/// `writeStoredWidth`: `String(width)` — a whole number prints without a
/// decimal point.
pub fn write_stored_width_value(width: f64) -> String {
    if width.fract() == 0.0 {
        format!("{}", width as i64)
    } else {
        format!("{width}")
    }
}

/// The cursor and user-select the body gets for an axis.
pub fn body_drag_style(axis: PanelAxis) -> (&'static str, &'static str) {
    let cursor = match axis {
        PanelAxis::Vertical => CURSOR_ROW_RESIZE,
        PanelAxis::Horizontal => CURSOR_COL_RESIZE,
    };
    (cursor, BODY_USER_SELECT_NONE)
}

/// The two stores a width can live in, in the restore order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelStores {
    pub session: Option<String>,
    pub local: Option<String>,
}

impl Default for PanelStores {
    fn default() -> Self {
        Self {
            session: None,
            local: None,
        }
    }
}

impl PanelStores {
    /// The restore candidate: `readStoredWidth(session) ?? readStoredWidth(local)
    /// ?? getDefaultWidth?.() ?? defaultWidth`.
    pub fn restore_candidate(
        &self,
        get_default_width: Option<f64>,
        default_width: f64,
    ) -> f64 {
        read_stored_width(self.session.as_deref())
            .or_else(|| read_stored_width(self.local.as_deref()))
            .or(get_default_width)
            .unwrap_or(default_width)
    }
}

/// One pointer drag record (`dragRef.current`): the pointer, the axis's start
/// position, the width it started from and the body styles to restore.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResizeDrag {
    pub pointer_id: i64,
    pub start_position_milli: i64,
    pub start_width_milli: i64,
    pub axis: PanelAxis,
    pub previous_cursor: String,
    pub previous_user_select: String,
}

/// What `onPointerDown` decides.
#[derive(Debug, Clone, PartialEq)]
pub enum PointerDownOutcome {
    /// A mouse's non-primary button is ignored.
    Ignore,
    Start {
        finish_previous_pointer: Option<i64>,
        focus_prevent_scroll: bool,
        capture_pointer: bool,
        drag: ResizeDrag,
        body_cursor: &'static str,
        body_user_select: &'static str,
    },
}

/// `onPointerDown`: a mouse's non-primary button returns; a previous drag is
/// finished first; focus without scroll, pointer capture, the drag record with
/// its axis start position and current width, and the body cursor/user-select.
pub fn resizable_pointer_down(
    pointer_type: &str,
    button: i16,
    pointer_id: i64,
    client_x: f64,
    client_y: f64,
    axis: PanelAxis,
    current_width: f64,
    active_drag: Option<&ResizeDrag>,
    previous_cursor: &str,
    previous_user_select: &str,
) -> PointerDownOutcome {
    if pointer_type == "mouse" && button != 0 {
        return PointerDownOutcome::Ignore;
    }
    let (cursor, user_select) = body_drag_style(axis);
    let start_position = match axis {
        PanelAxis::Vertical => client_y,
        PanelAxis::Horizontal => client_x,
    };
    PointerDownOutcome::Start {
        finish_previous_pointer: active_drag.map(|drag| drag.pointer_id),
        focus_prevent_scroll: true,
        capture_pointer: true,
        drag: ResizeDrag {
            pointer_id,
            start_position_milli: (start_position * 1000.0) as i64,
            start_width_milli: (current_width * 1000.0) as i64,
            axis,
            previous_cursor: previous_cursor.to_string(),
            previous_user_select: previous_user_select.to_string(),
        },
        body_cursor: cursor,
        body_user_select: user_select,
    }
}

/// What `onPointerMove` decides.
#[derive(Debug, Clone, PartialEq)]
pub enum PointerMoveOutcome {
    Ignore,
    /// A mouse move with `buttons === 0`: finish this pointer's drag.
    Finish,
    Drag {
        next_width: f64,
        aria_value_now: String,
        aria_value_text: String,
    },
}

/// `onPointerMove`: wrong pointer ignored; a mouse with no buttons finishes;
/// otherwise `startWidth + (position - startPosition) * direction`, clamped,
/// with the two aria strings written.
pub fn resizable_pointer_move(
    drag: &ResizeDrag,
    pointer_id: i64,
    pointer_type: &str,
    buttons: i64,
    position: f64,
    min_width: f64,
    max_width: f64,
    get_max_width: f64,
    direction: GrowthDirection,
) -> PointerMoveOutcome {
    if drag.pointer_id != pointer_id {
        return PointerMoveOutcome::Ignore;
    }
    if pointer_type == "mouse" && buttons == 0 {
        return PointerMoveOutcome::Finish;
    }
    let start_position = drag.start_position_milli as f64 / 1000.0;
    let start_width = drag.start_width_milli as f64 / 1000.0;
    let next_width = clamp_panel_width(
        start_width + (position - start_position) * direction.sign(),
        min_width,
        effective_max_width(max_width, min_width, get_max_width),
    );
    PointerMoveOutcome::Drag {
        next_width,
        aria_value_now: write_stored_width_value(next_width),
        aria_value_text: format!("{}{}", write_stored_width_value(next_width), ARIA_VALUE_TEXT_SUFFIX),
    }
}

/// The body styles a drag restores on pointer up/cancel/lost capture/unmount.
pub fn restore_body_state(drag: &ResizeDrag) -> (&str, &str) {
    (&drag.previous_cursor, &drag.previous_user_select)
}

/// The blur/visibility cancel rules: a visible page does nothing; any other
/// `visibilityState` cancels an active drag; blur cancels too.
pub fn resizable_visibility_cancels(visibility_state: &str) -> bool {
    visibility_state != "visible"
}

pub fn resizable_blur_cancels(is_resizing: bool) -> bool {
    is_resizing
}

/// The panel's state: the shown width, the `widthRef` mirror, the user's
/// preferred width, the two stores and the `mounted`/`isResizing` flags.
#[derive(Debug, Clone, PartialEq)]
pub struct ResizablePanelState {
    pub width: f64,
    pub width_ref: f64,
    pub preferred: f64,
    pub min_width: f64,
    pub max_width: f64,
    pub get_max_width: f64,
    pub persist_clamp: bool,
    pub default_width: f64,
    pub get_default_width: Option<f64>,
    pub css_variable: String,
    pub stores: PanelStores,
    pub mounted: bool,
    pub is_resizing: bool,
}

impl ResizablePanelState {
    pub fn new(
        default_width: f64,
        min_width: f64,
        max_width: f64,
        get_max_width: f64,
        css_variable: &str,
        persist_clamp: bool,
    ) -> Self {
        Self {
            width: default_width,
            width_ref: default_width,
            preferred: default_width,
            min_width,
            max_width,
            get_max_width,
            persist_clamp,
            default_width,
            get_default_width: None,
            css_variable: format!("--{}", css_variable.trim_start_matches('-')),
            stores: PanelStores::default(),
            mounted: false,
            is_resizing: false,
        }
    }

    pub fn effective_max(&self) -> f64 {
        effective_max_width(self.max_width, self.min_width, self.get_max_width)
    }

    pub fn clamp(&self, candidate: f64) -> f64 {
        clamp_panel_width(candidate, self.min_width, self.effective_max())
    }

    /// `applyLiveWidth`: the live mirror and the CSS variable.
    pub fn apply_live_width(&mut self, next: f64) -> String {
        self.width_ref = next;
        format!("{}px", write_stored_width_value(next))
    }

    /// `commitWidth`: returns the CSS variable value applied, and whether
    /// anything was persisted.
    pub fn commit_width(&mut self, candidate: f64, source: CommitSource) -> (String, bool) {
        let next = self.clamp(candidate);
        let changed = next != self.width_ref;
        let css = self.apply_live_width(next);
        self.width = next;
        if source == CommitSource::Fit && (!self.persist_clamp || !changed) {
            return (css, false);
        }
        // Remember even the initial size: an untouched tab must not pick up
        // another tab's resize on reload.
        self.preferred = if self.persist_clamp {
            next
        } else {
            clamp_panel_width(candidate, self.min_width, self.max_width)
        };
        self.stores.session = Some(write_stored_width_value(self.preferred));
        if source == CommitSource::User {
            self.stores.local = Some(write_stored_width_value(self.preferred));
        }
        (css, true)
    }

    /// `fitWidth`: a drag keeps the size under the pointer; with `persistClamp`
    /// off and no drag the user's preferred size comes back.
    pub fn fit_width(&mut self, dragging: bool) -> (String, bool) {
        let candidate = if self.persist_clamp || dragging {
            self.width_ref
        } else {
            self.preferred
        };
        self.commit_width(candidate, CommitSource::Fit)
    }

    /// `onPointerMove`: the drag's live width, clamped. The drag starts from
    /// `start_width` at `start_position`.
    pub fn drag_to(&mut self, start_width: f64, start_position: f64, position: f64, direction: GrowthDirection) -> (f64, String) {
        let next = self.clamp(start_width + (position - start_position) * direction.sign());
        let css = self.apply_live_width(next);
        (next, css)
    }

    /// `finishResize`: a click that did not move the width commits as `"fit"`
    /// (nothing published as a new default); a real move commits as `"user"`.
    pub fn finish_resize(&mut self, start_width: f64) -> (String, bool) {
        self.is_resizing = false;
        let source = if self.width_ref != start_width {
            CommitSource::User
        } else {
            CommitSource::Fit
        };
        self.commit_width(self.width_ref, source)
    }

    /// `resetWidth`: the default width committed as `user`.
    pub fn reset_width(&mut self) -> (String, bool) {
        let next_default = self.get_default_width.unwrap_or(self.default_width);
        self.commit_width(next_default, CommitSource::User)
    }

    /// `onKeyDown`: the width a key moves to, and whether it is committed as
    /// `user`. `None` means the key is not this separator's.
    pub fn key_target(&self, key: &str, shift: bool, axis: PanelAxis, direction: GrowthDirection) -> Option<f64> {
        let step = if shift { KEY_STEP_SHIFT_PX } else { KEY_STEP_PX };
        let positive_key = axis.grow_key();
        let negative_key = axis.shrink_key();
        let grow_key = if direction.is_positive() { positive_key } else { negative_key };
        let shrink_key = if direction.is_positive() { negative_key } else { positive_key };
        // Growing never lowers the user's size: while the window caps the panel
        // below it, grow and End start from that size, not the one shown.
        let grow_from = if self.persist_clamp {
            self.width_ref
        } else {
            self.width_ref.max(self.preferred)
        };
        match key {
            k if k == grow_key => Some(self.clamp(grow_from + step)),
            k if k == shrink_key => Some(self.clamp(self.width_ref - step)),
            KEY_MIN => Some(self.clamp(self.min_width)),
            KEY_MAX => Some(self.clamp(grow_from.max(self.effective_max()))),
            _ => None,
        }
    }

    /// `onKeyDown` applied: Enter resets, the other keys commit as `user`.
    pub fn on_key_down(&mut self, key: &str, shift: bool, axis: PanelAxis, direction: GrowthDirection) -> Option<(String, bool)> {
        if key == KEY_RESET {
            return Some(self.reset_width());
        }
        let target = self.key_target(key, shift, axis, direction)?;
        Some(self.commit_width(target, CommitSource::User))
    }

    /// The restore effect's once-only guard.
    pub fn restore(&mut self, already_restored: bool) -> Option<(String, bool)> {
        if already_restored {
            return None;
        }
        let candidate = self.stores.restore_candidate(self.get_default_width, self.default_width);
        Some(self.commit_width(candidate, CommitSource::Restore))
    }

    /// The separator's aria-valuemax: `mounted ? effectiveMaxWidth() : maxWidth`.
    pub fn aria_value_max(&self) -> f64 {
        if self.mounted {
            self.effective_max()
        } else {
            self.max_width
        }
    }

    /// `aria-valuetext`: `` `${width} px` ``.
    pub fn aria_value_text(&self) -> String {
        format!("{}{}", write_stored_width_value(self.width), ARIA_VALUE_TEXT_SUFFIX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_source() {
        assert_eq!(SEPARATOR_ROLE, "separator");
        assert_eq!(SEPARATOR_TAB_INDEX, 0);
        assert_eq!(CURSOR_ROW_RESIZE, "row-resize");
        assert_eq!(CURSOR_COL_RESIZE, "col-resize");
        assert_eq!(KEY_STEP_PX, 12.0);
        assert_eq!(KEY_STEP_SHIFT_PX, 32.0);
        assert_eq!(PanelAxis::Vertical.aria_orientation(), "horizontal");
        assert_eq!(PanelAxis::Horizontal.aria_orientation(), "vertical");
        assert_eq!(GrowthDirection::Right.sign(), 1.0);
        assert_eq!(GrowthDirection::Left.sign(), -1.0);
    }

    #[test]
    fn stores_parse_and_print_like_the_source() {
        assert_eq!(read_stored_width(None), None);
        assert_eq!(read_stored_width(Some("320")), Some(320.0));
        assert_eq!(read_stored_width(Some(" 320 ")), Some(320.0));
        assert_eq!(read_stored_width(Some("abc")), None);
        assert_eq!(write_stored_width_value(320.0), "320");
        assert!(write_stored_width_value(320.5).starts_with("320.5"));
        assert_eq!(body_drag_style(PanelAxis::Vertical), ("row-resize", "none"));
    }
}

#[cfg(test)]
mod use_resizable_panel_extra_tests {
    use super::*;

    pub(super) fn panel() -> ResizablePanelState {
        ResizablePanelState::new(320.0, 240.0, 600.0, 480.0, "--sidebar-width", true)
    }

    #[test]
    fn the_effective_max_respects_both_bounds() {
        assert_eq!(effective_max_width(600.0, 240.0, 480.0), 480.0);
        assert_eq!(effective_max_width(600.0, 240.0, 100.0), 240.0);
        assert_eq!(effective_max_width(300.0, 240.0, 480.0), 300.0);
        assert_eq!(panel().effective_max(), 480.0);
        assert_eq!(panel().clamp(1000.0), 480.0);
        assert_eq!(panel().clamp(10.0), 240.0);
    }

    #[test]
    fn a_restore_falls_through_the_stores() {
        let mut state = panel();
        state.stores.session = Some("400".into());
        state.stores.local = Some("300".into());
        assert_eq!(state.stores.restore_candidate(None, 320.0), 400.0);

        state.stores.session = Some("junk".into());
        assert_eq!(state.stores.restore_candidate(Some(360.0), 320.0), 300.0);

        state.stores.local = None;
        assert_eq!(state.stores.restore_candidate(Some(360.0), 320.0), 360.0);
        assert_eq!(state.stores.restore_candidate(None, 320.0), 320.0);
    }

    #[test]
    fn restoring_happens_once_and_writes_session_storage_only() {
        let mut state = panel();
        state.get_default_width = Some(360.0);
        let (css, persisted) = state.restore(false).unwrap();
        assert_eq!(css, "360px");
        assert!(persisted);
        assert_eq!(state.width, 360.0);
        assert_eq!(state.stores.session.as_deref(), Some("360"));
        // A restore never publishes a fresh tab's default.
        assert_eq!(state.stores.local, None);
        // The second call does nothing.
        assert!(state.restore(true).is_none());
    }

    #[test]
    fn clamping_on_restore_is_remembered() {
        let mut state = panel();
        state.stores.session = Some("9999".into());
        state.restore(false);
        assert_eq!(state.width, 480.0);
        assert_eq!(state.stores.session.as_deref(), Some("480"));
    }

    #[test]
    fn a_fit_that_changed_nothing_persists_nothing_and_one_that_shrank_does() {
        let mut state = panel();
        // Width already equals the candidate: nothing changes, nothing stored.
        let (_, persisted) = state.commit_width(320.0, CommitSource::Fit);
        assert!(!persisted);
        assert_eq!(state.stores.session, None);

        // A window too narrow to show 320 clamps to 300: the fit is persisted
        // while persistClamp is on.
        state.get_max_width = 300.0;
        let (_, persisted) = state.fit_width(false);
        assert!(persisted);
        assert_eq!(state.width, 300.0);
        assert_eq!(state.preferred, 300.0);
    }

    #[test]
    fn without_persist_clamp_the_user_size_survives_a_narrow_window() {
        let mut state = ResizablePanelState::new(320.0, 240.0, 600.0, 480.0, "--sidebar-width", false);
        state.commit_width(400.0, CommitSource::User);
        assert_eq!(state.width, 400.0);
        assert_eq!(state.preferred, 400.0);

        // The window shrinks: 400 is shown as 300, but 400 is what was chosen.
        state.get_max_width = 300.0;
        state.fit_width(false);
        assert_eq!(state.width, 300.0);
        assert_eq!(state.preferred, 400.0);

        // The window grows back: the panel returns to the user's size.
        state.get_max_width = 600.0;
        state.fit_width(false);
        assert_eq!(state.width, 400.0);

        // The session store keeps the clamped value, the user's own store 400.
        assert_eq!(state.stores.session.as_deref(), Some("400"));
        assert_eq!(state.stores.local.as_deref(), Some("400"));
    }

    #[test]
    fn a_drag_under_way_keeps_the_size_under_the_pointer() {
        let mut state = ResizablePanelState::new(320.0, 240.0, 600.0, 480.0, "--sidebar-width", false);
        state.commit_width(400.0, CommitSource::User);
        state.get_max_width = 300.0;
        state.fit_width(false);
        assert_eq!(state.width, 300.0);
        // While dragging, a fit keeps the shown width, not the preferred one.
        state.fit_width(true);
        assert_eq!(state.width, 300.0);
    }

    #[test]
    fn dragging_follows_the_growth_direction() {
        let mut state = panel();
        // Right-growing: moving right widens.
        let (next, css) = state.drag_to(320.0, 100.0, 140.0, GrowthDirection::Right);
        assert_eq!(next, 360.0);
        assert_eq!(css, "360px");
        // Left-growing: moving right narrows.
        let (next, _) = state.drag_to(320.0, 100.0, 140.0, GrowthDirection::Left);
        assert_eq!(next, 280.0);
        // Clamped on the way.
        let (next, _) = state.drag_to(320.0, 100.0, 999.0, GrowthDirection::Right);
        assert_eq!(next, 480.0);
    }

    #[test]
    fn a_click_without_movement_is_not_a_new_default() {
        let mut state = panel();
        state.is_resizing = true;
        // The drag started at 320 and ended at 320.
        let (_, persisted) = state.finish_resize(320.0);
        assert!(!state.is_resizing);
        assert!(!persisted);
        assert_eq!(state.stores.local, None);
    }

    #[test]
    fn a_real_drag_publishes_the_size() {
        let mut state = panel();
        state.drag_to(320.0, 100.0, 140.0, GrowthDirection::Right);
        let (_, persisted) = state.finish_resize(320.0);
        assert!(persisted);
        assert_eq!(state.stores.local.as_deref(), Some("360"));
        assert_eq!(state.stores.session.as_deref(), Some("360"));
    }

    #[test]
    fn reset_returns_to_the_default_as_a_user_commit() {
        let mut state = panel();
        state.commit_width(420.0, CommitSource::User);
        state.get_default_width = Some(360.0);
        let (css, persisted) = state.reset_width();
        assert_eq!(css, "360px");
        assert!(persisted);
        assert_eq!(state.width, 360.0);
        assert_eq!(state.stores.local.as_deref(), Some("360"));

        // Without getDefaultWidth the constructor's default is used.
        let mut plain = panel();
        plain.commit_width(420.0, CommitSource::User);
        plain.reset_width();
        assert_eq!(plain.width, 320.0);
    }

    #[test]
    fn keyboard_steps_follow_the_axis_and_direction() {
        let state = panel();
        // Grow right: ArrowRight grows by 12, Shift by 32.
        assert_eq!(
            state.key_target(KEY_GROW_HORIZONTAL, false, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(332.0)
        );
        assert_eq!(
            state.key_target(KEY_GROW_HORIZONTAL, true, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(352.0)
        );
        // Shrink by 12.
        assert_eq!(
            state.key_target(KEY_SHRINK_HORIZONTAL, false, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(308.0)
        );
        // Growth direction left swaps the two keys.
        assert_eq!(
            state.key_target(KEY_SHRINK_HORIZONTAL, false, PanelAxis::Horizontal, GrowthDirection::Left),
            Some(332.0)
        );
        assert_eq!(
            state.key_target(KEY_GROW_HORIZONTAL, false, PanelAxis::Horizontal, GrowthDirection::Left),
            Some(308.0)
        );
        // Up/down uses the vertical pair.
        assert_eq!(
            state.key_target(KEY_GROW_VERTICAL, false, PanelAxis::Vertical, GrowthDirection::Down),
            Some(332.0)
        );
        assert_eq!(
            state.key_target(KEY_GROW_VERTICAL, false, PanelAxis::Vertical, GrowthDirection::Up),
            Some(308.0)
        );
        // Home and End.
        assert_eq!(
            state.key_target(KEY_MIN, false, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(240.0)
        );
        assert_eq!(
            state.key_target(KEY_MAX, false, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(480.0)
        );
        // A key for the other axis is not this separator's.
        assert_eq!(
            state.key_target(KEY_GROW_VERTICAL, false, PanelAxis::Horizontal, GrowthDirection::Right),
            None
        );
    }

    #[test]
    fn enter_resets_and_other_keys_commit_as_user() {
        let mut state = panel();
        let (css, persisted) = state.on_key_down(KEY_GROW_HORIZONTAL, false, PanelAxis::Horizontal, GrowthDirection::Right).unwrap();
        assert_eq!(css, "332px");
        assert!(persisted);
        assert_eq!(state.stores.local.as_deref(), Some("332"));

        let (css, _) = state.on_key_down(KEY_RESET, false, PanelAxis::Horizontal, GrowthDirection::Right).unwrap();
        assert_eq!(css, "320px");
        assert_eq!(state.width, 320.0);
        assert!(state
            .on_key_down("x", false, PanelAxis::Horizontal, GrowthDirection::Right)
            .is_none());
    }

    #[test]
    fn growing_never_lowers_the_users_size() {
        let mut state = ResizablePanelState::new(320.0, 240.0, 600.0, 480.0, "--sidebar-width", false);
        state.commit_width(400.0, CommitSource::User);
        state.get_max_width = 300.0;
        state.fit_width(false);
        assert_eq!(state.width, 300.0);
        // Grow starts from the user's 400, not the shown 300.
        assert_eq!(
            state.key_target(KEY_GROW_HORIZONTAL, false, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(300.0)
        );
        // With persistClamp on, grow starts from the shown width.
        let mut clamped = panel();
        clamped.get_max_width = 300.0;
        clamped.commit_width(300.0, CommitSource::User);
        assert_eq!(
            clamped.key_target(KEY_GROW_HORIZONTAL, false, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(300.0)
        );
    }

    #[test]
    fn the_aria_values_match_the_source() {
        let mut state = panel();
        assert_eq!(state.aria_value_max(), 600.0);
        state.mounted = true;
        assert_eq!(state.aria_value_max(), 480.0);
        assert_eq!(state.aria_value_text(), "320 px");
    }
}

#[cfg(test)]
mod use_resizable_panel_depth_tests {
    use super::*;
    use super::use_resizable_panel_extra_tests::panel;

    #[test]
    fn read_stored_width_matches_parse_int_radix_ten() {
        assert_eq!(read_stored_width(Some("320.9px")), Some(320.0));
        assert_eq!(read_stored_width(Some("12abc")), Some(12.0));
        assert_eq!(read_stored_width(Some("  +42")), Some(42.0));
        assert_eq!(read_stored_width(Some("-7")), Some(-7.0));
        assert_eq!(read_stored_width(Some("0x10")), Some(0.0));
        assert_eq!(read_stored_width(Some("   ")), None);
        assert_eq!(read_stored_width(Some("abc")), None);
        assert_eq!(read_stored_width(Some(".")), None);
    }

    #[test]
    fn pointer_down_guard_finishes_previous_and_records_axis_and_body() {
        let drag = ResizeDrag {
            pointer_id: 3,
            start_position_milli: 100_000,
            start_width_milli: 320_000,
            axis: PanelAxis::Horizontal,
            previous_cursor: "default".into(),
            previous_user_select: "auto".into(),
        };
        // A mouse's right button is ignored.
        assert_eq!(
            resizable_pointer_down("mouse", 2, 9, 0.0, 0.0, PanelAxis::Horizontal, 320.0, Some(&drag), "default", "auto"),
            PointerDownOutcome::Ignore
        );
        // A touch's non-zero button still starts (only mouse is guarded).
        let outcome = resizable_pointer_down(
            "touch",
            2,
            9,
            10.0,
            20.0,
            PanelAxis::Vertical,
            300.0,
            Some(&drag),
            "default",
            "auto",
        );
        match outcome {
            PointerDownOutcome::Start {
                finish_previous_pointer,
                focus_prevent_scroll,
                capture_pointer,
                drag,
                body_cursor,
                body_user_select,
            } => {
                assert_eq!(finish_previous_pointer, Some(3));
                assert!(focus_prevent_scroll);
                assert!(capture_pointer);
                assert_eq!(drag.pointer_id, 9);
                assert_eq!(drag.axis, PanelAxis::Vertical);
                // Vertical uses clientY.
                assert_eq!(drag.start_position_milli, 20_000);
                assert_eq!(drag.start_width_milli, 300_000);
                assert_eq!(drag.previous_cursor, "default");
                assert_eq!(body_cursor, "row-resize");
                assert_eq!(body_user_select, "none");
            }
            _ => panic!("expected start"),
        }
    }

    #[test]
    fn pointer_move_checks_pointer_mouse_buttons_and_clamps() {
        let drag = ResizeDrag {
            pointer_id: 1,
            start_position_milli: 100_000,
            start_width_milli: 320_000,
            axis: PanelAxis::Horizontal,
            previous_cursor: "default".into(),
            previous_user_select: "auto".into(),
        };
        assert_eq!(
            resizable_pointer_move(&drag, 2, "mouse", 1, 140.0, 240.0, 600.0, 480.0, GrowthDirection::Right),
            PointerMoveOutcome::Ignore
        );
        assert_eq!(
            resizable_pointer_move(&drag, 1, "mouse", 0, 140.0, 240.0, 600.0, 480.0, GrowthDirection::Right),
            PointerMoveOutcome::Finish
        );
        match resizable_pointer_move(&drag, 1, "mouse", 1, 140.0, 240.0, 600.0, 480.0, GrowthDirection::Right) {
            PointerMoveOutcome::Drag { next_width, aria_value_now, aria_value_text } => {
                assert_eq!(next_width, 360.0);
                assert_eq!(aria_value_now, "360");
                assert_eq!(aria_value_text, "360 px");
            }
            _ => panic!("expected drag"),
        }
        match resizable_pointer_move(&drag, 1, "pen", 1, 999.0, 240.0, 600.0, 480.0, GrowthDirection::Left) {
            PointerMoveOutcome::Drag { next_width, .. } => assert_eq!(next_width, 240.0),
            _ => panic!("expected drag"),
        }
        assert!(resizable_visibility_cancels("hidden"));
        assert!(!resizable_visibility_cancels("visible"));
        assert!(resizable_blur_cancels(true));
        assert!(!resizable_blur_cancels(false));
        let (cursor, select) = restore_body_state(&drag);
        assert_eq!((cursor, select), ("default", "auto"));
    }

    #[test]
    fn key_end_never_goes_below_the_shown_size_and_shift_step_is_32() {
        let state = panel();
        assert_eq!(
            state.key_target(KEY_GROW_HORIZONTAL, true, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(352.0)
        );
        let mut narrow = panel();
        narrow.get_max_width = 300.0;
        narrow.commit_width(300.0, CommitSource::User);
        assert_eq!(
            narrow.key_target(KEY_MAX, false, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(300.0)
        );
        // With persistClamp off and a preferred width above the cap, End starts
        // from max(shown, preferred), then clamps to effective max.
        let mut off = ResizablePanelState::new(320.0, 240.0, 600.0, 480.0, "--sidebar-width", false);
        off.preferred = 400.0;
        off.width_ref = 300.0;
        off.get_max_width = 350.0;
        assert_eq!(
            off.key_target(KEY_MAX, false, PanelAxis::Horizontal, GrowthDirection::Right),
            Some(350.0)
        );
    }
}
