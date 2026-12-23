//! Translated from pi-web lib/notice-queue.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeType {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NoticeItem {
    pub id: String,
    pub message: String,
    pub notice_type: NoticeType,
    pub exiting: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoticeState {
    pub visible: Vec<NoticeItem>,
    pub pending: Vec<NoticeItem>,
}

pub enum NoticeAction {
    Add(NoticeItem),
    MarkOldestExiting,
    Remove(String),
}

pub const MAX_NOTICES: usize = 5;
pub const NOTICE_VISIBLE_MS: u64 = 5000;
pub const NOTICE_EXIT_ANIMATION_MS: u64 = 180;

fn mark_oldest_exiting(notices: &[NoticeItem]) -> Vec<NoticeItem> {
    let mut out = notices.to_vec();
    if let Some(first) = out.iter_mut().find(|notice| !notice.exiting) {
        first.exiting = true;
    }
    out
}

fn fill_pending(mut visible: Vec<NoticeItem>, mut pending: Vec<NoticeItem>) -> NoticeState {
    while !pending.is_empty() && visible.len() < MAX_NOTICES {
        visible.push(pending.remove(0));
    }
    if !pending.is_empty() && !visible.iter().any(|notice| notice.exiting) {
        visible = mark_oldest_exiting(&visible);
    }
    NoticeState { visible, pending }
}

pub fn notice_reducer(state: NoticeState, action: NoticeAction) -> NoticeState {
    match action {
        NoticeAction::Add(notice) => {
            if state.visible.iter().any(|item| item.exiting) || state.visible.len() >= MAX_NOTICES {
                let visible = if state.visible.iter().any(|item| item.exiting) {
                    state.visible
                } else {
                    mark_oldest_exiting(&state.visible)
                };
                let mut pending = state.pending;
                pending.push(notice);
                NoticeState { visible, pending }
            } else {
                let mut visible = state.visible;
                visible.push(notice);
                NoticeState { visible, pending: state.pending }
            }
        }
        NoticeAction::MarkOldestExiting => NoticeState {
            visible: mark_oldest_exiting(&state.visible),
            pending: state.pending,
        },
        NoticeAction::Remove(id) => {
            let visible: Vec<NoticeItem> =
                state.visible.into_iter().filter(|notice| notice.id != id).collect();
            fill_pending(visible, state.pending)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn notice(id: &str) -> NoticeItem {
        NoticeItem { id: id.into(), message: id.into(), notice_type: NoticeType::Info, exiting: false }
    }
    #[test]
    fn notice_matches_source() {
        let mut state = NoticeState::default();
        for id in ["1", "2", "3", "4", "5", "6"] {
            state = notice_reducer(state, NoticeAction::Add(notice(id)));
        }
        assert_eq!(state.visible.len(), 5);
        assert_eq!(state.pending.len(), 1);
        assert!(state.visible[0].exiting);
        state = notice_reducer(state, NoticeAction::Remove("1".into()));
        assert_eq!(state.visible.len(), 5);
        assert!(state.pending.is_empty());
    }
}
