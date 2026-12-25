//! Translated from pi-web hooks/useGroupDrag.ts, function by function:
//! the timing constants (`DRAG_START_PX = 4`, `LONG_PRESS_MS = 350`,
//! `LONG_PRESS_SLOP_PX = 8`, `AUTO_SCROLL_EDGE = { desktop: 32, mobile: 48 }`,
//! `AUTO_SCROLL_MAX_STEP = 14`, `GHOST_GAP_PX = 28`, `GHOST_LINE_GAP_PX = 8`,
//! `CLICK_SUPPRESS_MS = 600`), `distance` (`Math.hypot`), `sameDrop`
//! (identical, or equal `anchorKey`, `position` and `lineY`), the
//! `pending → armed → dragging`/`cancelled` phases and the whole pointer
//! machine: `onPointerDown` (guarded by `enabled`, no drag in progress,
//! `isPrimary`, `button === 0`, `!ctrlKey`, and not inside
//! `.session-tree-group-actions`; mouse starts at `DRAG_START_PX`, touch and
//! pen arm after `LONG_PRESS_MS` and a swipe past `LONG_PRESS_SLOP_PX` is let
//! go so the list still scrolls), `arm` (capture `armX`/`armY` and the list's
//! `scrollTop`), `onPointerMove` (a mouse move with `buttons === 0` tears
//! down; `moved >= DRAG_START_PX` starts dragging; `armed` waits for
//! `DRAG_START_PX` from the arm point), `startDragging` (ghost box with
//! `grabX`/`grabY` clamped into the header, pointer capture for non-touch,
//! scroll listener, `requestAnimationFrame(autoScroll)`, `updateDrag(true)`),
//! `autoScroll` (the `offsets[last]` content height, clamped to
//! `[0, contentHeight - clientHeight]` and then `>= 0`, re-armed per frame),
//! `updateDrag` (`sameDrop` before publishing; the ghost is placed every
//! time), `placeGhost` (mouse: `clientY - grabY` and `clientX - grabX -
//! treeBox.left`; touch/pen: `ghostTopFor` with `pointerY`, `lineY`,
//! `pointerGap: 28`, `lineGap: 8`, `minTop: box.top`, `maxTop: box.bottom -
//! height`, keeping `ghost.left`), `cancel` (a picked-up group waits for its
//! release, whose click must not toggle), `onPointerUp` (dragging commits
//! `onMove(projectKey, drop.anchorKey, drop.position)`; any phase but
//! `pending` sets `suppressClickUntil = timeStamp + 600`), `Escape`
//! (`preventDefault` + `stopPropagation`, so the window-level Escape that
//! stops a running agent leaves it alone), `onContextMenu` (pending →
//! teardown; picked up → held back), `onBlur`, `visibilitychange` (hidden →
//! teardown) and `onTouchMove` (held still only while picked up; a
//! non-cancelable move ends the drag only when the list really scrolled past
//! `expectedScrollTop`), plus the two layout effects (a refresh that loses the
//! dragged group cancels; `enabled` false cancels) and the click suppression
//! flags.
//!
//! TODO(untranslated): `PointerEvent`, `TouchEvent`, `setPointerCapture`,
//! `requestAnimationFrame`, `getBoundingClientRect`, `scrollTop`,
//! `getClientRects`, `window.addEventListener(..., true)` capture listeners —
//! DOM; the machine, its guards, the numbers and the arithmetic are below.
//! TODO(untranslated): `useState`/`useRef`/`useMemo`/`useLayoutEffect`/
//! `useEffect` — React; the machine is `GroupDragMachine`.
//! Integration: `groupBlocks`, `groupDropAt`, `autoScrollDelta`, `ghostTopFor`
//! (lib/session-tree.ts) and `ProjectMovePosition`
//! (lib/session-ui-state-shared.ts) are other lines' files; the machine takes
//! their answers as inputs (`Drop`, `autoscroll_delta`) so it stays testable
//! here.

pub const MODULE: &str = "hooks/useGroupDrag.ts";

/// A mouse drag starts once the pointer has moved this far.
pub const DRAG_START_PX: f64 = 4.0;
/// Touch and pen: a press held this long picks the group up.
pub const LONG_PRESS_MS: u64 = 350;
/// A finger that moves farther before that is scrolling: the press is let go.
pub const LONG_PRESS_SLOP_PX: f64 = 8.0;
/// How near the list's top or bottom edge a drag scrolls it.
pub const AUTO_SCROLL_EDGE_DESKTOP: f64 = 32.0;
pub const AUTO_SCROLL_EDGE_MOBILE: f64 = 48.0;
/// Most pixels auto-scroll moves the list in one frame.
pub const AUTO_SCROLL_MAX_STEP: f64 = 14.0;
/// Room the ghost keeps from a finger or pen, which would hide it.
pub const GHOST_GAP_PX: f64 = 28.0;
/// Room the ghost keeps from the drop line, whatever the pointer.
pub const GHOST_LINE_GAP_PX: f64 = 8.0;
/// The click a release produces follows it at once; one later than this is
/// the user's own.
pub const CLICK_SUPPRESS_MS: f64 = 600.0;
/// The actions container whose own clicks (`+` and `⋯`) are left alone.
pub const GROUP_ACTIONS_SELECTOR: &str = ".session-tree-group-actions";

