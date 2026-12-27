//! Settings pages beyond Models: Skills / Agents / Plugins / MCP
//! (settings.css config-* + agents-* + mcp-* classes; components
//! AgentsConfig.tsx / PluginsConfig.tsx / McpConfig.tsx).

use cpui::Ui;

use crate::components::settings_dialog::config_button;
use crate::theme::{self, c};


impl CfgState {
    fn path() -> String {
        let agent = crate::agent_dir();
        format!("{agent}/pi-cpui-settings.json")
    }
    pub fn to_json(&self) -> String {
        // serde_json replaces the hand-rolled esc/format serializer.
        let v = serde_json::json!({
            "theme": self.theme_name,
            "section": self.section,
            "toggles": self.toggles,
            "values": self.values,
            "choices": self.choices,
            "texts": self.texts,
            "selected": self.selected,
        });
        v.to_string()
    }
    pub fn save(&self) {
        let _ = std::fs::write(Self::path(), self.to_json());
    }
    pub fn load() -> Self {
        let mut cfg = Self::default();
        let Ok(text) = std::fs::read_to_string(Self::path()) else { return cfg };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return cfg };
        if let Some(t) = v.get("theme").and_then(|x| x.as_str()) {
            cfg.theme_name = match t {
                "浅色" => "浅色", "跟随系统" => "跟随系统",
                "高对比浅色" => "高对比浅色", "高对比深色" => "高对比深色",
                "Zenburn" => "Zenburn", _ => "深色",
            };
            crate::theme::set_dark(if cfg.theme_name == "跟随系统" { crate::theme::system_dark() } else { cfg.theme_name != "浅色" && cfg.theme_name != "高对比浅色" });
        }
        if let Some(sec) = v.get("section").and_then(|x| x.as_str()) {
            cfg.section = match sec { "模型"=>"模型","技能"=>"技能","子代理"=>"子代理","插件"=>"插件","MCP"=>"MCP",_=>"设置" };
        }
        if let Some(m) = v.get("selected").and_then(|x| x.as_object()) {
            for (k, val) in m { if let Some(n) = val.as_u64() { cfg.selected.insert(leak_key(k), n as usize); } }
        }
        if let Some(m) = v.get("toggles").and_then(|x| x.as_object()) {
            for (k, val) in m { if let Some(b) = val.as_bool() { cfg.toggles.insert(k.clone(), b); } }
        }
        if let Some(m) = v.get("values").and_then(|x| x.as_object()) {
            for (k, val) in m { if let Some(f) = val.as_f64() { cfg.values.insert(leak_key(k), f as f32); } }
        }
        if let Some(m) = v.get("choices").and_then(|x| x.as_object()) {
            for (k, val) in m { if let Some(n) = val.as_u64() { cfg.choices.insert(leak_key(k), n as usize); } }
        }
        if let Some(m) = v.get("texts").and_then(|x| x.as_object()) {
            for (k, val) in m { if let Some(t) = val.as_str() { cfg.texts.insert(k.clone(), t.to_string()); } }
        }
        cfg
    }
}


pub fn scope_tag(ui: &mut Ui<'_>, label: &str, project: bool) {
    let (bg, fg) = if project {
        (0x2b2c3d, 0x5659c8)
    } else {
        (0x262626, theme::DIM())
    };
    ui.row().px(5).py(1).rounded(3).bg(c(bg)).children(|ui| {
        ui.text(label).text_size(10).text_color(c(fg));
    });
}

pub fn status_dot(ui: &mut Ui<'_>, active: bool) {
    ui.row().w(7).h(7).rounded(4)
        .bg(c(if active { theme::ACCENT() } else { theme::DIM() }))
        .children(|_| {});
}

/// Interactive settings state (behavior layer): per-section sidebar
/// selection, switch/checkbox toggles, chosen theme tile name.
/// MCP selection: 0 = codemode row, 1.. = servers (default 1, first server).
pub struct CfgState {
    pub selected: std::collections::HashMap<&'static str, usize>,
    pub toggles: std::collections::HashMap<String, bool>,
    pub theme_name: &'static str,
    pub open_select: Option<&'static str>,
    pub choices: std::collections::HashMap<&'static str, usize>,
    pub values: std::collections::HashMap<&'static str, f32>,
    pub notice: String,
    pub texts: std::collections::HashMap<String, String>,
    pub section: &'static str,
}

impl Default for CfgState {
    fn default() -> Self {
        Self { selected: Default::default(), toggles: Default::default(), theme_name: "深色", open_select: None, choices: Default::default(), values: Default::default(), notice: String::new(), texts: Default::default(), section: "设置" }
    }
}

impl CfgState {
    pub fn sel(&self, section: &'static str) -> usize {
        self.selected.get(section).copied()
            .unwrap_or(if section == "MCP" { 1 } else { 0 })
    }
    pub fn toggle(&self, key: &str, default: bool) -> bool {
        self.toggles.get(key).copied().unwrap_or(default)
    }
    pub fn flip(&mut self, key: &str, default: bool) {
        let v = self.toggle(key, default);
        self.toggles.insert(key.to_string(), !v);
    }
}

/// Previous-frame hover key: CPUI hover Style has no text color, so
/// color-only hovers (web: tab/button/close MUTED->TEXT) read last
/// frame's hovered element. One frame lag, invisible in practice.
static HOVER_KEY: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
pub fn hover_is(key: &str) -> bool {
    HOVER_KEY.lock().map(|g| g.as_deref() == Some(key)).unwrap_or(false)
}
pub fn set_hover(key: &str, hovered: bool) {
    if let Ok(mut g) = HOVER_KEY.lock() {
        if hovered { *g = Some(key.to_string()); }
        else if g.as_deref() == Some(key) { *g = None; }
    }
}

/// Web cursor:pointer on every clickable (probe 2026-12-27: tabs,
/// sidebar items, switches, buttons, theme tiles, language rows...).
pub fn ptr(ui: &mut Ui<'_>, resp: &cpui::Response) {
    if resp.hovered() { ui.set_cursor(cpui::CursorIcon::Pointer); }
}
pub fn txt(ui: &mut Ui<'_>, resp: &cpui::Response) {
    if resp.hovered() { ui.set_cursor(cpui::CursorIcon::Text); }
}
/// Clickable switch; returns true when clicked this frame.
pub fn toggle_switch(ui: &mut Ui<'_>, on: bool) -> bool {
    let (_, resp) = ui.stack().w(32).h(18).children_with_response(|ui| {
        if on { checked_switch(ui); } else { unchecked_switch(ui); }
    });
    set_hover("switch", resp.hovered());
    ptr(ui, &resp); resp.clicked()
}

pub fn unchecked_switch(ui: &mut Ui<'_>) {
    ui.stack().w(32).h(18).children(|ui| {
        // Web .config-switch:hover border BORDER->MUTED (probe 2026-12-27).
        // No .hover() here: a hover-styled child swallows the parent
        // stack's click (headless test: switch stuck after first toggle).
        let border = if hover_is("switch") { theme::MUTED() } else { theme::BORDER() };
        ui.row().w(32).h(18).rounded(9)
            .border(1, c(border)).bg(c(theme::SELECTED())).children(|_| {});
        ui.row().absolute().left(3).top(3).w(12).h(12)
            .rounded(6).bg(c(theme::MUTED())).children(|_| {});
    });
}

pub fn checked_switch(ui: &mut Ui<'_>) {
    ui.stack().w(32).h(18).children(|ui| {
        ui.row().w(32).h(18).rounded(9)
            .border(1, c(theme::ACCENT())).bg(c(theme::ACCENT())).children(|_| {});
        ui.row().absolute().left(17).top(3).w(12).h(12)
            .rounded(6).bg(c(theme::BG())).children(|_| {});
    });
}

fn field_label(ui: &mut Ui<'_>, label: &str) {
    ui.text(label).text_size(11).line_height(14.85).font_medium()
        .text_color(c(theme::MUTED()));
}

