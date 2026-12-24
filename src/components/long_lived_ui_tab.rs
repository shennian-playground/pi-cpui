//! Translated from pi-web components/LongLivedUiTab.tsx.
//!
//! A long-lived custom UI, a command's web card placed in the panel, in its
//! right-panel tab: the card fills the tab. A card that failed shows the
//! extension's TUI lines instead, which keep the keys while focused, take focus
//! when the tab opens or is clicked, and on a phone get the terminal's extra
//! keys (arrows, Esc). The tab goes when the UI does.
//!
//! TODO(untranslated): LongLivedUiTab/LongLivedUiLines the React tree, the
//! `useSyncExternalStore` subscriptions, the canvas text measurement in
//! `useFitTerminalFont` and the `<pre>`/`<textarea>` focus handling. What is
//! translated: which of the card and the lines shows, the line normalization
//! and column count that size the font, the fit formula, the label fallback and
//! the key-sending decisions.
//!
//! TODO(untranslated): `normalizeCustomPanelLines`/`terminalWidth` live in
//! pi-web lib/ansi.ts, which this repo's lib/ansi.rs does not translate yet;
//! the local versions below cover the frame and width rules without the
//! grapheme tables (`Intl.Segmenter` and the East Asian width data).

use crate::lib::ansi::strip_ansi;
use crate::lib::long_lived_ui_feed::long_lived_ui_label;

/// The largest font a long-lived UI is drawn in.
pub const FONT_PX: f64 = 13.0;
/// The smallest font it shrinks to.
pub const MIN_FONT_PX: f64 = 9.0;
/// `data-long-lived-ui={requestId}` and the tab class.
pub const TAB_CLASS: &str = "long-lived-ui-tab";
pub const TAB_ATTRIBUTE: &str = "data-long-lived-ui";
/// Inline styles the tab sets, in source order.
pub const TAB_STYLE_HEIGHT: &str = "100%";
pub const TAB_STYLE_BACKGROUND: &str = "var(--bg)";
pub const TAB_STYLE_POSITION: &str = "relative";
pub const TAB_STYLE_DISPLAY: &str = "flex";
pub const TAB_STYLE_FLEX_DIRECTION: &str = "column";
/// `boxShadow: focused ? "inset 0 0 0 1px var(--accent)" : undefined`.
pub const TAB_FOCUS_SHADOW: &str = "inset 0 0 0 1px var(--accent)";
/// `<pre>` style values.
pub const PRE_PADDING: &str = "12px 14px";
pub const PRE_COLOR: &str = "var(--text)";
pub const PRE_FONT_FAMILY: &str = "var(--font-mono)";
pub const PRE_LINE_HEIGHT: f64 = 1.4;
pub const PRE_WHITE_SPACE: &str = "pre";

/// What the tab shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LongLivedUiTabView {
    /// The request is gone (the tab is about to go too).
    Nothing,
    /// A web card fills the tab.
    Card {
        session_id: String,
        request_id: String,
        /// `longLivedUiLabel(request.lines) || requestId`.
        title: String,
        fill: bool,
    },
    /// The extension's TUI lines, in a `<pre>`.
    Lines { request_id: String, lines: Vec<String>, columns: usize },
}

/// The decision at the top of `LongLivedUiTab`:
/// `request && cards.sessionId && showsPluginUiCard(request, cards.fallbacks)`.
pub fn long_lived_ui_tab_view(
    request: Option<&[String]>,
    request_id: &str,
    session_id: Option<&str>,
    card_shown: bool,
) -> LongLivedUiTabView {
    match request {
        None => LongLivedUiTabView::Nothing,
        Some(lines) => match session_id {
            Some(session_id) if card_shown => {
                let label = long_lived_ui_label(&lines);
                LongLivedUiTabView::Card {
                    session_id: session_id.to_string(),
                    request_id: request_id.to_string(),
                    title: if label.is_empty() { request_id.to_string() } else { label },
                    fill: true,
                }
            }
            _ => {
                let lines: Vec<String> = normalize_custom_panel_lines(lines)
                    .into_iter()
                    .map(|line| line.trim_end().to_string())
                    .collect();
                let columns = display_columns(&lines);
                LongLivedUiTabView::Lines { request_id: request_id.to_string(), lines, columns }
            }
        },
    }
}

