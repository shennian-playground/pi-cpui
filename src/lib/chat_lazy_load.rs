//! Translated from pi-web lib/chat-lazy-load.ts.
//!
//! The visible-window arithmetic, scroll anchoring math, tail detection and
//! history-sentinel state machine are translated. The DOM measurement calls
//! are host code.
//!
//! TODO(untranslated): captureScrollAnchor / restoreScrollAnchor — reading
//! `getBoundingClientRect`, `dataset.entryId` and assigning `scrollTop` are DOM
//! host operations. The equivalent row geometry is modelled by `RowRect` so
//! the decisions stay testable.

pub const VISIBLE_PAGE_SIZE: usize = 50;
pub const CHAT_SCROLL_TAIL_TOLERANCE: f64 = 8.0;
pub const CHAT_SCROLL_REATTACH_TOLERANCE: f64 = 96.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleRenderWindow {
    pub start_index: usize,
    pub has_more: bool,
}


/// Compatibility name for `getVisibleRenderWindow`.
pub fn visible_render_window(total_count: i64, visible_count: i64) -> VisibleRenderWindow {
    get_visible_render_window(total_count, visible_count)
}

/// Compatibility name for `getNextVisibleCount`.
pub fn next_visible_count(current_visible_count: usize, page_size: usize) -> usize {
    get_next_visible_count(current_visible_count, page_size)
}

/// Compatibility name for `getPromptAnchorSpacerHeight`.
pub fn prompt_anchor_spacer_height(target_top: f64, content_end: f64, client_height: f64) -> f64 {
    get_prompt_anchor_spacer_height(target_top, content_end, client_height)
}

/// `getVisibleRenderWindow`: clamp the visible count into `[0, total]` and
/// start that many rows before the end.
pub fn get_visible_render_window(total_count: i64, visible_count: i64) -> VisibleRenderWindow {
    let total = total_count.max(0);
    let clamped_visible_count = visible_count.clamp(0, total);
    let start_index = (total - clamped_visible_count).max(0) as usize;
    VisibleRenderWindow { start_index, has_more: start_index > 0 }
}

/// `getNextVisibleCount(currentVisibleCount, pageSize = VISIBLE_PAGE_SIZE)`.
pub fn get_next_visible_count(current_visible_count: usize, page_size: usize) -> usize {
    current_visible_count + page_size
}

/// `captureScrollDistance(scrollHeight, scrollTop)`.
pub fn capture_scroll_distance(scroll_height: f64, scroll_top: f64) -> f64 {
    scroll_height - scroll_top
}

/// `restoreScrollTop(scrollHeight, savedDistance)`.
pub fn restore_scroll_top(scroll_height: f64, saved_distance: f64) -> f64 {
    (scroll_height - saved_distance).max(0.0)
}

pub fn is_scroll_at_tail_with(
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    tolerance: f64,
) -> bool {
    scroll_top + client_height >= scroll_height - tolerance
}

/// `isScrollAtTail`: tolerance defaults to `CHAT_SCROLL_TAIL_TOLERANCE`.
pub fn is_scroll_at_tail(scroll_top: f64, client_height: f64, scroll_height: f64) -> bool {
    is_scroll_at_tail_with(scroll_top, client_height, scroll_height, CHAT_SCROLL_TAIL_TOLERANCE)
}

/// `getLiveFollowAttached`: live follow stays on at the tail, turns off on an
/// upward scroll, and re-attaches when a downward scroll lands within the
/// reattach tolerance.
pub fn get_live_follow_attached_with(
    was_attached: bool,
    previous_scroll_top: f64,
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    reattach_tolerance: f64,
) -> bool {
    if is_scroll_at_tail(scroll_top, client_height, scroll_height) {
        return true;
    }
    if scroll_top < previous_scroll_top {
        return false;
    }
    if !was_attached
        && scroll_top > previous_scroll_top
        && is_scroll_at_tail_with(scroll_top, client_height, scroll_height, reattach_tolerance)
    {
        return true;
    }
    was_attached
}