fn edit_field(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &str, h: i32, mono: bool, initial: &str) {
    let val = cfg.texts.entry(key.to_string()).or_insert_with(|| initial.to_string());
    ui.row().w_fill().h(h).px(9).items_center().rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
        .children(|ui| {
            let inp = ui.text_input(val).unframed().w_fill();
            if mono { inp.mono(); }
        });
}

fn edit_area(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &str, h: i32, initial: &str) {
    let val = cfg.texts.entry(key.to_string()).or_insert_with(|| initial.to_string());
    ui.row().w_fill().h(h).pl(10).pt(8).pr(9).pb(9).rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::PANEL())).items_start()
        .children(|ui| { ui.text_input(val).unframed().w_fill().multiline(10); });
}

fn field_box(ui: &mut Ui<'_>, h: i32, mono: bool, text: &str) {
    let (_, resp) = ui.row().w_fill().h(h).px(9).items_center().rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
        .children_with_response(|ui| {
            if mono {
                ui.text(text).text_size(12).mono().truncate().text_color(c(theme::DIM()));
            } else {
                ui.text(text).text_size(12).truncate().text_color(c(theme::DIM()));
            }
        });
    txt(ui, &resp);
}

pub fn checkbox_row(ui: &mut Ui<'_>, label: &str, checked: bool) -> bool {
    let (_, resp) = ui.row().gap(7).items_center().children_with_response(|ui| {
        // Native checkbox (AgentsConfig input[type=checkbox]): checked
        // fill measured #757575 on web, not accent.
        ui.row().w(13).h(13).rounded(2)
            .border(1, c(theme::BORDER()))
            .bg(c(if checked { 0x757575 } else { theme::BG() }))
            .items_center().justify_center()
            .children(|ui| {
                if checked {
                    crate::icons::draw(ui, crate::icons::WebIcon::Check, 9.0, c(theme::BG()));
                }
            });
        ui.text(label).text_size(12).text_color(c(theme::MUTED()));
    });
    ptr(ui, &resp); resp.clicked()
}

fn group_label(ui: &mut Ui<'_>, label: &str) {
    ui.row().w_fill().h(21).px(8).items_center().gap(6).children(|ui| {
        ui.text(label).text_size(10).font_semibold().text_color(c(theme::DIM()));
    });
}

fn sidebar_item(ui: &mut Ui<'_>, inner_w: i32, label: &str, dot: Option<bool>, muted: bool, selected: bool) -> bool {
    // Explicit width: w_fill shrink-wraps inside the scroll column
    // (selected bg measured ~120px instead of 227 in headless test).
    let row = ui.row().w(inner_w).h(30).px(8).gap(8).items_center().rounded(5);
    let row = if selected { row.bg(c(theme::SELECTED())) } else { row.hover(|s| s.bg(c(theme::HOVER()))) };
    let (_, resp) = row.children_with_response(|ui| {
        if let Some(active) = dot {
            status_dot(ui, active);
        }
        let col = if muted { theme::DIM() } else { theme::TEXT() };
        if selected {
            ui.text(label).text_size(12).font_bold().truncate().text_color(c(col));
        } else {
            ui.text(label).text_size(12).truncate().text_color(c(col));
        }
    });
    crate::geom::record_first("cfg_sidebar_item", resp.rect());
    ptr(ui, &resp); resp.clicked()
}

struct McpServerRow {
    name: String,
    enabled: bool,
    direct: bool,
    url: String,
    path: String,
}

fn mcp_servers() -> Vec<McpServerRow> {
    let agent = crate::agent_dir();
    let path = format!("{agent}/mcp.json");
    let mut out = Vec::new();
    let Ok(text) = std::fs::read_to_string(&path) else { return out };
    use crate::lib::codemode_settings::SettingsValue as SV;
    if let Ok(v) = crate::lib::jsonc::parse_jsonc(&text) {
        if let Some(SV::Object(servers)) = v.as_object().and_then(|o| o.get("mcpServers")) {
            for (name, cfg) in servers {
                let o = cfg.as_object();
                let get = |k: &str| match o.and_then(|m| m.get(k)) {
                    Some(SV::String(s)) => s.clone(),
                    _ => String::new(),
                };
                let enabled = match o.and_then(|m| m.get("enabled")) {
                    Some(SV::Bool(b)) => *b,
                    _ => true,
                };
                let direct = get("exposure") == "direct";
                out.push(McpServerRow {
                    name: name.clone(),
                    enabled,
                    direct,
                    url: get("url"),
                    path: "~/.pi/agent/mcp.json".to_string(),
                });
            }
        }
    }
    // SettingsValue objects are BTreeMaps (alphabetical); web keeps
    // mcp.json file order, so re-sort by first key occurrence in text.
    out.sort_by_key(|s| text.find(&format!("\"{}\"", s.name)).unwrap_or(usize::MAX));
    out
}


fn skills_list() -> Vec<(String, String)> {
    // Web: DefaultResourceLoader.getSkills() over agentDir (skills-service.ts);
    // on disk that is ~/.pi/agent/skills/<name>/SKILL.md (frontmatter name/description).
    let agent = crate::agent_dir();
    let dir = format!("{agent}/skills");
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let fname = e.file_name().to_string_lossy().into_owned();
            let md = format!("{dir}/{fname}/SKILL.md");
            let mut name = fname.clone();
            let mut desc = String::new();
            if let Ok(text) = std::fs::read_to_string(&md) {
                for line in text.lines().take(20) {
                    if let Some(v) = line.strip_prefix("name:") { name = v.trim().trim_matches('"').to_string(); }
                    if let Some(v) = line.strip_prefix("description:") { desc = v.trim().trim_matches('"').to_string(); }
                }
            } else if !e.path().is_dir() { continue; }
            out.push((name, desc));
        }
    }
    out.sort();
    out
}

