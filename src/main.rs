//! pi-cpui: pi-web core agent UI in native CPUI rendering.
//! Frontend first, aligned to docs/目标界面.md. No real agent yet.

mod app;
mod markdown;
mod model;
mod theme;
mod view;

use cpui::{Appearance, Options};

fn main() -> Result<(), cpui::Error> {
    let options = Options::new("pi-cpui")
        .size(1600, 1000)
        .appearance(Appearance::Dark);
    cpui::run(options, app::Shell::default())
}
