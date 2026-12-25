//! Translated from pi-web hooks/useSkipOffscreenRows.ts, function by function:
//! `scrollParent` (the first ancestor whose `overflowY` is `auto` or
//! `scroll`), `contentBlockSize` (`getBoundingClientRect().height` minus the
//! four `paddingTop`/`paddingBottom`/`borderTopWidth`/`borderBottomWidth`
//! values, never below 0), `rowOf` (walk up until `parentNode === rows`),
//! `skipOffscreenRows` — which bails out when there is no scroll container, no
//! `IntersectionObserver`/`ResizeObserver`, or no
//! `CSS.supports("content-visibility", "auto")` — and then its sets and
//! rules: `unskip` removes `content-visibility` and
//! `contain-intrinsic-block-size`; `skip` measures each target's content block
//! size, writes `contain-intrinsic-block-size: ${size}px` and
//! `content-visibility: auto` ("the size alone, without `auto`"); `near`'s
//! observer (`root: scroller`, `rootMargin: "100% 0px"`) deletes on a
//! non-intersecting entry, and on intersecting adds the row to `inside`,
//! settles it and unskips it; `far`'s observer (`rootMargin: "125% 0px"`)
//! collects the non-intersecting rows that are not already skipped and whose
//! parent is `rows`, settles them, and skips them after the loop; `adopt`/
//! `forget` observe/unobserve and clean the sets; the `MutationObserver` rules
//! (for a record on `rows` itself: only `childList` counts — removed nodes go
//! through `forget`, added ones through `adopt`; a row's own `style`
//! attribute is skipped's own writing and is ignored; any other record inside
//! a skipped row marks it for `remeasure`); the width settle (`RESIZE_SETTLE_MS
//! = 200` after a width change, re-measuring all skipped rows); the font and
//! chat-appearance subscriptions plus `document.fonts`'s `"loadingdone"`; and
//! the cleanup that clears the width timer, disconnects all five observers,
//! unsubscribes and unskips everything left.
//!
//! TODO(untranslated): `IntersectionObserver`, `ResizeObserver`,
//! `MutationObserver`, `CSS.supports`, `getComputedStyle`,
//! `document.fonts` and `style.*` — DOM observers and style; the two margins,
//! the settle delay, the set bookkeeping and every guard are below.
//! TODO(untranslated): `useCallback`'s ref plumbing — React; the callback ref's
//! cleanup contract is `skip_offscreen_rows_plan`.
//! Integration: `subscribeChatAppearance` (useChatAppearance.ts) and
//! `subscribeFontPreferences` (useFontPreferences.ts) are in this same line.

pub const MODULE: &str = "hooks/useSkipOffscreenRows.ts";

/// Inside this band past the scroll container's edges a row is laid out.
pub const NEAR_MARGIN: &str = "100% 0px";
/// Outside this wider band a row is skipped. The gap between the two is
/// deliberate: IntersectionObserver reads a laid-out row's box snapped to
/// whole pixels and a skipped one's unsnapped, so one edge for both would flip
/// a row sitting within that fraction of it every frame.
pub const FAR_MARGIN: &str = "125% 0px";
/// A width change re-measures the skipped rows once it has settled.
pub const RESIZE_SETTLE_MS: u64 = 200;
/// The feature `CSS.supports` is asked about.
pub const CONTENT_VISIBILITY_FEATURE: &str = "content-visibility";
pub const CONTENT_VISIBILITY_VALUE: &str = "auto";
/// The two inline properties skipping writes, and the attribute that reveals
/// them (`record.attributeName === "style"`).
pub const PROP_CONTENT_VISIBILITY: &str = "content-visibility";
pub const PROP_CONTAIN_INTRINSIC_BLOCK_SIZE: &str = "contain-intrinsic-block-size";
pub const STYLE_ATTRIBUTE: &str = "style";
/// The `overflowY` values that make an ancestor a scroll container.
pub const SCROLL_OVERFLOW_VALUES: [&str; 2] = ["auto", "scroll"];
/// The font event that re-measures everything.
pub const FONTS_LOADING_DONE_EVENT: &str = "loadingdone";

/// `scrollParent`: does this ancestor's `overflowY` make it the scroll
/// container?
pub fn is_scroll_container_overflow(overflow_y: &str) -> bool {
    SCROLL_OVERFLOW_VALUES.contains(&overflow_y)
}