fn extensions_list() -> Vec<(String, String)> {
    let agent = crate::agent_dir();
    let dir = format!("{agent}/extensions");
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let fname = e.file_name().to_string_lossy().into_owned();
            let full = format!("{agent}/extensions/{fname}");
            // Directory package: pi resolves package.json pi.extensions[0]
            // (e.g. ./src/index.ts) and web names it by the entry's parent
            // dir ("src"), not the package dir. Mirror that.
            let pkg = format!("{full}/package.json");
            use crate::lib::codemode_settings::SettingsValue as SV;
            let entry = std::fs::read_to_string(&pkg).ok()
                .and_then(|text| crate::lib::jsonc::parse_jsonc(&text).ok())
                .and_then(|v| v.as_object().and_then(|o| o.get("pi"))
                    .and_then(|p| p.as_object()).and_then(|o| o.get("extensions"))
                    .and_then(|x| match x { SV::Array(a) => a.first(), _ => None })
                    .and_then(|x| x.as_str()).map(|s| s.to_string()));
            if let Some(entry) = entry {
                let rel = entry.trim_start_matches("./");
                let parent = rel.rsplit_once('/').map(|(p, _)| p.rsplit('/').next().unwrap_or(p))
                    .unwrap_or(&fname).to_string();
                out.push((parent, format!("{full}/{rel}")));
            } else {
                let display = fname.strip_suffix(".js")
                    .or_else(|| fname.strip_suffix(".ts")).unwrap_or(&fname).to_string();
                out.push((display, full));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// agents-feature-setting: content 67 + border-bottom 1 = 68.
pub fn agents_feature(ui: &mut Ui<'_>, cfg: &mut CfgState) {
    let (_, resp) = ui.column().w_fill().h(68).children_with_response(|ui| {
        ui.row().w_fill().h(67).px(18).gap(18).items_center().bg(c(theme::PANEL()))
            .children(|ui| {
                ui.column().gap(3).children(|ui| {
                    ui.text("启用 Pi Web 内置子代理").text_size(12).font_semibold()
                        .line_height(18.0).text_color(c(theme::TEXT()));
                    ui.text("提供 Pi Web 集成的 Agent 工具，并停用发生冲突的 pi-subagents 扩展。")
                        .text_size(12).line_height(16.8).truncate().text_color(c(theme::MUTED()));
                });
                ui.spacer();
                ui.row().gap(10).items_center().children(|ui| {
                    ui.row().gap(5).items_center().children(|ui| {
                        ui.text("并发子代理数").text_size(11).text_color(c(theme::MUTED()));
                        ui.row().w(52).h(28).px(6).rounded(4).border(1, c(theme::BORDER()))
                            .bg(c(theme::BG())).items_center()
                            .children(|ui| {
                                let v = cfg.texts.entry("agent:concurrency".to_string()).or_insert_with(|| "10".to_string());
                                ui.text_input(v).unframed().w_fill();
                            });
                    });
                    unchecked_switch(ui);
                });
            });
        ui.row().w_fill().h(1).bg(c(theme::BORDER())).children(|_| {});
    });
    crate::geom::record("agents_feature", resp.rect());
}

/// Sidebar list contents for sections other than Models (inside the px6 py8
/// scroll column). Returns true when it rendered something.
/// Dropdown select: click toggles an absolute option list under the box,
/// click an option to choose + close. Option rows h30, hover HOVER bg,
/// chosen row SELECTED bg (web config-select menu approximation).
pub fn select_box(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &'static str,
                  options: &[&'static str], width: i32) {
    select_box_dir(ui, cfg, key, options, width, false)
}
pub fn select_box_dir(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &'static str,
                  options: &[&'static str], width: i32, up: bool) {
    let cur = cfg.choices.get(key).copied().unwrap_or(0).min(options.len() - 1);
    let open = cfg.open_select == Some(key);
    ui.stack().w(width).h(34).children(|ui| {
        let (_, resp) = ui.row().w(width).h(34).px(9).rounded(5)
            .border(1, c(theme::BORDER())).bg(c(theme::BG()))
            .items_center().justify_between()
            .children_with_response(|ui| {
                ui.text(options[cur]).text_size(12).truncate().text_color(c(theme::TEXT()));
                crate::icons::draw(ui, crate::icons::WebIcon::ChevronDown, 12.0, c(theme::DIM()));
            });
        ptr(ui, &resp); if resp.clicked() {
            cfg.open_select = if open { None } else { Some(key) };
        }
        if open {
            let menu_h = options.len() as i32 * 30 + 8;
            ui.column().absolute().left(0).top(if up { -menu_h - 4 } else { 38 }).w(width).h(menu_h).p(4)
                .rounded(7).border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
                .children(|ui| {
                    for (i, opt) in options.iter().enumerate() {
                        let row = ui.row().w(width - 8).h(30).px(8).items_center().rounded(5);
                        let row = if i == cur { row.bg(c(theme::SELECTED())) }
                                  else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                        let (_, r) = row.children_with_response(|ui| {
                            ui.text(*opt).text_size(12).truncate().text_color(c(theme::TEXT()));
                        });
                        ptr(ui, &r); if r.clicked() {
                            cfg.choices.insert(key, i);
                            cfg.open_select = None;
                        }
                    }
                });
        }
    });
}

pub fn sidebar_for(ui: &mut Ui<'_>, section: &'static str, inner_w: i32, cfg: &mut CfgState) -> bool {
    match section {
        "技能" => {
            let skills = skills_list();
            if skills.is_empty() {
                ui.row().h(38).px(8).py(10).items_center().children(|ui| {
                    ui.text("未找到技能").text_size(12).text_color(c(theme::DIM()));
                });
            } else {
                for (i, (name, _)) in skills.iter().enumerate() {
                    if sidebar_item(ui, inner_w, name, Some(true), false, cfg.sel(section) == i) {
                        cfg.selected.insert(section, i);
                    }
                }
            }
        }
        "子代理" => {
            group_label(ui, "内置");
            for (i, name) in ["Explore", "General purpose", "Plan"].iter().enumerate() {
                if sidebar_item(ui, inner_w, name, Some(true), false, cfg.sel(section) == i) {
                    cfg.selected.insert(section, i);
                }
            }
            let customs = custom_agents();
            if !customs.is_empty() {
                group_label(ui, "全局");
                for (j, name) in customs.iter().enumerate() {
                    if sidebar_item(ui, inner_w, name, Some(true), false, cfg.sel(section) == 3 + j) {
                        cfg.selected.insert(section, 3 + j);
                    }
                }
            }
        }
        "插件" => {
            mcp_group_label(ui, inner_w, "扩展");
            ui.row().h(7).children(|_| {});
            for (i, (name, _)) in extensions_list().iter().enumerate() {
                if mcp_sidebar_item(ui, inner_w, name, theme::ACCENT(), false, cfg.sel(section) == i, None) {
                    cfg.selected.insert(section, i);
                }
            }
        }
        "MCP" => {
            // McpConfig sidebar: codemode row, project group (empty here),
            // global group with count + group switch, server rows with
            // status dot and state badge. Spacing measured from web
            // elements: group mt 10/12, label h14, empty h21, rows h30.
            if mcp_sidebar_item(ui, inner_w, "代码模式", theme::ACCENT(), false,
                cfg.sel(section) == 0, Some(("自动", theme::DIM()))) {
                cfg.selected.insert(section, 0);
            }
            ui.row().h(10).children(|_| {});
            mcp_group_label(ui, inner_w, "项目");
            ui.row().w(inner_w).h(21).mt(3).px(8).items_center().children(|ui| {
                ui.text("没有服务器").text_size(12).text_color(c(theme::DIM()));
            });
            ui.row().h(12).children(|_| {});
            ui.row().w(inner_w).h(14).px(8).items_center().gap(6).children(|ui| {
                ui.text("全局").text_size(10).font_semibold().text_color(c(theme::DIM()));
                ui.spacer();
                let servers = mcp_servers();
                let enabled_n = servers.iter().filter(|s| s.enabled).count();
                ui.text(&format!("{}/{}", enabled_n, servers.len()))
                    .text_size(10).mono().text_color(c(theme::DIM()));
                checked_switch(ui);
            });
            ui.row().h(5).children(|_| {});
            for (i, srv) in mcp_servers().iter().enumerate() {
                let failed = cfg.texts.get(&format!("mcp:{}:status", srv.name))
                    .map(|v| v.starts_with("连接失败")).unwrap_or(false);
                let (dot, badge) = if failed {
                    (theme::DANGER(), Some(("失败", theme::DANGER())))
                } else if srv.enabled {
                    (theme::ACCENT(), None)
                } else {
                    (theme::DIM(), None)
                };
                if mcp_sidebar_item(ui, inner_w, &srv.name, dot, srv.direct || !srv.enabled,
                    cfg.sel(section) == i + 1, badge) {
                    cfg.selected.insert(section, i + 1);
                }
            }
        }
        _ => return false,
    }
    true
}

fn mcp_group_label(ui: &mut Ui<'_>, inner_w: i32, label: &str) {
    ui.row().w(inner_w).h(14).px(8).items_center().children(|ui| {
        ui.text(label).text_size(10).font_semibold().text_color(c(theme::DIM()));
    });
}

fn mcp_sidebar_item(ui: &mut Ui<'_>, inner_w: i32, label: &str, dot: u32, muted: bool,
                    selected: bool, badge: Option<(&str, u32)>) -> bool {
    // Explicit width: w_fill shrink-wraps inside the sidebar scroll column,
    // which left the selected bg and badges short of the right edge.
    let row = ui.row().w(inner_w).h(30).px(8).gap(8).items_center().rounded(5);
    let row = if selected { row.bg(c(theme::SELECTED())) } else { row.hover(|s| s.bg(c(theme::HOVER()))) };
    let (_, resp) = row.children_with_response(|ui| {
        ui.row().w(7).h(7).rounded(4).bg(c(dot)).children(|_| {});
        let col = if muted { theme::DIM() } else { theme::TEXT() };
        if selected {
            ui.text(label).text_size(12).font_bold().truncate().text_color(c(col));
        } else {
            ui.text(label).text_size(12).truncate().text_color(c(col));
        }
        if let Some((text, color)) = badge {
            ui.spacer();
            ui.text(text).text_size(10).text_color(c(color));
        }
    });
    crate::geom::record_first("cfg_sidebar_item", resp.rect());
    ptr(ui, &resp); resp.clicked()
}

pub fn list_action_label(section: &str) -> &'static str {
    match section {
        "模型" => "添加 Provider",
        "技能" => "添加技能",
        "子代理" => "新建子代理",
        "插件" => "添加插件",
        _ => "添加 MCP",
    }
}

pub fn agents_detail(ui: &mut Ui<'_>, cfg: &mut CfgState) {
    // BUILTIN_PROFILES (lib/subagents.ts), sidebar order.
    let profiles: [(&str, &str, &str, &str, &[&str]); 3] = [
        ("explore", "Explore", "Quickly inspect a codebase without modifying it",
         "Explore the codebase to answer the delegated question. Do not modify files. Report concrete findings with file paths and relevant symbols.",
         &["read", "bash", "grep", "find", "ls"]),
        ("general-purpose", "General purpose", "Handle a focused implementation or investigation task",
         "Work autonomously on the delegated task. Keep the final answer concise and include important files, decisions, and remaining risks.",
         &["read", "bash", "edit", "write", "grep", "find", "ls"]),
        ("plan", "Plan", "Design an implementation plan without modifying files",
         "Produce an implementation-ready plan for the delegated task. Inspect the repository as needed, do not modify files, and call out dependencies, risks, and verification steps.",
         &["read", "bash", "grep", "find", "ls"]),
    ];
    let (pid, pname, pdesc, pprompt, ptools) = profiles[cfg.sel("子代理").min(2)];
    ui.column().w_fill().gap(16).children(|ui| {
        let (_, dh) = ui.row().w_fill().h(28).gap(12).items_center().children_with_response(|ui| {
            ui.row().gap(7).items_center().children(|ui| {
                scope_tag(ui, "内置", false);
                ui.text("内置配置").text_size(11).mono().truncate()
                    .text_color(c(theme::DIM()));
            });
            ui.spacer();
            ui.row().gap(8).items_center().children(|ui| {
                if config_button(ui, "创建副本", 0, true, 66) {
                    cfg.notice = create_agent_copy(pid, pname, pdesc, pprompt, ptools);
                }
                let key = format!("agent:{pid}:enabled");
                if toggle_switch(ui, cfg.toggle(&key, true)) { cfg.flip(&key, true); }
            });
        });
        crate::geom::record("cfg_detail_header", dh.rect());
        ui.row().w_fill().gap(12).children(|ui| {
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "子代理 ID");
                ui.row().w_fill().h(34).items_center().children(|ui| {
                    ui.text(pid).text_size(12).mono().text_color(c(theme::TEXT()));
                });
            });
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "显示名称");
                edit_field(ui, cfg, &format!("agent:{pid}:name"), 34, false, pname);
            });
        });
        ui.column().w_fill().gap(5).children(|ui| {
            field_label(ui, "描述");
            // BUILTIN_PROFILES explore (lib/subagents.ts).
            edit_field(ui, cfg, &format!("agent:{pid}:desc"), 34, false, pdesc);
        });
        ui.column().w_fill().gap(5).children(|ui| {
            field_label(ui, "系统指令");
            // Ink measured: web text x372 y423, cpui was x371 y421.
edit_area(ui, cfg, &format!("agent:{pid}:prompt"), 195, pprompt);
        });
        ui.column().w_fill().gap(8).children(|ui| {
            field_label(ui, "工具");
            ui.row().gap(16).children(|ui| {
                for tool in ["read", "bash", "edit", "write", "grep", "find", "ls"] {
                    let key = format!("agent:{pid}:tool:{tool}");
                    let on = cfg.toggle(&key, ptools.contains(&tool));
                    if checkbox_row(ui, tool, on) { cfg.flip(&key, ptools.contains(&tool)); }
                }
            });
        });
        ui.column().w_fill().gap(8).children(|ui| {
            field_label(ui, "资源");
            ui.row().gap(16).children(|ui| {
                for label in ["加载技能", "加载扩展", "连接 MCP 服务器"] {
                    let key = format!("agent:{pid}:{label}");
                    if checkbox_row(ui, label, cfg.toggle(&key, false)) { cfg.flip(&key, false); }
                }
            });
        });
        ui.column().w_fill().gap(5).children(|ui| {
            field_label(ui, "代码模式");
            select_box_dir(ui, cfg, "agent-codemode", &["跟随父会话", "启用", "禁用"], 180, true);
            ui.text("「跟随父会话」沿用父会话当前的代码模式启用状态。代码模式内的工具权限仍取自此配置的工具列表。更改对之后新建的子代理生效。")
                .text_size(11).line_height(16.0).text_color(c(theme::MUTED()));
        });
        ui.row().w_fill().gap(12).children(|ui| {
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "指定模型");
                select_box_dir(ui, cfg, "agent-model", &["跟随父会话"], 258, true);
            });
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "思考级别");
                select_box_dir(ui, cfg, "agent-thinking",
                    &["跟随父会话", "off", "minimal", "low", "medium", "high", "xhigh", "max"], 258, true);
            });
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "最大轮次");
                edit_field(ui, cfg, &format!("agent:{pid}:max-turns"), 32, true, "继承父会话");
            });
        });
        ui.row().gap(16).children(|ui| {
            for label in ["继承父会话上下文", "默认在后台运行"] {
                let key = format!("agent:{pid}:{label}");
                if checkbox_row(ui, label, cfg.toggle(&key, false)) { cfg.flip(&key, false); }
            }
        });
    });
}

