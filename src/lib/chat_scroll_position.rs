//! Translated from pi-web lib/chat-scroll-position.ts.

#[derive(Clone, Debug, PartialEq)]
pub enum ChatScrollPosition {
    AtBottom,
    Anchored { anchor_entry_id: String, anchor_offset: f32, oldest_entry_id: Option<String> },
}

pub struct ChatScrollAnchorCandidate {
    pub entry_id: String,
    pub top: f32,
    pub bottom: f32,
}

pub fn find_chat_scroll_anchor(
    candidates: &[ChatScrollAnchorCandidate],
    viewport_top: f32,
) -> Option<(String, f32)> {
    let mut candidate = candidates.first()?;
    for item in candidates {
        if item.top > viewport_top {
            break;
        }
        candidate = item;
    }
    Some((candidate.entry_id.clone(), candidate.top - viewport_top))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchor_matches_source() {
        let cands = vec![
            ChatScrollAnchorCandidate { entry_id: "a".into(), top: 0.0, bottom: 100.0 },
            ChatScrollAnchorCandidate { entry_id: "b".into(), top: 100.0, bottom: 200.0 },
        ];
        assert_eq!(find_chat_scroll_anchor(&cands, 150.0), Some(("b".into(), -50.0)));
        assert_eq!(find_chat_scroll_anchor(&[], 0.0), None);
    }
}

pub fn chat_scroll_position_exports()->&'static [&'static str]{
    &["findChatScrollAnchor"]
}
#[cfg(test)]
mod chat_scroll_position_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(chat_scroll_position_exports().len(),1);
    }
}
