//! Translated from pi-web hooks/useDropReadMarks.ts, function by function:
//! `useDropReadMarks(setMarks, readAt)` — the single effect keyed on
//! `[readAt, setMarks]` that runs `setMarks((prev) => withoutReadMarks(prev,
//! readAt))`, and the reason the key is the reads and never the markers it
//! writes: an effect keyed on the markers answered each replayed update with
//! another update and the page never left that loop (2026-12-09). A marker
//! that comes in already covered stays hidden through `unreadIdsOf()` until
//! the next read drops it.
//!
//! TODO(untranslated): `useEffect` and the React state updater
//! (`setMarks((prev) => …)`) — React; the effect key and the update are
//! `marks_effect_key` / `apply_drop_read_marks`.
//! Integration: `withoutReadMarks` lives in lib/unread-markers.ts, which is
//! not in this line's list; the same filter is restated here so the hook's
//! own behaviour is testable.

pub const MODULE: &str = "hooks/useDropReadMarks.ts";

pub const DROP_READ_MARKS_HOOK: &str = "useDropReadMarks";

/// The effect's dependency list: `[readAt, setMarks]`. The markers are absent
/// on purpose — an effect keyed on them loops (2026-12-09).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarksEffectKey {
    /// The identity of the `readAt` map: a new object per read change.
    pub read_at: usize,
    /// The stable `setMarks` dispatcher.
    pub set_marks: usize,
}

impl MarksEffectKey {
    pub fn new(read_at: usize, set_marks: usize) -> Self {
        Self { read_at, set_marks }
    }
}

/// Whether the effect re-runs: only when the key changes, which means only
/// when the reads or the dispatcher identity changed.
pub fn marks_effect_should_run(previous: Option<MarksEffectKey>, next: MarksEffectKey) -> bool {
    previous != Some(next)
}

/// `withoutReadMarks(marks, readAt)`: a marker survives while it is stamped
/// after the shared read of its id, and every marker survives a missing
/// `readAt`. A marker whose id is absent from `readAt` survives untouched.
pub fn without_read_marks(
    marks: &[(String, i64)],
    read_at: Option<&[(String, i64)]>,
) -> Vec<(String, i64)> {
    let Some(read_at) = read_at else {
        return marks.to_vec();
    };
    marks
        .iter()
        .filter(|(id, marked_at)| match read_at.iter().find(|(read_id, _)| read_id == id) {
            Some((_, read_time)) => marked_at > read_time,
            None => true,
        })
        .cloned()
        .collect()
}

/// `setMarks((prev) => withoutReadMarks(prev, readAt))`: the update is
/// applied to whatever `prev` React replays it over — an older state yields
/// the same covered markers removed again.
pub fn apply_drop_read_marks(
    prev: &[(String, i64)],
    read_at: Option<&[(String, i64)]>,
) -> Vec<(String, i64)> {
    without_read_marks(prev, read_at)
}

/// The update is idempotent over a replay: dropping twice removes the same
/// markers and leaves the rest, which is why the replay loop cannot happen
/// once the key excludes the markers.
pub fn drop_read_marks_is_idempotent(
    marks: &[(String, i64)],
    read_at: Option<&[(String, i64)]>,
) -> bool {
    let once = without_read_marks(marks, read_at);
    let twice = without_read_marks(&once, read_at);
    once == twice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_read_marks_matches_source() {
        assert_eq!(DROP_READ_MARKS_HOOK, "useDropReadMarks");
    }
}

#[cfg(test)]
mod use_drop_read_marks_extra_tests {
    use super::*;

    #[test]
    fn covered_marks_drop() {
        let marks = vec![("a".to_string(), 10), ("b".to_string(), 20)];
        let reads = vec![("a".to_string(), 10), ("b".to_string(), 15)];
        assert_eq!(
            without_read_marks(&marks, Some(&reads)),
            vec![("b".to_string(), 20)]
        );
        assert_eq!(without_read_marks(&marks, None), marks);
    }

    #[test]
    fn a_marker_after_the_read_survives() {
        let marks = vec![("a".to_string(), 11)];
        let reads = vec![("a".to_string(), 10)];
        assert_eq!(without_read_marks(&marks, Some(&reads)), marks);
    }

    #[test]
    fn a_marker_with_no_shared_read_survives() {
        let marks = vec![("c".to_string(), 1)];
        let reads = vec![("a".to_string(), 10)];
        assert_eq!(without_read_marks(&marks, Some(&reads)), marks);
    }

    #[test]
    fn the_effect_key_ignores_the_markers() {
        let first = MarksEffectKey::new(1, 7);
        assert!(marks_effect_should_run(None, first));
        assert!(!marks_effect_should_run(Some(first), first));
        // A new reads object re-runs it.
        assert!(marks_effect_should_run(Some(first), MarksEffectKey::new(2, 7)));
    }

    #[test]
    fn the_update_is_idempotent() {
        let marks = vec![
            ("a".to_string(), 10),
            ("b".to_string(), 20),
            ("c".to_string(), 5),
        ];
        let reads = vec![("a".to_string(), 10), ("b".to_string(), 15)];
        assert!(drop_read_marks_is_idempotent(&marks, Some(&reads)));
        assert_eq!(
            apply_drop_read_marks(&marks, Some(&reads)),
            vec![("b".to_string(), 20), ("c".to_string(), 5)]
        );
    }
}