pub fn plugins_detail(ui: &mut Ui<'_>, cfg: &CfgState) {
    let exts = extensions_list();
    let (name, path) = exts.get(cfg.sel("插件")).or_else(|| exts.first()).cloned()
        .unwrap_or_else(|| ("（没有插件）".to_string(), String::new()));
    ui.column().w_fill().gap(16).children(|ui| {
        let (_, dh) = ui.row().w_fill().h(28).gap(12).items_center().children_with_response(|ui| {
            scope_tag(ui, "全局", false);
            ui.text(name.clone()).text_size(14).font_semibold().truncate()
                .text_color(c(theme::TEXT()));
        });
        crate::geom::record("cfg_detail_header", dh.rect());
        for (label, value, mono) in [
            ("状态", "已加载".to_string(), false),
            ("安装路径", path, true),
        ] {
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text(label).text_size(12).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().children(|ui| {
                    if mono {
                        ui.text(value).text_size(12).mono().text_color(c(theme::TEXT()));
                    } else {
                        ui.text(value).text_size(12).text_color(c(theme::TEXT()));
                    }
                });
            });
        }
    });
}




pub fn custom_agents() -> Vec<String> {
    // ~/.pi/agent/agents/*.md, name from frontmatter or file stem.
    let agent = crate::agent_dir();
    let dir = format!("{agent}/agents");
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let fname = e.file_name().to_string_lossy().into_owned();
            if let Some(stem) = fname.strip_suffix(".md") {
                let mut name = stem.to_string();
                if let Ok(text) = std::fs::read_to_string(e.path()) {
                    for line in text.lines().take(20) {
                        if let Some(v) = line.strip_prefix("name:") { name = v.trim().trim_matches('"').to_string(); }
                    }
                }
                out.push(name);
            }
        }
    }
    out.sort();
    out
}

pub fn list_action(section: &str) -> String {
    let agent = crate::agent_dir();
    match section {
        "子代理" => {
            let dir = format!("{agent}/agents");
            let mut n = 1;
            loop {
                let path = format!("{dir}/agent-{n}.md");
                if !std::path::Path::new(&path).exists() {
                    let body = format!("---\nname: agent-{n}\ndescription: \ntools: [read, bash]\n---\n\n");
                    return match std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, body)) {
                        Ok(_) => format!("已新建 ~/.pi/agent/agents/agent-{n}.md"),
                        Err(e) => format!("新建失败：{e}"),
                    };
                }
                n += 1;
            }
        }
        "技能" => {
            let dir = format!("{agent}/skills");
            let mut n = 1;
            loop {
                let path = format!("{dir}/skill-{n}/SKILL.md");
                if !std::path::Path::new(&path).exists() {
                    let body = format!("---\nname: skill-{n}\ndescription: \n---\n\n");
                    let d = format!("{dir}/skill-{n}");
                    return match std::fs::create_dir_all(&d).and_then(|_| std::fs::write(&path, body)) {
                        Ok(_) => format!("已新建 ~/.pi/agent/skills/skill-{n}/SKILL.md"),
                        Err(e) => format!("新建失败：{e}"),
                    };
                }
                n += 1;
            }
        }
        _ => format!("{section}：需写回本体文件，等确认"),
    }
}

