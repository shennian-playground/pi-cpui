//! Settings pages beyond Models: Skills / Agents / Plugins / MCP
//! (settings.css config-* + agents-* + mcp-* classes; components
//! AgentsConfig.tsx / PluginsConfig.tsx / McpConfig.tsx).

use cpui::Ui;

use crate::ui::config_button;
use crate::theme::{self, c};
pub use crate::ui::{checkbox_row, checked_switch, field_box, field_label, group_label, hover_is, ptr, scope_tag, section_desc, section_title, set_hover, status_dot, toggle_switch, txt, unchecked_switch, sidebar_item};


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
        let json = self.to_json();
        crate::config_watch::note_saved(&json);
        let _ = std::fs::write(Self::path(), json);
    }
    pub fn load() -> Self {
        let mut cfg = Self::default();
        let Ok(text) = std::fs::read_to_string(Self::path()) else { return cfg };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return cfg };
        if let Some(t) = v.get("theme").and_then(|x| x.as_str()) {
            cfg.theme_name = match t {
                "浅色" => "浅色", "跟随系统" => "跟随系统",
                "雾青" => "雾青", "丁香" => "丁香", "暖沙" => "暖沙", "蔷薇" => "蔷薇",
                "松夜" => "松夜", "暮紫" => "暮紫", "余烬" => "余烬", "岩蓝" => "岩蓝",
                "高对比浅色" => "高对比浅色", "高对比深色" => "高对比深色",
                "Zenburn" => "Zenburn", _ => "深色",
            };
            if cfg.theme_name == "跟随系统" { crate::theme::set_dark(crate::theme::system_dark()); } else { crate::theme::set_theme(cfg.theme_name); }
        }
        if let Some(sec) = v.get("section").and_then(|x| x.as_str()) {
            // SettingsSection values (settings_panel translation); Chinese
            // labels from older saves still read.
            use super::settings_panel::SettingsSection as SS;
            cfg.section = match SS::from_str(sec) {
                Some(SS::Models) => "模型",
                Some(SS::Skills) => "技能",
                Some(SS::Agents) => "子代理",
                Some(SS::Plugins) => "插件",
                Some(SS::Mcp) => "MCP",
                Some(SS::General) => "设置",
                None => match sec { "模型"=>"模型","技能"=>"技能","子代理"=>"子代理","插件"=>"插件","MCP"=>"MCP",_=>"设置" },
            };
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















struct McpServerRow {
    name: String,
    enabled: bool,
    direct: bool,
    url: String,
    path: String,
    header_names: Vec<String>,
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
                let header_names = match o.and_then(|m| m.get("headers")) {
                    Some(SV::Object(h)) => h.keys().cloned().collect(),
                    _ => Vec::new(),
                };
                out.push(McpServerRow {
                    name: name.clone(),
                    enabled,
                    direct,
                    url: get("url"),
                    path: "~/.pi/agent/mcp.json".to_string(),
                    header_names,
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
                                ui.text_input(v).unframed().w_fill().small();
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

/// Disabled input look (AgentsConfig disabledInputStyle): bg-panel, border,
/// 12px text-dim, padding 0 10 (web 0 9 + 1px border).
fn readonly_field(ui: &mut Ui<'_>, value: &str, h: i32) {
    ui.row().w_fill().h(h).px(10).items_center().rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
        .children(|ui| {
            ui.text(value).text_size(12).truncate().text_color(c(theme::DIM()));
        });
}

/// Disabled textarea (padding 9 + border, line-height 1.5 at 12px).
fn readonly_area(ui: &mut Ui<'_>, value: &str, h: i32) {
    ui.row().w_fill().h(h).pl(10).pt(11).pr(10).pb(10).rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::PANEL()))
        .items_start().children(|ui| {
            ui.text(value).text_size(12).line_height(18.0).text_color(c(theme::DIM()));
        });
}

fn edit_field(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &str, h: i32, mono: bool, initial: &str) {
    let val = cfg.texts.entry(key.to_string()).or_insert_with(|| initial.to_string());
    crate::ui::text_field(ui, val, h, mono);
}
fn edit_area(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &str, h: i32, initial: &str) {
    let val = cfg.texts.entry(key.to_string()).or_insert_with(|| initial.to_string());
    crate::ui::text_area(ui, val, h);
}

pub fn select_box(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &'static str,
                  options: &[&'static str], width: i32) {
    select_box_dir(ui, cfg, key, options, width, false)
}
pub fn select_box_dir(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &'static str,
                  options: &[&'static str], width: i32, up: bool) {
    let cur = cfg.choices.get(key).copied().unwrap_or(0).min(options.len() - 1);
    let open = cfg.open_select == Some(key);
    match crate::ui::select_disabled(ui, width, options, cur, open, up, options.len() <= 1) {
        crate::ui::SelectAction::Toggle => {
            cfg.open_select = if open { None } else { Some(key) };
        }
        crate::ui::SelectAction::Pick(i) => {
            cfg.choices.insert(key, i);
            cfg.open_select = None;
        }
        crate::ui::SelectAction::None => {}
    }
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
                // skills_config scope grouping: these are user skills.
                group_label(ui, match super::skills_config::source_label(Some("user"), None) {
                    super::skills_config::SkillScope::Global => "全局",
                    super::skills_config::SkillScope::Project => "项目",
                    super::skills_config::SkillScope::Path => "路径",
                });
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


pub fn mcp_sign_in(name: &str) -> String {
    // Web flow: POST /api/mcp/sign-in {scope,name} -> flow {phase,authorizationUrl}.
    // CPUI talks to the local pi-web server (same machine); tokens land in
    // mcp-auth.json server-side, never in mcp.json.
    let base = std::env::var("PI_CPUI_WEB_URL").unwrap_or_else(|_| "http://127.0.0.1:30141".to_string());
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(10))).build().into();
    let body = serde_json::json!({"scope": "global", "name": name}).to_string();
    match agent.post(&format!("{base}/api/mcp/sign-in"))
        .header("content-type", "application/json").send(body.as_str()) {
        Ok(mut resp) => {
            let text = resp.body_mut().read_to_string().unwrap_or_default();
            let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
            if let Some(url) = v.get("authorizationUrl").and_then(|u| u.as_str()) {
                let _ = std::process::Command::new("xdg-open").arg(url).spawn();
                if let Some(fid) = v.get("flowId").and_then(|u| u.as_str()) {
                    let base2 = base.clone(); let fid = fid.to_string();
                    std::thread::spawn(move || {
                        let a: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(5))).build().into();
                        for _ in 0..60 { std::thread::sleep(std::time::Duration::from_secs(2));
                            if let Ok(mut r) = a.get(&format!("{base2}/api/mcp/sign-in/{fid}")).call() {
                                let t = r.body_mut().read_to_string().unwrap_or_default();
                                if t.contains("done") || t.contains("error") || t.contains("expired") { break; } } }
                    });
                }
                format!("已打开 {name} 登录页，授权后自动完成")
            } else if let Some(err) = v.get("error").and_then(|u| u.as_str()) {
                format!("登录失败：{err}")
            } else {
                format!("登录 {name}：{}", v.get("phase").and_then(|u| u.as_str()).unwrap_or("已启动"))
            }
        }
        Err(e) => format!("登录失败（pi-web 未运行？）：{e}"),
    }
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
            let (_, fresp) = ui.column().w_fill().gap(5).children_with_response(|ui| {
                field_label(ui, "子代理 ID");
                ui.row().w_fill().h(34).items_center().children(|ui| {
                    ui.text(pid).text_size(12).mono().text_color(c(theme::TEXT()));
                });
            });
            crate::geom::record_first("cfg_field", fresp.rect());
            ui.column().w_fill().gap(5).children(|ui| {
                field_label(ui, "显示名称");
                // Built-in profile: web renders these inputs disabled
                // (disabledInputStyle: bg-panel, text-dim, cursor default).
                readonly_field(ui, pname, 34);
            });
        });
        ui.column().w_fill().gap(5).children(|ui| {
            field_label(ui, "描述");
            // BUILTIN_PROFILES explore (lib/subagents.ts).
            readonly_field(ui, pdesc, 34);
        });
        ui.column().w_fill().gap(5).children(|ui| {
            field_label(ui, "系统指令");
            readonly_area(ui, pprompt, 195);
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

pub fn plugins_detail(ui: &mut Ui<'_>, cfg: &mut CfgState) {
    let exts = extensions_list();
    let (name, path) = exts.get(cfg.sel("插件")).or_else(|| exts.first()).cloned()
        .unwrap_or_else(|| ("（没有插件）".to_string(), String::new()));
    ui.column().w_fill().gap(16).children(|ui| {
        let (_, dh) = ui.row().w_fill().h(28).gap(12).items_center().children_with_response(|ui| {
            scope_tag(ui, "全局", false);
            // status_color (plugins_config translation): loaded accent,
            // disabled dim.
            let status = if cfg.toggle(&format!("plugin:{name}:enabled"), true) {
                "loaded"
            } else { "disabled" };
            let dot = match super::plugins_config::status_color(status) {
                "var(--accent)" => theme::ACCENT(),
                "var(--warning)" => theme::AMBER(),
                "var(--danger)" => theme::DANGER(),
                _ => theme::DIM(),
            };
            ui.column().w(7).h(7).rounded(4).bg(c(dot)).children(|_| {});
            ui.text(name.clone()).text_size(14).font_semibold().truncate()
                .text_color(c(theme::TEXT()));
            ui.spacer();
            let key = format!("plugin:{name}:enabled");
            if toggle_switch(ui, cfg.toggle(&key, true)) { cfg.flip(&key, true); }
            let (_, dresp) = ui.row().h(28).px(9).rounded(5).border(1, c(theme::BORDER()))
                .items_center().justify_center().hover(|s| s.bg(c(theme::HOVER())))
                .children_with_response(|ui| { ui.text("删除").text_size(11).text_color(c(theme::MUTED())); });
            ptr(ui, &dresp);
            if dresp.clicked() { cfg.notice = delete_plugin(cfg); }
        });
        crate::geom::record("cfg_detail_header", dh.rect());
        for (label, value, mono) in [
            ("状态", if cfg.toggle(&format!("plugin:{name}:enabled"), true) {
                "已加载".to_string()
            } else { "已禁用".to_string() }, false),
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

pub fn list_action(section: &str, cfg: &mut CfgState) -> String {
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
        "模型" => super::settings_save::add_provider(cfg),
        "插件" => add_plugin(cfg),
        "MCP" => super::settings_save::add_mcp(cfg),
        _ => format!("{section}：需写回本体文件，等确认"),
    }
}

pub fn create_agent_copy(pid: &str, pname: &str, pdesc: &str, pprompt: &str, ptools: &[&str]) -> String {
    // Web 创建副本: writes ~/.pi/agent/agents/<pid>-copy.md (frontmatter+prompt),
    // detail switches to it. We write the same file; sidebar listing of custom
    // agents is still pending, so report the path.
    let agent = crate::agent_dir();
    let dir = format!("{agent}/agents");
    // duplicate_profile_name (agents_config translation): -copy, then -copy-2…
    // against existing agent files, never overwriting an earlier copy.
    let existing: Vec<String> = std::fs::read_dir(&dir)
        .map(|rd| rd.flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|n| n.strip_suffix(".md").map(str::to_string))
            .collect())
        .unwrap_or_default();
    let refs: Vec<&str> = existing.iter().map(String::as_str).collect();
    let copy_name = super::agents_config::duplicate_profile_name(pid, &refs);
    let path = format!("{dir}/{copy_name}.md");
    let tools = ptools.join(", ");
    let body = format!("---\nname: {copy_name}\ndescription: {pdesc}\ntools: [{tools}]\n---\n\n{pprompt}\n");
    let _ = pname;
    match std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, body)) {
        Ok(_) => format!("已创建副本 ~/.pi/agent/agents/{copy_name}.md"),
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
                Ok(_) => format!("已连接（{}ms）", t.elapsed().as_millis()),
                Err(e) => format!("未能连接：{e}"),
            }
        }
        None => "未能连接：无法解析地址".to_string(),
    }
}

