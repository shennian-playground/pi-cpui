//! The SidebarMenu filter field: only menus with >= 8 choices show it, and the
//! list it narrows keeps non-choice entries while narrowing the choices.

use cpui::{Context, Offscreen, Theme, Ui};

struct App {
    items: Vec<pi_cpui::lib::sidebar_menus::SidebarMenuEntry>,
    query: String,
    shown_len: usize,
    clicked: Option<String>,
}

impl cpui::App for App {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column()
            .style(pi_cpui::ui::surface_style(pi_cpui::ui::MenuShadow::Down))
            .w(264)
            .p(4)
            .children(|ui| {
                let shown = pi_cpui::ui::sidebar_menu_filter(
                    ui, &self.items, &mut self.query, "筛选…", "没有匹配项");
                self.shown_len = shown.len();
                self.clicked = pi_cpui::ui::sidebar_menu_entries(ui, &shown, None);
            });
    }
}

#[test]
fn filter_field_appears_only_with_eight_choices_and_narrows_the_list() {
    use pi_cpui::lib::sidebar_menus::{choice_item, menu_item, SidebarMenuEntry};
    let mut target = Offscreen::with_fonts(400.0, 600.0, 1.0, &pi_cpui::fonts::font_set())
        .expect("offscreen");
    let mut ctx = Context::new(Theme::dark());
    // Seven choices: no filter, the list is drawn whole.
    let mut items: Vec<SidebarMenuEntry> = (0..7)
        .map(|i| choice_item(&format!("c{i}"), format!("项目 {i}"), i == 2, false))
        .collect();
    items.push(menu_item("act", "动作".into(), "pin", None, false, false));
    let mut app = App { items: items.clone(), query: String::new(), shown_len: 0, clicked: None };
    ctx.frame(&mut target, &mut app);
    assert_eq!(app.shown_len, items.len(), "no filter: every item shown");

    // Eight choices: filter on, query narrows choices and keeps the action.
    items.push(choice_item("c7", "项目 7".into(), false, false));
    let mut app = App { items, query: "项目 3".to_string(), shown_len: 0, clicked: None };
    ctx.frame(&mut target, &mut app);
    assert_eq!(app.shown_len, 2, "only the matching choice and the action survive");
}