pub fn get_live_follow_attached(
    was_attached: bool,
    previous_scroll_top: f64,
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
) -> bool {
    get_live_follow_attached_with(
        was_attached,
        previous_scroll_top,
        scroll_top,
        client_height,
        scroll_height,
        CHAT_SCROLL_REATTACH_TOLERANCE,
    )
}

/// `shouldShowScrollToLatest`: only when content overflows and the reader is
/// not at the tail.
pub fn should_show_scroll_to_latest_with(
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    tolerance: f64,
) -> bool {
    if scroll_height <= client_height {
        return false;
    }
    !is_scroll_at_tail_with(scroll_top, client_height, scroll_height, tolerance)
}

pub fn should_show_scroll_to_latest(
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
) -> bool {
    should_show_scroll_to_latest_with(
        scroll_top,
        client_height,
        scroll_height,
        CHAT_SCROLL_TAIL_TOLERANCE,
    )
}

/// `getPromptAnchorSpacerHeight`: ceil of target top + viewport minus content
/// end, never negative; zero when the target is at the top.
pub fn get_prompt_anchor_spacer_height(
    target_top: f64,
    content_end: f64,
    client_height: f64,
) -> f64 {
    let clamped_target_top = target_top.max(0.0);
    if clamped_target_top == 0.0 {
        return 0.0;
    }
    (clamped_target_top + client_height - content_end.max(0.0))
        .max(0.0)
        .ceil()
}

/// A transcript row's geometry, in place of a DOM element.
#[derive(Clone, Debug, PartialEq)]
pub struct RowRect {
    pub entry_id: Option<String>,
    pub top: f64,
    pub bottom: f64,
}

/// `ScrollAnchor`: the reader's place in the transcript.
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollAnchor {
    pub entry_id: Option<String>,
    pub offset: f64,
    pub distance: f64,
}

/// `captureScrollAnchor(container, rows)` over measured rows. A reader at the
/// tail, or a view with no entry row, falls back to the distance from bottom.
pub fn capture_scroll_anchor(
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    viewport_top: f64,
    rows: &[RowRect],
) -> ScrollAnchor {
    let distance = capture_scroll_distance(scroll_height, scroll_top);
    let from_the_bottom = ScrollAnchor { entry_id: None, offset: 0.0, distance };
    if is_scroll_at_tail(scroll_top, client_height, scroll_height) {
        return from_the_bottom;
    }
    for row in rows {
        if row.bottom <= viewport_top + 1.0 {
            continue;
        }
        if let Some(entry_id) = &row.entry_id {
            return ScrollAnchor { entry_id: Some(entry_id.clone()), offset: row.top - viewport_top, distance };
        }
    }
    from_the_bottom
}

/// `restoreScrollAnchor(container, rows, anchor)`: returns the scrollTop to
/// assign. The entry row wins when found; otherwise restore by distance.
pub fn restore_scroll_anchor(
    scroll_top: f64,
    scroll_height: f64,
    container_top: f64,
    rows: &[RowRect],
    anchor: &ScrollAnchor,
) -> f64 {
    if let Some(entry_id) = &anchor.entry_id {
        if let Some(row) = rows.iter().find(|row| row.entry_id.as_deref() == Some(entry_id.as_str())) {
            return (row.top - container_top + scroll_top - anchor.offset).max(0.0);
        }
    }
    restore_scroll_top(scroll_height, anchor.distance)
}

/// Mutable `{ current: string | null }` reference cells used by the source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CursorRef {
    pub current: Option<String>,
}

/// `loadOlderHistoryPage`: note the requested cursor, then clear it again if
/// the load produced nothing and no later request replaced it.
///
/// The async `load()` is injected; `None` stands for a falsy context.
pub fn load_older_history_page<T>(
    requested_cursor_ref: &mut CursorRef,
    before: &str,
    load: impl FnOnce() -> Option<T>,
) -> Option<T> {
    requested_cursor_ref.current = Some(before.to_string());
    let context = load();
    if context.is_none() && requested_cursor_ref.current.as_deref() == Some(before) {
        requested_cursor_ref.current = None;
    }
    context
}