pub fn create_agent_copy(pid: &str, pname: &str, pdesc: &str, pprompt: &str, ptools: &[&str]) -> String {
    // Web 创建副本: writes ~/.pi/agent/agents/<pid>-copy.md (frontmatter+prompt),
    // detail switches to it. We write the same file; sidebar listing of custom
    // agents is still pending, so report the path.
    let agent = crate::agent_dir();
    let dir = format!("{agent}/agents");
    let path = format!("{dir}/{pid}-copy.md");
    let tools = ptools.join(", ");
    let body = format!("---\nname: {pname} copy\ndescription: {pdesc}\ntools: [{tools}]\n---\n\n{pprompt}\n");
    match std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, body)) {
        Ok(_) => format!("已创建副本 ~/.pi/agent/agents/{pid}-copy.md"),
        Err(e) => format!("创建副本失败：{e}"),
    }
}

pub fn fetch_models(base_url: &str) -> String {
    // Web import: GET {baseUrl}/models via ureq, parse with serde_json.
    let base = base_url.trim_end_matches('/');
    if base.is_empty() { return "导入失败：Base URL 为空".to_string(); }
    let url = format!("{base}/models");
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(8)))
        .build().into();
    match agent.get(&url).call() {
        Ok(mut resp) => match resp.body_mut().read_to_string() {
            Ok(text) => {
                let n = serde_json::from_str::<serde_json::Value>(&text).ok()
                    .and_then(|v| v.get("data").and_then(|d| d.as_array()).map(|a| a.len()))
                    .unwrap_or(0);
                if n > 0 { format!("已获取 {n} 个模型（{url}）") }
                else { format!("导入失败：响应无模型（{url}）") }
            }
            Err(e) => format!("导入失败：{e}"),
        },
        Err(e) => format!("导入失败：{e}"),
    }
}

fn probe_url(url: &str) -> String {
    // Real reachability probe (web status lives in server memory;
    // cpui has no host, so Test does an actual TCP connect).
    let rest = url.split("://").nth(1).unwrap_or(url);
    let hostport = rest.split('/').next().unwrap_or("");
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().unwrap_or(80)),
        None => (hostport.to_string(), if url.starts_with("https") { 443 } else { 80 }),
    };
    use std::net::ToSocketAddrs;
    let addr = format!("{host}:{port}").to_socket_addrs().ok().and_then(|mut i| i.next());
    match addr {
        Some(a) => {
            let t = std::time::Instant::now();
            match std::net::TcpStream::connect_timeout(&a, std::time::Duration::from_millis(1500)) {
                Ok(_) => format!("连接成功（{}ms）", t.elapsed().as_millis()),
                Err(e) => format!("连接失败：{e}"),
            }
        }
        None => "连接失败：无法解析地址".to_string(),
    }
}

