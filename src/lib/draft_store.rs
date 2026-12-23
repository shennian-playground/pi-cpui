//! Translated from pi-web lib/draft-store.ts (pure parts).
use crate::lib::composer_images::DraftImage;
use crate::lib::image_attachments::{is_base64_image_within_limits, MAX_ATTACHED_IMAGES};
use std::collections::HashMap;

pub const MAX_STORED_DRAFTS: usize = 50;
pub const MAX_STORED_DRAFT_LENGTH: usize = 20_000;
const STORE_INTERVAL_MS: u64 = 300;
pub const STORE_INTERVAL: u64 = STORE_INTERVAL_MS;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatDraft {
    pub value: String,
    pub images: Vec<DraftImage>,
}

pub fn parked_new_session_draft_key(cwd: &str) -> String {
    format!("parked-new:{cwd}")
}

pub fn is_empty_draft(draft: &ChatDraft) -> bool {
    draft.value.is_empty() && draft.images.is_empty()
}

#[derive(Default)]
pub struct DraftStore {
    drafts: HashMap<String, ChatDraft>,
}

impl DraftStore {
    pub fn get(&self, key: &str) -> Option<ChatDraft> {
        self.drafts.get(key).cloned()
    }

    pub fn set(&mut self, key: &str, draft: ChatDraft) {
        if is_empty_draft(&draft) {
            self.clear(key);
            return;
        }
        self.drafts.insert(key.to_string(), draft);
    }

    pub fn clear(&mut self, key: &str) {
        self.drafts.remove(key);
    }
}

pub fn merge_restored_submission_text(submitted: &str, current: &str) -> String {
    if submitted.trim().is_empty() {
        return current.to_string();
    }
    if current.trim().is_empty() {
        return submitted.to_string();
    }
    format!("{submitted}\n\n{current}")
}

pub fn merge_restored_submission_draft(
    submitted_text: &str,
    submitted_images: &[DraftImage],
    current_text: &str,
    current_images: &[DraftImage],
) -> ChatDraft {
    let images = submitted_images
        .iter()
        .chain(current_images.iter())
        .filter(|image| is_base64_image_within_limits(&image.data, &image.mime_type))
        .take(MAX_ATTACHED_IMAGES)
        .cloned()
        .collect();
    ChatDraft { value: merge_restored_submission_text(submitted_text, current_text), images }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draft_matches_source() {
        assert_eq!(parked_new_session_draft_key("/tmp"), "parked-new:/tmp");
        assert_eq!(merge_restored_submission_text("a", "b"), "a\n\nb");
        assert_eq!(merge_restored_submission_text("", "b"), "b");
        let mut store = DraftStore::default();
        store.set("k", ChatDraft { value: "hi".into(), images: vec![] });
        assert_eq!(store.get("k").unwrap().value, "hi");
    }
}