/// `contentBlockSize`: the height with the four vertical paddings and borders
/// taken out, never below zero.
pub fn content_block_size(
    border_box_height: f64,
    padding_top: f64,
    padding_bottom: f64,
    border_top: f64,
    border_bottom: f64,
) -> f64 {
    let size = border_box_height - padding_top - padding_bottom - border_top - border_bottom;
    size.max(0.0)
}

/// The `!!` of `skipOffscreenRows`: every capability must be there.
pub fn can_skip_offscreen_rows(
    has_scroll_parent: bool,
    has_intersection_observer: bool,
    has_resize_observer: bool,
    supports_content_visibility: bool,
) -> bool {
    has_scroll_parent
        && has_intersection_observer
        && has_resize_observer
        && supports_content_visibility
}

/// `rowOf(rows, node)`: true when `node` is inside a direct child of `rows`
/// (the child itself included) — the walk starts at `node` and stops when the
/// parent is `rows`.
pub fn is_within_a_row(row_ids: &[u64], rows_id: u64, node: u64) -> bool {
    row_ids.contains(&node) && rows_id != node
}

/// The `style` attribute write skipping performs: `containIntrinsicBlockSize`
/// first, then `contentVisibility = "auto"`.
pub fn skip_style_writes(content_size: f64) -> [(&'static str, String); 2] {
    [
        (
            PROP_CONTAIN_INTRINSIC_BLOCK_SIZE,
            format!("{content_size}px"),
        ),
        (PROP_CONTENT_VISIBILITY, CONTENT_VISIBILITY_VALUE.to_string()),
    ]
}

/// The `MutationObserver` decision for one record: whether it forces the row
/// to be re-measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MutationKind {
    ChildList,
    CharacterData,
    Attributes,
    Other,
}

pub fn mutation_marks_row(
    target_is_rows: bool,
    kind: MutationKind,
    attribute_name: Option<&str>,
    target_parent_is_rows: bool,
    row_is_skipped: bool,
) -> bool {
    if target_is_rows {
        // Only `childList` on `rows` itself matters; the caller handles
        // removed/added nodes.
        return false;
    }
    // A row's own style is what skipping writes.
    if kind == MutationKind::Attributes
        && attribute_name == Some(STYLE_ATTRIBUTE)
        && target_parent_is_rows
    {
        return false;
    }
    row_is_skipped
}

/// The three things a `MutationRecord` can do to the rows list.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MutationSteps {
    pub forget: Vec<u64>,
    pub adopt: Vec<u64>,
    pub remeasure: Option<u64>,
}

/// The `MutationObserver` callback's per-record rules: a record on `rows`
/// itself only counts `childList` (removed → forget, added → adopt); a row's
/// own `style` attribute is skipped's own writing and ignored; any other
/// record inside a skipped row marks it for re-measure.
pub fn mutation_steps(
    target_is_rows: bool,
    kind: MutationKind,
    attribute_name: Option<&str>,
    target_parent_is_rows: bool,
    row_is_skipped: bool,
    row: Option<u64>,
    removed: &[u64],
    added: &[u64],
) -> MutationSteps {
    if target_is_rows {
        if kind != MutationKind::ChildList {
            return MutationSteps::default();
        }
        return MutationSteps {
            forget: removed.to_vec(),
            adopt: added.to_vec(),
            remeasure: None,
        };
    }
    if kind == MutationKind::Attributes
        && attribute_name == Some(STYLE_ATTRIBUTE)
        && target_parent_is_rows
    {
        return MutationSteps::default();
    }
    if row_is_skipped && row.is_some() {
        MutationSteps {
            remeasure: row,
            ..Default::default()
        }
    } else {
        MutationSteps::default()
    }
}

/// The bookkeeping sets behind `skipOffscreenRows`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct OffscreenRowsTracker {
    /// Rows inside the near band (no containment there).
    pub inside: Vec<u64>,
    /// Rows currently skipped.
    pub skipped: Vec<u64>,
    /// Rows that must be laid out again and re-skipped at their new size.
    pub stale: Vec<u64>,
    pub was_skipped: Vec<u64>,
    /// Whether the width settle timer is armed.
    pub width_timer_armed: bool,
    /// Whether the observers are disconnected and the effect cleaned up.
    pub disposed: bool,
}

