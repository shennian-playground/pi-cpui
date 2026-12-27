//! Config file watch (Winc winc-watch pattern): notify watcher on the
//! agent dir; settings dialog reloads cfg when pi-cpui-settings.json
//! changes externally. Event-driven, no polling.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

static CHANGED: AtomicBool = AtomicBool::new(false);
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
    CHANGED.swap(false, Ordering::Relaxed)
}
