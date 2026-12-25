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
//! `normalizeCustomPanelLines`/`terminalWidth` from pi-web lib/ansi.ts are
//! reproduced below with the grapheme grouping and East Asian width ranges the
//! source's `Intl.Segmenter`/`get-east-asian-width` calls produce.

use crate::lib::ansi::strip_ansi;
use crate::lib::long_lived_ui_feed::long_lived_ui_label;
use crate::lib::terminal_extra_keys::{
    apply_terminal_modifiers, terminal_extra_key_sequence, TerminalExtraKey, TerminalModifiers,
};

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

/// `terminalWidth(text)`: ASCII counts its code units; other text is split
/// into graphemes and each grapheme's cells are counted (`graphemeCells`).
pub fn terminal_width(text: &str) -> usize {
    if text.is_ascii() {
        return text.chars().count();
    }
    graphemes(text)
        .iter()
        .map(|grapheme| grapheme_cells(grapheme))
        .sum()
}

/// A base character plus the marks/joiners that follow it, as
/// `Intl.Segmenter` groups them.
fn graphemes(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut prev_zwj = false;
    let mut ri_run = 0usize;
    for ch in text.chars() {
        let code = ch as u32;
        let is_ri = (0x1f1e6..=0x1f1ff).contains(&code);
        let joins = prev_zwj || (is_ri && ri_run % 2 == 1) || matches!(code,
            0x0300..=0x036f | 0x0483..=0x0489 | 0x0591..=0x05bd | 0x1ab0..=0x1aff
            | 0x1dc0..=0x1dff | 0x20d0..=0x20f0 | 0xfe00..=0xfe0f | 0xfe20..=0xfe2f
            | 0x200d | 0x200b..=0x200f | 0x2060..=0x206f);
        prev_zwj = code == 0x200d;
        ri_run = if is_ri { ri_run + 1 } else { 0 };
        match out.last_mut() {
            Some(last) if joins => last.push(ch),
            _ => out.push(ch.to_string()),
        }
    }
    out
}

/// `graphemeCells(grapheme)`: one cell for printable ASCII, two for emoji
/// presentation/ZWJ/regional indicators or East Asian wide characters, and
/// zero for a grapheme of only non-printing marks.
pub fn grapheme_cells(grapheme: &str) -> usize {
    if grapheme.chars().count() == 1 {
        let code = grapheme.chars().next().unwrap() as u32;
        if (0x20..=0x7e).contains(&code) {
            return 1;
        }
    }
    let base: String = grapheme
        .chars()
        .skip_while(|ch| is_default_ignorable(*ch) || ch.is_control() || is_mark(*ch))
        .collect();
    let Some(code) = base.chars().next().map(|ch| ch as u32) else {
        return 0;
    };
    if base.contains('\u{fe0f}') || base.contains('\u{200d}') || (0x1f1e6..=0x1f1ff).contains(&code) {
        return 2;
    }
    east_asian_width(code)
}

