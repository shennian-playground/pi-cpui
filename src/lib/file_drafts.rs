//! Translated from pi-web lib/file-drafts.ts.
//!
//! The file viewer's unsaved edits (ADR 0009), one per file path, for the life
//! of the page. Nothing is persisted: a reload asks first while a draft holds
//! changes, then drops it.
//!
//! TODO(untranslated): useFileDraft / the `beforeunload` listener — React's
//! `useSyncExternalStore` and `window` are host APIs. The draft store and its
//! notify-when-dirty-changes rule are translated.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::lib::file_viewer_state::FileViewerDisplayMode;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDraft {
    /// The textarea's text, written in place on every input.
    pub text: String,
    /// The text the editor started from.
    pub original: String,
    /// SHA-256 of the file bytes the editor started from: the save's `base`.
    pub base: String,
    /// The view to return to once editing ends.
    pub return_mode: FileViewerDisplayMode,
    /// Bumped when the draft is replaced, so an uncontrolled textarea remounts.
    pub revision: u64,
    /// The last save found the file changed on disk.
    pub conflict: bool,
}

pub fn is_file_draft_dirty(draft: Option<&FileDraft>) -> bool {
    draft.map(|draft| draft.text != draft.original).unwrap_or(false)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartFileDraft<'a> {
    pub text: &'a str,
    pub base: &'a str,
    pub return_mode: FileViewerDisplayMode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileDraftAfterSave {
    Gone,
    Done { file_path: String },
    Typed { file_path: String },
}

#[derive(Default)]
pub struct FileDraftStore {
    drafts: HashMap<String, FileDraft>,
    revision: u64,
    /// Incremented whenever listeners would be notified.
    notifications: u64,
}

impl FileDraftStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn notifications(&self) -> u64 {
        self.notifications
    }

    pub fn get_file_draft(&self, file_path: &str) -> Option<&FileDraft> {
        self.drafts.get(file_path)
    }

    pub fn has_unsaved_file_draft(&self, file_path: &str) -> bool {
        is_file_draft_dirty(self.drafts.get(file_path))
    }

    /// `startFileDraft`: start (or restart, from the file as it is now).
    pub fn start_file_draft(&mut self, file_path: &str, draft: StartFileDraft<'_>) {
        self.revision += 1;
        self.drafts.insert(
            file_path.to_string(),
            FileDraft {
                text: draft.text.to_string(),
                original: draft.text.to_string(),
                base: draft.base.to_string(),
                return_mode: draft.return_mode,
                revision: self.revision,
                conflict: false,
            },
        );
        self.notifications += 1;
    }

    pub fn end_file_draft(&mut self, file_path: &str) {
        if self.drafts.remove(file_path).is_some() {
            self.notifications += 1;
        }
    }

    /// `setFileDraftText`: notify only when the draft turns dirty or clean.
    pub fn set_file_draft_text(&mut self, file_path: &str, text: &str) {
        let Some(draft) = self.drafts.get_mut(file_path) else {
            return;
        };
        if draft.text == text {
            return;
        }
        let was_dirty = draft.text != draft.original;
        draft.text = text.to_string();
        let is_dirty = draft.text != draft.original;
        if was_dirty != is_dirty {
            // A fresh map entry, so a snapshot comparison sees the change.
            let cloned = draft.clone();
            self.drafts.insert(file_path.to_string(), cloned);
            self.notifications += 1;
        }
    }

    pub fn get_file_draft_revision(&self, file_path: &str, revision: u64) -> Option<&FileDraft> {
        self.drafts.get(file_path).filter(|draft| draft.revision == revision)
    }

    /// `findFileDraft`: revisions are unique, so a renamed draft is still found.
    pub fn find_file_draft(&self, revision: u64) -> Option<(String, &FileDraft)> {
        self.drafts
            .iter()
            .find(|(_, draft)| draft.revision == revision)
            .map(|(path, draft)| (path.clone(), draft))
    }

    /// `fileDraftAfterSave`: gone / done (nothing typed since) / typed on.
    pub fn file_draft_after_save(&self, revision: u64, text: &str) -> FileDraftAfterSave {
        match self.find_file_draft(revision) {
            None => FileDraftAfterSave::Gone,
            Some((file_path, draft)) => {
                if draft.text == text {
                    FileDraftAfterSave::Done { file_path }
                } else {
                    FileDraftAfterSave::Typed { file_path }
                }
            }
        }
    }

    /// `rebaseFileDraft`: a save wrote `original`, the file hashes to `base`.
    pub fn rebase_file_draft(&mut self, revision: u64, original: &str, base: &str) {
        let Some(file_path) = self
            .drafts
            .iter()
            .find(|(_, draft)| draft.revision == revision)
            .map(|(path, _)| path.clone())
        else {
            return;
        };
        if let Some(draft) = self.drafts.get_mut(&file_path) {
            draft.original = original.to_string();
            draft.base = base.to_string();
            draft.conflict = false;
        }
        self.notifications += 1;
    }

    /// `markFileDraftConflict`: mark once per conflict.
    pub fn mark_file_draft_conflict(&mut self, revision: u64) {
        let Some(file_path) = self
            .drafts
            .iter()
            .find(|(_, draft)| draft.revision == revision && !draft.conflict)
            .map(|(path, _)| path.clone())
        else {
            return;
        };
        if let Some(draft) = self.drafts.get_mut(&file_path) {
            draft.conflict = true;
        }
        self.notifications += 1;
    }

    /// `moveFileDrafts`: drafts follow a move/rename; `target` returns the new
    /// path or None when unaffected.
    pub fn move_file_drafts(&mut self, target: impl Fn(&str) -> Option<String>) {
        let mut changed = false;
        let entries: Vec<(String, FileDraft)> = self.drafts.iter().map(|(path, draft)| (path.clone(), draft.clone())).collect();
        for (file_path, draft) in entries {
            let Some(next) = target(&file_path) else {
                continue;
            };
            if next == file_path {
                continue;
            }
            self.drafts.remove(&file_path);
            self.drafts.insert(next, draft);
            changed = true;
        }
        if changed {
            self.notifications += 1;
        }
    }

    /// `dropFileDrafts`: deleted entries lose their drafts.
    pub fn drop_file_drafts(&mut self, matches: impl Fn(&str) -> bool) {
        let mut changed = false;
        let paths: Vec<String> = self.drafts.keys().cloned().collect();
        for file_path in paths {
            if matches(&file_path) {
                self.drafts.remove(&file_path);
                changed = true;
            }
        }
        if changed {
            self.notifications += 1;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.drafts.is_empty()
    }
}

fn global_store() -> &'static Mutex<FileDraftStore> {
    static STORE: OnceLock<Mutex<FileDraftStore>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(FileDraftStore::new()))
}

