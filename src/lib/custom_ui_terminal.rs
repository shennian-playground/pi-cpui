//! Translated from pi-web lib/custom-ui-terminal.ts.
//!
//! The `tui` a custom() or widget factory gets. Its size and methods are fixed,
//! but the page draws the component from its lines: raw terminal writes are
//! dropped, and `stop()`/`start()` cannot hand a real terminal over.
//!
//! TODO(untranslated): the JS property-descriptor shape (`enumerable`,
//! `writable`, getters) is object-model host behaviour; the equivalent fixed
//! methods live on the structs below.

use std::cell::Cell;

pub const DEFAULT_CUSTOM_UI_COLUMNS: u32 = 92;
pub const DEFAULT_CUSTOM_UI_ROWS: u32 = 40;
/// The fewest columns the page may narrow a custom UI to.
pub const MIN_CUSTOM_UI_COLUMNS: u32 = 20;
/// The most columns a custom UI may ask for (`overlayOptions.width`).
pub const MAX_CUSTOM_UI_COLUMNS: u32 = 140;

pub const NO_TERMINAL_HANDOVER: &str =
    "Pi Web draws this extension's UI in the browser and has no terminal to hand over (tui.stop/tui.start)";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoTerminalHandover;

impl std::fmt::Display for NoTerminalHandover {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(NO_TERMINAL_HANDOVER)
    }
}

impl std::error::Error for NoTerminalHandover {}

/// `columns` may be a fixed number or a function following the page's panel.
pub enum ColumnsSource {
    Fixed(u32),
    Dynamic(Box<dyn Fn() -> u32>),
}

pub struct HeadlessCustomUiTerminal {
    columns: ColumnsSource,
    rows: u32,
}

impl HeadlessCustomUiTerminal {
    pub fn columns(&self) -> u32 {
        match &self.columns {
            ColumnsSource::Fixed(columns) => *columns,
            ColumnsSource::Dynamic(columns) => columns(),
        }
    }

    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// `kittyProtocolActive: false`, fixed.
    pub fn kitty_protocol_active(&self) -> bool {
        false
    }

    /// `write(data)`: raw terminal bytes mean nothing to the page and are dropped.
    pub fn write(&self, _data: &str) {}
}

pub struct HeadlessCustomUiTui {
    terminal: HeadlessCustomUiTerminal,
    request_render: Box<dyn FnMut(bool)>,
    show_hardware_cursor: Cell<bool>,
}

impl HeadlessCustomUiTui {
    pub fn terminal(&self) -> &HeadlessCustomUiTerminal {
        &self.terminal
    }

    /// `requestRender(force = false)`.
    pub fn request_render(&mut self, force: bool) {
        (self.request_render)(force);
    }

    pub fn get_show_hardware_cursor(&self) -> bool {
        self.show_hardware_cursor.get()
    }

    /// `setShowHardwareCursor(enabled)`: remembered for the extension that saves
    /// and restores it, though the page draws no cursor of its own.
    pub fn set_show_hardware_cursor(&self, enabled: bool) {
        self.show_hardware_cursor.set(enabled);
    }

    /// `stop()`: the source never returns; the error carries the same message.
    pub fn stop(&self) -> Result<(), NoTerminalHandover> {
        Err(NoTerminalHandover)
    }

    /// `start()`: the source never returns; the error carries the same message.
    pub fn start(&self) -> Result<(), NoTerminalHandover> {
        Err(NoTerminalHandover)
    }
}