/// `columns = Math.max(1, ...displayLines.map((line) => terminalWidth(stripAnsi(line))))`.
pub fn display_columns(display_lines: &[String]) -> usize {
    display_lines
        .iter()
        .map(|line| terminal_width(&strip_ansi(line)))
        .max()
        .unwrap_or(0)
        .max(1)
}

/// `terminalWidth(text)`: characters, with the wide ones counted as two cells.
///
/// TODO(untranslated): grapheme segmentation and the East Asian width tables —
/// this counts `char`s and doubles the common wide ranges.
pub fn terminal_width(text: &str) -> usize {
    text.chars()
        .map(|character| if is_wide(character) { 2 } else { 1 })
        .sum()
}

fn is_wide(character: char) -> bool {
    matches!(character as u32,
        0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF | 0xA000..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF
        | 0xFE30..=0xFE6F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1F64F
        | 0x1F900..=0x1F9FF | 0x20000..=0x3FFFD)
}

/// `normalizeCustomPanelLines`: drops the horizontal frame lines and the left
/// and right box borders, so the TUI's box does not eat the panel's width.
pub fn normalize_custom_panel_lines(lines: &[String]) -> Vec<String> {
    let mut normalized = Vec::new();
    for raw_line in lines {
        let line_without_cursor = crate::lib::ansi::resolve_tui_cursor_markers(raw_line);
        let plain = strip_ansi(&line_without_cursor);
        let plain = plain.trim_end();
        if is_horizontal_frame_line(plain) {
            continue;
        }
        let mut line: Vec<char> = line_without_cursor.chars().collect();
        if matches!(line.first().copied(), Some('│') | Some('┃')) {
            line.remove(0);
            if matches!(line.first().copied(), Some(' ')) {
                line.remove(0);
            }
        }
        let last_non_space = line.iter().rposition(|character| !character.is_whitespace());
        if let Some(index) = last_non_space {
            if matches!(line.get(index).copied(), Some('│') | Some('┃')) {
                line.remove(index);
            }
        }
        normalized.push(line.into_iter().collect());
    }
    normalized
}

/// `/^[┌├└╭╰][─┬┴┼]+[┐┤┘╮╯]$/`.
pub fn is_horizontal_frame_line(plain: &str) -> bool {
    let characters: Vec<char> = plain.chars().collect();
    if characters.len() < 3 {
        return false;
    }
    let first = matches!(characters[0], '┌' | '├' | '└' | '╭' | '╰');
    let last = matches!(characters[characters.len() - 1], '┐' | '┤' | '┘' | '╮' | '╯');
    first && last && characters[1..characters.len() - 1].iter().all(|character| matches!(character, '─' | '┬' | '┴' | '┼'))
}

/// The fit formula of `useFitTerminalFont`:
/// `Math.floor((available / (columns * cell)) * 10) / 10`, clamped to
/// `[MIN_FONT_PX, FONT_PX]`. `cell` is the measured width of `0` at `FONT_PX`.
pub fn fit_terminal_font_size(available: f64, columns: usize, cell: f64) -> f64 {
    if !(available > 0.0) || !(cell > 0.0) || columns == 0 {
        return FONT_PX;
    }
    let fitted = ((available / (columns as f64 * cell)) * 10.0).floor() / 10.0;
    fitted.max(MIN_FONT_PX).min(FONT_PX)
}

/// The measure step: `measure.font = `${FONT_PX}px ${style.fontFamily}`` and
/// `measureText("0").width / FONT_PX`.
pub fn measured_cell(zero_width_px: f64) -> f64 {
    zero_width_px / FONT_PX
}

/// The `onClick` on the tab: focus goes back to the key input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LongLivedUiClick {
    FocusInput,
}

pub fn tab_click_decision() -> LongLivedUiClick {
    LongLivedUiClick::FocusInput
}

/// `sendTyped`: the data goes through the pending terminal modifiers before it
/// is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedSend {
    pub data: String,
    /// Whether the modifiers were consumed by this send (`consumeModifiers()`).
    pub consumed_modifiers: bool,
}

pub fn typed_send(data: &str, has_modifiers: bool) -> TypedSend {
    // TODO(untranslated): `applyTerminalModifiers(data, modifiers)` — pi-web
    // lib/terminal-extra-keys.ts is not translated in this repo, so the data
    // is sent as typed and only the consumption is reported.
    TypedSend { data: data.to_string(), consumed_modifiers: has_modifiers }
}

/// `sendExtraKey`: `terminalExtraKeySequence(key, consumeModifiers(), false)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtraKeySend {
    /// The extra key's name (`arrows`, `Esc`, …).
    pub key: &'static str,
    /// The `enterKey` flag the source passes to `TerminalExtraKeys`.
    pub enter_key: bool,
}