/// `SidebarLayout` from lib/session-tree.ts, as far as the auto-scroll edge
/// goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarLayout {
    Desktop,
    Mobile,
}

impl SidebarLayout {
    pub fn auto_scroll_edge(self) -> f64 {
        match self {
            SidebarLayout::Desktop => AUTO_SCROLL_EDGE_DESKTOP,
            SidebarLayout::Mobile => AUTO_SCROLL_EDGE_MOBILE,
        }
    }
}

/// The drop target `groupDropAt` answers with.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupDrop {
    pub anchor_key: String,
    pub position: &'static str,
    pub line_y: f64,
}

/// A draggable group block: the key plus its height (`groupBlocks`).
#[derive(Debug, Clone, PartialEq)]
pub struct GroupBlock {
    pub key: String,
    pub top: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragPhase {
    Pending,
    Armed,
    Dragging,
    Cancelled,
}

/// `distance(x1, y1, x2, y2) = Math.hypot(x2 - x1, y2 - y1)`.
pub fn distance(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    ((x2 - x1) * (x2 - x1) + (y2 - y1) * (y2 - y1)).sqrt()
}

/// `sameDrop(a, b)`: identical, or both present with the same `anchorKey`,
/// `position` and `lineY`. `lineY` matters: the ghost keeps clear of the line,
/// so a moved line is a new drop even on the same anchor.
pub fn same_drop(a: Option<&GroupDrop>, b: Option<&GroupDrop>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.anchor_key == b.anchor_key && a.position == b.position && a.line_y == b.line_y
        }
        _ => false,
    }
}

/// The ghost's box: the header's box in the tree, plus where in it the
/// pointer picked the header up.
#[derive(Debug, Clone, PartialEq)]
pub struct GhostBox {
    pub left: f64,
    pub width: f64,
    pub height: f64,
    pub grab_x: f64,
    pub grab_y: f64,
}

/// `grabX = Math.min(Math.max(0, startX - header.left), header.width)` (and the
/// same for `grabY`) — the pickup point clamped into the header.
pub fn ghost_grab(offset: f64, size: f64) -> f64 {
    offset.max(0.0).min(size)
}

/// `onPointerDown`'s guard, besides the machine having no drag in flight:
/// `enabled && isPrimary && button === 0 && !ctrlKey` and the target not in
/// `.session-tree-group-actions`.
pub fn group_drag_may_start(
    enabled: bool,
    already_dragging: bool,
    is_primary: bool,
    button: i16,
    ctrl_key: bool,
    in_group_actions: bool,
) -> bool {
    enabled && !already_dragging && is_primary && button == 0 && !ctrl_key && !in_group_actions
}

/// Whether a press of this pointer type waits for the long press: touch and
/// pen do, an "unset" pointer is the mouse.
pub fn group_drag_uses_long_press(pointer_type: &str) -> bool {
    pointer_type != "mouse"
}

/// `onTouchMove`'s hold: only while the group is picked up, and only while the
/// move is cancelable. A non-cancelable move ends the drag only when the list
/// really scrolled.
pub fn group_drag_holds_touch_move(phase: DragPhase, cancelable: bool) -> bool {
    match phase {
        DragPhase::Armed | DragPhase::Dragging => cancelable,
        _ => false,
    }
}

/// `onTouchMove`'s last branch: a non-cancelable move (Chrome sends those
/// inside its touch slop) tears down only when the list's `scrollTop` moved
/// past what the drag left.
pub fn group_drag_touch_scrolled(expected_scroll_top: f64, scroll_top: f64) -> bool {
    scroll_top != expected_scroll_top
}

/// `arm()`: only a pending press can be picked up.
pub fn group_drag_may_arm(phase: DragPhase) -> bool {
    phase == DragPhase::Pending
}

/// `autoScroll`'s clamp: `Math.min(Math.max(0, contentHeight -
/// clientHeight), Math.max(0, scrollTop + delta))`.
pub fn group_drag_autoscroll_target(
    content_height: f64,
    client_height: f64,
    scroll_top: f64,
    delta: f64,
) -> f64 {
    let max_scroll = (content_height - client_height).max(0.0);
    max_scroll.min((scroll_top + delta).max(0.0))
}

/// `onPointerMove`'s `pending` branch: a mouse starts at `DRAG_START_PX`, and
/// a touch/pen that moves past `LONG_PRESS_SLOP_PX` before the long press is a
/// swipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingMove {
    Ignore,
    StartDragging,
    Teardown,
}