pub fn mcp_detail(ui: &mut Ui<'_>, cfg: &mut CfgState) {
    if cfg.sel("MCP") == 0 {
        // Web codemode detail (browser probe): intro, 模式 select,
        // 内置工具 select, 工具清单预算 input+保存, 沙箱 status.
        ui.column().w_fill().gap(16).children(|ui| {
            ui.row().w_fill().h(28).gap(12).items_center().children(|ui| {
                scope_tag(ui, "全局", false);
                ui.text("代码模式").text_size(14).font_semibold().truncate()
                    .text_color(c(theme::TEXT()));
            });
            ui.text("让模型写一小段脚本来调用工具，MCP 工具默认用这种方式调用。改动只对之后新建的会话生效。")
                .text_size(12).line_height(18.0).text_color(c(theme::DIM()));
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "模式");
                select_box(ui, cfg, "codemode-mode", &["自动", "始终开启"], 220);
                ui.text("有使用代码模式的 MCP 服务器连上时自动开启。")
                    .text_size(11).text_color(c(theme::MUTED()));
            });
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "内置工具");
                select_box(ui, cfg, "codemode-builtin", &["直接调用", "脚本调用"], 220);
                ui.text("模型直接调用 read、bash 等工具。")
                    .text_size(11).text_color(c(theme::MUTED()));
            });
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "工具清单预算");
                ui.row().gap(8).items_center().children(|ui| {
                    ui.column().w(160).children(|ui| {
                        edit_field(ui, cfg, "codemode:budget", 32, true, "0");
                    });
                    ui.text("token").text_size(11).text_color(c(theme::MUTED()));
                    if config_button(ui, "保存", 2, true, 56) {
                        cfg.notice = "已保存（本地设置文件）".to_string();
                    }
                });
                ui.text("系统提示的代码模式段落里列出工具声明最多用的 token 数，其余由脚本用 api() 查找。留空使用默认值 0。")
                    .text_size(11).line_height(16.5).text_color(c(theme::MUTED()));
            });
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "沙箱");
                ui.text("可用。").text_size(12).text_color(c(theme::TEXT()));
            });
        });
        return;
    }
    let servers = mcp_servers();
    let sel = servers.get(cfg.sel("MCP") - 1).or_else(|| servers.first());
    let (name, url, path, enabled, direct) = match sel {
        Some(s) => (s.name.clone(), s.url.clone(), s.path.clone(), s.enabled, s.direct),
        None => ("（未配置 MCP）".to_string(), String::new(), String::new(), false, false),
    };
    ui.column().w_fill().gap(16).children(|ui| {
        ui.column().w_fill().gap(9).children(|ui| {
            // Header to first grid row gap 16 (rows gap 9): mb7 + gap9.
            let (_, dh) = ui.row().w_fill().h(28).mb(7).gap(12).items_center().children_with_response(|ui| {
                ui.row().gap(7).items_center().children(|ui| {
                    scope_tag(ui, "全局", false);
                    ui.text(name.clone()).text_size(14).font_semibold().truncate()
                        .text_color(c(theme::TEXT()));
                });
                ui.spacer();
                ui.row().gap(8).items_center().children(|ui| {
                    if config_button(ui, "测试连接", 0, true, 66) {
                        let r = probe_url(&url); cfg.texts.insert(format!("mcp:{name}:status"), r.clone()); cfg.notice = format!("连接测试：{r}");
                    }
                    if config_button(ui, "移除", 1, true, 44) {
                        cfg.notice = remove_mcp(&name);
                    }
                    let key = format!("mcp:{name}:enabled");
                    if toggle_switch(ui, cfg.toggle(&key, enabled)) { cfg.flip(&key, enabled); }
                });
            });
            crate::geom::record("cfg_detail_header", dh.rect());
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("状态").text_size(12).line_height(17.4).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().gap(4).children(|ui| {
                    ui.text(cfg.texts.get(&format!("mcp:{name}:status")).map(|s| s.as_str()).unwrap_or("未测试")).text_size(12).font_semibold().line_height(17.4)
                        .text_color(c(theme::ACCENT()));
                    ui.text("点「测试连接」做真实 TCP 探测。")
                        .text_size(12).line_height(18.0).truncate().text_color(c(theme::DIM()));
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("URL").text_size(12).line_height(17.4).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().children(|ui| {
                    let val = cfg.texts.entry(format!("mcp:{name}:url")).or_insert_with(|| url.clone());
                    ui.row().w_fill().h(28).px(8).rounded(5).border(1, c(theme::BORDER()))
                        .bg(c(theme::PANEL())).items_center().children(|ui| {
                            ui.text_input(val).unframed().w_fill().mono();
                        });
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("登录").text_size(12).line_height(17.4).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().gap(4).children(|ui| {
                    ui.text("未登录。").text_size(12).line_height(18.0).text_color(c(theme::TEXT()));
                    if config_button(ui, "登录", 2, true, 44) {
                        cfg.notice = format!("登录 {name} 需 OAuth 流程，未接入");
                    }
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("工具").text_size(12).line_height(17.4).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().gap(4).children(|ui| {
                    // McpConfig exposure select: codemode default, direct
                    // only when exposure:"direct" (seed choice once).
                    cfg.choices.entry("mcp-exposure").or_insert(if direct { 1 } else { 0 });
                    select_box(ui, cfg, "mcp-exposure",
                        &["代码模式（默认）", "直接暴露"], 139);
                    ui.text("只列出服务器名称和简介，代码模式脚本按需搜索它的工具。")
                        .text_size(12).line_height(18.0).truncate().text_color(c(theme::MUTED()));
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("文件").text_size(12).line_height(17.4).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().children(|ui| {
                    ui.text(path).text_size(11).mono().truncate().text_color(c(theme::TEXT()));
                });
            });
        });
    });
}

pub fn footer_summary(section: &str) -> Option<String> {
    match section {
        "插件" => Some(format!("{}扩展 · 0技能 · 0提示词 · 0主题", extensions_list().len())),
        "MCP" => {
            let servers = mcp_servers();
            let on = servers.iter().filter(|s| s.enabled).count();
            Some(format!("已开启 {}/{} 个服务器", on, servers.len()))
        }
        _ => None,
    }
}

// ── General settings page (settings.css settings-general-*) ─────────────────
fn section_title(ui: &mut Ui<'_>, title: &str) {
    ui.row().w_fill().h(19).mb(5).items_center().children(|ui| {
        ui.text(title).text_size(13).font_bold().line_height(19.5)
            .text_color(c(theme::TEXT()));
    });
}

fn section_desc(ui: &mut Ui<'_>, text: &str) {
    ui.column().w_fill().mb(12).children(|ui| {
        ui.text(text).text_size(11).line_height(16.5).text_color(c(theme::DIM()));
    });
}

fn slider_row(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &'static str, width: i32, pct: f32) {
    // Chrome accent-color range (measured from web): 8px track (1px #858585
    // outline, #3b3b3b fill, #a4c2f4 filled part) and a 16px accent thumb.
    // Click/drag on the track sets the value from pointer x.
    let pct = cfg.values.get(key).copied().unwrap_or(pct);
    let (_, resp) = ui.stack().w(width).h(16).children_with_response(|ui| {
        ui.row().absolute().left(0).top(4).w(width).h(8).rounded(4)
            .border(1, c(0x858585)).bg(c(0x3b3b3b)).children(|_| {});
        let left = ((width as f32 - 16.0) * pct).round().max(0.0) as i32;
        let fill_w = (left + 8).clamp(2, width);
        ui.row().absolute().left(0).top(5).w(fill_w).h(6)
            .bg(c(theme::ACCENT())).children(|_| {});
        ui.row().absolute().left(left).top(0).w(16).h(16).rounded(8)
            .bg(c(theme::ACCENT())).children(|_| {});
    });
    if resp.pressed() || resp.clicked() {
        if let Some((px, _)) = ui.pointer() {
            let r = resp.rect();
            let v = ((px - r.x as f32 - 8.0) / (width as f32 - 16.0)).clamp(0.0, 1.0);
            cfg.values.insert(key, v);
        }
    }
}

fn reset_button(ui: &mut Ui<'_>) {
    ui.row().w(28).h(28).rounded(5).items_center().justify_center()
        .hover(|s| s.bg(c(theme::HOVER())))
        .children(|ui| {
            // settings-chat-reset ghost icon: Refresh 14, stroke 1.8, dim.
            crate::icons::draw_sw(ui, crate::icons::WebIcon::Refresh, 14.0, c(theme::DIM()), 1.8);
        });
}

fn serif_input(ui: &mut Ui<'_>, cfg: &mut CfgState, width: i32, h: i32, mono: bool, placeholder: &str) {
    let key = if mono { "font:mono" } else { "font:ui" };
    let val = cfg.texts.entry(key.to_string()).or_default();
    ui.row().w(width).h(h).px(8).rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::BG())).items_center()
        .children(|ui| {
            let ti = ui.text_input(val).unframed().w_fill().placeholder(placeholder);
            if mono { ti.mono(); }
        });
}

pub fn general_typography(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32, phone: bool) {
    section_title(ui, "字体与排版");
    section_desc(ui, "填写本机已安装的字体名，多个用逗号分隔，留空使用默认。等宽字体用于代码和终端。仅保存在当前浏览器。");
    let label_w = 52;
    let out_w = 67;
    let input_w = (opt_w - label_w - out_w - 28 - 24).max(60);
    ui.column().w(opt_w).gap(12).children(|ui| {
        // Two font rows: label 52 / input flex / weight 67 / reset 28,
        // gaps 8; weight slider full width below (h16, margin-top 2).
        for (label, mono, placeholder) in [
            ("界面字体", false, "系统默认"),
            ("等宽字体", true, "默认 Noto Sans Mono"),
        ] {
            ui.column().w(opt_w).gap(2).children(|ui| {
                ui.row().w(opt_w).h(28).gap(8).items_center().children(|ui| {
                    ui.row().w(label_w).items_center().children(|ui| {
                        ui.text(label).text_size(12).truncate().text_color(c(theme::TEXT()));
                    });
                    serif_input(ui, cfg, input_w, if phone { 32 } else { 26 }, mono, placeholder);
                    ui.row().w(out_w).justify_end().items_center().children(|ui| {
                        ui.text("常规").text_size(11).text_color(c(theme::MUTED()));
                    });
                    reset_button(ui);
                });
                slider_row(ui, cfg, if mono { "mono-weight" } else { "ui-weight" }, opt_w, 0.6);
            });
        }
        // Chat content font size (14 in 12..24) and width (820 = min).
        for (label, key, value, pct) in [
            ("聊天和终端字体大小", "chat-font-size", "14px", 2.0 / 12.0),
            ("聊天内容宽度", "chat-width", "820px", 0.0),
        ] {
            let value = if key == "chat-font-size" {
                format!("{}px", (12.0 + cfg.values.get(key).copied().unwrap_or(pct) * 12.0).round() as i32)
            } else {
                // 820 = min; max unverified, assume 1200.
                format!("{}px", (820.0 + cfg.values.get(key).copied().unwrap_or(pct) * 380.0).round() as i32)
            };
            ui.column().w(opt_w).gap(2).children(|ui| {
                ui.row().w(opt_w).h(28).gap(8).items_center().children(|ui| {
                    ui.text(label).text_size(12).truncate().text_color(c(theme::TEXT()));
                    ui.spacer();
                    ui.text(value.clone()).text_size(11).text_color(c(theme::MUTED()));
                    reset_button(ui);
                });
                slider_row(ui, cfg, key, opt_w, pct);
            });
        }
    });
}

fn segmented(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &str, options: &[(&str, bool)]) {
    let cur = cfg.selected.get(key).copied()
        .unwrap_or_else(|| options.iter().position(|(_, s)| *s).unwrap_or(0));
    ui.row().gap(3).p(3).rounded(6).border(1, c(theme::BORDER()))
        .items_center().children(|ui| {
            for (i, (label, _)) in options.iter().enumerate() {
                let selected = i == cur;
                let row = ui.row().h(26).px(10).rounded(4).items_center().justify_center();
                let row = if selected { row.bg(c(theme::SELECTED())) }
                    else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                let (_, resp) = row.children_with_response(|ui| {
                    if selected {
                        ui.text(*label).text_size(12).font_semibold().text_color(c(theme::ACCENT()));
                    } else {
                        ui.text(*label).text_size(12).text_color(c(theme::MUTED()));
                    }
                });
                ptr(ui, &resp); if resp.clicked() { cfg.selected.insert(leak_key(key), i); }
            }
        });
}

/// Segmented keys are &'static literals at call sites; leak is a no-op
/// guard for the HashMap key type.
fn leak_key(key: &str) -> &'static str {
    match key {
        "发送按键" => "发送按键", "引导消息" => "引导消息", "后续消息" => "后续消息",
        "文件浏览器" => "文件浏览器", "语言" => "语言", _ => "segmented",
    }
}

fn switch_option(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32, label: &str, checked: bool) {
    ui.row().w(opt_w).h(28).gap(16).items_center().justify_between().children(|ui| {
        ui.text(label).text_size(12).text_color(c(theme::TEXT()));
        let key = format!("general:{label}");
        if toggle_switch(ui, cfg.toggle(&key, checked)) { cfg.flip(&key, checked); }
    });
}

fn segmented_option(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32, label: &'static str, options: &[(&str, bool)]) {
    ui.row().w(opt_w).h(34).gap(16).items_center().justify_between().children(|ui| {
        ui.text(label).text_size(12).text_color(c(theme::TEXT()));
        segmented(ui, cfg, label, options);
    });
}

pub fn general_chat(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32) {
    section_title(ui, "对话");
    ui.column().w(opt_w).gap(12).children(|ui| {
        switch_option(ui, cfg, opt_w, "默认展开思考块", true);
        switch_option(ui, cfg, opt_w, "选中文字时显示操作浮窗", true);
        segmented_option(ui, cfg, opt_w, "发送按键", &[("Enter", true), ("Ctrl/Cmd+Enter", false)]);
        segmented_option(ui, cfg, opt_w, "引导消息", &[("逐条送达", true), ("一次全部送达", false)]);
        segmented_option(ui, cfg, opt_w, "后续消息", &[("逐条送达", false), ("一次全部送达", true)]);
    });
}

pub fn general_prompt(ui: &mut Ui<'_>, cfg: &mut CfgState, col_w: i32, opt_w: i32) {
    section_title(ui, "提示");
    ui.column().w(opt_w).gap(12).children(|ui| {
        switch_option(ui, cfg, opt_w, "缓存未命中", true);
        switch_option(ui, cfg, opt_w, "缓存预热", true);
        switch_option(ui, cfg, opt_w, "压缩费用", true);
        switch_option(ui, cfg, opt_w, "推理被丢弃", true);
    });
    ui.column().w_fill().mt(6).children(|ui| {
        ui.text("pi 在对话中显示的提示：回复重新计费了大部分提示缓存、缓存预热和压缩的费用，以及推理被丢弃。")
            .text_size(11).line_height(16.5).text_color(c(theme::DIM()));
    });
    let _ = col_w;
}

pub fn general_sidebar(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32) {
    section_title(ui, "侧边栏");
    ui.row().w(opt_w).h(34).gap(16).items_center().justify_between().children(|ui| {
        ui.text("文件浏览器").text_size(12).text_color(c(theme::TEXT()));
        segmented(ui, cfg, "文件浏览器", &[("会话下方", true), ("单独标签页", false)]);
    });
    ui.row().w_fill().mt(6).children(|ui| {
        ui.text("手机上始终用标签页切换。").text_size(11).line_height(16.5)
            .text_color(c(theme::DIM()));
    });
}

pub fn general_tools(ui: &mut Ui<'_>, cfg: &mut CfgState) {
    section_title(ui, "内置工具");
    section_desc(ui, "工具菜单选 configured 时，新会话启用这些工具。保存到全局 defaultTools。");
    ui.row().gap(3).p(3).rounded(6).border(1, c(theme::BORDER())).children(|ui| {
        for (name, checked) in [
            ("read", true), ("grep", true), ("find", true), ("ls", true),
            ("edit", false), ("write", false), ("bash", false),
        ] {
            let key = format!("general:tool:{name}");
            let on = cfg.toggle(&key, checked);
            let row = ui.row().h(26).px(10).rounded(4).items_center().justify_center();
            let row = if on { row.bg(c(theme::SELECTED())) }
                else { row.hover(|s| s.bg(c(theme::HOVER()))) };
            let (_, resp) = row.children_with_response(|ui| {
                if on {
                    ui.text(name).text_size(12).font_semibold().text_color(c(theme::ACCENT()));
                } else {
                    ui.text(name).text_size(12).text_color(c(theme::MUTED()));
                }
            });
            ptr(ui, &resp); if resp.clicked() { cfg.flip(&key, checked); }
        }
    });
}

pub fn general_proxy(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32) {
    ui.row().w(opt_w).h(28).items_center().justify_between().children(|ui| {
        ui.text("网络代理").text_size(13).font_bold().line_height(19.5)
            .text_color(c(theme::TEXT()));
        let key = "general:网络代理";
        if toggle_switch(ui, cfg.toggle(key, false)) { cfg.flip(key, false); }
    });
}

pub fn general_push(ui: &mut Ui<'_>, opt_w: i32) {
    section_title(ui, "后台推送");
    ui.row().w(opt_w).px(10).gap(6).items_center().children(|ui| {
        ui.column().w_fill().children(|ui| {
            ui.text("会话在后台完成时发送通知。iPhone 需先将本站添加到主屏幕（iOS 16.4+）。")
                .text_size(12).line_height(18).text_color(c(theme::MUTED()));
        });
        config_button(ui, "注册推送", 0, true, 66);
    });
}

pub fn general_lang(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32) {
    section_title(ui, "语言");
    ui.column().w(opt_w).gap(3).children(|ui| {
        for (i, (name, code, def_selected)) in [
            ("English", "en", false),
            ("简体中文", "zh-CN", true),
            ("繁體中文", "zh-TW", false),
            ("한국어", "ko", false),
            ("Русский", "ru", false),
        ].iter().enumerate() {
            let (name, code) = (*name, *code);
            let selected = cfg.selected.get("语言").copied()
                .unwrap_or(if *def_selected { i } else { usize::MAX }) == i;
            let row = ui.row().w(opt_w).h(44).pl(36).pr(10).gap(10)
                .items_center().justify_between().rounded(5);
            let row = if selected { row.bg(c(theme::SELECTED())) }
                else { row.hover(|s| s.bg(c(theme::HOVER()))) };
            let (_, resp) = row.children_with_response(|ui| {
                ui.text(name).text_size(12).text_color(c(theme::TEXT()));
                ui.text(code).text_size(10).mono().text_color(c(theme::MUTED()));
            });
            ptr(ui, &resp); if resp.clicked() { cfg.selected.insert("语言", i); }
        }
    });
}

/// Read a JSONC config file as serde_json::Value (comments/trailing commas ok).
fn read_jsonc_value(path: &str) -> Result<serde_json::Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    // Direct parse first: jsonc-to-json mangles some pretty JSON whose
    // strings contain // (observed: dropped comma after nested object).
    if let Ok(v) = serde_json::from_str(&text) { return Ok(v); }
    let json = jsonc_to_json::jsonc_to_json(&text);
    serde_json::from_str(&json).map_err(|e| e.to_string())
}

fn write_json_value(path: &str, v: &serde_json::Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    std::fs::write(path, text + "\n").map_err(|e| e.to_string())
}

/// Save model provider fields back to models.json (first provider).
/// Preserves all other fields/models; masked apiKey is left untouched.
pub fn save_models(cfg: &CfgState) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) {
        Ok(v) => v,
        Err(e) => return format!("保存失败：{e}"),
    };
    let Some(providers) = v.get_mut("providers").and_then(|p| p.as_object_mut()) else {
        return "保存失败：models.json 无 providers".to_string();
    };
    let Some((_name, prov)) = providers.iter_mut().next() else {
        return "保存失败：无 provider".to_string();
    };
    let Some(obj) = prov.as_object_mut() else {
        return "保存失败：provider 不是对象".to_string();
    };
    if let Some(base) = cfg.texts.get("model:provider:Base URL") {
        if !base.is_empty() { obj.insert("baseUrl".into(), serde_json::Value::String(base.clone())); }
    }
    if let Some(key) = cfg.texts.get("model:provider:API Key") {
        if !key.is_empty() && !key.chars().all(|c| c == '•') {
            obj.insert("apiKey".into(), serde_json::Value::String(key.clone()));
        }
    }
    let nheaders = cfg.values.get("model:headers").copied().unwrap_or(0.0) as usize;
    if nheaders > 0 {
        let mut headers = serde_json::Map::new();
        for hi in 0..nheaders {
            let k = cfg.texts.get(&format!("model:header:{hi}:key")).cloned().unwrap_or_default();
            let val = cfg.texts.get(&format!("model:header:{hi}:value")).cloned().unwrap_or_default();
            if !k.is_empty() { headers.insert(k, serde_json::Value::String(val)); }
        }
        obj.insert("headers".into(), serde_json::Value::Object(headers));
    }
    match write_json_value(&path, &v) {
        Ok(()) => "已保存到 models.json".to_string(),
        Err(e) => format!("保存失败：{e}"),
    }
}

