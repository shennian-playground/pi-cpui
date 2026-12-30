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
