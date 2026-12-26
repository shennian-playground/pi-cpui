//! pi-cpui library: shell, views, model, markdown, theme.
//! The binary is a thin runner; examples/shot.rs renders offscreen
//! for quantitative comparison against pi-web captures.

#![allow(special_module_name)]

pub mod app;
pub mod fonts;
pub mod icons;
pub mod geom;
pub mod svg_path;
pub mod components;
#[allow(special_module_name)]
pub mod lib;
pub mod markdown;
pub mod model;
pub mod theme;
pub mod tokens;
pub mod view;
pub mod hooks;
pub mod app_routes;
