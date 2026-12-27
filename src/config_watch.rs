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
                if ev.paths.iter().any(|p| p.ends_with("pi-cpui-settings.json")) {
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