// Module-level wrappers mirroring the source's singletons.

pub fn get_file_draft(file_path: &str) -> Option<FileDraft> {
    global_store().lock().unwrap().get_file_draft(file_path).cloned()
}

pub fn has_unsaved_file_draft(file_path: &str) -> bool {
    global_store().lock().unwrap().has_unsaved_file_draft(file_path)
}

pub fn start_file_draft(file_path: &str, draft: StartFileDraft<'_>) {
    global_store().lock().unwrap().start_file_draft(file_path, draft);
}

pub fn end_file_draft(file_path: &str) {
    global_store().lock().unwrap().end_file_draft(file_path);
}

pub fn set_file_draft_text(file_path: &str, text: &str) {
    global_store().lock().unwrap().set_file_draft_text(file_path, text);
}

pub fn get_file_draft_revision(file_path: &str, revision: u64) -> Option<FileDraft> {
    global_store().lock().unwrap().get_file_draft_revision(file_path, revision).cloned()
}

pub fn find_file_draft(revision: u64) -> Option<(String, FileDraft)> {
    global_store()
        .lock()
        .unwrap()
        .find_file_draft(revision)
        .map(|(path, draft)| (path, draft.clone()))
}

pub fn file_draft_after_save(revision: u64, text: &str) -> FileDraftAfterSave {
    global_store().lock().unwrap().file_draft_after_save(revision, text)
}

pub fn rebase_file_draft(revision: u64, original: &str, base: &str) {
    global_store().lock().unwrap().rebase_file_draft(revision, original, base);
}

pub fn mark_file_draft_conflict(revision: u64) {
    global_store().lock().unwrap().mark_file_draft_conflict(revision);
}

pub fn move_file_drafts(target: impl Fn(&str) -> Option<String>) {
    global_store().lock().unwrap().move_file_drafts(target);
}

