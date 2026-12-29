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
            *CACHE.lock().unwrap() = Some((Instant::now(), snap));
            INFLIGHT.store(false, Ordering::SeqCst);
        });
    }
    guard.as_ref().map(|(_, s)| s.clone()).unwrap_or_default()
}
