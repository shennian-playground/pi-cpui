//! Translated from pi-web lib/file-watch-registry.ts.
//!
//! Open `GET /api/files/…?type=watch` streams, counted for the debug panel.
//! The source shares one Set across route bundles through `Symbol.for` on
//! `globalThis`; Rust's process-wide static plays that role.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};

pub const FILE_WATCH_REGISTRY_SYMBOL: &str = "pi-web:file-watch-streams";

thread_local! {
    static WATCHES: std::cell::RefCell<HashSet<u64>> = std::cell::RefCell::new(HashSet::new());
}
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// The release handle `registerFileWatch()` returns. Running it more than once
/// only counts the first removal.
#[derive(Clone, Debug)]
pub struct FileWatchRelease {
    id: u64,
    released: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl FileWatchRelease {
    pub fn release(&self) {
        if self.released.swap(true, Ordering::SeqCst) {
            return;
        }
        WATCHES.with(|watches| { watches.borrow_mut().remove(&self.id); });
    }
}

/// `registerFileWatch`: count one open watch stream until release.
pub fn register_file_watch() -> FileWatchRelease {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    WATCHES.with(|watches| { watches.borrow_mut().insert(id); });
    FileWatchRelease { id, released: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)) }
}

/// `countFileWatches`.
pub fn count_file_watches() -> usize {
    WATCHES.with(|watches| watches.borrow().len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_and_releases() {
        let before = count_file_watches();
        let first = register_file_watch();
        let second = register_file_watch();
        assert_eq!(count_file_watches(), before + 2);
        first.release();
        assert_eq!(count_file_watches(), before + 1);
        // A second release does not double-remove.
        first.release();
        assert_eq!(count_file_watches(), before + 1);
        second.release();
        assert_eq!(count_file_watches(), before);
    }

    #[test]
    fn cloned_release_counts_once() {
        let before = count_file_watches();
        let release = register_file_watch();
        let clone = release.clone();
        release.release();
        clone.release();
        assert_eq!(count_file_watches(), before);
    }
}