fn east_asian_width(code: u32) -> usize {
    const WIDE: &[(u32, u32)] = &[
        (0x1100, 0x115f), (0x2e80, 0x303e), (0x3041, 0x33ff), (0x3400, 0x4dbf),
        (0x4e00, 0x9fff), (0xa000, 0xa4cf), (0xa960, 0xa97f), (0xac00, 0xd7a3),
        (0xf900, 0xfaff), (0xfe10, 0xfe19), (0xfe30, 0xfe6f), (0xff00, 0xff60),
        (0xffe0, 0xffe6), (0x16fe0, 0x16fe4), (0x17000, 0x18cd5), (0x1b000, 0x1b2fb),
        (0x1f004, 0x1f004), (0x1f0cf, 0x1f0cf), (0x1f18e, 0x1f18e), (0x1f191, 0x1f19a),
        (0x1f200, 0x1f320), (0x1f32d, 0x1f335), (0x1f337, 0x1f37c), (0x1f37e, 0x1f393),
        (0x1f3a0, 0x1f3ca), (0x1f3cf, 0x1f3d3), (0x1f3e0, 0x1f3f0), (0x1f3f4, 0x1f3f4),
        (0x1f3f8, 0x1f43e), (0x1f440, 0x1f440), (0x1f442, 0x1f4fc), (0x1f4ff, 0x1f53d),
        (0x1f54b, 0x1f54e), (0x1f550, 0x1f567), (0x1f57a, 0x1f57a), (0x1f595, 0x1f596),
        (0x1f5a4, 0x1f5a4), (0x1f5fb, 0x1f64f), (0x1f680, 0x1f6c5), (0x1f6cc, 0x1f6cc),
        (0x1f6d0, 0x1f6d2), (0x1f6d5, 0x1f6d7), (0x1f6eb, 0x1f6ec), (0x1f6f4, 0x1f6fc),
        (0x1f7e0, 0x1f7eb), (0x1f90c, 0x1f93a), (0x1f93c, 0x1f945), (0x1f947, 0x1f978),
        (0x1f97a, 0x1f9cb), (0x1f9cd, 0x1f9ff), (0x1fa70, 0x1fa74), (0x1fa78, 0x1fa7a),
        (0x1fa80, 0x1fa86), (0x1fa90, 0x1faa8), (0x1fab0, 0x1fab6), (0x1fac0, 0x1fac2),
        (0x1fad0, 0x1fad6), (0x20000, 0x2fffd), (0x30000, 0x3fffd),
    ];
    if WIDE.iter().any(|(low, high)| (*low..=*high).contains(&code)) { 2 } else { 1 }
}

fn is_default_ignorable(ch: char) -> bool {
    matches!(ch as u32, 0x00ad | 0x034f | 0x061c | 0x115f | 0x1160 | 0x17b4 | 0x17b5
        | 0x180b..=0x180f | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f
        | 0x3164 | 0xfe00..=0xfe0f | 0xfeff | 0xffa0 | 0xfff0..=0xfff8
        | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a | 0xe0000..=0xe0fff)
}

