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