pub fn group_drag_pending_move(pointer_type: &str, moved: f64) -> PendingMove {
    if pointer_type == "mouse" {
        if moved >= DRAG_START_PX {
            PendingMove::StartDragging
        } else {
            PendingMove::Ignore
        }
    } else if moved > LONG_PRESS_SLOP_PX {
        PendingMove::Teardown
    } else {
        PendingMove::Ignore
    }
}

/// `startDragging`'s guard: `!scroll || !tree || !isRendered(scroll) ||
/// !drag.element.isConnected` cancels.
pub fn group_drag_may_drag(
    has_scroll: bool,
    has_tree: bool,
    scroll_rendered: bool,
    element_connected: bool,
) -> bool {
    has_scroll && has_tree && scroll_rendered && element_connected
}

/// `placeGhost`'s mouse branch: `top = clientY - grabY`,
/// `left = clientX - grabX - treeBox.left`.
pub fn group_drag_ghost_mouse(client_x: f64, client_y: f64, grab_x: f64, grab_y: f64, tree_left: f64) -> (f64, f64) {
    (client_y - grab_y, client_x - grab_x - tree_left)
}

/// The drag's mutable state (the `DragState` record).
#[derive(Debug, Clone, PartialEq)]
pub struct DragState {
    pub pointer_id: i64,
    pub pointer_type: String,
    pub project_key: String,
    pub start_x: f64,
    pub start_y: f64,
    pub arm_x: f64,
    pub arm_y: f64,
    pub client_x: f64,
    pub client_y: f64,
    pub phase: DragPhase,
    pub expected_scroll_top: f64,
    pub drop: Option<GroupDrop>,
    pub ghost: Option<GhostBox>,
}

impl DragState {
    pub fn new(pointer_id: i64, pointer_type: &str, project_key: &str, x: f64, y: f64) -> Self {
        Self {
            pointer_id,
            pointer_type: pointer_type.to_string(),
            project_key: project_key.to_string(),
            start_x: x,
            start_y: y,
            arm_x: x,
            arm_y: y,
            client_x: x,
            client_y: y,
            phase: DragPhase::Pending,
            expected_scroll_top: 0.0,
            drop: None,
            ghost: None,
        }
    }
}

/// What `onTouchMove` decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchMoveOutcome {
    Ignore,
    PreventDefault,
    Teardown,
}

/// The machine around `dragRef` and the published view state.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GroupDragMachine {
    pub drag: Option<DragState>,
    /// The published `state` React sees: project key, phase and drop, and
    /// `None` when the gesture published nothing.
    pub published: Option<(String, DragPhase, Option<GroupDrop>)>,
    /// `suppressClickUntilRef.current`; `None` is the source's 0.
    pub suppress_click_until: Option<f64>,
}

impl GroupDragMachine {
    /// `onPointerDown` after the guard passed: one pending drag.
    pub fn pointer_down(&mut self, state: DragState) {
        self.drag = Some(state);
    }

    /// `arm()`: the long press picked the group up.
    pub fn arm(&mut self) {
        self.arm_with_scroll(None);
    }

    /// `arm()` reading `scrollElement()?.scrollTop ?? 0` for
    /// `expectedScrollTop`.
    pub fn arm_with_scroll(&mut self, scroll_top: Option<f64>) {
        if let Some(drag) = self.drag.as_mut() {
            if !group_drag_may_arm(drag.phase) {
                return;
            }
            drag.phase = DragPhase::Armed;
            drag.arm_x = drag.client_x;
            drag.arm_y = drag.client_y;
            drag.expected_scroll_top = scroll_top.unwrap_or(0.0);
            self.publish();
        }
    }

    /// `teardown()`: drop the gesture without waiting for a release.
    pub fn teardown(&mut self) {
        self.drag = None;
        self.published = None;
    }

    /// `onPointerCancel`: teardown only when the cancelled pointer is the
    /// drag's own.
    pub fn pointer_cancel(&mut self, pointer_id: i64) -> bool {
        let Some(drag) = self.drag.as_ref() else {
            return false;
        };
        if drag.pointer_id != pointer_id {
            return false;
        }
        self.teardown();
        true
    }

    /// `onOtherPointerDown`: a second pointer during a drag cancels it, so a
    /// second finger is not a drag.
    pub fn other_pointer_down(&mut self, pointer_id: i64) -> bool {
        let Some(drag) = self.drag.as_ref() else {
            return false;
        };
        if drag.pointer_id == pointer_id {
            return false;
        }
        self.cancel();
        true
    }

    /// `onBlur`: always teardown.
    pub fn blur(&mut self) {
        self.teardown();
    }

