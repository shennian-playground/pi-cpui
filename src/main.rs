//! pi-cpui: pi-web core agent UI in native CPUI rendering.
//! Frontend first, aligned to docs/目标界面.md. No real agent yet.

use cpui::{Appearance, Options};
use pi_cpui::app::Shell;

fn main() -> Result<(), cpui::Error> {
    let t = std::time::Instant::now();
    let fonts = pi_cpui::fonts::font_set();
    pi_cpui::frame_log::startup("fonts", t.elapsed());
    let options = Options::new("pi-cpui")
        .size(1600, 1000)
        .appearance(Appearance::Dark)
        .fonts(fonts);
    let t = std::time::Instant::now();
    let shell = Shell::default();
    pi_cpui::frame_log::startup("shell_default", t.elapsed());
    cpui::run(options, shell)
}
