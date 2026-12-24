//! Translated from pi-web hooks/useDragDrop.ts, function by function:
//! `draggedKind` (the `dataTransfer.types` scan in order — `SESSION_DRAG_MIME`
//! → session, `FILE_ENTRY_DRAG_MIME` → entry, else any item with `kind ===
//! "file"` → files, else null), `droppedItems` (per item with `kind ===
//! "file"`: `item.webkitGetAsEntry?.()`; a directory becomes `{ kind:
//! "folder", name, entry }` and `continue`s; otherwise `item.getAsFile()`
//! becomes `{ kind: "file", file }` when non-null; if any item was collected
//! those are the answer, otherwise every `dataTransfer.files` entry is a file
//! item), and `useDragDrop`'s handlers: `handleDragEnter` (ignore an unknown
//! kind, `preventDefault`, `counterRef.current += 1`, `isDragOver = true`),
//! `handleDragOver` (same guard, `preventDefault`, `dropEffect = "copy"`),
//! `handleDragLeave` (`counter -= 1`, clamp at 0 and clear `isDragOver` when
//! `<= 0`) and `handleDrop` (`preventDefault`, counter 0, `isDragOver`
//! false, then `readSessionDrag` first, `readFileEntryMention` only when no
//! session was dragged, and the callback gets `[]` items when either was
//! found, plus the session/mention as given).
//!
//! TODO(untranslated): `React.DragEvent`, `DataTransfer`/`DataTransferItem`,
//! `webkitGetAsEntry`, `webkitGetAsFile`, `FileSystemDirectoryEntry`,
//! `dropEffect` — DOM drag-and-drop; the classification, the counter and the
//! drop decisions are below.
//! TODO(untranslated): `useState`/`useCallback`/`useRef` — React; the
//! counter/drag-over transitions are `DragDropState`.
//! Integration: `SESSION_DRAG_MIME` (lib/session-drag.ts),
//! `FILE_ENTRY_DRAG_MIME`, `readFileEntryMention`, `DroppedItem`
//! (lib/file-manage-client.ts), `readSessionDrag` and `SessionReferenceTarget`
//! (lib/session-reference-target.ts) are not in this line's list — the MIME
//! strings are passed in, not restated here.

pub const MODULE: &str = "hooks/useDragDrop.ts";

pub const DRAG_DROP_HOOK: &str = "useDragDrop";
/// `e.dataTransfer.dropEffect = "copy"` while a known drag is over.
pub const DRAG_DROP_EFFECT: &str = "copy";

/// What a drag carries: a dragged sidebar row, an explorer row, or files and
/// folders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraggedKind {
    Session,
    Entry,
    Files,
}

/// `draggedKind(e)`: `types` is `dataTransfer.types` in order, `has_file_item`
/// is `Array.from(e.dataTransfer.items).some((item) => item.kind === "file")`.
pub fn dragged_kind(
    has_session_mime: bool,
    has_entry_mime: bool,
    has_file_item: bool,
) -> Option<DraggedKind> {
    if has_session_mime {
        return Some(DraggedKind::Session);
    }
    if has_entry_mime {
        return Some(DraggedKind::Entry);
    }
    if has_file_item {
        return Some(DraggedKind::Files);
    }
    None
}

/// One item of a drop, before the file handle itself is involved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DroppedItem {
    Folder { name: String },
    File { name: String },
}

/// One `dataTransfer.items` entry as `droppedItems` reads it: only `kind ===
/// "file"` entries are looked at, and a directory is told by its entry first
/// because some browsers return no `File` for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropItem {
    pub kind: &'static str,
    /// `item.webkitGetAsEntry?.()?.isDirectory`.
    pub entry_is_directory: bool,
    /// `entry.name` when there is an entry.
    pub entry_name: Option<String>,
    /// `item.getAsFile()`'s name, when a file came back.
    pub file_name: Option<String>,
}

/// `droppedItems(dataTransfer)`: the items pass, then the `dataTransfer.files`
/// fallback only when the first pass produced nothing.
pub fn dropped_items(items: &[DropItem], files: &[&str]) -> Vec<DroppedItem> {
    let mut collected: Vec<DroppedItem> = Vec::new();
    for item in items {
        if item.kind != "file" {
            continue;
        }
        if item.entry_is_directory {
            collected.push(DroppedItem::Folder {
                name: item.entry_name.clone().unwrap_or_default(),
            });
            continue;
        }
        if let Some(name) = &item.file_name {
            collected.push(DroppedItem::File { name: name.clone() });
        }
    }
    if !collected.is_empty() {
        return collected;
    }
    files
        .iter()
        .map(|name| DroppedItem::File {
            name: (*name).to_string(),
        })
        .collect()
}

/// What a drop means: a session row quotes that session, an explorer row
/// mentions its file, anything else is files. A session drag never also reads
/// an entry mention (`mention = session ? null : readFileEntryMention(...)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropPayload {
    Session { session: String, mention: Option<String> },
    Mention { mention: String },
    Files(Vec<DroppedItem>),
}

