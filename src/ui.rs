//! The crate's own UI primitives: one home for the repeated shapes the
//! hand-written renderers used to copy per call site (banners, chips,
//! icon buttons, ghost buttons). Geometry and colours come from the
//! pi-web source each shape was first translated from; the primitive
//! owns them so a fix lands everywhere at once. See docs/UI-SYSTEM.md.

use cpui::Ui;

use crate::icons::{self, WebIcon};
use crate::theme::{self, c};

/// Semantic tone shared by banners and chips.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Warning,
    Error,
    Success,
    Info,
    Muted,
    Dim,
    Accent,
}

impl Tone {
    pub fn color(self) -> u32 {
        match self {
            Tone::Warning => theme::AMBER(),
            Tone::Error => theme::DANGER(),
            Tone::Success => theme::SUCCESS(),
            Tone::Info | Tone::Accent => theme::ACCENT(),
            Tone::Muted => theme::MUTED(),
            Tone::Dim => theme::DIM(),
        }
    }
    fn banner_bg(self) -> u32 {
        let dark = theme::is_dark();
        match self {
            Tone::Warning => if dark { 0x2a2410 } else { 0xfdf6e0 },
            Tone::Error => if dark { 0x2a1717 } else { 0xfdf0f0 },
            Tone::Success => if dark { 0x12241c } else { 0xe7f6ef },
            _ => theme::PANEL(),
        }
    }
    fn banner_border(self) -> u32 {
        match self {
            Tone::Error => 0x8a3a3a,
            Tone::Success => 0x2f7d5c,
            other => other.color(),
        }
    }
    fn icon(self) -> WebIcon {
        match self {
            Tone::Success => WebIcon::Check,
            _ => WebIcon::Warning,
        }
    }
}

/// ModelNoticeBanner shape (ChatInput.tsx:278): flex gap 8, padding
/// 7px 10px, radius 6, 11px/1.45, icon 13. `title` bold above body
/// lines; `dismiss` adds the × at the right. Returns true when the
/// dismiss × was clicked.
pub fn banner(ui: &mut Ui<'_>, width: i32, tone: Tone, title: Option<&str>,
    body: &[String], dismiss: bool) -> bool {
    let mut dismissed = false;
    ui.row().w(width).px(10).py(7).gap(8).items_start().rounded(6)
        .bg(c(tone.banner_bg())).border(1, c(tone.banner_border()))
        .children(|ui| {
            ui.row().mt(1).children(|ui| {
                icons::draw(ui, tone.icon(), 13.0, c(tone.color()));
            });
            ui.column().w_fill().gap(2).children(|ui| {
                if let Some(title) = title {
                    ui.text(title).text_size(11).font_semibold()
                        .line_height(15.95).text_color(c(tone.color()));
                }
                for line in body {
                    ui.text(line).text_size(11).line_height(15.95)
                        .text_color(c(tone.color()));
                }
            });
            if dismiss {
                let (_, x) = ui.row().w(24).h(24).rounded(4).items_center()
                    .justify_center().hover(|s| s.bg(c(theme::HOVER())))
                    .children_with_response(|ui| {
                        ui.text("×").text_size(13).text_color(c(tone.color()));
                    });
                if x.clicked() { dismissed = true; }
            }
        });
    dismissed
}

/// BadgeRun chip shape (DebugPanel): h16 px4 radius 3, 10px bold mono,
/// outlined in the tone, or filled accent with dark text when `filled`.
pub fn chip(ui: &mut Ui<'_>, label: &str, tone: Tone, filled: bool) {
    if filled {
        ui.row().h(16).px(4).rounded(3).border(1, c(theme::ACCENT()))
            .bg(c(theme::ACCENT())).items_center().children(|ui| {
                ui.text(label).text_size(10).font_bold().mono()
                    .text_color(c(0x1a1a1a));
            });
    } else {
        ui.row().h(16).px(4).rounded(3).border(1, c(tone.color()))
            .items_center().children(|ui| {
                ui.text(label).text_size(10).font_bold().mono()
                    .text_color(c(tone.color()));
            });
    }
}

/// Square ghost icon button: hover bg, pointer cursor, centred icon.
/// Returns true when clicked.
pub fn icon_button(ui: &mut Ui<'_>, icon: WebIcon, size: i32,
    icon_size: f32, color: u32) -> bool {
    let (_, resp) = ui.row().w(size).h(size).rounded(5).items_center()
        .justify_center().hover(|s| s.bg(c(theme::HOVER())))
        .children_with_response(|ui| {
            icons::draw(ui, icon, icon_size, c(color));
        });
    crate::components::settings_pages::ptr(ui, &resp);
    resp.clicked()
}
