//! Translated from pi-web lib/notice-queue.ts, function by function.
//!
//! The page's notice shelf: at most `MAX_NOTICES` show at once, the oldest leaves
//! first (marked `exiting` for its animation, then removed), and the rest wait their
//! turn. The reducer is pure, so the whole shelf is a state machine.

/// `NoticeType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeType {
    Info,
    Success,
    Warning,
    Error,
}

impl NoticeType {
    pub fn as_str(self) -> &'static str {
        match self {
            NoticeType::Info => "info",
            NoticeType::Success => "success",
            NoticeType::Warning => "warning",
            NoticeType::Error => "error",
        }
    }
}

/// `NoticeItem`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeItem {
    pub id: String,
    pub message: String,
    pub notice_type: NoticeType,
    /// Marked while it plays its exit animation.
    pub exiting: bool,
}

impl NoticeItem {
    pub fn new(id: impl Into<String>, message: impl Into<String>, notice_type: NoticeType) -> Self {
        Self {
            id: id.into(),
            message: message.into(),
            notice_type,
            exiting: false,
        }
    }
}

/// `NoticeState`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NoticeState {
    pub visible: Vec<NoticeItem>,
    pub pending: Vec<NoticeItem>,
}

/// `NoticeAction`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoticeAction {
    Add(NoticeItem),
    MarkOldestExiting,
    Remove(String),
}

/// `MAX_NOTICES`.
pub const MAX_NOTICES: usize = 5;

/// How long the oldest notice shows, counted while it is not hovered or focused.
pub const NOTICE_VISIBLE_MS: u64 = 5000;

/// How long its exit animation runs.
pub const NOTICE_EXIT_ANIMATION_MS: u64 = 180;

/// `createNoticeId()`: `crypto.randomUUID()` when the host has it, else
/// `` `${Date.now()}-${Math.random().toString(36).slice(2)}` ``.
///
/// `random` is `Math.random()`: its base-36 digits after "0." are the fallback's
/// suffix.
pub fn create_notice_id(random_uuid: Option<&str>, now_ms: i64, random: f64) -> String {
    if let Some(uuid) = random_uuid {
        return uuid.to_string();
    }
    format!("{}-{}", now_ms, random_base36_fraction(random))
}

/// `Math.random().toString(36).slice(2)`: the fractional part in base 36.
pub fn random_base36_fraction(random: f64) -> String {
    let mut value = random.fract().abs();
    if value == 0.0 {
        return "0".to_string();
    }
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = String::new();
    // `Number.prototype.toString(36)` stops when the remaining value is exhausted.
    while value > 0.0 && out.len() < 11 {
        value *= 36.0;
        let digit = value.floor();
        out.push(DIGITS[digit as usize % 36] as char);
        value -= digit;
    }
    if out.is_empty() {
        "0".to_string()
    } else {
        out
    }
}

/// `markOldestNoticeExiting()`: the first notice not already exiting is marked;
/// nothing when they all are.
pub fn mark_oldest_notice_exiting(notices: &[NoticeItem]) -> Vec<NoticeItem> {
    let Some(index) = notices.iter().position(|notice| !notice.exiting) else {
        return notices.to_vec();
    };
    let mut next = notices.to_vec();
    next[index].exiting = true;
    next
}

/// `fillPendingNotices()`: move waiting notices onto the shelf while there is
/// room; when some still wait, the oldest shown one starts leaving.
pub fn fill_pending_notices(visible: &[NoticeItem], pending: &[NoticeItem]) -> NoticeState {
    let mut next_visible: Vec<NoticeItem> = visible.to_vec();
    let mut next_pending: Vec<NoticeItem> = pending.to_vec();
    while !next_pending.is_empty() && next_visible.len() < MAX_NOTICES {
        let next = next_pending.remove(0);
        next_visible.push(next);
    }
    if !next_pending.is_empty() && !next_visible.iter().any(|notice| notice.exiting) {
        next_visible = mark_oldest_notice_exiting(&next_visible);
    }
    NoticeState {
        visible: next_visible,
        pending: next_pending,
    }
}