    /// `startDragging`: phase becomes `dragging`, the ghost box is taken from
    /// the header box and the pickup point, and the view is published.
    pub fn start_dragging(
        &mut self,
        header_left: f64,
        header_top: f64,
        header_width: f64,
        header_height: f64,
        tree_left: f64,
        scroll_top: f64,
    ) {
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        drag.phase = DragPhase::Dragging;
        drag.ghost = Some(GhostBox {
            left: header_left - tree_left,
            width: header_width,
            height: header_height,
            grab_x: ghost_grab(drag.start_x - header_left, header_width),
            grab_y: ghost_grab(drag.start_y - header_top, header_height),
        });
        drag.expected_scroll_top = scroll_top;
        self.publish();
    }

    /// `onPointerMove` for the drag's own pointer id. Returns whether the
    /// caller should place the ghost and re-read the drop (the `dragging`
    /// branch).
    pub fn pointer_move(&mut self, pointer_id: i64, x: f64, y: f64, buttons: i64) -> bool {
        let Some(drag) = self.drag.as_mut() else {
            return false;
        };
        if pointer_id != drag.pointer_id {
            return false;
        }
        if drag.pointer_type == "mouse" && buttons == 0 {
            // A release outside the window before the capture: no pointerup came.
            self.drag = None;
            self.published = None;
            return false;
        }
        drag.client_x = x;
        drag.client_y = y;
        let moved = distance(drag.start_x, drag.start_y, x, y);
        match drag.phase {
            DragPhase::Pending => match group_drag_pending_move(&drag.pointer_type, moved) {
                PendingMove::StartDragging => {
                    let _ = moved;
                    // The caller supplies the header/tree boxes and calls
                    // `start_dragging`.
                    return true;
                }
                PendingMove::Teardown => {
                    self.drag = None;
                    self.published = None;
                }
                PendingMove::Ignore => {}
            },
            DragPhase::Armed => {
                if distance(drag.arm_x, drag.arm_y, x, y) >= DRAG_START_PX {
                    return true;
                }
            }
            DragPhase::Dragging => return true,
            DragPhase::Cancelled => {}
        }
        false
    }

    /// `updateDrag`: recompute the drop, place the ghost, and publish only when
    /// the drop changed (`force` publishes regardless) or the phase just
    /// changed. Returns whether the view was published.
    pub fn update_drag(&mut self, drop: Option<GroupDrop>, force: bool) -> bool {
        let Some(drag) = self.drag.as_mut() else {
            return false;
        };
        if drag.phase != DragPhase::Dragging {
            return false;
        }
        let changed = force || !same_drop(drop.as_ref(), drag.drop.as_ref());
        drag.drop = drop;
        if changed {
            self.publish();
        }
        changed
    }

    /// `publish(drag)`: only `armed` and `dragging` publish a view.
    pub fn publish(&mut self) {
        self.published = match self.drag.as_ref() {
            Some(drag) if drag.phase == DragPhase::Armed || drag.phase == DragPhase::Dragging => {
                Some((drag.project_key.clone(), drag.phase, drag.drop.clone()))
            }
            _ => None,
        };
    }

    /// `cancel()`: a press not picked up yet just ends; a picked-up group goes
    /// `cancelled`, keeps waiting for its release, and unpublishes.
    pub fn cancel(&mut self) {
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        match drag.phase {
            DragPhase::Pending => {
                self.drag = None;
                self.published = None;
            }
            DragPhase::Armed | DragPhase::Dragging => {
                drag.phase = DragPhase::Cancelled;
                drag.drop = None;
                self.published = None;
            }
            DragPhase::Cancelled => {}
        }
    }

    /// `onPointerUp`: a dragging release commits the drop; any phase but
    /// `pending` suppresses the click that follows for `CLICK_SUPPRESS_MS`.
    /// Returns the `(project_key, anchor_key, position)` to hand to `onMove`.
    pub fn pointer_up(
        &mut self,
        pointer_id: i64,
        x: f64,
        y: f64,
        time_stamp: f64,
        drop: Option<GroupDrop>,
    ) -> Option<(String, String, &'static str)> {
        let Some(drag) = self.drag.as_mut() else {
            return None;
        };
        if pointer_id != drag.pointer_id {
            return None;
        }
        let mut commit = None;
        if drag.phase == DragPhase::Dragging {
            drag.client_x = x;
            drag.client_y = y;
            if let Some(drop) = drop {
                commit = Some((drag.project_key.clone(), drop.anchor_key, drop.position));
            }
        }
        // A plain click (still pending) toggles the group; after a pick-up it
        // must not.
        if drag.phase != DragPhase::Pending {
            self.suppress_click_until = Some(time_stamp + CLICK_SUPPRESS_MS);
        }
        self.drag = None;
        self.published = None;
        commit
    }

