//! cpui-test harness smoke: drive the real Shell without a window.
use cpui_test::{Harness, Role};
use pi_cpui::app::Shell;

#[test]
fn shell_renders_and_finds_widgets() {
    let mut harness = Harness::new(Shell::default());
    let buttons = harness.all(Role::Label);
    assert!(!buttons.is_empty(), "expected labels in shell");
}
