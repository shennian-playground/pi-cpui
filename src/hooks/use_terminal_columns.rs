//! Translated from pi-web hooks/useTerminalColumns.ts, function by function:
//! `useTerminalColumns(node, bounds)` — the `columns` state (null until
//! measured), the layout effect that walks up from `node` to the direct child
//! of `bounds` (the panel), builds a canvas 2D context to measure with,
//! `fit` (the bounds' inner width minus its paddings minus the panel's own
//! width is the room the panel may still grow into; the scrollbar is
//! `offsetWidth - clientWidth - borderLeftWidth - borderRightWidth`; the
//! available width is the node's border-box width minus the scrollbar, its two
//! paddings and its two borders, plus `Math.max(0, room)`; the font is
//! `${fontSize} ${fontFamily}`, the cell is `measureText("0").width` and the
//! count is `Math.floor(available / cell)` when it is above zero), the initial
//! `fit()`, the `document.fonts.ready` re-fit (a web font draws different
//! cells than the fallback), and the `ResizeObserver` on both `node` and
//! `bounds`. The comment's own reason: measuring from the current box alone
//! makes word-wrapped lines one cell short narrow the panel, then the next
//! render, and a panel narrowed once never widens again — counting the room
//! within `bounds` keeps the measure on the page's width alone.
//!
//! TODO(untranslated): `canvas.getContext("2d")`, `measureText`,
//! `getComputedStyle`, `getBoundingClientRect`, `ResizeObserver` and
//! `document.fonts` — DOM measurement; the arithmetic, the fallbacks and the
//! event ordering are below.

pub const MODULE: &str = "hooks/useTerminalColumns.ts";

/// The glyph measured for the cell width: `measureText("0").width`.
pub const CELL_SAMPLE: &str = "0";
/// The font shorthand `fit` builds: `${fontSize} ${fontFamily}`.
pub fn measure_font(font_size: &str, font_family: &str) -> String {
    format!("{font_size} {font_family}")
}

/// The scrollbar width: `offsetWidth - clientWidth - borderLeftWidth -
/// borderRightWidth`.
pub fn scrollbar_width(offset_width: f64, client_width: f64, border_left: f64, border_right: f64) -> f64 {
    offset_width - client_width - border_left - border_right
}

/// The room the panel may still grow into: `boundsWidth - boundsPaddingLeft -
/// boundsPaddingRight - panelWidth`.
pub fn panel_room(
    bounds_width: f64,
    bounds_padding_left: f64,
    bounds_padding_right: f64,
    panel_width: f64,
) -> f64 {
    bounds_width - bounds_padding_left - bounds_padding_right - panel_width
}

/// The available content width: the node's border-box width, minus the
/// scrollbar, minus both paddings and both borders, plus `max(0, room)`.
pub fn available_width(
    node_width: f64,
    scrollbar: f64,
    padding_left: f64,
    padding_right: f64,
    border_left: f64,
    border_right: f64,
    room: f64,
) -> f64 {
    node_width - scrollbar - padding_left - padding_right - border_left - border_right
        + room.max(0.0)
}

/// The column count: `Math.floor(available / cell)` when the context exists,
/// the available width is above zero and the cell is above zero; else none
/// (the previous count stays).
pub fn terminal_columns(
    has_measure_context: bool,
    available: f64,
    cell: f64,
) -> Option<u64> {
    if !has_measure_context || available <= 0.0 || cell <= 0.0 {
        return None;
    }
    Some((available / cell).floor() as u64)
}

/// The measured column state:
/// `Some(columns)` once `fit` produced a value, unchanged when a later fit
/// is skipped (`!measure || available <= 0`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TerminalColumnsState {
    pub columns: Option<u64>,
    pub fits: u64,
}

impl TerminalColumnsState {
    /// One `fit` pass: the count only moves when the measurement is usable.
    pub fn fit(&mut self, has_measure_context: bool, available: f64, cell: f64) -> Option<u64> {
        self.fits += 1;
        if let Some(columns) = terminal_columns(has_measure_context, available, cell) {
            self.columns = Some(columns);
        }
        self.columns
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_measure_constants_match_source() {
        assert_eq!(CELL_SAMPLE, "0");
        assert_eq!(measure_font("13px", "\"Mono\""), "13px \"Mono\"");
    }

    #[test]
    fn the_widths_match_source() {
        assert_eq!(scrollbar_width(120.0, 108.0, 1.0, 1.0), 10.0);
        assert_eq!(panel_room(800.0, 16.0, 16.0, 300.0), 468.0);
        assert_eq!(
            available_width(300.0, 10.0, 8.0, 8.0, 1.0, 1.0, 468.0),
            740.0
        );
        // A negative room counts as none.
        assert_eq!(
            available_width(300.0, 10.0, 8.0, 8.0, 1.0, 1.0, -50.0),
            272.0
        );
    }
}

#[cfg(test)]
mod use_terminal_columns_extra_tests {
    use super::*;

    #[test]
    fn the_column_count_is_floored() {
        assert_eq!(terminal_columns(true, 100.0, 8.0), Some(12));
        assert_eq!(terminal_columns(true, 100.5, 8.0), Some(12));
        assert_eq!(terminal_columns(true, 7.9, 8.0), Some(0));
    }

    #[test]
    fn an_unusable_measure_keeps_the_previous_count() {
        let mut state = TerminalColumnsState::default();
        assert_eq!(state.columns, None);
        // No context yet: nothing.
        assert_eq!(state.fit(false, 100.0, 8.0), None);
        assert_eq!(state.fit(true, 100.0, 8.0), Some(12));
        // A zero available width or a zero cell keeps the old count.
        assert_eq!(state.fit(true, 0.0, 8.0), Some(12));
        assert_eq!(state.fit(true, 100.0, 0.0), Some(12));
        assert_eq!(state.fits, 4);
    }

    #[test]
    fn a_later_fit_updates_the_count() {
        let mut state = TerminalColumnsState::default();
        state.fit(true, 80.0, 8.0);
        assert_eq!(state.columns, Some(10));
        // A web font that loads later draws wider cells.
        state.fit(true, 80.0, 10.0);
        assert_eq!(state.columns, Some(8));
    }
}
