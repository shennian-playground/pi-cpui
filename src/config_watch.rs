//! Config file watch (Winc winc-watch pattern): notify watcher on the
//! agent dir; settings dialog reloads cfg when pi-cpui-settings.json
//! changes externally. Event-driven, no polling.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

static CHANGED: AtomicBool = AtomicBool::new(false);
static LAST_SAVED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Record our own save so the watcher ignores the self-triggered
/// event (reloading it would clobber state changed since the save
/// check ran, e.g. a switch flip in the same frame).
pub fn note_saved(content: &str) {
    if let Ok(mut last) = LAST_SAVED.lock() { *last = content.to_string(); }
}
static WATCHER: OnceLock<notify::RecommendedWatcher> = OnceLock::new();

pub fn start() {
    use notify::Watcher;
    let dir = crate::agent_dir();
    let _ = WATCHER.get_or_init(|| {
        let mut w = notify::recommended_watcher(|res: notify::Result<notify::Event>| {
            if let Ok(ev) = res {
                // Ignore access events: take_changed reads the file to compare
                // its content, and IN_ACCESS would otherwise re-arm CHANGED
                // forever, reloading (and clobbering) in-memory edits every
                // frame while the settings dialog is open.
                let write_like = matches!(
                    ev.kind,
                    notify::EventKind::Modify(_) | notify::EventKind::Create(_) | notify::EventKind::Remove(_)
                );
                if write_like && ev.paths.iter().any(|p| p.ends_with("pi-cpui-settings.json")) {
                    CHANGED.store(true, Ordering::Relaxed);
                }
            }
        }).expect("config watcher");
        let _ = w.watch(std::path::Path::new(&dir), notify::RecursiveMode::NonRecursive);
        w
    });
}

pub fn take_changed() -> bool {
    if !CHANGED.swap(false, Ordering::Relaxed) { return false; }
    let path = format!("{}/pi-cpui-settings.json", crate::agent_dir());
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(last) = LAST_SAVED.lock() {
            if *last == text { return false; }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn self_save_ignored_external_reloads() {
        let dir = std::env::temp_dir().join("pi-cpui-watch-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_var("PI_CPUI_AGENT_DIR", &dir);
        let path = dir.join("pi-cpui-settings.json");
        // Own save: watcher fires but content matches -> no reload.
        note_saved("{\"a\":1}");
        std::fs::write(&path, "{\"a\":1}").unwrap();
        CHANGED.store(true, Ordering::Relaxed);
        assert!(!take_changed());
        // External edit: content differs -> reload.
        std::fs::write(&path, "{\"a\":2}").unwrap();
        CHANGED.store(true, Ordering::Relaxed);
        assert!(take_changed());
        // No event -> no reload.
        assert!(!take_changed());
    }
}