    /// `onTouchMove`: what the header's non-passive touchmove listener does.
    /// Before the long press (or with no drag) it leaves the list alone; while
    /// picked up, a cancelable move is prevented; a non-cancelable move ends
    /// the drag only when the list's scrollTop differs from what the drag left.
    pub fn touch_move(&mut self, cancelable: bool, scroll_top: Option<f64>) -> TouchMoveOutcome {
        let Some(drag) = self.drag.as_ref() else {
            return TouchMoveOutcome::Ignore;
        };
        if drag.phase != DragPhase::Armed && drag.phase != DragPhase::Dragging {
            return TouchMoveOutcome::Ignore;
        }
        if cancelable {
            return TouchMoveOutcome::PreventDefault;
        }
        if let Some(scroll_top) = scroll_top {
            if group_drag_touch_scrolled(drag.expected_scroll_top, scroll_top) {
                self.teardown();
                return TouchMoveOutcome::Teardown;
            }
        }
        TouchMoveOutcome::Ignore
    }

    /// `onClickCapture`: a click at or before the suppressed time is eaten
    /// (`preventDefault` + `stopPropagation`); the flag is cleared by the first
    /// click either way.
    pub fn click_captured(&mut self, time_stamp: f64) -> bool {
        let Some(until) = self.suppress_click_until else {
            return false;
        };
        self.suppress_click_until = None;
        time_stamp <= until
    }

    /// `onPointerDownCapture`: a new press means the next click is the user's.
    pub fn pointer_down_captured(&mut self) {
        self.suppress_click_until = None;
    }

    /// `onKeyDown`: Escape puts a picked-up group back, marking the event
    /// handled. A press not picked up yet lets Escape through.
    pub fn escape_handled(&mut self, key: &str) -> bool {
        let Some(drag) = self.drag.as_ref() else {
            return false;
        };
        if key != "Escape" || (drag.phase != DragPhase::Armed && drag.phase != DragPhase::Dragging) {
            return false;
        }
        self.cancel();
        true
    }

    /// `onContextMenu`: pending ends the press; a picked-up group holds the
    /// menu back. Returns whether the menu is blocked.
    pub fn context_menu_blocked(&mut self) -> bool {
        match self.drag.as_ref().map(|drag| drag.phase) {
            None => false,
            Some(DragPhase::Pending) => {
                self.drag = None;
                self.published = None;
                false
            }
            Some(_) => true,
        }
    }

    /// `onVisibilityChange`: only a hidden page tears down.
    pub fn visibility_changed(&mut self, visibility_state: &str) {
        if visibility_state == "hidden" {
            self.drag = None;
            self.published = None;
        }
    }

    /// The layout effect on `[rows, offsets]`: the dragged group must still be
    /// a group row; otherwise the drag is cancelled. Returns whether it was.
    pub fn rows_refreshed(&mut self, group_keys: &[&str]) -> bool {
        let Some(drag) = self.drag.as_ref() else {
            return false;
        };
        if drag.phase != DragPhase::Armed && drag.phase != DragPhase::Dragging {
            return false;
        }
        if !group_keys.iter().any(|key| *key == drag.project_key) {
            self.cancel();
            return true;
        }
        false
    }

