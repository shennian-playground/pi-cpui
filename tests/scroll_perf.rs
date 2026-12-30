//! Scroll frame timing via cpui-test injection.
use cpui_test::{Harness, Setup};
use pi_cpui::app::Shell;
use std::time::Instant;

#[test]
fn sidebar_scroll_frame_time() {
    let mut harness = Harness::with(Setup::new().size(1600, 1000), Shell::default());
    harness.scroll_at((150.0, 500.0), 0.0, 120.0);
    let mut times = Vec::new();
    for i in 0..30 {
        let dy = if i % 2 == 0 { 120.0 } else { -120.0 };
        let t = Instant::now();
        harness.scroll_at((150.0, 500.0), 0.0, dy);
        times.push(t.elapsed());
    }
    times.sort();
    eprintln!("scroll frame median={:?} p90={:?} max={:?}", times[15], times[27], times[29]);
}
