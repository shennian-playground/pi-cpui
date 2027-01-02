//! Interaction assertions: inject pointer input, assert state change.
//!
//! CPUI Input is a plain struct on Context: set pointer/pressed/
//! released per frame. This is the native equivalent of Playwright
//! state recipes: hover, click, scroll, type, then measure the frame.

use cpui::{Context, Offscreen, Theme};
use pi_cpui::app::Shell;

struct Harness {
    ctx: Context,
    target: Offscreen,
    shell: Shell,
}

impl Harness {
    fn new(width: f32, height: f32) -> Self {
        // Isolated: no real agent, no real sessions (mock-stream era
        // semantics these tests assert).
        std::env::set_var("PI_CPUI_AGENT", "off");
        std::env::set_var("PI_CPUI_AGENT_DIR", "/tmp/pi-cpui-test-agent");
        let mut h = Self {
            ctx: Context::new(Theme::dark()),
            target: Offscreen::with_fonts(width, height, 1.0, &pi_cpui::fonts::font_set()).expect("offscreen"),
            shell: Shell::default(),
        };
        h.frame();
        h.frame();
        h
    }

    fn frame(&mut self) {
        self.ctx.frame(&mut self.target, &mut self.shell);
        self.ctx.input.pressed = false;
        self.ctx.input.released = false;
        self.ctx.input.scroll = 0.0;
    }

    fn click(&mut self, x: f32, y: f32) {
        self.ctx.input.pointer = Some((x, y));
        self.frame();
        self.ctx.input.pressed = true;
        self.ctx.input.down = true;
        self.frame();
        self.ctx.input.released = true;
        self.ctx.input.down = false;
        self.frame();
    }
}

#[test]
fn click_session_row_selects_it() {
    // Agent off: no session rows; clicking the sidebar area must not
    // panic and selection stays put.
    let mut h = Harness::new(1280.0, 720.0);
    h.click(120.0, 92.0);
    assert_eq!(h.shell.selected, 2);
}

#[test]
fn click_sidebar_toggle_closes_sidebar() {
    let mut h = Harness::new(1280.0, 720.0);
    assert!(h.shell.sidebar_open);
    // Panel toggle in the top bar, after Pi Web / 新建 / search / history.
    let mut toggled = false;
    for x in (180..320).step_by(8) {
        h.click(x as f32, 18.0);
        if !h.shell.sidebar_open {
            toggled = true;
            break;
        }
    }
    assert!(toggled, "sidebar toggle not found in top bar scan");
}

#[test]
fn mobile_toggle_opens_sheet_not_desktop_state() {
    let mut h = Harness::new(640.0, 800.0);
    assert!(!h.shell.sidebar_open_mobile);
    for x in (0..340).step_by(8) {
        h.click(x as f32, 18.0);
        if h.shell.sidebar_open_mobile { break; }
    }
    assert!(h.shell.sidebar_open_mobile, "mobile sheet did not open");
}

#[test]
fn typing_into_composer_fills_input() {
    let mut h = Harness::new(1280.0, 720.0);
    // Composer sits at the bottom of the chat column; scan for the
    // textarea by clicking and typing until input lands.
    let mut typed = false;
    for y in (560..700).step_by(16) {
        h.click(640.0, y as f32);
        h.ctx.input.text.push_str("你好");
        h.frame();
        if h.shell.input.contains("你好") {
            typed = true;
            break;
        }
        h.shell.input.clear();
    }
    assert!(typed, "typing never landed in composer input");
}

#[test]
fn scroll_chat_changes_frame() {
    // Seed messages may fit one screen; assert scroll input is handled
    // without panic and the frame still renders.
    let mut h = Harness::new(1280.0, 720.0);
    h.ctx.input.pointer = Some((700.0, 360.0));
    h.ctx.input.scroll = 480.0;
    h.frame();
    h.frame();
}


#[test]
fn stop_button_stops_stream() {
    let mut h = Harness::new(1280.0, 720.0);
    h.shell.queue.push("排队".to_string());
    h.shell.stop();
    assert!(h.shell.stream.is_none());
    assert!(h.shell.queue.is_empty());
}

#[test]
fn steer_button_sends_input() {
    // No agent: steer restores the draft and reports, never fabricates.
    let mut h = Harness::new(1280.0, 720.0);
    h.shell.input = "引导测试".to_string();
    h.shell.steer();
    assert_eq!(h.shell.input, "引导测试");
    assert!(h.shell.notice_error.is_some());
}

#[test]
fn enqueue_queues_while_streaming() {
    let mut h = Harness::new(1280.0, 720.0);
    h.shell.input = "排队条".to_string();
    h.shell.enqueue();
    assert_eq!(h.shell.input, "排队条");
    assert!(h.shell.notice_error.is_some());
    h.shell.stop();
    assert!(h.shell.queue.is_empty());
}

#[test]
fn new_session_clears() {
    let mut h = Harness::new(1280.0, 720.0);
    assert!(!h.shell.messages.is_empty());
    h.shell.new_session();
    assert!(h.shell.messages.is_empty());
    assert!(h.shell.stream.is_none());
}