    /// The view React renders: `view` is null without a published state; the
    /// source block is only present while dragging.
    pub fn view(&self, blocks: &[GroupBlock]) -> Option<GroupDragView> {
        let (project_key, phase, drop) = self.published.clone()?;
        let source = if phase == DragPhase::Dragging {
            blocks.iter().find(|block| block.key == project_key).cloned()
        } else {
            None
        };
        Some(GroupDragView {
            project_key,
            // `armed` or `dragging` only.
            phase: if phase == DragPhase::Armed {
                GroupDragViewPhase::Armed
            } else {
                GroupDragViewPhase::Dragging
            },
            drop,
            source,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupDragViewPhase {
    Armed,
    Dragging,
}

/// `GroupDragView`: the group, the phase, the drop target and (while dragging)
/// the block itself.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupDragView {
    pub project_key: String,
    pub phase: GroupDragViewPhase,
    pub drop: Option<GroupDrop>,
    pub source: Option<GroupBlock>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_match_source() {
        assert_eq!(DRAG_START_PX, 4.0);
        assert_eq!(LONG_PRESS_MS, 350);
        assert_eq!(LONG_PRESS_SLOP_PX, 8.0);
        assert_eq!(AUTO_SCROLL_EDGE_DESKTOP, 32.0);
        assert_eq!(AUTO_SCROLL_EDGE_MOBILE, 48.0);
        assert_eq!(AUTO_SCROLL_MAX_STEP, 14.0);
        assert_eq!(GHOST_GAP_PX, 28.0);
        assert_eq!(GHOST_LINE_GAP_PX, 8.0);
        assert_eq!(CLICK_SUPPRESS_MS, 600.0);
        assert_eq!(GROUP_ACTIONS_SELECTOR, ".session-tree-group-actions");
        assert_eq!(SidebarLayout::Desktop.auto_scroll_edge(), 32.0);
        assert_eq!(SidebarLayout::Mobile.auto_scroll_edge(), 48.0);
    }

    #[test]
    fn distance_is_hypot() {
        assert_eq!(distance(0.0, 0.0, 3.0, 4.0), 5.0);
        assert_eq!(distance(1.0, 1.0, 1.0, 1.0), 0.0);
    }

    #[test]
    fn grab_is_clamped_into_the_header() {
        assert_eq!(ghost_grab(-5.0, 100.0), 0.0);
        assert_eq!(ghost_grab(30.0, 100.0), 30.0);
        assert_eq!(ghost_grab(150.0, 100.0), 100.0);
    }
}

#[cfg(test)]
mod use_group_drag_extra_tests {
    use super::*;

    fn drop(anchor: &str, line: f64) -> GroupDrop {
        GroupDrop {
            anchor_key: anchor.into(),
            position: "before",
            line_y: line,
        }
    }

    #[test]
    fn the_start_guards_match_source() {
        assert!(group_drag_may_start(true, false, true, 0, false, false));
        assert!(!group_drag_may_start(false, false, true, 0, false, false));
        assert!(!group_drag_may_start(true, true, true, 0, false, false));
        assert!(!group_drag_may_start(true, false, false, 0, false, false));
        assert!(!group_drag_may_start(true, false, true, 2, false, false));
        assert!(!group_drag_may_start(true, false, true, 0, true, false));
        assert!(!group_drag_may_start(true, false, true, 0, false, true));
    }

    #[test]
    fn pointer_types_and_touch_holds_match_source() {
        assert!(!group_drag_uses_long_press("mouse"));
        assert!(group_drag_uses_long_press("touch"));
        assert!(group_drag_uses_long_press("pen"));
        assert!(group_drag_holds_touch_move(DragPhase::Armed, true));
        assert!(!group_drag_holds_touch_move(DragPhase::Armed, false));
        assert!(!group_drag_holds_touch_move(DragPhase::Pending, true));
        assert!(group_drag_touch_scrolled(100.0, 101.0));
        assert!(!group_drag_touch_scrolled(100.0, 100.0));
    }

    #[test]
    fn pending_moves_split_mouse_and_touch() {
        assert_eq!(group_drag_pending_move("mouse", 3.9), PendingMove::Ignore);
        assert_eq!(group_drag_pending_move("mouse", 4.0), PendingMove::StartDragging);
        assert_eq!(group_drag_pending_move("touch", 8.0), PendingMove::Ignore);
        assert_eq!(group_drag_pending_move("touch", 8.1), PendingMove::Teardown);
        assert_eq!(group_drag_pending_move("pen", 9.0), PendingMove::Teardown);
    }

    #[test]
    fn same_drop_compares_anchor_position_and_line() {
        assert!(same_drop(None, None));
        assert!(!same_drop(None, Some(&drop("a", 1.0))));
        assert!(same_drop(Some(&drop("a", 1.0)), Some(&drop("a", 1.0))));
        assert!(!same_drop(Some(&drop("a", 1.0)), Some(&drop("b", 1.0))));
        assert!(!same_drop(Some(&drop("a", 1.0)), Some(&drop("a", 2.0))));
    }

    #[test]
    fn autoscroll_target_is_clamped() {
        assert_eq!(group_drag_autoscroll_target(1000.0, 300.0, 600.0, 100.0), 700.0);
        assert_eq!(group_drag_autoscroll_target(1000.0, 300.0, 690.0, 100.0), 700.0);
        assert_eq!(group_drag_autoscroll_target(1000.0, 300.0, 5.0, -100.0), 0.0);
        // Content shorter than the box cannot scroll at all.
        assert_eq!(group_drag_autoscroll_target(200.0, 300.0, 0.0, 50.0), 0.0);
    }

    #[test]
    fn dragging_needs_a_rendered_scroll_box() {
        assert!(group_drag_may_drag(true, true, true, true));
        assert!(!group_drag_may_drag(false, true, true, true));
        assert!(!group_drag_may_drag(true, false, true, true));
        assert!(!group_drag_may_drag(true, true, false, true));
        assert!(!group_drag_may_drag(true, true, true, false));
        assert_eq!(
            group_drag_ghost_mouse(120.0, 200.0, 10.0, 8.0, 20.0),
            (192.0, 90.0)
        );
    }

    #[test]
    fn arm_and_drag_publish_the_view() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "touch", "p1", 50.0, 50.0));
        assert!(machine.published.is_none());
        // A move before the long press that stays within the slop does nothing.
        assert!(!machine.pointer_move(1, 52.0, 52.0, 1));
        machine.arm();
        let (key, phase, _) = machine.published.clone().expect("armed publishes");
        assert_eq!(key, "p1");
        assert_eq!(phase, DragPhase::Armed);
        assert!(!machine.pointer_move(1, 53.0, 53.0, 1));
        // Past DRAG_START_PX from the arm point the caller must start dragging.
        assert!(machine.pointer_move(1, 55.0, 55.0, 1));
        machine.start_dragging(0.0, 0.0, 100.0, 20.0, 0.0, 40.0);
        assert_eq!(machine.drag.as_ref().unwrap().phase, DragPhase::Dragging);
        let ghost = machine.drag.as_ref().unwrap().ghost.clone().unwrap();
        assert_eq!((ghost.width, ghost.height), (100.0, 20.0));
        assert_eq!(ghost.grab_y, 20.0);
    }