/// Save MCP server url/enabled back to mcp.json; preserves other fields.
pub fn save_mcp(cfg: &CfgState) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/mcp.json");
    let mut v = match read_jsonc_value(&path) {
        Ok(v) => v,
        Err(e) => return format!("保存失败：{e}"),
    };
    let Some(servers) = v.get_mut("mcpServers").and_then(|p| p.as_object_mut()) else {
        return "保存失败：mcp.json 无 mcpServers".to_string();
    };
    for (name, srv) in servers.iter_mut() {
        let Some(obj) = srv.as_object_mut() else { continue };
        if let Some(url) = cfg.texts.get(&format!("mcp:{name}:url")) {
            if !url.is_empty() { obj.insert("url".into(), serde_json::Value::String(url.clone())); }
        }
        if let Some(on) = cfg.toggles.get(&format!("mcp:{name}:enabled")) {
            obj.insert("enabled".into(), serde_json::Value::Bool(*on));
        }
    }
    match write_json_value(&path, &v) {
        Ok(()) => "已保存到 mcp.json".to_string(),
        Err(e) => format!("保存失败：{e}"),
    }
}

/// Remove one MCP server from mcp.json.
pub fn remove_mcp(name: &str) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/mcp.json");
    let mut v = match read_jsonc_value(&path) {
        Ok(v) => v,
        Err(e) => return format!("移除失败：{e}"),
    };
    let Some(servers) = v.get_mut("mcpServers").and_then(|p| p.as_object_mut()) else {
        return "移除失败：mcp.json 无 mcpServers".to_string();
    };
    if servers.remove(name).is_none() {
        return format!("移除失败：无 {name}");
    }
    match write_json_value(&path, &v) {
        Ok(()) => format!("已移除 {name}"),
        Err(e) => format!("移除失败：{e}"),
    }
}