pub fn drop_file_drafts(matches: impl Fn(&str) -> bool) {
    global_store().lock().unwrap().drop_file_drafts(matches);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(store: &mut FileDraftStore, path: &str, text: &str) -> u64 {
        store.start_file_draft(path, StartFileDraft { text, base: "sha", return_mode: FileViewerDisplayMode::Source });
        store.get_file_draft(path).unwrap().revision
    }

    #[test]
    fn dirty_means_text_differs_from_original() {
        assert!(!is_file_draft_dirty(None));
        let mut store = FileDraftStore::new();
        let revision = start(&mut store, "/a", "hello");
        assert!(!store.has_unsaved_file_draft("/a"));
        store.set_file_draft_text("/a", "hello!");
        assert!(store.has_unsaved_file_draft("/a"));
        store.set_file_draft_text("/a", "hello");
        assert!(!store.has_unsaved_file_draft("/a"));
        assert_eq!(store.get_file_draft("/a").unwrap().revision, revision);
    }

    #[test]
    fn notifications_only_when_dirty_state_flips_or_lifecycle_changes() {
        let mut store = FileDraftStore::new();
        let baseline = store.notifications();
        let _ = start(&mut store, "/a", "x");
        assert_eq!(store.notifications(), baseline + 1);
        store.set_file_draft_text("/a", "xy");
        assert_eq!(store.notifications(), baseline + 2);
        store.set_file_draft_text("/a", "xyz");
        assert_eq!(store.notifications(), baseline + 2);
        store.set_file_draft_text("/a", "x");
        assert_eq!(store.notifications(), baseline + 3);
        store.end_file_draft("/a");
        assert_eq!(store.notifications(), baseline + 4);
        store.end_file_draft("/a");
        assert_eq!(store.notifications(), baseline + 4);
    }

    #[test]
    fn revisions_are_unique_and_start_drafts_restart_them() {
        let mut store = FileDraftStore::new();
        let first = start(&mut store, "/a", "one");
        let second = start(&mut store, "/b", "two");
        assert_ne!(first, second);
        let restarted = start(&mut store, "/a", "again");
        assert_ne!(restarted, first);
        assert!(store.get_file_draft_revision("/a", first).is_none());
        assert!(store.get_file_draft_revision("/a", restarted).is_some());
    }

    #[test]
    fn find_tracks_a_renamed_draft() {
        let mut store = FileDraftStore::new();
        let revision = start(&mut store, "/a", "text");
        store.move_file_drafts(|path| if path == "/a" { Some("/b".into()) } else { None });
        let (path, draft) = store.find_file_draft(revision).unwrap();
        assert_eq!(path, "/b");
        assert_eq!(draft.text, "text");
    }

    #[test]
    fn after_save_distinguishes_done_and_typed() {
        let mut store = FileDraftStore::new();
        let revision = start(&mut store, "/a", "sent");
        assert_eq!(
            store.file_draft_after_save(revision, "sent"),
            FileDraftAfterSave::Done { file_path: "/a".into() }
        );
        store.set_file_draft_text("/a", "typed");
        assert_eq!(
            store.file_draft_after_save(revision, "sent"),
            FileDraftAfterSave::Typed { file_path: "/a".into() }
        );
        store.end_file_draft("/a");
        assert_eq!(store.file_draft_after_save(revision, "sent"), FileDraftAfterSave::Gone);
    }

    #[test]
    fn rebase_moves_the_original_and_clears_conflict() {
        let mut store = FileDraftStore::new();
        let revision = start(&mut store, "/a", "old");
        store.mark_file_draft_conflict(revision);
        assert!(store.get_file_draft("/a").unwrap().conflict);
        store.set_file_draft_text("/a", "typed");
        store.rebase_file_draft(revision, "old", "new-sha");
        let draft = store.get_file_draft("/a").unwrap();
        assert_eq!(draft.original, "old");
        assert_eq!(draft.base, "new-sha");
        assert!(!draft.conflict);
        assert_eq!(draft.text, "typed");
        // A later save typed over the same text: dirty again relative to the new original.
        assert!(store.has_unsaved_file_draft("/a"));
    }

    #[test]
    fn conflict_is_marked_once() {
        let mut store = FileDraftStore::new();
        let revision = start(&mut store, "/a", "x");
        let before = store.notifications();
        store.mark_file_draft_conflict(revision);
        assert_eq!(store.notifications(), before + 1);
        store.mark_file_draft_conflict(revision);
        assert_eq!(store.notifications(), before + 1);
    }

    #[test]
    fn move_ignores_null_and_unchanged_targets() {
        let mut store = FileDraftStore::new();
        let _ = start(&mut store, "/a", "x");
        let _ = start(&mut store, "/b", "y");
        store.move_file_drafts(|path| match path {
            "/a" => Some("/a".into()),
            "/b" => Some("/c".into()),
            _ => None,
        });
        assert!(store.get_file_draft("/a").is_some());
        assert!(store.get_file_draft("/b").is_none());
        assert!(store.get_file_draft("/c").is_some());
    }

    #[test]
    fn drop_removes_matching_drafts() {
        let mut store = FileDraftStore::new();
        let _ = start(&mut store, "/dir/a", "x");
        let _ = start(&mut store, "/dir/b", "y");
        let _ = start(&mut store, "/other", "z");
        store.drop_file_drafts(|path| path.starts_with("/dir/"));
        assert!(store.get_file_draft("/dir/a").is_none());
        assert!(store.get_file_draft("/dir/b").is_none());
        assert!(store.get_file_draft("/other").is_some());
    }
}