/// `createHeadlessCustomUiTui(requestRender, columns, rows)`.
pub fn create_headless_custom_ui_tui(
    request_render: Box<dyn FnMut(bool)>,
    columns: ColumnsSource,
    rows: u32,
) -> HeadlessCustomUiTui {
    HeadlessCustomUiTui {
        terminal: HeadlessCustomUiTerminal { columns, rows },
        request_render,
        show_hardware_cursor: Cell::new(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn defaults_match_source() {
        assert_eq!(DEFAULT_CUSTOM_UI_COLUMNS, 92);
        assert_eq!(DEFAULT_CUSTOM_UI_ROWS, 40);
        assert_eq!(MIN_CUSTOM_UI_COLUMNS, 20);
        assert_eq!(MAX_CUSTOM_UI_COLUMNS, 140);
    }

    #[test]
    fn fixed_terminal_reports_its_size() {
        let tui = create_headless_custom_ui_tui(Box::new(|_| {}), ColumnsSource::Fixed(80), 24);
        assert_eq!(tui.terminal().columns(), 80);
        assert_eq!(tui.terminal().rows(), 24);
        assert!(!tui.terminal().kitty_protocol_active());
        tui.terminal().write("\x1b[2J");
    }

    #[test]
    fn dynamic_columns_follow_the_closure() {
        let width = Rc::new(Cell::new(40u32));
        let width_in = width.clone();
        let tui = create_headless_custom_ui_tui(
            Box::new(|_| {}),
            ColumnsSource::Dynamic(Box::new(move || width_in.get())),
            20,
        );
        assert_eq!(tui.terminal().columns(), 40);
        width.set(100);
        assert_eq!(tui.terminal().columns(), 100);
    }

    #[test]
    fn request_render_forwards_force() {
        let calls = Rc::new(std::cell::RefCell::new(Vec::new()));
        let calls_in = calls.clone();
        let mut tui = create_headless_custom_ui_tui(
            Box::new(move |force| calls_in.borrow_mut().push(force)),
            ColumnsSource::Fixed(92),
            40,
        );
        tui.request_render(false);
        tui.request_render(true);
        assert_eq!(*calls.borrow(), vec![false, true]);
    }

    #[test]
    fn hardware_cursor_is_remembered_but_starts_hidden() {
        let tui = create_headless_custom_ui_tui(Box::new(|_| {}), ColumnsSource::Fixed(92), 40);
        assert!(!tui.get_show_hardware_cursor());
        tui.set_show_hardware_cursor(true);
        assert!(tui.get_show_hardware_cursor());
        tui.set_show_hardware_cursor(false);
        assert!(!tui.get_show_hardware_cursor());
    }

    #[test]
    fn stop_and_start_explain_the_missing_terminal() {
        let tui = create_headless_custom_ui_tui(Box::new(|_| {}), ColumnsSource::Fixed(92), 40);
        assert_eq!(tui.stop().unwrap_err().to_string(), NO_TERMINAL_HANDOVER);
        assert_eq!(tui.start().unwrap_err().to_string(), NO_TERMINAL_HANDOVER);
        assert!(NO_TERMINAL_HANDOVER.contains("tui.stop/tui.start"));
    }
}

#[cfg(test)]
mod custom_ui_terminal_depth_tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn the_terminal_fixed_methods_are_stable() {
        // `columns`/`rows`/`kittyProtocolActive`/`write` are
        // fixed own properties; `write` drops raw bytes.
        let tui = create_headless_custom_ui_tui(
            Box::new(|_| {}),
            ColumnsSource::Fixed(100),
            30,
        );
        assert_eq!(tui.terminal().columns(), 100);
        assert_eq!(tui.terminal().rows(), 30);
        assert!(!tui.terminal().kitty_protocol_active());
        tui.terminal().write("\x1b[31mred\x1b[0m");
        // No escape sequence reaches anywhere: the write
        // is a no-op by contract.
    }

    #[test]
    fn the_hardware_cursor_is_remembered_for_the_extension() {
        let tui = create_headless_custom_ui_tui(
            Box::new(|_| {}),
            ColumnsSource::Fixed(92),
            40,
        );
        tui.set_show_hardware_cursor(true);
        assert!(tui.get_show_hardware_cursor());
        tui.set_show_hardware_cursor(false);
        assert!(!tui.get_show_hardware_cursor());
        // Only `true` is remembered: the source's
        // `enabled === true`.
        tui.set_show_hardware_cursor(true);
        tui.set_show_hardware_cursor(false);
        assert!(!tui.get_show_hardware_cursor());
    }

    #[test]
    fn the_handover_error_names_the_terminal_methods() {
        let tui = create_headless_custom_ui_tui(
            Box::new(|_| {}),
            ColumnsSource::Fixed(92),
            40,
        );
        assert_eq!(
            tui.stop().unwrap_err().to_string(),
            NO_TERMINAL_HANDOVER
        );
        assert_eq!(
            tui.start().unwrap_err().to_string(),
            NO_TERMINAL_HANDOVER
        );
        assert!(NO_TERMINAL_HANDOVER.contains("tui.stop/tui.start"));
    }

    #[test]
    fn request_render_receives_the_force_flag() {
        let seen = Rc::new(Cell::new(None));
        let seen_in = seen.clone();
        let mut tui = create_headless_custom_ui_tui(
            Box::new(move |force| seen_in.set(Some(force))),
            ColumnsSource::Fixed(92),
            40,
        );
        tui.request_render(false);
        assert_eq!(seen.get(), Some(false));
        tui.request_render(true);
        assert_eq!(seen.get(), Some(true));
    }
}
