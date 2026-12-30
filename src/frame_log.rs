//! Frame log, modelled on Winc's frame_log: PI_CPUI_FRAME_LOG=1 enables
//! a stderr line every 5s with frame count, avg/max ui time, slow frames.

use std::sync::Mutex;
use std::time::{Duration, Instant};

const REPORT_EVERY: Duration = Duration::from_secs(5);
const SLOW: Duration = Duration::from_micros(16_700);

struct State {
    enabled: bool,
    since: Option<Instant>,
    times: Vec<Duration>,
    slow: usize,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

pub fn record(dur: Duration) {
    let mut guard = STATE.lock().unwrap();
    let st = guard.get_or_insert_with(|| State {
        enabled: std::env::var_os("PI_CPUI_FRAME_LOG").is_some(),
        since: None, times: Vec::new(), slow: 0,
    });
    if !st.enabled { return; }
    let now = Instant::now();
    let since = *st.since.get_or_insert(now);
    st.times.push(dur);
    if dur > SLOW { st.slow += 1; }
    if now.duration_since(since) >= REPORT_EVERY && !st.times.is_empty() {
        let n = st.times.len();
        let avg = st.times.iter().sum::<Duration>() / n as u32;
        let max = st.times.iter().max().copied().unwrap_or_default();
        eprintln!("frame_log: frames={n} avg_ui={avg:?} max_ui={max:?} slow={}", st.slow);
        st.since = Some(now);
        st.times.clear();
        st.slow = 0;
    }
}


pub fn record_ui(dur: Duration) {
    if std::env::var_os("PI_CPUI_FRAME_LOG").is_none() { return; }
    if dur > Duration::from_millis(16) {
        eprintln!("frame_log: ui_build={dur:?}");
    }
}


/// Startup segment timing, same gate as section().
pub fn startup(name: &str, dur: Duration) {
    if std::env::var_os("PI_CPUI_FRAME_LOG").is_none() { return; }
    eprintln!("frame_log: startup {name}={dur:?}");
}

pub fn section(name: &str, dur: Duration) {
    if std::env::var_os("PI_CPUI_FRAME_LOG").is_none() { return; }
    if dur > Duration::from_millis(1) {
        eprintln!("frame_log: section {name}={dur:?}");
    }
}
