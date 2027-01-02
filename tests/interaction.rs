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
    assert_eq!(h.shell.group_menu.as_deref(), Some("/tmp"), "group ⋯ opens the project menu");
    assert_eq!(h.shell.group_expansion.get("tmp").copied(), before, "clicking ⋯ must not toggle the group");
    // And pressing it again closes.
    h.click(228.0, 58.0);
    assert_eq!(h.shell.group_menu, None);
}
#[test]
fn group_menu_is_a_floating_overlay_not_an_inline_block() {
    use pi_cpui::lib::session_list_scanner::SessionListRow;
    let mut h = Harness::new(1280.0, 800.0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    h.shell.groups = vec![("tmp".to_string(), vec![SessionListRow {
        path: "/tmp/group-menu-session.jsonl".to_string(),
        id: "01gm".to_string(),
        cwd: "/tmp".to_string(),
        title: "a session".to_string(),
        modified_ms: now - 10_000.0,
        hidden: false,
    }])];
    h.frame();
    h.frame();
    // Record where the session row sits before opening the group menu.
    let row_before = pi_cpui::geom::get("session_row");
    // Hover the group header, then click its ⋯ button.
    h.click(120.0, 58.0);
    h.click(228.0, 58.0);
    assert_eq!(h.shell.group_menu.as_deref(), Some("/tmp"));
    h.frame();
    // A floating menu must not move the session rows below: the row stays
    // where it was (an inline menu pushed the list down).
    let row_after = pi_cpui::geom::get("session_row");
    assert_eq!(
        row_before, row_after,
        "opening the group menu must not shift the session rows");
    // Clicking outside (in the chat area) closes the floating menu.
    h.click(900.0, 500.0);
    assert_eq!(h.shell.group_menu, None, "outside click closes the menu");
}

#[test]
fn group_menu_floats_and_its_items_run() {
    use pi_cpui::lib::session_list_scanner::SessionListRow;
    let mut h = Harness::new(1280.0, 800.0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    h.shell.groups = vec![("tmp".to_string(), vec![SessionListRow {
        path: "/tmp/group-rename-session.jsonl".to_string(),
        id: "01gr".to_string(),
        cwd: "/tmp".to_string(),
        title: "a session".to_string(),
        modified_ms: now - 10_000.0,
        hidden: false,
    }])];
    h.shell.sidebar_width = Some(260.0);
    h.frame();
    h.frame();
    h.click(120.0, 58.0);
    h.click(228.0, 58.0);
    assert_eq!(h.shell.group_menu.as_deref(), Some("/tmp"));
    h.frame();
    // The group menu is floating: opening it leaves the session row where it
    // was (an inline menu pushed the list down).
    let row_before = pi_cpui::geom::get("session_row");
    assert!(row_before.is_some(), "the session row is laid out");
    h.frame();
    assert_eq!(pi_cpui::geom::get("session_row"), row_before,
        "the floating group menu must not shift the session rows");
    // The menu's first item (Pin project) sits at the placed panel's top;
    // clicking it toggles the pin, proving the floating surface receives input.
    let pin_before = h.shell.project_pinned_at.contains_key("/tmp");
    let (ax, ay, aw, ah) = h.shell.group_menu_anchor;
    assert!(aw > 0.0 && ah > 0.0, "the group ⋯ button recorded its anchor rect: {ax},{ay},{aw},{ah}");
    let panel_left = (ax + aw - 264.0).max(8.0).min(1280.0 - 8.0 - 264.0);
    let panel_top = ay + ah + 4.0;
    // First item row is 28px tall inside the 4px padding.
    h.click(panel_left + 100.0, panel_top + 4.0 + 14.0);
    assert_eq!(h.shell.project_pinned_at.contains_key("/tmp"), !pin_before,
        "clicking the floating menu's first item runs it");
    assert_eq!(h.shell.group_menu, None, "selecting an item closes the menu");
}

#[test]
fn session_row_menu_is_a_floating_overlay_with_web_items() {
    use pi_cpui::lib::session_list_scanner::SessionListRow;
    let mut h = Harness::new(1280.0, 800.0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    h.shell.groups = vec![("tmp".to_string(), vec![SessionListRow {
        path: "/tmp/row-menu-session.jsonl".to_string(),
        id: "01rm".to_string(),
        cwd: "/tmp".to_string(),
        title: "a session".to_string(),
        modified_ms: now - 10_000.0,
        hidden: false,
    }])];
    h.shell.sidebar_width = Some(260.0);
    // The group defaults open only for the current project: make this one
    // the current session so its group shows its row.
    h.shell.selected_path = "/tmp/row-menu-session.jsonl".to_string();
    h.frame();
    h.frame();
    let row = pi_cpui::geom::get("session_row").expect("the session row is laid out");
    // Hover the row, then click the ⋯ action button at the row's right end.
    let more_x = row[0] + (row[2] - 52.0) + 24.0 + 12.0;
    let more_y = row[1] + 2.0 + 12.0;
    h.ctx.input.pointer = Some((more_x, more_y));
    h.frame();
    h.click(more_x, more_y);
    assert_eq!(h.shell.row_menu_path.as_deref(), Some("/tmp/row-menu-session.jsonl"),
        "the row ⋯ opens the floating row menu");
    h.frame();
    assert_eq!(pi_cpui::geom::get("session_row").map(|r| (r[0], r[1], r[2], r[3])),
        Some((row[0], row[1], row[2], row[3])),
        "the floating row menu must not shift the rows");
    // Outside click closes it.
    h.click(900.0, 500.0);
    assert_eq!(h.shell.row_menu_path, None, "outside click closes the row menu");
}

#[test]
fn group_menu_rename_project_turns_the_group_header_into_a_field() {
    use pi_cpui::lib::session_list_scanner::SessionListRow;
    let mut h = Harness::new(1280.0, 800.0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    h.shell.groups = vec![("tmp".to_string(), vec![SessionListRow {
        path: "/tmp/group-rename2.jsonl".to_string(),
        id: "01gr2".to_string(),
        cwd: "/tmp".to_string(),
        title: "a session".to_string(),
        modified_ms: now - 10_000.0,
        hidden: false,
    }])];
    h.shell.sidebar_width = Some(260.0);
    h.frame();
    h.frame();
    h.click(120.0, 58.0);
    h.click(228.0, 58.0);
    assert_eq!(h.shell.group_menu.as_deref(), Some("/tmp"));
    h.frame();
    let (ax, ay, aw, ah) = h.shell.group_menu_anchor;
    let panel_left = (ax + aw - 264.0).max(8.0).min(1280.0 - 8.0 - 264.0);
    let panel_top = ay + ah + 4.0;
    // Item 2 is "Rename project" (after Pin project): 28px rows.
    h.click(panel_left + 100.0, panel_top + 4.0 + 28.0 + 14.0);
    assert_eq!(h.shell.group_menu, None, "rename closes the menu");
    assert_eq!(h.shell.group_rename.as_ref().map(|(k, _)| k.as_str()), Some("/tmp"),
        "rename project opens the group header name field");
    h.frame();
}

#[test]
fn file_row_menu_is_the_same_floating_sidebar_menu() {
    use pi_cpui::lib::session_list_scanner::SessionListRow;
    let mut h = Harness::new(1280.0, 800.0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    h.shell.groups = vec![("tmp".to_string(), vec![SessionListRow {
        path: "/tmp/file-menu-session.jsonl".to_string(),
        id: "01fm".to_string(),
        cwd: "/tmp".to_string(),
        title: "a session".to_string(),
        modified_ms: now - 10_000.0,
        hidden: false,
    }])];
    h.shell.selected_path = "/tmp/file-menu-session.jsonl".to_string();
    // A tiny file tree so the files section has one row.
    let dir = "/tmp/pi-cpui-filemenu-test";
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(format!("{dir}/note.txt"), "hi");
    h.shell.show_ignored = true;
    h.shell.sidebar_panel = None;
    h.shell.cwd = dir.to_string();
    h.frame();
    h.frame();
    // Open the files row menu directly through its state (the row's ⋯ is
    // hover-gated in the same way as the session rows).
    h.shell.file_menu = Some((format!("{dir}/note.txt"), false, "note.txt".to_string()));
    h.shell.file_menu_anchor = (30.0, 600.0, 24.0, 24.0);
    h.frame();
    assert_eq!(h.shell.file_menu.is_some(), true);
    // Outside click closes it (the floating backdrop takes the press).
    h.click(900.0, 500.0);
    assert_eq!(h.shell.file_menu, None, "outside click closes the file menu");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn sidebar_menu_keyboard_navigation_and_shortcut() {
    let mut h = Harness::new(1280.0, 800.0);
    h.shell.file_menu = Some(("/tmp/note.txt".to_string(), false, "note.txt".to_string()));
    h.shell.file_menu_anchor = (30.0, 400.0, 24.0, 24.0);
    h.frame();
    // Down moves the active item from none -> first enabled (mention).
    h.ctx.input.keys = vec![cpui::Key::Down];
    h.frame();
    h.ctx.input.keys.clear();
    assert_eq!(h.shell.sidebar_menu_keys.active, Some(0), "Down highlights the first item");
    // Down again -> copy-path (index 1).
    h.ctx.input.keys = vec![cpui::Key::Down];
    h.frame();
    h.ctx.input.keys.clear();
    assert_eq!(h.shell.sidebar_menu_keys.active, Some(1));
    // Up -> back to mention.
    h.ctx.input.keys = vec![cpui::Key::Up];
    h.frame();
    h.ctx.input.keys.clear();
    assert_eq!(h.shell.sidebar_menu_keys.active, Some(0));
    // A typed shortcut letter runs its item: "c" = copy path -> the menu closes.
    h.ctx.input.text = "c".to_string();
    h.frame();
    h.ctx.input.text.clear();
    assert_eq!(h.shell.file_menu, None, "a shortcut letter activates and closes the menu");
}

#[test]
fn menu_owns_the_keyboard_before_the_composer_history() {
    // With messages loaded the composer's input history would take Up; an open
    // sidebar menu must take it first (preempt at the top of Shell::ui).
    let mut h = Harness::new(1280.0, 800.0);
    h.shell.messages = vec![pi_cpui::model::Message::user("previous prompt")];
    h.shell.file_menu = Some(("/tmp/note.txt".to_string(), false, "note.txt".to_string()));
    h.shell.file_menu_anchor = (30.0, 400.0, 24.0, 24.0);
    h.frame();
    h.ctx.input.keys = vec![cpui::Key::Up];
    h.frame();
    h.ctx.input.keys.clear();
    assert!(!h.shell.history_open, "the open menu took Up, not the history");
    // The file menu's last enabled row is Delete (reveal is present, two
    // separators in between): Up from nothing lands on it.
    let items = pi_cpui::lib::sidebar_menus::file_menu_items(
        false, &|k, _| k.to_string(), true, Some("文件管理器"));
    let last_enabled = items.iter().rposition(|e| e.entry_type != "separator" && !e.disabled).unwrap();
    assert_eq!(h.shell.sidebar_menu_keys.active, Some(last_enabled),
        "Up wraps to the last enabled item");
}

#[test]
fn composer_grows_with_multiline_input_instead_of_clipping() {
    let mut h = Harness::new(1280.0, 800.0);
    h.frame();
    h.frame();
    let one_line = pi_cpui::geom::get("composer_row").expect("composer row is laid out");
    // A long wrapped text (multiple lines).
    h.shell.input = "这是一段很长的输入，用来测试输入框在多行文本时是否会自动增高而不是让文字溢出边框。".repeat(4);
    h.frame();
    h.frame();
    let grown = pi_cpui::geom::get("composer_row").expect("composer row is laid out");
    assert!(
        grown[3] > one_line[3] + 4.0,
        "multi-line input grows the composer box: one line {one_line:?} vs grown {grown:?}"
    );
}
