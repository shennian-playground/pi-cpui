//! Translated from pi-web hooks/useHorizontalStrip.ts, function by function:
//! `useHorizontalStrip(currentSelector, revealKey)` — the `ref` for the
//! scrolling element, the wheel listener (`{ passive: false }` so the page
//! does not scroll as well) whose `onWheel` returns early on `event.ctrlKey`,
//! on `Math.abs(deltaY) <= Math.abs(deltaX)` (a horizontal wheel is the
//! list's own) and on `list.scrollWidth <= list.clientWidth` (nothing to
//! scroll); otherwise `preventDefault()` and
//! `scrollLeft += deltaY * (deltaMode === 1 ? 16 : deltaMode === 2 ?
//! list.clientWidth : 1)` (line, page, pixel), and the reveal effect keyed on
//! `[currentSelector, revealKey]`: `list.querySelector(currentSelector)`, the
//! strip's box against the current element's box, `scrollLeft -= strip.left -
//! left` when the element starts before the strip, `scrollLeft += right -
//! strip.right` when it ends after it — only the strip moves, never
//! `scrollIntoView`, which could scroll the panels around it.
//!
//! TODO(untranslated): `WheelEvent`, `getBoundingClientRect`, `querySelector`,
//! `scrollLeft`/`scrollWidth`/`clientWidth` and `addEventListener` — DOM; the
//! decision rules, the wheel factor and the reveal arithmetic are below.
//! TODO(untranslated): `useRef`/`useEffect` — React; the returned ref is the
//! element handle the caller owns.

pub const MODULE: &str = "hooks/useHorizontalStrip.ts";

/// `event.deltaMode === 1` (DOM_DELTA_LINE): one wheel notch is 16 px.
pub const WHEEL_DELTA_LINE_PX: f64 = 16.0;
/// `event.deltaMode === 0` (DOM_DELTA_PIXEL): the delta is already pixels.
pub const WHEEL_DELTA_PIXEL_FACTOR: f64 = 1.0;
/// `event.deltaMode === 2` (DOM_DELTA_PAGE): one notch is the strip's
/// `clientWidth`.
pub const WHEEL_DELTA_PAGE_FACTOR: f64 = 1.0;

/// The wheel guard, in the source's order: a ctrl-wheel (pinch-zoom) is the
/// browser's, a horizontal wheel is the list's own, and a strip that does not
/// overflow has nothing to scroll.
pub fn horizontal_strip_wants_wheel(
    ctrl_key: bool,
    delta_y: f64,
    delta_x: f64,
    scroll_width: f64,
    client_width: f64,
) -> bool {
    if ctrl_key {
        return false;
    }
    if delta_y.abs() <= delta_x.abs() {
        return false;
    }
    if scroll_width <= client_width {
        return false;
    }
    true
}

/// `deltaY * (deltaMode === 1 ? 16 : deltaMode === 2 ? list.clientWidth : 1)`.
pub fn horizontal_strip_wheel_delta(delta_y: f64, delta_mode: u32, client_width: f64) -> f64 {
    let factor = match delta_mode {
        1 => WHEEL_DELTA_LINE_PX,
        2 => client_width * WHEEL_DELTA_PAGE_FACTOR,
        _ => WHEEL_DELTA_PIXEL_FACTOR,
    };
    delta_y * factor
}

/// The reveal step: `Some(-(strip.left - left))` when the element starts
/// before the strip, `Some(right - strip.right)` when it ends after it, else
/// `None` (already visible — and then nothing is assigned at all).
pub fn horizontal_strip_reveal_delta(
    strip_left: f64,
    strip_right: f64,
    item_left: f64,
    item_right: f64,
) -> Option<f64> {
    if item_left < strip_left {
        return Some(-(strip_left - item_left));
    }
    if item_right > strip_right {
        return Some(item_right - strip_right);
    }
    None
}

/// The strip's new `scrollLeft` after a reveal step, clamped at zero (the DOM
/// clamps too, but a negative in-memory offset would make the next step's
/// arithmetic drift).
pub fn apply_horizontal_strip_reveal(scroll_left: f64, delta: Option<f64>) -> f64 {
    match delta {
        Some(delta) => (scroll_left + delta).max(0.0),
        None => scroll_left,
    }
}

/// The context the strip is used in: `TabBar`'s `.tabbar-scroll` and the
/// Agents strip — the class the comment names.
pub const HORIZONTAL_STRIP_CLASS: &str = ".tabbar-scroll";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_guard_matches_source() {
        assert!(horizontal_strip_wants_wheel(false, 100.0, 0.0, 900.0, 300.0));
        assert!(!horizontal_strip_wants_wheel(true, 100.0, 0.0, 900.0, 300.0));
        assert!(!horizontal_strip_wants_wheel(false, 100.0, 100.0, 900.0, 300.0));
        assert!(!horizontal_strip_wants_wheel(false, 100.0, 200.0, 900.0, 300.0));
        assert!(!horizontal_strip_wants_wheel(false, 100.0, 0.0, 300.0, 300.0));
        assert!(!horizontal_strip_wants_wheel(false, -100.0, 0.0, 200.0, 300.0));
    }

    #[test]
    fn wheel_delta_follows_delta_mode() {
        assert_eq!(horizontal_strip_wheel_delta(10.0, 0, 300.0), 10.0);
        assert_eq!(horizontal_strip_wheel_delta(10.0, 1, 300.0), 160.0);
        assert_eq!(horizontal_strip_wheel_delta(10.0, 2, 300.0), 3000.0);
        assert_eq!(horizontal_strip_wheel_delta(-10.0, 1, 300.0), -160.0);
    }

    #[test]
    fn reveal_moves_only_the_strip() {
        // Before the strip: scroll left by the overlap.
        assert_eq!(
            horizontal_strip_reveal_delta(0.0, 300.0, -50.0, 50.0),
            Some(-50.0)
        );
        // After the strip: scroll right by the overlap.
        assert_eq!(
            horizontal_strip_reveal_delta(0.0, 300.0, 250.0, 400.0),
            Some(100.0)
        );
        // Already visible: nothing is touched.
        assert_eq!(horizontal_strip_reveal_delta(0.0, 300.0, 10.0, 100.0), None);
        // Exactly on the edges is still visible.
        assert_eq!(horizontal_strip_reveal_delta(0.0, 300.0, 0.0, 300.0), None);
    }

    #[test]
    fn reveal_never_scrolls_negative() {
        assert_eq!(apply_horizontal_strip_reveal(10.0, Some(-50.0)), 0.0);
        assert_eq!(apply_horizontal_strip_reveal(100.0, Some(50.0)), 150.0);
        assert_eq!(apply_horizontal_strip_reveal(100.0, None), 100.0);
    }
}