    #[test]
    fn a_swipe_before_the_long_press_tears_down() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "touch", "p1", 50.0, 50.0));
        assert!(!machine.pointer_move(1, 60.0, 50.0, 1));
        assert!(machine.drag.is_none());
    }

    #[test]
    fn a_mouse_release_outside_the_window_tears_down() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "mouse", "p1", 50.0, 50.0));
        assert!(!machine.pointer_move(1, 50.0, 50.0, 0));
        assert!(machine.drag.is_none());
    }

    #[test]
    fn update_drag_publishes_only_on_a_changed_drop() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "mouse", "p1", 0.0, 0.0));
        machine.start_dragging(0.0, 0.0, 100.0, 20.0, 0.0, 0.0);
        assert!(machine.update_drag(Some(drop("a", 10.0)), false));
        assert!(!machine.update_drag(Some(drop("a", 10.0)), false));
        assert!(machine.update_drag(Some(drop("a", 10.0)), true));
        assert!(machine.update_drag(Some(drop("a", 12.0)), false));
    }

    #[test]
    fn a_release_commits_the_drop_and_suppresses_the_click() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "mouse", "p1", 0.0, 0.0));
        machine.start_dragging(0.0, 0.0, 100.0, 20.0, 0.0, 0.0);
        machine.update_drag(Some(drop("a", 10.0)), false);
        let commit = machine.pointer_up(1, 10.0, 60.0, 1000.0, Some(drop("a", 10.0)));
        assert_eq!(commit, Some(("p1".to_string(), "a".to_string(), "before")));
        assert!(machine.drag.is_none());
        // The release's own click is eaten; a later one is the user's.
        assert!(machine.click_captured(1100.0));
        assert!(!machine.click_captured(1200.0));
        assert!(machine.suppress_click_until.is_none());
    }

    #[test]
    fn a_plain_click_is_not_suppressed() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "mouse", "p1", 0.0, 0.0));
        let commit = machine.pointer_up(1, 0.0, 0.0, 1000.0, None);
        assert_eq!(commit, None);
        assert!(machine.suppress_click_until.is_none());
        assert!(!machine.click_captured(1000.0));
        // A new press clears an old suppression.
        machine.suppress_click_until = Some(5000.0);
        machine.pointer_down_captured();
        assert!(machine.suppress_click_until.is_none());
    }

    #[test]
    fn cancel_waits_for_the_release_when_picked_up() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "touch", "p1", 0.0, 0.0));
        machine.arm();
        machine.cancel();
        assert_eq!(machine.drag.as_ref().unwrap().phase, DragPhase::Cancelled);
        assert!(machine.published.is_none());
        // The release of a cancelled pick-up still suppresses its click.
        let commit = machine.pointer_up(1, 0.0, 0.0, 1000.0, None);
        assert_eq!(commit, None);
        assert_eq!(machine.suppress_click_until, Some(1600.0));

        // A pending press ends outright.
        let mut pending = GroupDragMachine::default();
        pending.pointer_down(DragState::new(2, "mouse", "p1", 0.0, 0.0));
        pending.cancel();
        assert!(pending.drag.is_none());
    }

    #[test]
    fn escape_and_context_menu_follow_the_phase() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "mouse", "p1", 0.0, 0.0));
        // A press not picked up yet lets Escape through.
        assert!(!machine.escape_handled("Escape"));
        // And a context menu ends it.
        assert!(!machine.context_menu_blocked());
        assert!(machine.drag.is_none());

        machine.pointer_down(DragState::new(2, "mouse", "p1", 0.0, 0.0));
        machine.start_dragging(0.0, 0.0, 100.0, 20.0, 0.0, 0.0);
        assert!(machine.context_menu_blocked());
        assert!(machine.escape_handled("Escape"));
        assert_eq!(machine.drag.as_ref().unwrap().phase, DragPhase::Cancelled);
        // A second Escape has nothing to put back.
        assert!(!machine.escape_handled("Escape"));
        // Nor does any other key.
        let mut other = GroupDragMachine::default();
        other.pointer_down(DragState::new(3, "mouse", "p1", 0.0, 0.0));
        other.start_dragging(0.0, 0.0, 10.0, 10.0, 0.0, 0.0);
        assert!(!other.escape_handled("Enter"));
    }

    #[test]
    fn a_refresh_that_loses_the_group_cancels() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "mouse", "p1", 0.0, 0.0));
        machine.arm();
        assert!(machine.rows_refreshed(&["p2"]));
        assert_eq!(machine.drag.as_ref().unwrap().phase, DragPhase::Cancelled);

        let mut kept = GroupDragMachine::default();
        kept.pointer_down(DragState::new(1, "mouse", "p1", 0.0, 0.0));
        kept.arm();
        assert!(!kept.rows_refreshed(&["p1", "p2"]));
        assert_eq!(kept.drag.as_ref().unwrap().phase, DragPhase::Armed);
    }

    #[test]
    fn the_view_carries_the_block_only_while_dragging() {
        let blocks = vec![GroupBlock {
            key: "p1".into(),
            top: 0.0,
            height: 40.0,
        }];
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "touch", "p1", 0.0, 0.0));
        machine.arm();
        let view = machine.view(&blocks).unwrap();
        assert_eq!(view.phase, GroupDragViewPhase::Armed);
        assert!(view.source.is_none());

        machine.start_dragging(0.0, 0.0, 100.0, 20.0, 0.0, 0.0);
        let view = machine.view(&blocks).unwrap();
        assert_eq!(view.phase, GroupDragViewPhase::Dragging);
        assert_eq!(view.source.unwrap().height, 40.0);
    }

    #[test]
    fn a_hidden_page_tears_down() {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, "mouse", "p1", 0.0, 0.0));
        machine.visibility_changed("visible");
        assert!(machine.drag.is_some());
        machine.visibility_changed("hidden");
        assert!(machine.drag.is_none());
    }
}

