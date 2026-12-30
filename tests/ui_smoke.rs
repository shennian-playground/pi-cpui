//! cpui-test harness smoke: drive the real Shell without a window.
use cpui_test::{Harness, Role, Setup};
use pi_cpui::app::Shell;

#[test]
fn shell_renders_and_finds_widgets() {
    let mut harness = Harness::new(Shell::default());
    let labels = harness.all(Role::Label);
    assert!(!labels.is_empty(), "expected labels in shell");
}

#[test]
fn shell_click_and_type() {
    let mut harness = Harness::with(Setup::new().size(1600, 1000), Shell::default());
    for r in [Role::TextInput, Role::MultilineTextInput, Role::SearchInput] { eprintln!("{:?} {}", r, harness.all(r).len()); } harness.click_at((900.0, 920.0));
    harness.type_text("hello");
    assert!(harness.app.input.contains("hello"), "input={:?}", harness.app.input);
}