pub const MCP_LISTING_TIMEOUT_MS: u64 = super::project_trust_dialog::MCP_LISTING_TIMEOUT_MS;
pub const OAUTH_PASTE_CAN_SUBMIT: fn(bool, &str) -> bool = super::oauth_paste_panel::oauth_paste_can_submit;
pub fn mcp_detail(ui: &mut Ui<'_>, cfg: &mut CfgState, selected_path: &str, session_cwd: &str) {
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
    let (name, url, path, enabled, direct, header_names) = match sel {
        Some(s) => (s.name.clone(), s.url.clone(), s.path.clone(), s.enabled, s.direct, s.header_names.clone()),
        None => ("（未配置 MCP）".to_string(), String::new(), String::new(), false, false, Vec::new()),
    };
    // mcp_sign_in_row_kind (mcp_sign_in_comp translation): own Authorization
    // header => no sign-in row at all.
    let sign_in_hidden = {
        use super::mcp_config_helpers::McpScope;
        let mut srv = super::mcp_sign_in_comp::McpSignInServer::new(McpScope::Global, &name, false);
        srv.header_names = header_names;
        matches!(super::mcp_sign_in_comp::mcp_sign_in_row_kind(&srv),
            super::mcp_sign_in_comp::McpSignInRowKind::Hidden)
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
                    // 60 s undo window (McpConfig.tsx McpUndoNotice).
                    let undo_fresh = super::settings_save::MCP_UNDO.lock().unwrap()
                        .as_ref()
                        .map(|(_, _, at)| at.elapsed().as_millis()
                            <= super::settings_save::MCP_UNDO_WINDOW_MS as u128)
                        .unwrap_or(false);
                    if undo_fresh && config_button(ui, "撤销移除", 1, true, 66) {
                        cfg.notice = super::settings_save::undo_remove_mcp();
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
                    // McpStatusRow: a test's state word + summary; else the
                    // session's own report (state word + where/when it saw it),
                    // else `mcp.test.never` ("尚未测试。").
                    let test_status = cfg.texts.get(&format!("mcp:{name}:status"))
                        .map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
                    if let Some(status) = test_status {
                        ui.text(status).text_size(12).font_semibold().line_height(17.4)
                            .text_color(c(theme::ACCENT()));
                    } else {
                        let state = if selected_path.is_empty() {
                            None
                        } else {
                            crate::lib::pi_rpc_events::mcp_session_states(selected_path).get(&name).cloned()
                        };
                        if let Some(st) = state {
                            let (word, color) = if st.connected {
                                ("已在会话中连接", theme::ACCENT())
                            } else {
                                ("正在会话中连接", theme::DIM())
                            };
                            ui.text(word).text_size(12).font_semibold().line_height(17.4)
                                .text_color(c(color));
                            // "{path} 中的一个会话于 {time} 连接了它。"
                            let hhmm = {
                                let secs = (st.timestamp_ms / 1000) as i64;
                                time::OffsetDateTime::from_unix_timestamp(secs).ok().map(|t| {
                                    let local = time::UtcOffset::local_offset_at(t)
                                        .map(|o| t.to_offset(o))
                                        .unwrap_or(t);
                                    format!("{:02}:{:02}", local.hour(), local.minute())
                                }).unwrap_or_default()
                            };
                            let cwd = if session_cwd.is_empty() { "/tmp".to_string() } else { session_cwd.to_string() };
                            let line = if st.connected {
                                format!("{cwd} 中的一个会话于 {hhmm} 连接了它。")
                            } else {
                                format!("{cwd} 中的一个会话于 {hhmm} 开始连接它。")
                            };
                            ui.text(line).text_size(12).line_height(18.0).truncate()
                                .text_color(c(theme::MUTED()));
                        } else {
                            ui.text("尚未测试。").text_size(12).line_height(18.0)
                                .text_color(c(theme::DIM()));
                        }
                    }
                });
            });
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("URL").text_size(12).line_height(17.4).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().children(|ui| {
                    // ConfigDetailGridRow tone="plain" mono .mcp-config-code:
                    // plain text, 11px mono, not an input (McpConfig.tsx:1571).
                    let val = cfg.texts.entry(format!("mcp:{name}:url")).or_insert_with(|| url.clone());
                    ui.text(val.as_str()).text_size(11).mono().line_height(17.4)
                        .text_color(c(theme::TEXT()));
                });
            });
            if !sign_in_hidden {
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("登录").text_size(12).line_height(17.4).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().gap(4).children(|ui| {
                    ui.text("未登录。").text_size(12).line_height(18.0).text_color(c(theme::TEXT()));
                    if config_button(ui, "登录", 2, true, 44) {
                        cfg.notice = mcp_sign_in(&name);
                    }
                });
            });
            }
            ui.row().w_fill().gap(14).items_start().children(|ui| {
                ui.column().w(130).children(|ui| {
                    ui.text("工具").text_size(12).line_height(17.4).text_color(c(theme::DIM()));
                });
                ui.column().w_fill().gap(4).children(|ui| {
                    // McpConfig exposure select: codemode default, direct
                    // only when exposure:"direct" (seed choice once).
                    let exp_key: &'static str = Box::leak(format!("mcp:{name}:exposure").into_boxed_str());
                    cfg.choices.entry(exp_key).or_insert(if direct { 1 } else { 0 });
                    select_box(ui, cfg, exp_key,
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
    // Directory scans (extensions/skills) run once per frame while the
    // settings dialog is open; memo them by the directory mtimes.
    let stamp = |dir: &str| std::fs::metadata(dir).and_then(|m| m.modified()).ok();
    let key = (stamp(&format!("{}/extensions", crate::agent_dir())),
               stamp(&format!("{}/skills", crate::agent_dir())));
    thread_local! {
        static SUMMARY_CACHE: std::cell::RefCell<Option<((Option<std::time::SystemTime>, Option<std::time::SystemTime>), String, String)>> =
            const { std::cell::RefCell::new(None) };
    }
    let cached = SUMMARY_CACHE.with(|c| {
        let g = c.borrow();
        g.as_ref().and_then(|(k, sec, out)| (*k == key && sec == section).then(|| out.clone()))
    });
    if let Some(out) = cached {
        return Some(out);
    }
    let out = match section {
        // totalsSummary (PluginsConfig.tsx): extensions, skills, prompts,
        // themes joined by " · "; skills from the on-disk list, prompts/themes
        // are pi's optional resource kinds (none here).
        "插件" => { let sep = super::plugins_config::SUMMARY_SEPARATOR; Some(format!("{}扩展{sep}{}技能{sep}0提示词{sep}0主题", extensions_list().len(), skills_list().len())) }
        "MCP" => {
            let servers = mcp_servers();
            let on = servers.iter().filter(|s| s.enabled).count();
            Some(format!("已开启 {}/{} 个服务器", on, servers.len()))
        }
        _ => None,
    };
    if let Some(out) = &out {
        SUMMARY_CACHE.with(|c| *c.borrow_mut() = Some((key, section.to_string(), out.clone())));
    }
    out
}

// ── General settings page (settings.css settings-general-*) ─────────────────




fn slider_row(ui: &mut Ui<'_>, cfg: &mut CfgState, key: &'static str, width: i32, pct: f32) {
    let pct = cfg.values.get(key).copied().unwrap_or(pct);
    if let Some(v) = crate::ui::slider(ui, width, pct) {
        cfg.values.insert(key, v);
    }
}

fn reset_button(ui: &mut Ui<'_>) -> bool {
    // settings-chat-reset ghost icon: Refresh 14, stroke 1.8, dim.
    crate::ui::icon_button_sw(ui, crate::icons::WebIcon::Refresh, 28, 5, super::font_settings::FONT_SETTINGS_ICON_SIZE, super::font_settings::FONT_SETTINGS_ICON_STROKE,
        theme::DIM(), theme::HOVER(), None)
}

fn serif_input(ui: &mut Ui<'_>, cfg: &mut CfgState, width: i32, h: i32, mono: bool, placeholder: &str) {
    let key = if mono { "font:mono" } else { "font:ui" };
    let val = cfg.texts.entry(key.to_string()).or_default();
    ui.row().w(width).h(h).px(8).rounded(5)
        .border(1, c(theme::BORDER())).bg(c(theme::PANEL())).items_center()
        .children(|ui| {
            let ti = ui.text_input(val).unframed().w_fill().placeholder(placeholder).small();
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
                    if reset_button(ui) {
                        cfg.texts.remove(if mono { "font:mono" } else { "font:ui" });
                        cfg.values.remove(if mono { "mono-weight" } else { "ui-weight" });
                    }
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
                // Web probe: range min 820 max 2000.
                format!("{}px", (820.0 + cfg.values.get(key).copied().unwrap_or(pct) * 1180.0).round() as i32)
            };
            ui.column().w(opt_w).gap(2).children(|ui| {
                ui.row().w(opt_w).h(28).gap(8).items_center().children(|ui| {
                    ui.text(label).text_size(12).truncate().text_color(c(theme::TEXT()));
                    ui.spacer();
                    ui.text(value.clone()).text_size(11).text_color(c(theme::MUTED()));
                    if reset_button(ui) { cfg.values.remove(key); }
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
                ptr(ui, &resp); if resp.clicked() {
                    cfg.selected.insert(leak_key(key), i);
                    // pi queue modes (SettingsPanel chooseQueueMode):
                    // steeringMode/followUpMode = one-at-a-time | all.
                    let mode = if i == 0 { "one-at-a-time" } else { "all" };
                    match key {
                        "引导消息" => write_pi_setting("steeringMode", serde_json::json!(mode)),
                        "后续消息" => write_pi_setting("followUpMode", serde_json::json!(mode)),
                        _ => {}
                    }
                }
            }
        });
}

/// Segmented keys are &'static literals at call sites; leak is a no-op
/// guard for the HashMap key type.
fn leak_key(key: &str) -> &'static str {
    // Every persisted key keeps its own name: mapping unknown keys to
    // one bucket silently ate sidebar-width/files-share/show-ignored/
    // files-collapsed on load (they all landed on "segmented").
    match key {
        "发送按键" => "发送按键", "引导消息" => "引导消息", "后续消息" => "后续消息",
        "文件浏览器" => "文件浏览器", "语言" => "语言",
        _ => Box::leak(key.to_string().into_boxed_str()),
    }
}

fn switch_option(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32, label: &str, checked: bool) {
    ui.row().w(opt_w).h(28).gap(16).items_center().justify_between().children(|ui| {
        ui.text(label).text_size(12).text_color(c(theme::TEXT()));
        let key = format!("general:{label}");
        if toggle_switch(ui, cfg.toggle(&key, checked)) {
            cfg.flip(&key, checked);
            // pi notices.* (transcript-notices NOTICE_SETTING_KEYS)
            let notice_key = match label {
                "缓存未命中" => Some("cacheMisses"),
                "缓存预热" => Some("cacheWarming"),
                "压缩费用" => Some("compactionCosts"),
                "推理被丢弃" => Some("reasoningDrops"),
                _ => None,
            };
            if let Some(nk) = notice_key {
                write_pi_notice(nk, cfg.toggle(&key, checked));
            }
        }
    });
}

fn segmented_option(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32, label: &'static str, options: &[(&str, bool)]) {
    ui.row().w(opt_w).h(34).gap(16).items_center().justify_between().children(|ui| {
        ui.text(label).text_size(12).text_color(c(theme::TEXT()));
        segmented(ui, cfg, label, options);
    });
}


/// Write one key into pi's settings.json ({agent}/settings.json),
/// preserving everything else. Used by queue modes / notices /
/// defaultTools / httpProxy so the toggles change real pi behavior.
pub fn write_pi_setting(key: &str, value: serde_json::Value) {
    let path = format!("{}/settings.json", crate::agent_dir());
    let mut root: serde_json::Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = root.as_object_mut() {
        if value.is_null() {
            obj.remove(key);
        } else {
            obj.insert(key.to_string(), value);
        }
    }
    if let Ok(text) = serde_json::to_string_pretty(&root) {
        let _ = std::fs::write(&path, text + "\n");
    }
}

pub fn write_pi_notice(key: &str, shown: bool) {
    let path = format!("{}/settings.json", crate::agent_dir());
    let mut root: serde_json::Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = root.as_object_mut() {
        let notices = obj.entry("notices".to_string()).or_insert_with(|| serde_json::json!({}));
        if let Some(n) = notices.as_object_mut() {
            n.insert(key.to_string(), serde_json::Value::Bool(shown));
        }
    }
    if let Ok(text) = serde_json::to_string_pretty(&root) {
        let _ = std::fs::write(&path, text + "\n");
    }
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
            ptr(ui, &resp); if resp.clicked() {
                cfg.flip(&key, checked);
                let tools: Vec<&str> = [
                    ("read", true), ("grep", true), ("find", true), ("ls", true),
                    ("edit", false), ("write", false), ("bash", false),
                ].iter()
                    .filter(|(n, d)| cfg.toggle(&format!("general:tool:{n}"), *d))
                    .map(|(n, _)| *n)
                    .collect();
                write_pi_setting("defaultTools", serde_json::json!(tools));
            }
        }
    });
}

pub fn general_proxy(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32) {
    ui.row().w(opt_w).h(28).items_center().justify_between().children(|ui| {
        ui.text("网络代理").text_size(13).font_bold().line_height(19.5)
            .text_color(c(theme::TEXT()));
        let key = "general:网络代理";
        if toggle_switch(ui, cfg.toggle(key, false)) {
            cfg.flip(key, false);
            if !cfg.toggle(key, false) {
                write_pi_setting("httpProxy", serde_json::Value::Null);
            } else if let Some(addr) = cfg.texts.get("httpProxy").filter(|a| !a.trim().is_empty()) {
                write_pi_setting("httpProxy", serde_json::json!(addr.trim()));
            }
        }
    });
    if cfg.toggle("general:网络代理", false) {
        // HttpProxyForm address field (placeholder from translation).
        let val = cfg.texts.entry("httpProxy".to_string()).or_default();
        ui.row().w(opt_w).px(10).children(|ui| {
            crate::ui::text_field(ui, val, 34, true);
        });
        ui.row().w(opt_w).px(10).children(|ui| {
            ui.text(super::http_proxy_form::HTTP_PROXY_PLACEHOLDER)
                .text_size(11).mono().text_color(c(theme::DIM()));
        });
    }
}

pub fn general_push(ui: &mut Ui<'_>, cfg: &mut CfgState, opt_w: i32) {
    section_title(ui, "后台推送");
    // Native equivalent of the web push registration: enabling it
    // turns on in-app GUI notifications when a session settles in
    // the background (same semantics, no browser push channel).
    let registered = cfg.toggle("general:push-registered", false);
    ui.row().w(opt_w).px(10).gap(6).items_center().children(|ui| {
        ui.column().w_fill().children(|ui| {
            ui.text("会话在后台完成时发送通知。iPhone 需先将本站添加到主屏幕（iOS 16.4+）。")
                .text_size(12).line_height(18).text_color(c(theme::MUTED()));
        });
        if config_button(ui, "注册推送", 0, true, 66) {
            cfg.flip("general:push-registered", false);
        }
    });
    if registered {
        ui.row().w(opt_w).px(10).children(|ui| {
            ui.text("✅ 推送已注册，后台通知就绪。")
                .text_size(12).text_color(c(theme::ACCENT()));
        });
    }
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
            ptr(ui, &resp); if resp.clicked() { cfg.selected.insert("语言", i); cfg.save(); }
        }
    });
}

