//! cpui-test harness smoke: drive the real Shell without a window.
use cpui_test::{Harness, Role, Setup};
use pi_cpui::app::Shell;

#[test]
fn shell_renders_and_finds_widgets() {
    std::env::set_var("PI_CPUI_AGENT", "off");
    std::env::set_var("PI_CPUI_AGENT_DIR", "/tmp/pi-cpui-test-agent");
    let mut harness = Harness::new(Shell::default());
    let labels = harness.all(Role::Label);
    assert!(!labels.is_empty(), "expected labels in shell");
}

#[test]
fn shell_click_and_type() {
    std::env::set_var("PI_CPUI_AGENT", "off");
    std::env::set_var("PI_CPUI_AGENT_DIR", "/tmp/pi-cpui-test-agent");
    let mut harness = Harness::with(Setup::new().size(1600, 1000), Shell::default());
    for y in (820..990).step_by(14) {
        harness.click_at((900.0, y as f32));
        harness.type_text("hello");
        if harness.app.input.contains("hello") { break; }
        harness.app.input.clear();
    }
    assert!(harness.app.input.contains("hello"), "input={:?}", harness.app.input);
}

#[test]
fn cpui_test_geometry_matches_piweb() {
    // Official cpui-test harness at pi-web's 1600x1000 viewport.
    // pi-web headless reference: sidebar divider x=259/260, topbar
    // bottom y=35/36, sidebar (36,36,36), chat bg (26,26,26).
    std::env::set_var("PI_CPUI_AGENT", "off");
    std::env::set_var("PI_CPUI_AGENT_DIR", "/tmp/pi-cpui-test-agent");
    let mut harness = Harness::with(Setup::new().size(1600, 1000), Shell::default());
    harness.settle();
    let snap = harness.snapshot();
    assert_eq!((snap.width, snap.height), (1600, 1000));
    let px = |x: u32, y: u32| snap.pixels[(y * snap.width + x) as usize] & 0x00ff_ffff;
    assert_eq!(px(140, 500), 0x242424, "sidebar color");
    assert_eq!(px(900, 500), 0x1a1a1a, "chat bg color");
    let row_changes: Vec<u32> = (1..1600).filter(|&x| px(x, 500) != px(x - 1, 500)).collect();
    assert!(row_changes.contains(&259) || row_changes.contains(&260), "divider {row_changes:?}");
    let col_changes: Vec<u32> = (1..1000).filter(|&y| px(900, y) != px(900, y - 1)).collect();
    assert!(col_changes.contains(&35) || col_changes.contains(&36), "topbar {col_changes:?}");
}

#[test]
fn cpui_test_opens_lingsante_session() {
    // Real session created with cpa/lingsante-3.1-flash in
    // /tmp/cpui-test-session; skip when absent (other machines).
    let dir = format!("{}/.pi/agent/sessions/--tmp-cpui-test-session--", std::env::var("HOME").unwrap());
    let Ok(entries) = std::fs::read_dir(&dir) else { return };
    let Some(path) = entries.flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "jsonl")) else { return };
    std::env::set_var("PI_CPUI_AGENT", "off");
    let mut harness = Harness::with(Setup::new().size(1600, 1000), Shell::default());
    harness.app.select_session(path.to_str().unwrap());
    harness.settle();
    assert!(!harness.app.messages.is_empty(), "no messages loaded");
    let labels = harness.all(Role::Label);
    assert!(!labels.is_empty());
    let snap = harness.snapshot();
    let non_bg = snap.pixels.iter().filter(|p| (*p & 0x00ff_ffff) != 0x1a1a1a).count();
    assert!(non_bg > 100_000, "chat area looks blank: {non_bg}");
}

#[test]
fn shell_snapshot_baseline() {
    std::env::set_var("PI_CPUI_AGENT", "off");
    std::env::set_var("PI_CPUI_AGENT_DIR", "/tmp/pi-cpui-test-agent");
    let mut harness = Harness::with(Setup::new().size(1280, 800), Shell::default());
    harness.settle();
    harness.assert_snapshot("shell-1280x800");
}

#[test]
fn shell_snapshot_mobile() {
    std::env::set_var("PI_CPUI_AGENT", "off");
    std::env::set_var("PI_CPUI_AGENT_DIR", "/tmp/pi-cpui-test-agent");
    let mut harness = Harness::with(Setup::new().size(390, 844), Shell::default());
    harness.settle();
    harness.assert_snapshot("shell-mobile-390x844");
}

#[test]
fn settings_snapshot_baseline() {
    std::env::set_var("PI_CPUI_AGENT", "off");
    std::env::set_var("PI_CPUI_AGENT_DIR", "/tmp/pi-cpui-test-agent");
    let mut harness = Harness::with(Setup::new().size(1280, 800), Shell::default());
    harness.settle();
    harness.app.sidebar_panel = Some("设置");
    harness.settle();
    assert!(harness.all(Role::Label).len() > 10);
    harness.assert_snapshot("settings-1280x800");
}

#[test]
fn acceptance_sidebar_drag_and_small_screen() {
    std::env::set_var("PI_CPUI_AGENT", "off");
    std::env::set_var("PI_CPUI_AGENT_DIR", "/tmp/pi-cpui-test-agent");
    let mut harness = Harness::with(Setup::new().size(1600, 1000), Shell::default());
    harness.settle();
    // Drag sidebar divider (x~260) rightwards.
    harness.press_at((254.0, 500.0)); harness.move_to((340.0, 500.0)); harness.frame(); harness.release_at((340.0, 500.0));
    harness.settle();
    assert!(harness.app.sidebar_width.is_some_and(|w| w > 280.0), "width={:?}", harness.app.sidebar_width);
    // Small screen tier renders without panic.
    harness.resize(800, 600);
    harness.settle();
    let snap = harness.snapshot();
    assert_eq!((snap.width, snap.height), (800, 600));
    let _ = std::fs::remove_file("/tmp/pi-cpui-test-agent/pi-cpui-settings.json");
}

#[test]
fn acceptance_mobile_and_scroll() {
    std::env::set_var("PI_CPUI_AGENT", "off");
    std::env::set_var("PI_CPUI_AGENT_DIR", "/tmp/pi-cpui-test-agent");
    let mut harness = Harness::with(Setup::new().size(390, 844), Shell::default());
    harness.settle();
    // Tap top-left toggle area to open drawer.
    for x in (8..80).step_by(8) { harness.click_at((x as f32, 18.0)); harness.frame(); if harness.app.sidebar_open_mobile { break; } }
    assert!(harness.app.sidebar_open_mobile);
    harness.resize(1600, 1000);
    harness.settle();
    harness.scroll_at((900.0, 500.0), 0.0, 600.0);
    harness.settle();
    harness.scroll_at((900.0, 500.0), 0.0, -600.0);
    harness.settle();
}