/// `handleDrop`'s branch order: session first, then mention, then files.
pub fn drop_payload(
    session: Option<String>,
    mention: Option<String>,
    items: &[DropItem],
    files: &[&str],
) -> DropPayload {
    match session {
        Some(session) => DropPayload::Session {
            session,
            mention: None,
        },
        None => match mention {
            Some(mention) => DropPayload::Mention { mention },
            None => DropPayload::Files(dropped_items(items, files)),
        },
    }
}

/// The drag-over counter state. `drag_leave` clamps at zero so a leave
/// without a matching enter (a browser quirk) cannot drive the counter
/// negative and swallow the next enter.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DragDropState {
    pub is_drag_over: bool,
    pub counter: i64,
}

impl DragDropState {
    /// `handleDragEnter`: an unknown drag is ignored.
    pub fn drag_enter(&mut self, kind: Option<DraggedKind>) {
        if kind.is_none() {
            return;
        }
        self.counter += 1;
        self.is_drag_over = true;
    }

    /// `handleDragOver`: guarded like the enter, which is what keeps the
    /// counter balanced. Returns the `dropEffect` to set, if any.
    pub fn drag_over(&self, kind: Option<DraggedKind>) -> Option<&'static str> {
        kind.map(|_| DRAG_DROP_EFFECT)
    }

    pub fn drag_leave(&mut self) {
        self.counter -= 1;
        if self.counter <= 0 {
            self.counter = 0;
            self.is_drag_over = false;
        }
    }

    /// `handleDrop`: the counter is reset outright, not decremented.
    pub fn drop(&mut self) {
        self.counter = 0;
        self.is_drag_over = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_drop_matches_source() {
        assert_eq!(DRAG_DROP_HOOK, "useDragDrop");
        assert_eq!(DRAG_DROP_EFFECT, "copy");
    }
}

#[cfg(test)]
mod use_drag_drop_extra_tests {
    use super::*;

    fn file(name: &str) -> DropItem {
        DropItem {
            kind: "file",
            entry_is_directory: false,
            entry_name: Some(name.to_string()),
            file_name: Some(name.to_string()),
        }
    }

    #[test]
    fn counter_and_kind_priority_match_source() {
        assert_eq!(dragged_kind(true, true, true), Some(DraggedKind::Session));
        assert_eq!(dragged_kind(false, true, true), Some(DraggedKind::Entry));
        assert_eq!(dragged_kind(false, false, true), Some(DraggedKind::Files));
        assert_eq!(dragged_kind(false, false, false), None);
        let mut state = DragDropState::default();
        state.drag_enter(Some(DraggedKind::Files));
        state.drag_enter(Some(DraggedKind::Files));
        state.drag_leave();
        assert!(state.is_drag_over);
        assert_eq!(state.counter, 1);
        state.drag_leave();
        assert!(!state.is_drag_over);
        assert_eq!(state.counter, 0);
        // A stray leave cannot go negative.
        state.drag_leave();
        assert_eq!(state.counter, 0);
    }

    #[test]
    fn unknown_drags_do_not_arm() {
        let mut state = DragDropState::default();
        state.drag_enter(None);
        assert!(!state.is_drag_over);
        assert_eq!(state.counter, 0);
        assert_eq!(state.drag_over(None), None);
        assert_eq!(state.drag_over(Some(DraggedKind::Entry)), Some("copy"));
    }

    #[test]
    fn drop_resets_the_counter() {
        let mut state = DragDropState::default();
        state.drag_enter(Some(DraggedKind::Session));
        state.drag_enter(Some(DraggedKind::Session));
        state.drop();
        assert!(!state.is_drag_over);
        assert_eq!(state.counter, 0);
    }

    #[test]
    fn dropped_items_prefer_entries_and_fall_back_to_files() {
        let items = vec![
            DropItem {
                kind: "string",
                entry_is_directory: false,
                entry_name: None,
                file_name: None,
            },
            DropItem {
                kind: "file",
                entry_is_directory: true,
                entry_name: Some("dir".into()),
                file_name: None,
            },
            file("a.txt"),
        ];
        assert_eq!(
            dropped_items(&items, &["ignored.txt"]),
            vec![
                DroppedItem::Folder { name: "dir".into() },
                DroppedItem::File { name: "a.txt".into() }
            ]
        );
        // Nothing came from the items: fall back to `dataTransfer.files`.
        let empty: Vec<DropItem> = vec![];
        assert_eq!(
            dropped_items(&empty, &["a.txt", "b.txt"]),
            vec![
                DroppedItem::File { name: "a.txt".into() },
                DroppedItem::File { name: "b.txt".into() }
            ]
        );
    }

    #[test]
    fn drop_payload_order_matches_source() {
        assert_eq!(
            drop_payload(Some("s1".into()), Some("m".into()), &[], &[]),
            DropPayload::Session {
                session: "s1".into(),
                mention: None
            }
        );
        assert_eq!(
            drop_payload(None, Some("m".into()), &[], &[]),
            DropPayload::Mention { mention: "m".into() }
        );
        assert_eq!(
            drop_payload(None, None, &[file("a.txt")], &[]),
            DropPayload::Files(vec![DroppedItem::File { name: "a.txt".into() }])
        );
    }
}
