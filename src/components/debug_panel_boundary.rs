//! Translated from pi-web components/DebugPanelBoundary.tsx: the error
//! boundary's state machine (`failed` starts false, an error sets it, the
//! fallback is drawn once it is set) and the fallback's layout.
//!
//! TODO(untranslated): the React `Component` itself (`getDerivedStateFromError`,
//! `componentDidCatch`'s `console.error("Debug panel failed:", error)`, and the
//! fallback `<div>`) — the state machine and the numbers it draws are below;
//! the element needs a renderer.

pub const MODULE: &str = "components/DebugPanelBoundary.tsx";
pub const DEBUG_PANEL_BOUNDARY_COMPONENT: &str = "DebugPanelBoundary";

/// `console.error("Debug panel failed:", error)`.
pub const DEBUG_PANEL_FAILED_MESSAGE: &str = "Debug panel failed:";

pub const DEBUG_PANEL_BOUNDARY_PADDING: (f32, f32) = (10.0, 16.0);
pub const DEBUG_PANEL_BOUNDARY_FONT_SIZE: f32 = 12.0;
pub const DEBUG_PANEL_BOUNDARY_BACKGROUND: &str = "var(--bg-panel)";
pub const DEBUG_PANEL_BOUNDARY_BORDER_BOTTOM: &str = "1px solid var(--border)";
pub const DEBUG_PANEL_BOUNDARY_COLOR: &str = "var(--text-muted)";
/// The fallback is a status region, not an alert.
pub const DEBUG_PANEL_BOUNDARY_ROLE: &str = "status";

/// The boundary's state: `{ failed: false }` on mount.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DebugPanelBoundaryState {
    pub failed: bool,
}

impl DebugPanelBoundaryState {
    pub fn new() -> Self {
        Self { failed: false }
    }

    /// `static getDerivedStateFromError()`: the next state after a render
    /// error, whatever the error was.
    pub fn get_derived_state_from_error() -> Self {
        Self { failed: true }
    }

    /// `componentDidCatch`: the message the console gets.
    pub fn did_catch(error: &str) -> String {
        format!("{DEBUG_PANEL_FAILED_MESSAGE} {error}")
    }

    /// `render()`: the children while nothing failed, else the fallback.
    pub fn shows_children(&self) -> bool {
        !self.failed
    }

    pub fn shows_fallback(&self) -> bool {
        self.failed
    }
}

/// What the fallback `<div>` draws: the fallback text and its style.
#[derive(Clone, Debug, PartialEq)]
pub struct DebugPanelFallback {
    pub role: &'static str,
    pub padding: (f32, f32),
    pub background: &'static str,
    pub border_bottom: &'static str,
    pub color: &'static str,
    pub font_size: f32,
    pub text: String,
}

pub fn debug_panel_fallback(fallback: &str) -> DebugPanelFallback {
    DebugPanelFallback {
        role: DEBUG_PANEL_BOUNDARY_ROLE,
        padding: DEBUG_PANEL_BOUNDARY_PADDING,
        background: DEBUG_PANEL_BOUNDARY_BACKGROUND,
        border_bottom: DEBUG_PANEL_BOUNDARY_BORDER_BOTTOM,
        color: DEBUG_PANEL_BOUNDARY_COLOR,
        font_size: DEBUG_PANEL_BOUNDARY_FONT_SIZE,
        text: fallback.to_string(),
    }
}

/// `debug.panelLabel`'s panel-level message, which the boundary's own caller
/// passes as `fallback`.
pub const DEBUG_PANEL_LABEL_KEY: &str = "debug.panelLabel";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_and_numbers_match_source() {
        assert_eq!(DEBUG_PANEL_BOUNDARY_COMPONENT, "DebugPanelBoundary");
        assert_eq!(DEBUG_PANEL_BOUNDARY_FONT_SIZE, 12.0);
        assert_eq!(DEBUG_PANEL_BOUNDARY_PADDING, (10.0, 16.0));
        assert_eq!(DEBUG_PANEL_BOUNDARY_ROLE, "status");
        assert_eq!(DEBUG_PANEL_FAILED_MESSAGE, "Debug panel failed:");
    }

    #[test]
    fn the_state_starts_whole_and_fails_once() {
        let state = DebugPanelBoundaryState::new();
        assert!(!state.failed);
        assert!(state.shows_children());
        assert!(!state.shows_fallback());
        let failed = DebugPanelBoundaryState::get_derived_state_from_error();
        assert!(failed.failed);
        assert!(failed.shows_fallback());
        assert!(!failed.shows_children());
        // `Default` is the mount state.
        assert_eq!(DebugPanelBoundaryState::default(), state);
    }

    #[test]
    fn the_console_message_matches_source() {
        assert_eq!(
            DebugPanelBoundaryState::did_catch("TypeError: x is undefined"),
            "Debug panel failed: TypeError: x is undefined"
        );
    }

    #[test]
    fn the_fallback_keeps_its_text_and_style() {
        let fallback = debug_panel_fallback("The panel could not be shown.");
        assert_eq!(fallback.text, "The panel could not be shown.");
        assert_eq!(fallback.role, "status");
        assert_eq!(fallback.padding, (10.0, 16.0));
        assert_eq!(fallback.background, "var(--bg-panel)");
        assert_eq!(fallback.border_bottom, "1px solid var(--border)");
        assert_eq!(fallback.color, "var(--text-muted)");
        assert_eq!(fallback.font_size, 12.0);
    }
}
