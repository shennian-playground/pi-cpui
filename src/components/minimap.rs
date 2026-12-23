//! Message minimap column (visual placeholder, non-core).

use cpui::{IconName, Ui};

use crate::theme::{self, c};

pub fn minimap(ui: &mut Ui<'_>) {
    if ui.window_size().0 < 960.0 {
        return;
    }
    ui.column()
        .w(theme::MINIMAP_W)
        .h_fill()
        .py(16)
        .gap(18)
        .items_center()
        .children(|ui| {
            for _ in 0..14 {
                ui.column()
                    .w(6)
                    .h(6)
                    .rounded_full()
                    .bg(c(theme::DIM))
                    .children(|_| {});
            }
            ui.spacer();
            ui.icon(IconName::Lock).size(14).text_color(c(theme::AMBER));
        });
}