/// The result of a near-band crossing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NearOutcome {
    /// The row left the near band: it stays skipped or becomes skippable.
    Left,
    /// The row is in the near band: unskipped if it was skipped.
    Entered { unskipped: bool },
}

impl OffscreenRowsTracker {
    /// `adopt(node)`: only a direct child of `rows` is observed.
    pub fn adopt(&mut self, is_row: bool) -> bool {
        is_row
    }

    /// `forget(node)`: a row that left `rows` loses its observations and its
    /// sets entry, and is unskipped if it was.
    pub fn forget(&mut self, row: u64) -> bool {
        let was_skipped = self.skipped.iter().any(|id| *id == row);
        self.inside.retain(|id| *id != row);
        self.skipped.retain(|id| *id != row);
        self.stale.retain(|id| *id != row);
        was_skipped
    }

    /// `near`'s observer callback for one row.
    pub fn near_intersection(&mut self, row: u64, intersecting: bool) -> NearOutcome {
        if !intersecting {
            self.inside.retain(|id| *id != row);
            return NearOutcome::Left;
        }
        if !self.inside.iter().any(|id| *id == row) {
            self.inside.push(row);
        }
        self.settle(row);
        let skipped = self.skipped.iter().any(|id| *id == row);
        if skipped {
            self.skipped.retain(|id| *id != row);
        }
        NearOutcome::Entered { unskipped: skipped }
    }

    /// `far`'s observer callback: a non-intersecting row that is not already
    /// skipped and still a child of `rows` is settled and then skipped.
    pub fn far_intersection(&mut self, row: u64, intersecting: bool, parent_is_rows: bool) -> bool {
        if intersecting {
            return false;
        }
        if self.skipped.iter().any(|id| *id == row) {
            return false;
        }
        if !parent_is_rows {
            return false;
        }
        self.settle(row);
        self.skipped.push(row);
        true
    }

    /// `remeasure(targets)`: only skipped rows, and each is unskipped, marked
    /// stale and observed by `settled`.
    pub fn remeasure(&mut self, targets: &[u64]) -> Vec<u64> {
        let mut measured = Vec::new();
        for row in targets {
            if !self.skipped.iter().any(|id| id == row) {
                continue;
            }
            self.skipped.retain(|id| id != row);
            if !self.stale.iter().any(|id| id == row) {
                self.stale.push(*row);
            }
            if !self.was_skipped.iter().any(|id| id == row) {
                self.was_skipped.push(*row);
            }
            measured.push(*row);
        }
        measured
    }

    /// `settle`: drop a stale mark (the `settled` observer also stops
    /// watching it).
    pub fn settle(&mut self, row: u64) -> bool {
        let was = self.stale.iter().any(|id| *id == row);
        if was {
            self.stale.retain(|id| *id != row);
        }
        was
    }

    /// The `settled` `ResizeObserver` callback: a stale row that is still a
    /// child of `rows` and not inside the near band is laid out and then
    /// re-skipped at its new size.
    pub fn settled_entry(&mut self, row: u64, parent_is_rows: bool) -> bool {
        if !self.stale.iter().any(|id| *id == row) {
            return false;
        }
        let was_skipped = self.was_skipped.iter().any(|id| *id == row);
        self.stale.retain(|id| *id != row);
        if !was_skipped || !parent_is_rows || self.inside.iter().any(|id| *id == row) {
            return false;
        }
        self.was_skipped.retain(|id| *id != row);
        self.skipped.push(row);
        true
    }

    /// The width observer: a changed width arms the settle timer.
    pub fn width_changed(&mut self, previous: f64, next: f64) -> bool {
        if previous == next {
            return false;
        }
        self.width_timer_armed = true;
        true
    }

    /// The settle timer firing: re-measure every skipped row.
    pub fn width_settled(&mut self) -> Vec<u64> {
        self.width_timer_armed = false;
        let targets: Vec<u64> = self.skipped.clone();
        self.remeasure(&targets)
    }

    /// The font/appearance change: the same re-measure of every skipped row.
    pub fn remeasure_all(&mut self) -> Vec<u64> {
        let targets: Vec<u64> = self.skipped.clone();
        self.remeasure(&targets)
    }