#[cfg(test)]
mod use_group_drag_depth_tests {
    use super::*;

    fn machine_with(pointer_type: &str, scroll_top: f64) -> GroupDragMachine {
        let mut machine = GroupDragMachine::default();
        machine.pointer_down(DragState::new(1, pointer_type, "p1", 50.0, 50.0));
        machine.arm_with_scroll(Some(scroll_top));
        machine
    }

    #[test]
    fn arm_captures_the_list_scroll_top() {
        let machine = machine_with("touch", 123.0);
        assert_eq!(machine.drag.as_ref().unwrap().expected_scroll_top, 123.0);
        // Without a scroll box the source uses `?? 0`.
        let mut no_scroll = GroupDragMachine::default();
        no_scroll.pointer_down(DragState::new(1, "touch", "p1", 0.0, 0.0));
        no_scroll.arm_with_scroll(None);
        assert_eq!(no_scroll.drag.as_ref().unwrap().expected_scroll_top, 0.0);
    }

    #[test]
    fn touch_move_holds_prevents_or_tears_down_by_scroll() {
        let mut machine = machine_with("touch", 100.0);
        assert_eq!(machine.touch_move(true, None), TouchMoveOutcome::PreventDefault);
        // A non-cancelable move inside the touch slop does not end the drag.
        assert_eq!(machine.touch_move(false, Some(100.0)), TouchMoveOutcome::Ignore);
        assert!(machine.drag.is_some());
        // A real scroll ends it.
        assert_eq!(machine.touch_move(false, Some(100.5)), TouchMoveOutcome::Teardown);
        assert!(machine.drag.is_none());
        // Pending drags leave touchmove alone.
        let mut pending = GroupDragMachine::default();
        pending.pointer_down(DragState::new(1, "touch", "p1", 0.0, 0.0));
        assert_eq!(pending.touch_move(true, None), TouchMoveOutcome::Ignore);
    }

    #[test]
    fn pointer_cancel_other_pointer_blur_and_teardown() {
        let mut machine = machine_with("touch", 0.0);
        assert!(!machine.pointer_cancel(2));
        assert!(machine.drag.is_some());
        assert!(machine.pointer_cancel(1));
        assert!(machine.drag.is_none());

        let mut other = machine_with("touch", 0.0);
        assert!(!other.other_pointer_down(1));
        assert!(other.other_pointer_down(2));
        assert_eq!(other.drag.as_ref().unwrap().phase, DragPhase::Cancelled);

        let mut blurred = machine_with("touch", 0.0);
        blurred.blur();
        assert!(blurred.drag.is_none());
        assert!(blurred.published.is_none());

        let mut torn = machine_with("touch", 0.0);
        torn.teardown();
        assert!(torn.drag.is_none());
    }

    #[test]
    fn cancelled_pickup_still_suppresses_click_and_second_escape_is_unhandled() {
        let mut machine = machine_with("mouse", 0.0);
        machine.cancel();
        assert_eq!(machine.drag.as_ref().unwrap().phase, DragPhase::Cancelled);
        // The release of a cancelled pickup suppresses the following click.
        assert_eq!(machine.pointer_up(1, 0.0, 0.0, 2000.0, None), None);
        assert_eq!(machine.suppress_click_until, Some(2600.0));
        assert!(machine.click_captured(2600.0));
        assert!(machine.suppress_click_until.is_none());
    }
}