fn is_mark(ch: char) -> bool {
    matches!(ch as u32, 0x0300..=0x036f | 0x0483..=0x0489 | 0x0591..=0x05bd
        | 0x0610..=0x061a | 0x064b..=0x065f | 0x0670 | 0x06d6..=0x06dc
        | 0x0900..=0x0903 | 0x093a..=0x094f | 0x0e31 | 0x0e34..=0x0e3a
        | 0x0e47..=0x0e4e | 0x1ab0..=0x1aff | 0x1dc0..=0x1dff | 0x20d0..=0x20f0
        | 0xfe20..=0xfe2f)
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

/// `sendTyped` with the real modifier state: the data goes through
/// `applyTerminalModifiers(data, modifiers)` and the flags it carried are the
/// ones consumed.
pub fn typed_send_with_modifiers(data: &str, modifiers: TerminalModifiers) -> TypedSend {
    let consumed = modifiers.ctrl || modifiers.alt;
    TypedSend {
        data: apply_terminal_modifiers(data, modifiers),
        consumed_modifiers: consumed,
    }
}

/// `sendTyped` when only whether any modifier is pending is known: pending
/// means Ctrl for this approximation of `consumeModifiers()`.
pub fn typed_send(data: &str, has_modifiers: bool) -> TypedSend {
    typed_send_with_modifiers(
        data,
        TerminalModifiers { ctrl: has_modifiers, alt: false },
    )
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

/// `terminalExtraKeySequence(key, consumeModifiers(), false)` for the named
/// key, returning `None` when the name is not a `TerminalExtraKey`.
pub fn extra_key_sequence(
    key: &str,
    modifiers: TerminalModifiers,
    application_cursor_keys: bool,
) -> Option<String> {
    let parsed = TerminalExtraKey::from_str(key)?;
    Some(terminal_extra_key_sequence(parsed, modifiers, application_cursor_keys))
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

#[cfg(test)]
mod long_lived_ui_tab_depth_tests {
    use super::*;

    #[test]
    fn width_counts_graphemes_and_wide_cells_as_the_source_does() {
        assert_eq!(terminal_width("abc"), 3);
        assert_eq!(terminal_width("hello world"), 11);
        assert_eq!(terminal_width("中文"), 4);
        assert_eq!(terminal_width("a中"), 3);
        assert_eq!(terminal_width("한"), 2);
        assert_eq!(terminal_width("e\u{301}"), 1);
        assert_eq!(terminal_width("👨‍👩‍👧"), 2);
        assert_eq!(terminal_width("🇨🇳"), 2);
        assert_eq!(terminal_width("α"), 1);
        assert_eq!(grapheme_cells("\u{301}"), 0);
    }

    #[test]
    fn display_columns_ignores_ansi_and_takes_the_max() {
        let lines = vec![
            "\u{1b}[31mred\u{1b}[0m".to_string(),
            "中文".to_string(),
            "ab".to_string(),
        ];
        assert_eq!(display_columns(&lines), 4);
        assert_eq!(display_columns(&["\u{1b}[0m".to_string(), "x".to_string()]), 1);
    }

    #[test]
    fn normalize_strips_left_and_right_box_borders() {
        let lines = vec![
            "┌────┐".to_string(),
            "│ foo │".to_string(),
            "└────┘".to_string(),
        ];
        assert_eq!(normalize_custom_panel_lines(&lines), vec!["foo ".to_string()]);
    }

    #[test]
    fn typed_send_applies_ctrl_and_alt_and_reports_consumption() {
        let none = TerminalModifiers { ctrl: false, alt: false };
        let ctrl = TerminalModifiers { ctrl: true, alt: false };
        let alt = TerminalModifiers { ctrl: false, alt: true };
        let both = TerminalModifiers { ctrl: true, alt: true };
        assert_eq!(
            typed_send_with_modifiers("c", none),
            TypedSend { data: "c".into(), consumed_modifiers: false }
        );
        assert_eq!(
            typed_send_with_modifiers("c", ctrl),
            TypedSend { data: "\u{3}".into(), consumed_modifiers: true }
        );
        assert_eq!(
            typed_send_with_modifiers("c", alt),
            TypedSend { data: "\u{1b}c".into(), consumed_modifiers: true }
        );
        assert_eq!(
            typed_send_with_modifiers("c", both),
            TypedSend { data: "\u{1b}\u{3}".into(), consumed_modifiers: true }
        );
        assert_eq!(
            typed_send_with_modifiers("ls\n", ctrl),
            TypedSend { data: "ls\n".into(), consumed_modifiers: true }
        );
        assert_eq!(typed_send("c", true).data, "\u{3}");
    }

    #[test]
    fn extra_key_sequences_match_terminal_extra_keys() {
        let none = TerminalModifiers { ctrl: false, alt: false };
        let ctrl = TerminalModifiers { ctrl: true, alt: false };
        assert_eq!(extra_key_sequence("ArrowUp", none, false).as_deref(), Some("\u{1b}[A"));
        assert_eq!(extra_key_sequence("ArrowUp", none, true).as_deref(), Some("\u{1b}OA"));
        assert_eq!(extra_key_sequence("ArrowUp", ctrl, false).as_deref(), Some("\u{1b}[1;5A"));
        assert_eq!(extra_key_sequence("PageUp", none, false).as_deref(), Some("\u{1b}[5~"));
        assert_eq!(extra_key_sequence("Escape", none, false).as_deref(), Some("\u{1b}"));
        assert_eq!(extra_key_sequence("Enter", none, false).as_deref(), Some("\r"));
        assert_eq!(extra_key_sequence("nope", none, false), None);
    }
}
