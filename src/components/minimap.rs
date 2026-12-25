//! Message minimap column (visual placeholder, non-core).
//!
//! TODO(untranslated): this file has no pi-web counterpart — the source's
//! minimaps are components/ChatMinimap.tsx and components/MobileMinimap.tsx,
//! translated in chat_minimap.rs and mobile_minimap.rs. What is here is a
//! hand-drawn column of 14 dots plus a lock, not the source's rail: the node
//! layout, turn numbering and preview live in chat_minimap.rs. Reported to the
//! integration stage rather than guessed at.

use cpui::{IconName, Ui};

use crate::theme::{self, c};

/// The column is hidden below this window width (the source's `xl` cutoff of 960px).
pub const MINIMAP_MIN_WINDOW_WIDTH: f32 = 960.0;
/// The column's vertical padding and gap between markers.
pub const MINIMAP_PADDING_Y: f32 = 16.0;
pub const MINIMAP_GAP: f32 = 18.0;
/// The visual placeholder's fixed geometry: 14 dots of 6px and a 14px lock.
pub const MINIMAP_DOT_COUNT: usize = 14;
pub const MINIMAP_DOT_SIZE: f32 = 6.0;
pub const MINIMAP_LOCK_SIZE: f32 = 14.0;

/// Whether the visual placeholder column is laid out at `window_width`.
pub fn minimap_visible(window_width: f32) -> bool {
    window_width >= MINIMAP_MIN_WINDOW_WIDTH
}

pub fn minimap(ui: &mut Ui<'_>, turn_count: usize) {
    if !minimap_visible(ui.window_size().0) {
        return;
    }
    ui.column()
        .w(theme::MINIMAP_W)
        .h_fill()
        .py(MINIMAP_PADDING_Y)
        .gap(MINIMAP_GAP)
        .items_center()
        .children(|ui| {
            for _ in 0..turn_count.max(1) {
                ui.column()
                    .w(MINIMAP_DOT_SIZE)
                    .h(MINIMAP_DOT_SIZE)
                    .rounded_full()
                    .bg(c(theme::DIM))
                    .children(|_| {});
            }
            ui.spacer();
            ui.icon(IconName::Lock)
                .size(MINIMAP_LOCK_SIZE)
                .text_color(c(theme::AMBER));
        });
}

#[cfg(test)]
mod minimap_depth_tests {
    use super::*;

    #[test]
    fn placeholder_is_hidden_below_960px() {
        assert!(!minimap_visible(0.0));
        assert!(!minimap_visible(959.9));
        assert!(minimap_visible(960.0));
        assert!(minimap_visible(1920.0));
    }

    #[test]
    fn placeholder_geometry_is_fixed() {
        assert_eq!(MINIMAP_DOT_COUNT, 14);
        assert_eq!(MINIMAP_DOT_SIZE, 6.0);
        assert_eq!(MINIMAP_LOCK_SIZE, 14.0);
        assert_eq!(MINIMAP_PADDING_Y, 16.0);
        assert_eq!(MINIMAP_GAP, 18.0);
    }
}