/// `noticeReducer()`.
pub fn notice_reducer(state: &NoticeState, action: &NoticeAction) -> NoticeState {
    match action {
        NoticeAction::Add(notice) => {
            let any_exiting = state.visible.iter().any(|notice| notice.exiting);
            if any_exiting || state.visible.len() >= MAX_NOTICES {
                let visible = if any_exiting {
                    state.visible.clone()
                } else {
                    mark_oldest_notice_exiting(&state.visible)
                };
                let mut pending = state.pending.clone();
                pending.push(notice.clone());
                return NoticeState { visible, pending };
            }
            let mut visible = state.visible.clone();
            visible.push(notice.clone());
            NoticeState {
                visible,
                pending: state.pending.clone(),
            }
        }
        NoticeAction::MarkOldestExiting => NoticeState {
            visible: mark_oldest_notice_exiting(&state.visible),
            pending: state.pending.clone(),
        },
        NoticeAction::Remove(id) => {
            let visible: Vec<NoticeItem> = state
                .visible
                .iter()
                .filter(|notice| &notice.id != id)
                .cloned()
                .collect();
            fill_pending_notices(&visible, &state.pending)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice(id: &str) -> NoticeItem {
        NoticeItem::new(id, format!("message {}", id), NoticeType::Info)
    }

    fn ids(notices: &[NoticeItem]) -> Vec<String> {
        notices.iter().map(|notice| notice.id.clone()).collect()
    }

    #[test]
    fn the_shelf_holds_five_and_queues_the_rest() {
        let mut state = NoticeState::default();
        for index in 0..6 {
            state = notice_reducer(&state, &NoticeAction::Add(notice(&index.to_string())));
        }
        assert_eq!(ids(&state.visible), ["0", "1", "2", "3", "4"]);
        assert_eq!(ids(&state.pending), ["5"]);
        // The oldest starts leaving so a slot can open.
        assert!(state.visible[0].exiting);
        assert!(!state.visible[1].exiting);
    }

    #[test]
    fn removing_the_exiting_notice_brings_the_next_one_in() {
        let mut state = NoticeState::default();
        for index in 0..6 {
            state = notice_reducer(&state, &NoticeAction::Add(notice(&index.to_string())));
        }
        state = notice_reducer(&state, &NoticeAction::Remove("0".to_string()));
        assert_eq!(ids(&state.visible), ["1", "2", "3", "4", "5"]);
        assert!(state.pending.is_empty());
        assert!(!state.visible.iter().any(|notice| notice.exiting));
    }

    #[test]
    fn a_second_add_while_one_leaves_only_queues() {
        let mut state = NoticeState::default();
        for index in 0..6 {
            state = notice_reducer(&state, &NoticeAction::Add(notice(&index.to_string())));
        }
        state = notice_reducer(&state, &NoticeAction::Add(notice("6")));
        assert_eq!(ids(&state.pending), ["5", "6"]);
        assert_eq!(state.visible.len(), MAX_NOTICES);
    }

    #[test]
    fn marking_the_oldest_is_idempotent_once_everything_exits() {
        let notices = vec![notice("a"), notice("b")];
        let marked = mark_oldest_notice_exiting(&notices);
        assert!(marked[0].exiting);
        assert!(!marked[1].exiting);
        let all = vec![
            NoticeItem { exiting: true, ..notice("a") },
            NoticeItem { exiting: true, ..notice("b") },
        ];
        assert_eq!(mark_oldest_notice_exiting(&all), all);
    }

    #[test]
    fn filling_marks_the_oldest_when_some_still_wait() {
        let visible = (0..MAX_NOTICES)
            .map(|index| notice(&index.to_string()))
            .collect::<Vec<_>>();
        let pending = vec![notice("p")];
        let state = fill_pending_notices(&visible, &pending);
        assert_eq!(state.pending.len(), 1);
        assert!(state.visible[0].exiting);
    }

    #[test]
    fn ids_are_a_uuid_when_available() {
        assert_eq!(
            create_notice_id(Some("uuid-1"), 1_700_000_000_000, 0.5),
            "uuid-1"
        );
        let fallback = create_notice_id(None, 1_700_000_000_000, 0.5);
        assert!(fallback.starts_with("1700000000000-"));
        assert!(fallback.len() > "1700000000000-".len());
        assert_eq!(random_base36_fraction(0.0), "0");
        assert_eq!(random_base36_fraction(0.5), "i");
    }

    #[test]
    fn the_timings_match_the_source() {
        assert_eq!(MAX_NOTICES, 5);
        assert_eq!(NOTICE_VISIBLE_MS, 5000);
        assert_eq!(NOTICE_EXIT_ANIMATION_MS, 180);
        assert_eq!(NoticeType::Error.as_str(), "error");
    }
}