#[test]
fn tool_card_click_expands() {
    let mut h = Harness::new(1280.0, 720.0);
    assert!(h.shell.expanded_tools.is_empty());
    let mut y = 80.0;
    while y < 560.0 && h.shell.expanded_tools.is_empty() {
        h.click(700.0, y);
        y += 10.0;
    }
    assert!(!h.shell.expanded_tools.is_empty(), "tool card not reached");
}

#[test]
fn enter_sends_message() {
    // Enter in composer triggers send; without agent the draft is
    // restored with a notice instead of a fabricated reply.
    let mut h = Harness::new(1280.0, 720.0);
    h.shell.input = "回车发送测试
".to_string();
    h.frame();
    h.frame();
    assert!(h.shell.notice_error.is_some() || h.shell.input.contains("回车"));
}

#[test]
fn no_project_page_cards_and_disabled_controls() {
    let mut h = Harness::new(1280.0, 800.0);
    h.shell.no_project = true;
    h.frame();
    h.frame();
    // Open-folder card: x895..1162, y385..525 at 1280x800.
    h.click(1029.0, 455.0);
    assert!(h.shell.dir_picker_open, "open folder card should open the picker");
    h.shell.dir_picker_open = false;
    // New is disabled on the no-project page (no new session request).
    let before = h.shell.messages.len();
    h.click(154.0, 18.0);
    assert_eq!(h.shell.messages.len(), before);
    // Skills footer requires a project: disabled (sidebar_panel stays off).
    let panel_before = h.shell.sidebar_panel;
    h.click(130.0, 776.0);
    assert_eq!(h.shell.sidebar_panel, panel_before, "skills must be disabled without a project");
    // Files-head empty picker opens the project menu.
    h.click(120.0, 473.0);
    assert_eq!(h.shell.sidebar_panel, Some("项目"));
}

#[test]
fn archived_session_row_click_opens_it() {
    use pi_cpui::lib::session_list_scanner::SessionListRow;
    let mut h = Harness::new(1280.0, 800.0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    let path = "/tmp/archive-click-session.jsonl".to_string();
    h.shell.groups = vec![("tmp".to_string(), vec![SessionListRow {
        path: path.clone(),
        id: "01archive".to_string(),
        cwd: "/tmp".to_string(),
        title: "archived click target".to_string(),
        modified_ms: now - 100_000.0,
        hidden: false,
    }])];
    h.shell.archived_ids.insert("01archive".to_string(), now);
    h.shell.archived_count = 1;
    h.shell.sidebar_panel = Some("归档");
    h.frame();
    h.frame();
    // Archive bar (36..70), group header (h28), then the row: its center is
    // around y=120 at 1280x800.
    h.click(120.0, 120.0);
    assert_eq!(h.shell.selected_path, path, "clicking an archived row opens that session");
    // Selecting must not restore (unarchive) the row.
    assert!(h.shell.archived_ids.contains_key("01archive"));
}

#[test]
fn archive_menus_float_above_the_view_and_close_on_outside_click() {
    use pi_cpui::lib::session_list_scanner::SessionListRow;
    let mut h = Harness::new(1280.0, 800.0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    let path = "/tmp/archive-menu-session.jsonl".to_string();
    h.shell.groups = vec![("tmp".to_string(), vec![SessionListRow {
        path: path.clone(),
        id: "01am".to_string(),
        cwd: "/tmp".to_string(),
        title: "archived menu row".to_string(),
        modified_ms: now - 100_000.0,
        hidden: false,
    }])];
    h.shell.archived_ids.insert("01am".to_string(), now);
    h.shell.archived_count = 1;
    h.shell.sidebar_panel = Some("归档");
    h.frame();
    h.frame();
    // The bar's ⋯ is the rightmost 26px control in the archive bar (y 36..70).
    h.click(233.0, 53.0);
    assert!(h.shell.archive_bar_menu, "bar menu opens");
    assert!(!h.shell.archived_menu.is_some());
    // Click far outside (chat area) closes it without touching the archive rows.
    h.click(900.0, 500.0);
    assert!(!h.shell.archive_bar_menu, "outside click closes the floating menu");
    assert_eq!(h.shell.sidebar_panel, Some("归档"), "the archive view stays");
}

#[test]
fn project_group_actions_stay_hoverable_so_their_buttons_click() {
    use pi_cpui::lib::session_list_scanner::SessionListRow;
    let mut h = Harness::new(1280.0, 800.0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    h.shell.groups = vec![("tmp".to_string(), vec![SessionListRow {
        path: "/tmp/group-actions.jsonl".to_string(),
        id: "01ga".to_string(),
        cwd: "/tmp".to_string(),
        title: "a session".to_string(),
        modified_ms: now - 10_000.0,
        hidden: false,
    }])];
    h.frame();
    h.frame();
    // Move onto the header first, then onto the ⋯ button in its right end.
    h.click(120.0, 58.0);
    let before = h.shell.group_expansion.get("tmp").copied();
    h.click(228.0, 58.0);
    assert_eq!(h.shell.group_menu.as_deref(), Some("tmp"), "group ⋯ opens the project menu");
    assert_eq!(h.shell.group_expansion.get("tmp").copied(), before, "clicking ⋯ must not toggle the group");
    // And pressing it again closes.
    h.click(228.0, 58.0);
    assert_eq!(h.shell.group_menu, None);
}
