//! pi-cpui: pi-web core agent UI in native CPUI rendering.
//! Frontend first, aligned to docs/目标界面.md. No real agent yet.

use cpui::{Appearance, Options};
use pi_cpui::app::Shell;

fn main() -> Result<(), cpui::Error> {
    let options = Options::new("pi-cpui")
        .size(1600, 1000)
        .appearance(Appearance::Dark)
        .fonts(pi_cpui::fonts::font_set());
    cpui::run(options, Shell::default())
}
