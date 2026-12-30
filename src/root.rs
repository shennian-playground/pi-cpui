//! pi-cpui library: shell, views, model, markdown, theme.
//! The binary is a thin runner; examples/shot.rs renders offscreen
//! for quantitative comparison against pi-web captures.

#![allow(special_module_name)]

pub mod app;
pub mod clipboard;
pub mod http;
pub mod fonts;
pub mod icons;
pub mod geom;
pub mod svg_path;
pub mod components;
#[allow(special_module_name)]
pub mod lib;
pub mod config_watch;
pub mod file_cache;
pub mod frame_log;
pub mod markdown;
pub mod model;
pub mod theme;
pub mod ui;
pub mod tokens;
pub mod view;
pub mod hooks;
pub mod app_routes;
pub mod terminal;


/// Agent config dir: PI_CPUI_AGENT_DIR overrides ~/.pi/agent so tests
/// run against an isolated copy and never touch the real config.
pub fn agent_dir() -> String {
    if let Ok(d) = std::env::var("PI_CPUI_AGENT_DIR") {
        if !d.is_empty() { return d; }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    format!("{home}/.pi/agent")
}
