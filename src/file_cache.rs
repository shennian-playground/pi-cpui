//! Memoized file reads (Winc typeset memo pattern): immediate-mode UI
//! redraws every frame, so per-frame read_to_string of config files is
//! pure waste. Cache by path + mtime; stat is far cheaper than read+parse.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::SystemTime;

static CACHE: Mutex<Option<HashMap<String, (SystemTime, String)>>> = Mutex::new(None);

pub fn cached_read(path: &str) -> Option<String> {
    let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
    let mut guard = CACHE.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    if let Some((t, text)) = map.get(path) {
        if *t == mtime { return Some(text.clone()); }
    }
    let text = std::fs::read_to_string(path).ok()?;
    map.insert(path.to_string(), (mtime, text.clone()));
    Some(text)
}

pub fn invalidate(path: &str) {
    if let Some(map) = CACHE.lock().unwrap().as_mut() {
        map.remove(path);
    }
}
