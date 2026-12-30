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

#[test]
fn chat_scroll_frame_time() {
    let mut shell = Shell::default();
    let body = "# 标题\n\n一段中文 markdown 文本，带 **粗体** 和 `inline code`，用来测排版。\n\n- 列表一\n- 列表二\n\n```rust\nfn main() { println!(\"hi\"); }\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
    shell.messages = (0..60)
        .map(|i| pi_cpui::model::Message::assistant(&format!("{body}\n第 {i} 条")))
        .collect();
    let mut harness = Harness::with(Setup::new().size(1600, 1000), shell);
    harness.scroll_at((900.0, 500.0), 0.0, 120.0);
    let iters: usize = std::env::var("PI_CPUI_PERF_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
    let mut times = Vec::new();
    for i in 0..iters {
        let dy = if i % 2 == 0 { 240.0 } else { -240.0 };
        let t = Instant::now();
        harness.scroll_at((900.0, 500.0), 0.0, dy);
        times.push(t.elapsed());
    }
    times.sort();
    eprintln!("chat scroll frame median={:?} p90={:?} max={:?}", times[times.len()/2], times[times.len()*9/10], times[times.len()-1]);
}
#[test]
fn open_session_cost() {
    let Ok(path) = std::env::var("PI_CPUI_BENCH_SESSION") else { return };
    let t = Instant::now();
    let stats = pi_cpui::lib::pi_rpc_events::file_stats(&path);
    eprintln!("file_stats {:?} -> {:?}", t.elapsed(), stats);
    let t = Instant::now();
    let (rows, more) = pi_cpui::lib::pi_rpc_events::rows_from_session_file_tail(&path, 200);
    eprintln!("tail200 {:?} rows={} more={}", t.elapsed(), rows.len(), more);
}