    /// `skip(targets)`: measure every target first, then write
    /// `contain-intrinsic-block-size` and `content-visibility: auto` and add
    /// them to `skipped`. Returns the style writes in target order.
    pub fn skip_targets(&mut self, targets: &[(u64, f64)]) -> Vec<(u64, [(&'static str, String); 2])> {
        let mut writes = Vec::new();
        for (row, size) in targets {
            if !self.skipped.iter().any(|id| id == row) {
                self.skipped.push(*row);
            }
            writes.push((*row, skip_style_writes(*size)));
        }
        writes
    }

    /// `forget(node)`'s guard: a node that is still a child of `rows` is left
    /// alone; a detached one is unobserved and dropped from every set.
    pub fn forget_if_detached(&mut self, row: u64, parent_is_rows: bool) -> bool {
        if parent_is_rows {
            return false;
        }
        self.forget(row)
    }

    /// The cleanup: unskips everything that is left.
    pub fn cleanup(&mut self) -> Vec<u64> {
        self.disposed = true;
        self.width_timer_armed = false;
        self.inside.clear();
        self.stale.clear();
        let left = std::mem::take(&mut self.skipped);
        left
    }
}

/// The callback ref's contract: a null element cleans up, a present one starts
/// skipping and returns the cleanup (when the browser can skip at all).
pub fn skip_offscreen_rows_plan(
    has_element: bool,
    has_scroll_parent: bool,
    has_intersection_observer: bool,
    has_resize_observer: bool,
    supports_content_visibility: bool,
) -> Option<bool> {
    if !has_element {
        return None;
    }
    Some(can_skip_offscreen_rows(
        has_scroll_parent,
        has_intersection_observer,
        has_resize_observer,
        supports_content_visibility,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn margins_and_constants_match_source() {
        assert_eq!(NEAR_MARGIN, "100% 0px");
        assert_eq!(FAR_MARGIN, "125% 0px");
        assert_eq!(RESIZE_SETTLE_MS, 200);
        assert_eq!(CONTENT_VISIBILITY_FEATURE, "content-visibility");
        assert_eq!(CONTENT_VISIBILITY_VALUE, "auto");
        assert_eq!(STYLE_ATTRIBUTE, "style");
        assert_eq!(SCROLL_OVERFLOW_VALUES, ["auto", "scroll"]);
        assert_eq!(FONTS_LOADING_DONE_EVENT, "loadingdone");
        assert!(is_scroll_container_overflow("auto"));
        assert!(is_scroll_container_overflow("scroll"));
        assert!(!is_scroll_container_overflow("hidden"));
        assert!(!is_scroll_container_overflow("visible"));
    }

    #[test]
    fn content_block_size_removes_padding_and_border() {
        assert_eq!(content_block_size(100.0, 10.0, 10.0, 1.0, 1.0), 78.0);
        assert_eq!(content_block_size(10.0, 10.0, 10.0, 1.0, 1.0), 0.0);
        assert_eq!(content_block_size(0.0, 0.0, 0.0, 0.0, 0.0), 0.0);
    }

    #[test]
    fn the_capability_gate_matches_source() {
        assert!(can_skip_offscreen_rows(true, true, true, true));
        assert!(!can_skip_offscreen_rows(false, true, true, true));
        assert!(!can_skip_offscreen_rows(true, false, true, true));
        assert!(!can_skip_offscreen_rows(true, true, false, true));
        assert!(!can_skip_offscreen_rows(true, true, true, false));
        assert_eq!(skip_offscreen_rows_plan(false, true, true, true, true), None);
        assert_eq!(skip_offscreen_rows_plan(true, true, true, true, false), Some(false));
        assert_eq!(skip_offscreen_rows_plan(true, true, true, true, true), Some(true));
    }

    #[test]
    fn skip_writes_the_size_before_the_auto() {
        assert_eq!(
            skip_style_writes(120.0),
            [
                ("contain-intrinsic-block-size", "120px".to_string()),
                ("content-visibility", "auto".to_string())
            ]
        );
    }
}

#[cfg(test)]
mod use_skip_offscreen_rows_extra_tests {
    use super::*;

    #[test]
    fn a_row_entering_the_near_band_is_unskipped() {
        let mut tracker = OffscreenRowsTracker::default();
        assert!(tracker.far_intersection(1, false, true));
        assert_eq!(tracker.skipped, vec![1]);
        // Entering: `settle` then unskip.
        assert_eq!(
            tracker.near_intersection(1, true),
            NearOutcome::Entered { unskipped: true }
        );
        assert!(!tracker.skipped.contains(&1));
        assert!(tracker.inside.contains(&1));
        // Leaving the near band does not re-skip by itself: `far` does that.
        assert_eq!(tracker.near_intersection(1, false), NearOutcome::Left);
        assert!(!tracker.inside.contains(&1));
        assert!(tracker.far_intersection(1, false, true));
        assert!(tracker.skipped.contains(&1));
    }

    #[test]
    fn an_already_skipped_row_is_not_skipped_twice() {
        let mut tracker = OffscreenRowsTracker::default();
        assert!(tracker.far_intersection(1, false, true));
        assert!(!tracker.far_intersection(1, false, true));
        assert_eq!(tracker.skipped, vec![1]);
        // A row no longer a child of `rows` is left alone.
        assert!(!tracker.far_intersection(2, false, false));
        // An intersecting far entry does nothing.
        assert!(!tracker.far_intersection(3, true, true));
    }

    #[test]
    fn remeasuring_unskips_and_marks_stale() {
        let mut tracker = OffscreenRowsTracker::default();
        tracker.far_intersection(1, false, true);
        tracker.far_intersection(2, false, true);
        // Only skipped rows are measured; row 3 was never skipped.
        assert_eq!(tracker.remeasure(&[1, 3]), vec![1]);
        assert_eq!(tracker.skipped, vec![2]);
        assert_eq!(tracker.stale, vec![1]);
    }

    #[test]
    fn a_settled_row_is_reskipped_at_its_new_size() {
        let mut tracker = OffscreenRowsTracker::default();
        tracker.far_intersection(1, false, true);
        tracker.remeasure(&[1]);
        // The layout settled, the row is still a child of `rows` and off screen.
        assert!(tracker.settled_entry(1, true));
        assert_eq!(tracker.skipped, vec![1]);
        assert!(tracker.stale.is_empty());

        // A row inside the near band is not re-skipped.
        tracker.skipped.clear();
        tracker.stale.push(2);
        assert!(!tracker.settled_entry(2, true));
        // And a row that is no longer a child of `rows` is dropped from the
        // stale set.
        tracker.stale.push(3);
        assert!(!tracker.settled_entry(3, false));
        assert!(!tracker.stale.contains(&3));
    }

    #[test]
    fn forgetting_a_row_clears_every_set() {
        let mut tracker = OffscreenRowsTracker::default();
        tracker.far_intersection(1, false, true);
        assert!(tracker.forget(1));
        assert!(tracker.skipped.is_empty());
        assert!(tracker.inside.is_empty());
        assert!(tracker.stale.is_empty());
        assert!(!tracker.forget(1));
    }

    #[test]
    fn a_width_change_settles_once_the_timer_fires() {
        let mut tracker = OffscreenRowsTracker::default();
        tracker.far_intersection(1, false, true);
        assert!(!tracker.width_changed(300.0, 300.0));
        assert!(!tracker.width_timer_armed);
        assert!(tracker.width_changed(300.0, 299.0));
        assert!(tracker.width_timer_armed);
        assert_eq!(tracker.width_settled(), vec![1]);
        assert!(!tracker.width_timer_armed);
    }

    #[test]
    fn mutation_rules_match_source() {
        // A record on `rows` itself is handled as childList by the caller.
        assert!(!mutation_marks_row(true, MutationKind::ChildList, None, false, true));
        // A skipped row's own style write is ignored.
        assert!(!mutation_marks_row(false, MutationKind::Attributes, Some("style"), true, true));
        // Any other change inside a skipped row marks it.
        assert!(mutation_marks_row(false, MutationKind::CharacterData, None, false, true));
        assert!(mutation_marks_row(false, MutationKind::ChildList, None, false, true));
        // A change in a row that is not skipped marks nothing.
        assert!(!mutation_marks_row(false, MutationKind::ChildList, None, false, false));
    }

    #[test]
    fn the_cleanup_unskips_what_is_left() {
        let mut tracker = OffscreenRowsTracker::default();
        tracker.far_intersection(1, false, true);
        tracker.far_intersection(2, false, true);
        assert_eq!(tracker.cleanup(), vec![1, 2]);
        assert!(tracker.disposed);
        assert!(tracker.skipped.is_empty());
        assert!(!tracker.width_timer_armed);
    }

    #[test]
    fn row_membership_checks_the_direct_child() {
        assert!(is_within_a_row(&[7, 8], 99, 7));
        assert!(!is_within_a_row(&[7, 8], 99, 5));
        assert!(!is_within_a_row(&[99], 99, 99));
    }
}

#[cfg(test)]
mod use_skip_offscreen_rows_depth_tests {
    use super::*;

    #[test]
    fn mutation_steps_match_rows_childlist_and_style_skip() {
        let steps = mutation_steps(
            true,
            MutationKind::ChildList,
            None,
            false,
            false,
            None,
            &[1, 2],
            &[3],
        );
        assert_eq!(steps.forget, vec![1, 2]);
        assert_eq!(steps.adopt, vec![3]);
        assert_eq!(steps.remeasure, None);
        // Non-childList records on rows itself are ignored.
        assert_eq!(
            mutation_steps(true, MutationKind::Attributes, Some("class"), false, false, None, &[1], &[]),
            MutationSteps::default()
        );
        // A row's own style attribute is skipping's write.
        assert_eq!(
            mutation_steps(false, MutationKind::Attributes, Some("style"), true, true, Some(7), &[], &[]),
            MutationSteps::default()
        );
        // A content change inside a skipped row marks it for remeasure.
        assert_eq!(
            mutation_steps(false, MutationKind::ChildList, None, false, true, Some(7), &[], &[]).remeasure,
            Some(7)
        );
        // A change in a non-skipped row marks nothing.
        assert_eq!(
            mutation_steps(false, MutationKind::CharacterData, None, false, false, Some(7), &[], &[]),
            MutationSteps::default()
        );
    }

    #[test]
    fn skip_targets_writes_size_before_visibility_and_dedupes() {
        let mut tracker = OffscreenRowsTracker::default();
        let writes = tracker.skip_targets(&[(1, 82.5), (2, 40.0)]);
        assert_eq!(writes.len(), 2);
        assert_eq!(
            writes[0].1,
            [
                ("contain-intrinsic-block-size", "82.5px".to_string()),
                ("content-visibility", "auto".to_string())
            ]
        );
        assert_eq!(tracker.skipped, vec![1, 2]);
        // Skipping an already skipped row does not duplicate it.
        tracker.skip_targets(&[(1, 82.5)]);
        assert_eq!(tracker.skipped, vec![1, 2]);
    }

    #[test]
    fn forget_leaves_a_still_attached_row_alone() {
        let mut tracker = OffscreenRowsTracker::default();
        tracker.skip_targets(&[(1, 10.0)]);
        assert!(!tracker.forget_if_detached(1, true));
        assert_eq!(tracker.skipped, vec![1]);
        assert!(tracker.forget_if_detached(1, false));
        assert!(tracker.skipped.is_empty());
    }

    #[test]
    fn settled_entry_drops_stale_for_inside_and_foreign_rows() {
        let mut tracker = OffscreenRowsTracker::default();
        tracker.far_intersection(1, false, true);
        tracker.remeasure(&[1]);
        // Inside the near band now: not re-skipped, stale cleared.
        tracker.inside.push(1);
        assert!(!tracker.settled_entry(1, true));
        assert!(tracker.stale.is_empty());
        assert!(!tracker.skipped.contains(&1));

        // A stale row no longer a child of rows is dropped from stale.
        tracker.far_intersection(2, false, true);
        tracker.remeasure(&[2]);
        assert!(!tracker.settled_entry(2, false));
        assert!(tracker.stale.is_empty());
    }

    #[test]
    fn remeasure_all_and_width_settle_only_touch_skipped_rows() {
        let mut tracker = OffscreenRowsTracker::default();
        tracker.skip_targets(&[(1, 10.0), (2, 20.0)]);
        assert_eq!(tracker.remeasure_all(), vec![1, 2]);
        assert!(tracker.skipped.is_empty());
        assert_eq!(tracker.stale, vec![1, 2]);
        // Width change on equal values does nothing.
        assert!(!tracker.width_changed(10.0, 10.0));
    }
}
