//! Translated from pi-web lib/chat-scroll-position.ts.
//!
//! Pure geometry used to keep the reader's place when older rows land above.

#[derive(Clone, Debug, PartialEq)]
pub struct ChatScrollAnchorCandidate {
    pub entry_id: String,
    pub top: f64,
    pub bottom: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatScrollPosition {
    AtBottom,
    Scrolled {
        anchor_entry_id: String,
        anchor_offset: f64,
        oldest_entry_id: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatScrollAnchor {
    pub anchor_entry_id: String,
    pub anchor_offset: f64,
}

/// `findChatScrollAnchor`: pick the last candidate whose top is at or above the
/// viewport top, and report its offset from that top.
pub fn find_chat_scroll_anchor(
    candidates: &[ChatScrollAnchorCandidate],
    viewport_top: f64,
) -> Option<ChatScrollAnchor> {
    let mut candidate: Option<&ChatScrollAnchorCandidate> = None;
    for item in candidates {
        if item.top > viewport_top {
            break;
        }
        candidate = Some(item);
    }
    let candidate = candidate?;
    Some(ChatScrollAnchor {
        anchor_entry_id: candidate.entry_id.clone(),
        anchor_offset: candidate.top - viewport_top,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(id: &str, top: f64, bottom: f64) -> ChatScrollAnchorCandidate {
        ChatScrollAnchorCandidate { entry_id: id.into(), top, bottom }
    }

    #[test]
    fn picks_the_last_row_starting_above_the_viewport() {
        let candidates = vec![
            candidate("a", 0.0, 20.0),
            candidate("b", 20.0, 50.0),
            candidate("c", 50.0, 80.0),
        ];
        assert_eq!(
            find_chat_scroll_anchor(&candidates, 25.0),
            Some(ChatScrollAnchor { anchor_entry_id: "b".into(), anchor_offset: -5.0 })
        );
    }

    #[test]
    fn a_row_exactly_at_the_viewport_top_is_an_anchor() {
        let candidates = vec![candidate("a", 0.0, 10.0), candidate("b", 10.0, 30.0)];
        assert_eq!(
            find_chat_scroll_anchor(&candidates, 10.0),
            Some(ChatScrollAnchor { anchor_entry_id: "b".into(), anchor_offset: 0.0 })
        );
    }

    #[test]
    fn no_candidate_when_every_row_starts_below() {
        let candidates = vec![candidate("a", 5.0, 10.0)];
        assert_eq!(find_chat_scroll_anchor(&candidates, 0.0), None);
        assert_eq!(find_chat_scroll_anchor(&[], 0.0), None);
    }

    #[test]
    fn later_rows_after_the_break_are_ignored_even_if_above() {
        let candidates = vec![candidate("a", 0.0, 10.0), candidate("b", 90.0, 100.0), candidate("c", 1.0, 2.0)];
        assert_eq!(
            find_chat_scroll_anchor(&candidates, 50.0).unwrap().anchor_entry_id,
            "a"
        );
    }
}