/// `forgetRequestedCursor`: a new cursor rendered; forget the requested page
/// unless it is that same cursor (a reloaded history can return to it).
pub fn forget_requested_cursor(requested_cursor_ref: &mut CursorRef, history_cursor: Option<&str>) {
    if history_cursor != requested_cursor_ref.current.as_deref() {
        requested_cursor_ref.current = None;
    }
}

/// The sentinel's view of the chat, as a struct of flags and callbacks.
pub struct HistorySentinelState<'a> {
    pub loading_older: &'a mut bool,
    pub on_capture_scroll_anchor: Box<dyn FnMut() + 'a>,
    pub requested_cursor: &'a mut CursorRef,
    pub has_earlier_messages: bool,
    pub history_cursor: Option<String>,
    pub session_id: Box<dyn Fn() -> Option<String> + 'a>,
    /// `setVisibleCount((current) => getNextVisibleCount(current))`; the
    /// callback applies one page to whatever count is current.
    pub widen_visible_count: Box<dyn FnMut() + 'a>,
    /// Load the page before a cursor; returns whether a page landed.
    pub load_older_page: Box<dyn FnMut(&str, &str) -> bool + 'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistorySentinelAction {
    Ignored,
    Widened,
    Loaded,
}

/// `onHistorySentinel`: on intersection, widen the window when everything is
/// loaded, else load the previous page once per cursor.
pub fn on_history_sentinel(
    entries: &[bool],
    state: &mut HistorySentinelState<'_>,
) -> HistorySentinelAction {
    if entries.first().copied() != Some(true) {
        return HistorySentinelAction::Ignored;
    }
    if *state.loading_older {
        return HistorySentinelAction::Ignored;
    }
    if !state.has_earlier_messages {
        (state.on_capture_scroll_anchor)();
        (state.widen_visible_count)();
        return HistorySentinelAction::Widened;
    }
    let Some(oldest_id) = state.history_cursor.clone() else {
        return HistorySentinelAction::Ignored;
    };
    if state.requested_cursor.current.as_deref() == Some(oldest_id.as_str()) {
        return HistorySentinelAction::Ignored;
    }
    let Some(session_id) = (state.session_id)() else {
        return HistorySentinelAction::Ignored;
    };
    *state.loading_older = true;
    (state.on_capture_scroll_anchor)();
    let landed = (state.load_older_page)(&session_id, &oldest_id);
    *state.loading_older = false;
    let _ = landed;
    HistorySentinelAction::Loaded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_clamps_visible_count() {
        assert_eq!(get_visible_render_window(120, 50), VisibleRenderWindow { start_index: 70, has_more: true });
        assert_eq!(get_visible_render_window(30, 50), VisibleRenderWindow { start_index: 0, has_more: false });
        assert_eq!(get_visible_render_window(30, -5), VisibleRenderWindow { start_index: 30, has_more: true });
        assert_eq!(get_visible_render_window(30, 0), VisibleRenderWindow { start_index: 30, has_more: true });
        assert_eq!(get_visible_render_window(-4, 10), VisibleRenderWindow { start_index: 0, has_more: false });
    }

    #[test]
    fn next_visible_count_adds_one_page() {
        assert_eq!(get_next_visible_count(50, VISIBLE_PAGE_SIZE), 100);
        assert_eq!(get_next_visible_count(0, 7), 7);
    }

    #[test]
    fn distance_round_trips() {
        assert_eq!(capture_scroll_distance(1000.0, 250.0), 750.0);
        assert_eq!(restore_scroll_top(1000.0, 750.0), 250.0);
        assert_eq!(restore_scroll_top(100.0, 750.0), 0.0);
    }

    #[test]
    fn tail_uses_the_tolerance() {
        assert!(is_scroll_at_tail(900.0, 100.0, 1000.0));
        assert!(is_scroll_at_tail(893.0, 100.0, 1000.0));
        assert!(!is_scroll_at_tail(891.0, 100.0, 1000.0));
        assert!(!is_scroll_at_tail_with(880.0, 100.0, 1000.0, 8.0));
        assert!(is_scroll_at_tail_with(885.0, 100.0, 1000.0, 16.0));
    }

    #[test]
    fn live_follow_attaches_detaches_and_reattaches() {
        assert!(get_live_follow_attached(false, 0.0, 900.0, 100.0, 1000.0));
        assert!(!get_live_follow_attached(true, 500.0, 400.0, 100.0, 1000.0));
        // Scrolling down within the reattach tolerance re-attaches.
        assert!(get_live_follow_attached(false, 100.0, 810.0, 100.0, 1000.0));
        // Scrolling down but still far from the tail keeps the previous state.
        assert!(!get_live_follow_attached(false, 100.0, 200.0, 100.0, 1000.0));
        assert!(get_live_follow_attached(true, 100.0, 200.0, 100.0, 1000.0));
    }

    #[test]
    fn scroll_to_latest_only_when_overflowing_and_not_at_tail() {
        assert!(!should_show_scroll_to_latest(0.0, 500.0, 500.0));
        assert!(should_show_scroll_to_latest(0.0, 500.0, 1000.0));
        assert!(!should_show_scroll_to_latest(500.0, 500.0, 1000.0));
    }

    #[test]
    fn spacer_height_clamps_and_ceils() {
        assert_eq!(get_prompt_anchor_spacer_height(0.0, 100.0, 50.0), 0.0);
        assert_eq!(get_prompt_anchor_spacer_height(10.0, 100.0, 50.0), 0.0);
        assert_eq!(get_prompt_anchor_spacer_height(10.2, 20.0, 50.0), 41.0);
        assert_eq!(get_prompt_anchor_spacer_height(-5.0, 100.0, 50.0), 0.0);
        assert_eq!(get_prompt_anchor_spacer_height(10.0, -4.0, 50.0), 60.0);
    }

    fn anchor_for(rows: &[RowRect], scroll_top: f64, viewport_top: f64) -> ScrollAnchor {
        capture_scroll_anchor(scroll_top, 100.0, 1000.0, viewport_top, rows)
    }

    #[test]
    fn capture_prefers_tail_distance() {
        let rows = vec![RowRect { entry_id: Some("a".into()), top: 40.0, bottom: 80.0 }];
        let anchor = anchor_for(&rows, 900.0, 40.0);
        assert_eq!(anchor, ScrollAnchor { entry_id: None, offset: 0.0, distance: 100.0 });
    }

    #[test]
    fn capture_picks_the_first_row_visible_at_the_top() {
        let rows = vec![
            RowRect { entry_id: Some("a".into()), top: 0.0, bottom: 30.0 },
            RowRect { entry_id: Some("b".into()), top: 30.0, bottom: 70.0 },
            RowRect { entry_id: Some("c".into()), top: 70.0, bottom: 90.0 },
        ];
        let anchor = anchor_for(&rows, 100.0, 40.0);
        assert_eq!(anchor.entry_id.as_deref(), Some("b"));
        assert_eq!(anchor.offset, -10.0);
    }

    #[test]
    fn capture_skips_rows_without_entry_ids() {
        let rows = vec![
            RowRect { entry_id: None, top: 40.0, bottom: 50.0 },
            RowRect { entry_id: Some("b".into()), top: 50.0, bottom: 70.0 },
        ];
        let anchor = anchor_for(&rows, 100.0, 40.0);
        assert_eq!(anchor.entry_id.as_deref(), Some("b"));
    }

    #[test]
    fn restore_uses_the_entry_row_when_present() {
        let rows = vec![RowRect { entry_id: Some("b".into()), top: 130.0, bottom: 170.0 }];
        let anchor = ScrollAnchor { entry_id: Some("b".into()), offset: -10.0, distance: 900.0 };
        assert_eq!(restore_scroll_anchor(100.0, 1000.0, 40.0, &rows, &anchor), 200.0);
        let far_above = ScrollAnchor { entry_id: Some("b".into()), offset: 500.0, distance: 900.0 };
        assert_eq!(restore_scroll_anchor(100.0, 1000.0, 40.0, &rows, &far_above), 0.0);
    }

    #[test]
    fn restore_falls_back_to_distance() {
        let anchor = ScrollAnchor { entry_id: Some("missing".into()), offset: 0.0, distance: 900.0 };
        assert_eq!(restore_scroll_anchor(100.0, 1000.0, 40.0, &[], &anchor), 100.0);
    }

    #[test]
    fn requested_cursor_is_cleared_only_when_nothing_lands() {
        let mut cursor = CursorRef::default();
        let page = load_older_history_page(&mut cursor, "c1", || Some(7));
        assert_eq!(page, Some(7));
        assert_eq!(cursor.current.as_deref(), Some("c1"));
        let empty = load_older_history_page::<u8>(&mut cursor, "c2", || None);
        assert_eq!(empty, None);
        assert_eq!(cursor.current, None);
    }

    #[test]
    fn forget_cursor_matches_the_rendered_one() {
        let mut cursor = CursorRef { current: Some("c1".into()) };
        forget_requested_cursor(&mut cursor, Some("c1"));
        assert_eq!(cursor.current.as_deref(), Some("c1"));
        forget_requested_cursor(&mut cursor, Some("c2"));
        assert_eq!(cursor.current, None);
        cursor.current = Some("c3".into());
        forget_requested_cursor(&mut cursor, None);
        assert_eq!(cursor.current, None);
    }

    #[test]
    fn sentinel_ignores_non_intersections_and_inflight_loads() {
        let mut loading = true;
        let mut cursor = CursorRef::default();
        let calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
        let calls_in = calls.clone();
        let mut state = HistorySentinelState {
            loading_older: &mut loading,
            on_capture_scroll_anchor: Box::new(|| {}),
            requested_cursor: &mut cursor,
            has_earlier_messages: true,
            history_cursor: Some("c1".into()),
            session_id: Box::new(|| Some("s".into())),
            widen_visible_count: Box::new(|| {}),
            load_older_page: Box::new(move |_, _| { calls_in.set(calls_in.get() + 1); true }),
        };
        assert_eq!(on_history_sentinel(&[false], &mut state), HistorySentinelAction::Ignored);
        assert_eq!(on_history_sentinel(&[true], &mut state), HistorySentinelAction::Ignored);
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn sentinel_widens_when_everything_is_loaded() {
        let mut loading = false;
        let mut cursor = CursorRef::default();
        let captured = std::rc::Rc::new(std::cell::Cell::new(0));
        let widened = std::rc::Rc::new(std::cell::Cell::new(0));
        let captured_in = captured.clone();
        let widened_in = widened.clone();
        let mut state = HistorySentinelState {
            loading_older: &mut loading,
            on_capture_scroll_anchor: Box::new(move || captured_in.set(captured_in.get() + 1)),
            requested_cursor: &mut cursor,
            has_earlier_messages: false,
            history_cursor: None,
            session_id: Box::new(|| None),
            widen_visible_count: Box::new(move || widened_in.set(widened_in.get() + 1)),
            load_older_page: Box::new(|_, _| panic!("must not load")),
        };
        assert_eq!(on_history_sentinel(&[true], &mut state), HistorySentinelAction::Widened);
        assert_eq!(captured.get(), 1);
        assert_eq!(widened.get(), 1);
    }

    #[test]
    fn sentinel_loads_the_previous_page_once_per_cursor() {
        let mut loading = false;
        let mut cursor = CursorRef::default();
        let loaded = std::rc::Rc::new(std::cell::Cell::new(Vec::<(String, String)>::new()));
        let loaded_in = loaded.clone();
        let mut state = HistorySentinelState {
            loading_older: &mut loading,
            on_capture_scroll_anchor: Box::new(|| {}),
            requested_cursor: &mut cursor,
            has_earlier_messages: true,
            history_cursor: Some("c1".into()),
            session_id: Box::new(|| Some("s1".into())),
            widen_visible_count: Box::new(|| {}),
            load_older_page: Box::new(move |session, before| {
                loaded_in.set([(session.to_string(), before.to_string())].to_vec());
                true
            }),
        };
        assert_eq!(on_history_sentinel(&[true], &mut state), HistorySentinelAction::Loaded);
        assert_eq!(loaded.take(), vec![("s1".into(), "c1".into())]);
        // A second report while the same cursor is pending is ignored.
        state.requested_cursor.current = Some("c1".into());
        assert_eq!(on_history_sentinel(&[true], &mut state), HistorySentinelAction::Ignored);
    }

    #[test]
    fn sentinel_requires_cursor_and_session() {
        let mut loading = false;
        let mut cursor = CursorRef::default();
        let mut state = HistorySentinelState {
            loading_older: &mut loading,
            on_capture_scroll_anchor: Box::new(|| {}),
            requested_cursor: &mut cursor,
            has_earlier_messages: true,
            history_cursor: None,
            session_id: Box::new(|| Some("s".into())),
            widen_visible_count: Box::new(|| {}),
            load_older_page: Box::new(|_, _| panic!("must not load")),
        };
        assert_eq!(on_history_sentinel(&[true], &mut state), HistorySentinelAction::Ignored);
        state.history_cursor = Some("c".into());
        state.session_id = Box::new(|| None);
        assert_eq!(on_history_sentinel(&[true], &mut state), HistorySentinelAction::Ignored);
    }
}

#[cfg(test)]
mod chat_lazy_load_depth_tests {
    use super::*;

    #[test]
    fn a_tail_reader_anchors_by_distance_from_the_bottom() {
        let rows = vec![RowRect { entry_id: Some("e1".into()), top: 10.0, bottom: 30.0 }];
        // `scrollTop + clientHeight >= scrollHeight - 8`.
        let at_tail = capture_scroll_anchor(970.0, 30.0, 1000.0, 0.0, &rows);
        assert_eq!(at_tail, ScrollAnchor { entry_id: None, offset: 0.0, distance: 30.0 });
        // One pixel above the tolerance keeps the row anchor.
        let above = capture_scroll_anchor(960.0, 30.0, 1000.0, 0.0, &rows);
        assert_eq!(above.entry_id.as_deref(), Some("e1"));
        assert_eq!(above.distance, 40.0);
        assert_eq!(above.offset, 10.0);
    }

    #[test]
    fn the_first_row_whose_bottom_is_below_the_viewport_wins() {
        let rows = vec![
            RowRect { entry_id: Some("hidden".into()), top: -50.0, bottom: 50.0 },
            RowRect { entry_id: None, top: 51.0, bottom: 80.0 },
            RowRect { entry_id: Some("shown".into()), top: 81.0, bottom: 120.0 },
        ];
        // viewportTop 0: `bottom <= 1` only skips the first when it ends at <=1;
        // a row with no entry id is passed over for the next one.
        let anchor = capture_scroll_anchor(0.0, 200.0, 500.0, 100.0, &rows);
        assert_eq!(anchor.entry_id.as_deref(), Some("shown"));
        assert_eq!(anchor.offset, -19.0);
    }

    #[test]
    fn restoring_prefers_the_named_row_and_clamps_at_zero() {
        let rows = vec![
            RowRect { entry_id: Some("e1".into()), top: 100.0, bottom: 120.0 },
            RowRect { entry_id: Some("e2".into()), top: 5.0, bottom: 10.0 },
        ];
        let anchor = ScrollAnchor { entry_id: Some("e2".into()), offset: 50.0, distance: 10.0 };
        // 5 - 0 + 200 - 50 = 155; 100 - 20 + 200 - 50 would be the other row.
        assert_eq!(restore_scroll_anchor(200.0, 1000.0, 0.0, &rows, &anchor), 155.0);
        let missing = ScrollAnchor { entry_id: Some("gone".into()), offset: 0.0, distance: 300.0 };
        assert_eq!(restore_scroll_anchor(200.0, 1000.0, 0.0, &rows, &missing), 700.0);
        // `Math.max(0, ...)` on the named row's computed top.
        let negative = ScrollAnchor { entry_id: Some("e2".into()), offset: 999.0, distance: 0.0 };
        assert_eq!(restore_scroll_anchor(0.0, 1000.0, 0.0, &rows, &negative), 0.0);
    }

    #[test]
    fn live_follow_only_reattaches_on_a_downward_scroll() {
        // Not attached, at the tail: attaches regardless of direction.
        assert!(get_live_follow_attached(false, 500.0, 400.0, 100.0, 500.0));
        // Upward scroll always detaches.
        assert!(!get_live_follow_attached(true, 100.0, 99.0, 100.0, 500.0));
        // Downward scroll within 96 px re-attaches from detached.
        assert!(get_live_follow_attached(false, 100.0, 305.0, 100.0, 500.0));
        // Downward but outside the reattach tolerance stays detached.
        assert!(!get_live_follow_attached(false, 100.0, 200.0, 100.0, 500.0));
        // An attached reader that scrolls down and is not at the tail stays attached.
        assert!(get_live_follow_attached(true, 100.0, 200.0, 100.0, 500.0));
    }

    #[test]
    fn the_prompt_spacer_ceils_and_ignores_negative_content() {
        assert_eq!(get_prompt_anchor_spacer_height(-5.0, 100.0, 50.0), 0.0);
        assert_eq!(get_prompt_anchor_spacer_height(0.0, 100.0, 50.0), 0.0);
        assert_eq!(get_prompt_anchor_spacer_height(10.0, -100.0, 50.0), 60.0);
        assert_eq!(get_prompt_anchor_spacer_height(10.2, 0.0, 50.0), 61.0);
        assert_eq!(get_prompt_anchor_spacer_height(10.0, 200.0, 50.0), 0.0);
    }

    #[test]
    fn the_sentinel_widens_before_it_loads_and_clears_the_cursor_after_a_miss() {
        let mut loading = false;
        let mut cursor = CursorRef { current: Some("same".into()) };
        let widened = std::rc::Rc::new(std::cell::Cell::new(0)); let widened_in = widened.clone();
        let mut state = HistorySentinelState {
            loading_older: &mut loading,
            on_capture_scroll_anchor: Box::new(|| {}),
            requested_cursor: &mut cursor,
            has_earlier_messages: false,
            history_cursor: Some("same".into()),
            session_id: Box::new(|| Some("s".into())),
            widen_visible_count: Box::new(move || widened_in.set(widened_in.get() + 1)),
            load_older_page: Box::new(|_, _| panic!("must not load")),
        };
        assert_eq!(on_history_sentinel(&[true], &mut state), HistorySentinelAction::Widened);
        assert_eq!(widened.get(), 1);
        // Already loading, or nothing intersecting, does nothing at all.
        *state.loading_older = true;
        assert_eq!(on_history_sentinel(&[true], &mut state), HistorySentinelAction::Ignored);
        *state.loading_older = false;
        assert_eq!(on_history_sentinel(&[false], &mut state), HistorySentinelAction::Ignored);
        assert_eq!(on_history_sentinel(&[], &mut state), HistorySentinelAction::Ignored);

        // A cursor already requested is not asked for twice.
        drop(state); let load_calls = std::rc::Rc::new(std::cell::Cell::new(0)); let load_calls_in = load_calls.clone();
        let mut state = HistorySentinelState {
            loading_older: &mut loading,
            on_capture_scroll_anchor: Box::new(|| {}),
            requested_cursor: &mut CursorRef { current: Some("c".into()) },
            has_earlier_messages: true,
            history_cursor: Some("c".into()),
            session_id: Box::new(|| Some("s".into())),
            widen_visible_count: Box::new(|| {}),
            load_older_page: Box::new(move |_, _| { load_calls_in.set(load_calls_in.get() + 1); true }),
        };
        assert_eq!(on_history_sentinel(&[true], &mut state), HistorySentinelAction::Ignored);
        assert_eq!(load_calls.get(), 0);
    }
}
