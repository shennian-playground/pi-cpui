//! The sidebar's `GET /api/agent/running` poll (pi-web
//! hooks/useSessionCatalog.ts, every 2.5 s while visible): the ids of the
//! sessions running or awaiting input on the server. Used by the project menu
//! for each project's running/awaiting badges (ProjectWorktreePicker →
//! ActivitySummary).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Clone, Default)]
pub struct RunningSnapshot {
    pub running: Vec<String>,
    pub awaiting: Vec<String>,
}

const POLL_MS: u128 = 2500;

static CACHE: Mutex<Option<(Instant, RunningSnapshot)>> = Mutex::new(None);
static INFLIGHT: AtomicBool = AtomicBool::new(false);
/// Round-trip samples (ms, failed), newest last, capped at DEBUG_SAMPLE_COUNT=30
/// (DebugPanel.tsx Sparkline samples.running).
static SAMPLES: Mutex<Vec<(f64, bool)>> = Mutex::new(Vec::new());
/// Unread marks (SessionSidebar: a session that was running and no longer
/// is, and is not selected, gets the completed dot; running again or
/// opening it clears). Persisted like localStorage pi-web:unread-session-ids.
static UNREAD: Mutex<Option<Vec<String>>> = Mutex::new(None);
static PREV_RUNNING: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn unread_path() -> String {
    format!("{}/pi-cpui-unread.txt", crate::agent_dir())
}
fn load_unread() -> Vec<String> {
    std::fs::read_to_string(unread_path())
        .map(|t| t.lines().filter(|l| !l.is_empty()).map(|l| l.to_string()).collect())
        .unwrap_or_default()
}
fn save_unread(ids: &[String]) {
    let _ = std::fs::write(unread_path(), ids.join("\n"));
}
pub fn unread_ids() -> Vec<String> {
    let mut g = UNREAD.lock().unwrap();
    if g.is_none() {
        *g = Some(load_unread());
    }
    g.clone().unwrap_or_default()
}
pub fn mark_unread(id: &str) {
    let mut g = UNREAD.lock().unwrap();
    if g.is_none() {
        *g = Some(load_unread());
    }
    if let Some(ids) = g.as_mut() {
        if !ids.iter().any(|x| x == id) {
            ids.push(id.to_string());
            save_unread(ids);
        }
    }
}
pub fn clear_unread(id: &str) {
    let mut g = UNREAD.lock().unwrap();
    if g.is_none() {
        *g = Some(load_unread());
    }
    if let Some(ids) = g.as_mut() {
        let before = ids.len();
        ids.retain(|x| x != id && !x.starts_with(&id.chars().take(8).collect::<String>()));
        if ids.len() != before {
            save_unread(ids);
        }
    }
}
fn note_snapshot(snap: &RunningSnapshot) {
    let mut prev = PREV_RUNNING.lock().unwrap();
    let finished: Vec<String> = prev.iter().filter(|id| !snap.running.contains(id)).cloned().collect();
    *prev = snap.running.clone();
    drop(prev);
    let mut g = UNREAD.lock().unwrap();
    if g.is_none() {
        *g = Some(load_unread());
    }
    if let Some(ids) = g.as_mut() {
        let before = ids.clone();
        ids.retain(|id| !snap.running.contains(id));
        for id in finished {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        if *ids != before {
            save_unread(ids);
        }
    }
}

pub fn samples() -> Vec<(f64, bool)> { SAMPLES.lock().unwrap().clone() }

pub fn snapshot() -> RunningSnapshot {
    let mut guard = CACHE.lock().unwrap();
    let stale = match guard.as_ref() {
        Some((at, _)) => at.elapsed().as_millis() >= POLL_MS,
        None => true,
    };
    if stale && !INFLIGHT.swap(true, Ordering::SeqCst) {
        std::thread::spawn(|| {
            let started = Instant::now();
            let base = std::env::var("PI_CPUI_WEB_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:30141".to_string());
            let url = format!("{}/api/agent/running", base.trim_end_matches('/'));
            let mut snap = RunningSnapshot::default();
            if let Ok(out) = std::process::Command::new("curl")
                .args(["-s", "--max-time", "2", &url])
                .output()
            {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&out.stdout) {
                    let ids = |key: &str| -> Vec<String> {
                        v[key]
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                    .collect()
                            })
                            .unwrap_or_default()
                    };
                    snap.running = ids("runningSessionIds");
                    snap.awaiting = ids("awaitingInputSessionIds");
                }
            }
            let failed = snap.running.is_empty() && snap.awaiting.is_empty();
            {
                let mut v = SAMPLES.lock().unwrap();
                v.push((started.elapsed().as_secs_f64() * 1000.0, failed));
                if v.len() > 30 { let excess = v.len() - 30; v.drain(..excess); }
            }
            note_snapshot(&snap);
            *CACHE.lock().unwrap() = Some((Instant::now(), snap));
            INFLIGHT.store(false, Ordering::SeqCst);
        });
    }
    guard.as_ref().map(|(_, s)| s.clone()).unwrap_or_default()
}
