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

#[test]
fn compaction_card_wraps_wide_content_and_keeps_it_inside_its_border() {
    std::env::set_var("PI_CPUI_AGENT", "off");
    use cpui::{Context, Offscreen, Theme};
    use pi_cpui::model::{Message, Role};
    let render = |summary: String| {
        let mut ctx = Context::new(Theme::dark());
        let mut target = Offscreen::with_fonts(1280.0, 800.0, 1.0, &pi_cpui::fonts::font_set()).unwrap();
        let mut shell = pi_cpui::app::Shell::default();
        let mut m = Message::assistant(&summary);
        m.role = Role::Compaction;
        m.tokens_before = 241_129;
        m.timestamp_ms = 1_798_097_048_000;
        shell.messages = vec![m];
        shell.expanded_tools.insert(0);
        for _ in 0..5 {
            ctx.frame(&mut target, &mut shell);
        }
        let snap = target.snapshot();
        (snap.width as usize, snap.height as usize, snap.pixels.to_vec())
    };
    let short = render("- `short`".to_string());
    let long = render(format!(
        "- `{}`\n\nThis is a long path /very/long/path/{}",
        "A".repeat(220),
        "B".repeat(220)
    ));
    let w = long.0;
    let bg = long.2[100 * w + 1275];
    // Nothing leaks to the right of the card into the chat's right margin.
    for y in 100..650 {
        for x in 1200..1275 {
            assert_eq!(long.2[y * w + x], bg, "content leaked at {x},{y}");
        }
    }
    // The long code run and path wrap into extra lines (not clipped away).
    let bottom = |snap: &(usize, usize, Vec<u32>)| {
        let mut bottom = 0;
        for y in 60..640 {
            for x in 300..1150 {
                if snap.2[y * snap.0 + x] != bg {
                    bottom = bottom.max(y);
                }
            }
        }
        bottom
    };
    assert!(
        bottom(&long) > bottom(&short) + 40,
        "long words must wrap inside the card: short bottom {}, long bottom {}",
        bottom(&short),
        bottom(&long)
    );
}
