use cpui::{Context, Offscreen, Theme};
use pi_cpui::model::{seed_messages, Role, GROUPS};

#[test]
fn seed_data_shape() {
    let msgs = seed_messages();
    assert!(msgs.len() >= 6);
    assert!(msgs.iter().any(|m| m.role == Role::User));
    assert!(msgs.iter().any(|m| m.role == Role::Tool));
    let total: usize = GROUPS.iter().map(|g| g.sessions.len()).sum();
    assert!(total >= 8);
}

#[test]
fn markdown_samples_render() {
    for text in [
        "# 标题\n\n正文 **粗体** 和 `code`",
        "```rust\nfn main() {}\n```",
        "- 一\n- 二\n- 三",
        "普通段落没有标记",
        "",
    ] {
        let mut ctx = Context::new(Theme::dark());
        let mut target = Offscreen::with_fonts(640.0, 400.0, 1.0, &pi_cpui::fonts::font_set()).expect("offscreen");
        let mut shell = pi_cpui::app::Shell::default();
        shell.messages = vec![pi_cpui::model::Message::assistant(text)];
        for _ in 0..3 {
            ctx.frame(&mut target, &mut shell);
        }
        let snap = target.snapshot();
        let distinct: std::collections::HashSet<u32> = snap.pixels.iter().copied().collect();
        assert!(distinct.len() > 10, "blank for {text:?}");
    }
}
