//! Geometry assertions: probe rendered pixels for layout boundaries.
//!
//! The web side states sidebar width 260 and top bar 36 as source
//! constants (panel-layout.ts, --top-bar-height). These tests render
//! offscreen and measure where the panel color actually ends, using
//! dominant-color fractions so text and icons do not break the probe.
//! A layout change that shifts a boundary fails with numbers.

use cpui::{Context, Offscreen, Theme};
use pi_cpui::app::Shell;

fn render(width: f32, height: f32) -> (usize, usize, Vec<u32>) {
    let mut ctx = Context::new(Theme::dark());
    let mut target = Offscreen::with_fonts(width, height, 1.0, &pi_cpui::fonts::font_set()).expect("offscreen");
    let mut shell = Shell::default();
    // Isolate from the saved cfg: a dragged sidebar width must not
    // break the 260 source-constant assertion.
    shell.sidebar_width = None;
    for _ in 0..3 {
        ctx.frame(&mut target, &mut shell);
    }
    let snap = target.snapshot();
    (snap.width as usize, snap.height as usize, snap.pixels.to_vec())
}

fn pixel(pixels: &[u32], width: usize, x: usize, y: usize) -> u32 {
    pixels[y * width + x] & 0x00ff_ffff
}

/// Fraction of a vertical strip column matching `color`.
fn column_fraction(pixels: &[u32], width: usize, x: usize, y0: usize, y1: usize, color: u32) -> f32 {
    let hits = (y0..y1).filter(|&y| pixel(pixels, width, x, y) == color).count();
    hits as f32 / (y1 - y0) as f32
}

/// Sidebar boundary: first column whose panel-color fraction drops
/// below half, scanning the mid-height strip.
fn sidebar_boundary(pixels: &[u32], width: usize, height: usize) -> usize {
    let panel = pixel(pixels, width, 2, height / 2);
    let (y0, y1) = (height / 4, height * 3 / 4);
    (0..width)
        .find(|&x| column_fraction(pixels, width, x, y0, y1, panel) < 0.5)
        .unwrap_or(width)
}

#[test]
fn sidebar_is_260_on_desktop() {
    let (w, h, px) = render(1280.0, 720.0);
    let boundary = sidebar_boundary(&px, w, h);
    assert!(
        (258..=262).contains(&boundary),
        "sidebar boundary at {boundary}, expected 260"
    );
}

#[test]
fn top_bar_is_36() {
    let (w, _h, px) = render(1280.0, 720.0);
    // Row fraction of the top-bar panel color across the chat column.
    let bar = pixel(&px, w, 900, 2);
    let boundary = (0..720)
        .find(|&y| {
            let hits = (400..1200).filter(|&x| pixel(&px, w, x, y) == bar).count();
            (hits as f32 / 800.0) < 0.5
        })
        .unwrap_or(720);
    assert!(
        (34..=38).contains(&boundary),
        "top bar boundary at {boundary}, expected 36"
    );
}

#[test]
fn mobile_hides_sidebar_column() {
    // At 640 the sidebar is a sheet overlay, not a layout column:
    // no 260-wide panel strip may occupy the left edge.
    let (w, h, px) = render(640.0, 800.0);
    let left = pixel(&px, w, 2, h / 2);
    assert_ne!(
        left,
        pi_cpui::theme::PANEL(),
        "mobile left edge is panel color, sidebar column still present"
    );
}

#[test]
fn width_sweep_renders() {
    for w in [320.0, 380.0, 480.0, 640.0, 641.0, 800.0, 959.0, 960.0, 1280.0, 1920.0] {
        let (width, _height, pixels) = render(w, 720.0);
        assert_eq!(width, w as usize);
        let distinct: std::collections::HashSet<u32> = pixels.iter().copied().collect();
        assert!(distinct.len() > 20, "width {w} looks blank");
    }
}