pub use super::settings_save::*;

/// Add plugin-N.ts stub under extensions/, select it.
pub fn add_plugin(cfg: &mut CfgState) -> String {
    let agent = crate::agent_dir();
    let dir = format!("{agent}/extensions");
    let mut n = 1;
    while std::path::Path::new(&format!("{dir}/plugin-{n}.ts")).exists() { n += 1; }
    let path = format!("{dir}/plugin-{n}.ts");
    let body = "export default function (pi) {}
";
    match std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, body)) {
        Ok(_) => {
            let name = format!("plugin-{n}");
            if let Some(idx) = extensions_list().iter().position(|(nm, _)| nm == &name) {
                cfg.selected.insert("插件", idx);
            }
            format!("已添加插件 {name}")
        }
        Err(e) => format!("添加失败：{e}"),
    }
}

/// Delete selected plugin file/dir; selected clamps to neighbour.
pub fn delete_plugin(cfg: &mut CfgState) -> String {
    let exts = extensions_list();
    if exts.is_empty() { return "没有插件可删".to_string(); }
    let sel = cfg.sel("插件").min(exts.len() - 1);
    let (name, path) = exts[sel].clone();
    // Directory package entry path points inside; remove package dir.
    let agent = crate::agent_dir();
    let target = if path.starts_with(&format!("{agent}/extensions/")) {
        let rest = &path[agent.len() + 12..];
        match rest.split_once('/') {
            Some((top, _)) if std::path::Path::new(&format!("{agent}/extensions/{top}")).is_dir() =>
                format!("{agent}/extensions/{top}"),
            _ => path.clone(),
        }
    } else { path.clone() };
    let res = if std::path::Path::new(&target).is_dir() {
        std::fs::remove_dir_all(&target)
    } else { std::fs::remove_file(&target) };
    match res {
        Ok(_) => {
            let left = extensions_list().len();
            cfg.selected.insert("插件", if left == 0 { 0 } else { sel.min(left - 1) });
            format!("已删除插件 {name}")
        }
        Err(e) => format!("删除失败：{e}"),
    }
}