pub fn extra_key_send(key: &'static str) -> ExtraKeySend {
    ExtraKeySend { key, enter_key: true }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lived_ui_tab_matches_source() {
        assert_eq!(FONT_PX, 13.0);
        assert_eq!(MIN_FONT_PX, 9.0);
        assert_eq!(TAB_CLASS, "long-lived-ui-tab");
        assert_eq!(PRE_PADDING, "12px 14px");
        assert_eq!(PRE_LINE_HEIGHT, 1.4);
    }

    #[test]
    fn font_fit_follows_the_formula() {
        // 100px available, 10 columns, cell 1 -> 10, clamped to 13.
        assert_eq!(fit_terminal_font_size(100.0, 10, 1.0), 10.0);
        // 300px, 10 columns, cell 1 -> 30 -> clamped to 13.
        assert_eq!(fit_terminal_font_size(300.0, 10, 1.0), 13.0);
        // 40px, 10 columns, cell 1 -> 4 -> clamped up to 9.
        assert_eq!(fit_terminal_font_size(40.0, 10, 1.0), 9.0);
        // A tenth is kept, not rounded.
        assert_eq!(fit_terminal_font_size(101.0, 10, 1.0), 10.1);
        // Nothing measured: the usual size.
        assert_eq!(fit_terminal_font_size(0.0, 10, 1.0), 13.0);
        assert_eq!(fit_terminal_font_size(100.0, 10, 0.0), 13.0);
        assert_eq!(measured_cell(7.8), 0.6);
    }

    #[test]
    fn widths_and_columns() {
        assert_eq!(terminal_width("abc"), 3);
        assert_eq!(terminal_width("你好"), 4);
        let lines = vec!["ab".to_string(), "abcde".to_string(), String::new()];
        assert_eq!(display_columns(&lines), 5);
        assert_eq!(display_columns(&[]), 1);
        assert_eq!(display_columns(&[String::new()]), 1);
    }

    #[test]
    fn frame_lines_and_borders_are_removed() {
        assert!(is_horizontal_frame_line("┌──┬──┐"));
        assert!(!is_horizontal_frame_line("│  x │"));
        assert!(!is_horizontal_frame_line("──"));
        let lines = vec![
            "┌────┐".to_string(),
            "│ hi │".to_string(),
            "└────┘".to_string(),
            "  plain  ".to_string(),
        ];
        assert_eq!(
            normalize_custom_panel_lines(&lines),
            vec!["hi ".to_string(), "  plain  ".to_string()]
        );
    }

    #[test]
    fn tab_shows_the_card_or_the_lines() {
        assert_eq!(long_lived_ui_tab_view(None, "r1", Some("s"), true), LongLivedUiTabView::Nothing);
        let lines = vec!["│ Choose an option │".to_string()];
        let card = long_lived_ui_tab_view(Some(&lines), "r1", Some("s1"), true);
        match card {
            LongLivedUiTabView::Card { session_id, request_id, title, fill } => {
                assert_eq!(session_id, "s1");
                assert_eq!(request_id, "r1");
                assert_eq!(title, "Choose an option");
                assert!(fill);
            }
            other => panic!("card expected, got {:?}", other),
        }
        // No card for the session: the lines, with the frame stripped.
        let view = long_lived_ui_tab_view(Some(&lines), "r1", None, true);
        match view {
            LongLivedUiTabView::Lines { lines, columns, .. } => {
                assert_eq!(lines, vec!["Choose an option".to_string()]);
                assert_eq!(columns, 16);
            }
            other => panic!("lines expected, got {:?}", other),
        }
        // A label-less UI is titled by its request id.
        let blank = vec!["│  │".to_string()];
        match long_lived_ui_tab_view(Some(&blank), "req-9", Some("s"), true) {
            LongLivedUiTabView::Card { title, .. } => assert_eq!(title, "req-9"),
            other => panic!("card expected, got {:?}", other),
        }
    }

    #[test]
    fn sends_and_clicks() {
        assert_eq!(tab_click_decision(), LongLivedUiClick::FocusInput);
        assert_eq!(typed_send("ls\n", true), TypedSend { data: "ls\n".into(), consumed_modifiers: true });
        assert_eq!(typed_send("ls\n", false).consumed_modifiers, false);
        assert!(extra_key_send("up").enter_key);
    }
}