/// Fetch model ids into cfg for the import checklist.
pub fn fetch_models_into(cfg: &mut CfgState, base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    if base.is_empty() { return "导入失败：Base URL 为空".to_string(); }
    let url = format!("{base}/models");
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(8)))
        .build().into();
    match agent.get(&url).call() {
        Ok(mut resp) => match resp.body_mut().read_to_string() {
            Ok(text) => {
                let ids: Vec<String> = serde_json::from_str::<serde_json::Value>(&text).ok()
                    .and_then(|v| v.get("data").and_then(|d| d.as_array()).cloned())
                    .unwrap_or_default().iter()
                    .filter_map(|m| m.get("id").and_then(|i| i.as_str()).map(|s| s.to_string()))
                    .collect();
                if ids.is_empty() { return format!("导入失败：响应无模型（{url}）"); }
                let n = ids.len();
                cfg.texts.insert("model:import:list".into(), ids.join("\n"));
                format!("已获取 {n} 个模型")
            }
            Err(e) => format!("导入失败：{e}"),
        },
        Err(e) => format!("导入失败：{e}"),
    }
}

/// Existing model ids of first provider (for 已添加 marking).
pub fn existing_model_ids() -> Vec<String> {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let Ok(v) = read_jsonc_value(&path) else { return Vec::new() };
    let Some(providers) = v.get("providers").and_then(|p| p.as_object()) else { return Vec::new() };
    let Some((_n, prov)) = providers.iter().next() else { return Vec::new() };
    prov.get("models").and_then(|m| m.as_array()).map(|a| a.iter()
        .filter_map(|m| m.get("id").and_then(|i| i.as_str()).map(|s| s.to_string())).collect())
        .unwrap_or_default()
}

/// Append checked import models to first provider's models array.
pub fn add_selected_models(cfg: &CfgState) -> String {
    let list = cfg.texts.get("model:import:list").cloned().unwrap_or_default();
    let picked: Vec<String> = list.lines()
        .filter(|id| cfg.toggles.get(&format!("import:{id}")).copied().unwrap_or(false))
        .map(|s| s.to_string()).collect();
    if picked.is_empty() { return "未选择模型".to_string(); }
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) { Ok(v) => v, Err(e) => return format!("添加失败：{e}") };
    let Some(providers) = v.get_mut("providers").and_then(|p| p.as_object_mut()) else {
        return "添加失败：无 providers".to_string();
    };
    let Some((_n, prov)) = providers.iter_mut().next() else { return "添加失败：无 provider".to_string() };
    let Some(obj) = prov.as_object_mut() else { return "添加失败：provider 不是对象".to_string() };
    let models = obj.entry("models".to_string())
        .or_insert_with(|| serde_json::Value::Array(Vec::new()));
    let Some(arr) = models.as_array_mut() else { return "添加失败：models 不是数组".to_string() };
    let existing: Vec<String> = arr.iter()
        .filter_map(|m| m.get("id").and_then(|i| i.as_str()).map(|s| s.to_string())).collect();
    let mut added = 0;
    for id in &picked {
        if !existing.contains(id) {
            arr.push(serde_json::json!({"id": id}));
            added += 1;
        }
    }
    match write_json_value(&path, &v) {
        Ok(()) => format!("已添加 {added} 个模型"),
        Err(e) => format!("添加失败：{e}"),
    }
}

#[cfg(test)]
mod save_tests {
    use super::*;
    #[test]
    fn save_models_and_mcp_isolated() {
        let dir = std::env::temp_dir().join("pi-cpui-save-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("models.json"),
            r#"{"providers":{"iso":{"baseUrl":"http://old/v1","apiKey":"keep-me","api":"openai-completions","models":[{"id":"m1"}]}}}"#).unwrap();
        std::fs::write(dir.join("mcp.json"),
            r#"{"mcpServers":{"iso-mcp":{"url":"http://old/mcp","enabled":true},"gone":{"url":"http://x"}}}"#).unwrap();
        std::env::set_var("PI_CPUI_AGENT_DIR", &dir);
        let mut cfg = CfgState::default();
        cfg.texts.insert("model:provider:Base URL".into(), "http://new/v1".into());
        cfg.texts.insert("model:provider:API Key".into(), "••••••".into());
        cfg.values.insert("model:headers", 1.0);
        cfg.texts.insert("model:header:0:key".into(), "X-Test".into());
        cfg.texts.insert("model:header:0:value".into(), "1".into());
        assert_eq!(save_models(&cfg), "已保存到 models.json");
        let v = read_jsonc_value(dir.join("models.json").to_str().unwrap()).unwrap();
        let p = &v["providers"]["iso"];
        assert_eq!(p["baseUrl"], "http://new/v1");
        assert_eq!(p["apiKey"], "keep-me");
        assert_eq!(p["headers"]["X-Test"], "1");
        assert_eq!(p["models"][0]["id"], "m1");
        cfg.texts.insert("mcp:iso-mcp:url".into(), "http://new/mcp".into());
        cfg.toggles.insert("mcp:iso-mcp:enabled".into(), false);
        assert_eq!(save_mcp(&cfg), "已保存到 mcp.json");
        assert_eq!(remove_mcp("gone"), "已移除 gone");
        let v = read_jsonc_value(dir.join("mcp.json").to_str().unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["iso-mcp"]["url"], "http://new/mcp");
        assert_eq!(v["mcpServers"]["iso-mcp"]["enabled"], false);
        assert!(v["mcpServers"].get("gone").is_none());
        cfg.texts.insert("model:import:list".into(), "m1\nm2".into());
        cfg.toggles.insert("import:m1".into(), true);
        cfg.toggles.insert("import:m2".into(), true);
        assert_eq!(add_selected_models(&cfg), "已添加 1 个模型");
        assert_eq!(existing_model_ids(), vec!["m1".to_string(), "m2".to_string()]);
        std::env::remove_var("PI_CPUI_AGENT_DIR");
    }
}
