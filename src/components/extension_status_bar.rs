//! Translated from pi-web components/ExtensionStatusBar.tsx, function by
//! function: `EXTENSION_STATUS_COMMAND_PREFIX`, `extensionStatusCommand`,
//! `sanitizeExtensionStatusText`, `sortedStatuses`,
//! `formatExtensionStatusLine`, `buildExtensionStatusCells`,
//! `FOOTER_RESIZE_DELAY_MS`, and `ExtensionStatusBar`'s own decisions (the
//! footer's blank check, the plain status line, the shelf's classes).
//!
//! TODO(untranslated): the React tree (`ExtensionFooter`'s `<pre>`,
//! `useTerminalColumns`, the `window` focus listener, the status `<span>` and
//! command `<button>` bodies) — the data they draw is below; the elements need
//! a renderer.

use crate::lib::ansi::{resolve_tui_cursor_markers, strip_ansi};

pub const MODULE: &str = "components/ExtensionStatusBar.tsx";
pub const EXTENSION_STATUS_BAR_COMPONENT: &str = "ExtensionStatusBar";

/// `ctx.ui.setStatus("command:/mode toggle", "Build")` shows "Build" as a
/// button that sends `/mode toggle`. The command lives in the key because
/// setStatus has no room for it, and Pi's own footer prints only the text, so
/// the same status is still plain text there.
pub const EXTENSION_STATUS_COMMAND_PREFIX: &str = "command:";

/// The slash command a status key asks for, or null for an ordinary status.
pub fn extension_status_command(key: &str) -> Option<String> {
    let command = key.strip_prefix(EXTENSION_STATUS_COMMAND_PREFIX)?.trim();
    // `command.length > 1 && command.startsWith("/")`.
    if command.chars().count() > 1 && command.starts_with('/') {
        Some(command.to_string())
    } else {
        None
    }
}

/// `\r\n?` → `\n`, tabs → spaces, runs of spaces collapsed, every line trimmed,
/// then the whole text trimmed.
pub fn sanitize_extension_status_text(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<String> = normalized
        .split('\n')
        .map(|line| {
            let line = line.replace('\t', " ");
            let mut collapsed = String::new();
            let mut last_space = false;
            for ch in line.chars() {
                if ch == ' ' {
                    if !last_space {
                        collapsed.push(' ');
                    }
                    last_space = true;
                } else {
                    collapsed.push(ch);
                    last_space = false;
                }
            }
            collapsed.trim().to_string()
        })
        .collect();
    lines.join("\n").trim().to_string()
}

/// By key, in `localeCompare` order: a byte-wise comparison of the lowercased
/// keys, which is what the panel's keys (ASCII) need.
fn sorted_statuses(statuses: &[ExtensionStatusItem]) -> Vec<ExtensionStatusItem> {
    let mut next = statuses.to_vec();
    next.sort_by(|a, b| {
        let left = a.key.to_lowercase();
        let right = b.key.to_lowercase();
        left.cmp(&right).then_with(|| a.key.cmp(&b.key))
    });
    next
}

/// pi-web `lib/types.ts` `ExtensionStatusItem`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionStatusItem {
    pub key: String,
    pub text: String,
}

/// The plain-text line pi's own footer would print.
pub fn format_extension_status_line(statuses: &[ExtensionStatusItem]) -> String {
    sorted_statuses(statuses)
        .iter()
        .map(|item| sanitize_extension_status_text(&item.text))
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatusCell {
    Text { text: String },
    Command { command: String, label: String },
}

impl StatusCell {
    /// The plain text the cell contributes to the line's label.
    pub fn plain(&self) -> String {
        match self {
            Self::Text { text } => strip_ansi(text),
            Self::Command { label, .. } => label.clone(),
        }
    }
}

/// One cell per status, in key order. A status with nothing visible to show has
/// no cell.
///
/// Under a custom footer (`ctx.ui.setFooter()`) only the command buttons
/// remain: the statuses are the last line of pi's own footer, which the custom
/// one replaces, so it is the footer that prints them now (it reads them from
/// `footerData`). A button is the page's, and a footer's text cannot stand in
/// for it.
pub fn build_extension_status_cells(
    statuses: &[ExtensionStatusItem],
    custom_footer: bool,
) -> Vec<StatusCell> {
    let mut cells: Vec<StatusCell> = Vec::new();
    for item in sorted_statuses(statuses) {
        let text = sanitize_extension_status_text(&item.text);
        let command = extension_status_command(&item.key);
        if custom_footer && command.is_none() {
            continue;
        }
        if let Some(command) = command {
            let label = collapse_whitespace(&strip_ansi(&text));
            cells.push(StatusCell::Command {
                command: command.clone(),
                label: if label.is_empty() { command } else { label },
            });
        } else if !strip_ansi(&text).trim().is_empty() {
            cells.push(StatusCell::Text { text });
        }
    }
    cells
}

/// `stripAnsi(text).replace(/\s+/g, " ").trim()`.
fn collapse_whitespace(text: &str) -> String {
    let mut out = String::new();
    let mut last_space = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !last_space {
                out.push(' ');
            }
            last_space = true;
        } else {
            out.push(ch);
            last_space = false;
        }
    }
    out.trim().to_string()
}

pub const FOOTER_RESIZE_DELAY_MS: u64 = 120;

/// `isBlankAnsiLine` from pi-web lib/ansi.ts: no character but whitespace, and
/// no whitespace on a background colour or in reverse video either (a
/// component draws a bar or a rule as coloured spaces, an input its cursor as
/// a reversed one).
///
/// `lib/ansi.rs` (another line's file) has no `is_blank_ansi_line` yet;
/// integration should move this there and have this file import it.
pub fn is_blank_ansi_line(line: &str) -> bool {
    if !line.contains('\u{1b}') {
        return line.trim().is_empty();
    }
    visible_char_positions(&resolve_tui_cursor_markers(line))
        .iter()
        .all(|(_, ch, painted)| !*painted && ch.is_whitespace())
}

/// `visibleCharPositions`: every visible character of a terminal line, with
/// whether it is painted (on a background colour or in reverse video, so even a
/// space shows).
fn visible_char_positions(text: &str) -> Vec<(usize, char, bool)> {
    let mut positions: Vec<(usize, char, bool)> = Vec::new();
    let mut background = false;
    let mut reverse = false;
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b {
            // An SGR sequence: its parameters move the paint state.
            if let Some(end) = sgr_end(text, i) {
                for attribute in sgr_attributes(&text[i + 2..end]) {
                    match attribute.as_str() {
                        "0" => {
                            background = false;
                            reverse = false;
                        }
                        "49" => background = false,
                        "7" => reverse = true,
                        "27" => reverse = false,
                        _ if is_background(&attribute) => background = true,
                        _ => {}
                    }
                }
                i = end + 1;
                continue;
            }
            // Any other escape: skipped whole.
            if let Some(end) = escape_end(text, i) {
                i = end;
                continue;
            }
        }
        let Some(ch) = text[i..].chars().next() else {
            break;
        };
        positions.push((i, ch, background || reverse));
        i += ch.len_utf8();
    }
    positions
}

/// The index of the `m` closing an `\x1B[...` SGR at `start`.
fn sgr_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    if bytes.get(start + 1) != Some(&b'[') {
        return None;
    }
    let mut j = start + 2;
    while j < bytes.len() && (bytes[j].is_ascii_digit() || matches!(bytes[j], b';' | b':')) {
        j += 1;
    }
    (bytes.get(j) == Some(&b'm')).then_some(j)
}

/// The index just past any other escape sequence at `start` (OSC, CSI, two-byte).
fn escape_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    match *bytes.get(start + 1)? {
        b']' => {
            let mut j = start + 2;
            while j < bytes.len() && bytes[j] != 0x07 && bytes[j] != 0x1b {
                j += 1;
            }
            if bytes.get(j) == Some(&0x07) {
                Some(j + 1)
            } else if bytes.get(j + 1) == Some(&b'\\') {
                Some(j + 2)
            } else {
                None
            }
        }
        b'[' => {
            let mut j = start + 2;
            while j < bytes.len() && (0x30..=0x3f).contains(&bytes[j]) {
                j += 1;
            }
            while j < bytes.len() && (0x20..=0x2f).contains(&bytes[j]) {
                j += 1;
            }
            if j < bytes.len() && (0x40..=0x7e).contains(&bytes[j]) {
                Some(j + 1)
            } else {
                None
            }
        }
        0x40..=0x5a | 0x5c..=0x5f => Some(start + 2),
        _ => None,
    }
}

/// `sgrAttributes` (lib/ansi.ts): one entry per attribute, extended colours kept
/// with `;`-joined arguments.
fn sgr_attributes(params: &str) -> Vec<String> {
    let groups: Vec<&str> = params.split(';').collect();
    let mut attributes: Vec<String> = Vec::new();
    let mut i = 0;
    while i < groups.len() {
        let group = groups[i];
        if group.contains(':') {
            let parts: Vec<&str> = group.split(':').collect();
            let code = parts[0];
            let mode = parts.get(1).copied().unwrap_or("");
            let args = &parts[2.min(parts.len())..];
            let is_colour = matches!(code, "38" | "48" | "58");
            if is_colour && mode == "5" {
                attributes.push(format!("{code};5;{}", args.first().copied().unwrap_or("")));
            } else if is_colour && mode == "2" {
                let tail: Vec<&str> = args[args.len().saturating_sub(3)..].to_vec();
                attributes.push(format!("{code};2;{}", tail.join(";")));
            } else {
                attributes.push(group.to_string());
            }
            i += 1;
            continue;
        }
        let next = groups.get(i + 1).copied();
        if matches!(group, "38" | "48" | "58") && matches!(next, Some("5") | Some("2")) {
            let length = if next == Some("5") { 3 } else { 5 };
            let end = (i + length).min(groups.len());
            attributes.push(groups[i..end].join(";"));
            i += length - 1;
        } else if group.is_empty() {
            attributes.push("0".to_string());
        } else {
            attributes.push(format!("{}", group.parse::<f64>().unwrap_or(f64::NAN)));
        }
        i += 1;
    }
    attributes
}

fn is_background(attribute: &str) -> bool {
    let code: f64 = attribute
        .split(';')
        .next()
        .and_then(|code| code.parse().ok())
        .unwrap_or(f64::NAN);
    (40.0..=48.0).contains(&code) || (100.0..=107.0).contains(&code)
}

/// The footer's lines, or null when it draws nothing: pi's TUI gives a blank
/// footer no room.
pub fn extension_footer_text(footer: Option<&[String]>) -> Option<String> {
    let footer = footer?;
    if footer.iter().all(|line| is_blank_ansi_line(line)) {
        return None;
    }
    Some(footer.join("\n"))
}

/// `ExtensionHeader`'s decision: nothing to draw for no lines or only blank
/// ones.
pub fn extension_header_text(lines: Option<&[String]>) -> Option<String> {
    let lines = lines?;
    if lines.iter().all(|line| is_blank_ansi_line(line)) {
        return None;
    }
    Some(lines.join("\n"))
}

/// What the bar draws, and whether it draws at all.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ExtensionStatusBarView {
    pub cells: Vec<StatusCell>,
    /// The footer's text, when it draws something.
    pub footer_text: Option<String>,
    /// The accessible name of the status line: text cells stripped, command
    /// cells by their label, joined by spaces.
    pub plain_status_line: String,
    /// The shelf's classes: `has-widgets`, `has-status`, `has-commands`,
    /// `has-footer`.
    pub classes: Vec<&'static str>,
}

/// `ExtensionStatusBar`: no cells, no widgets and no footer draws nothing.
pub fn extension_status_bar_view(
    statuses: &[ExtensionStatusItem],
    widget_count: usize,
    footer: Option<&[String]>,
) -> Option<ExtensionStatusBarView> {
    let cells = build_extension_status_cells(statuses, footer.is_some());
    let footer_text = extension_footer_text(footer);
    if cells.is_empty() && widget_count == 0 && footer_text.is_none() {
        return None;
    }
    let plain_status_line = cells
        .iter()
        .map(|cell| cell.plain())
        .collect::<Vec<_>>()
        .join(" ");
    let mut classes: Vec<&'static str> = Vec::new();
    if widget_count > 0 {
        classes.push("has-widgets");
    }
    if !cells.is_empty() {
        classes.push("has-status");
    }
    if cells
        .iter()
        .any(|cell| matches!(cell, StatusCell::Command { .. }))
    {
        classes.push("has-commands");
    }
    if footer_text.is_some() {
        classes.push("has-footer");
    }
    Some(ExtensionStatusBarView {
        cells,
        footer_text,
        plain_status_line,
        classes,
    })
}

/// A command button's `title` and `aria-label`.
pub fn command_button_title(label: &str, command: &str) -> String {
    format!("{label} · {command}")
}

pub fn command_button_label(label: &str, command: &str) -> String {
    format!("{label} ({command})")
}

/// A command button is disabled without a handler or while commands are off.
pub fn command_button_disabled(has_handler: bool, commands_disabled: bool) -> bool {
    !has_handler || commands_disabled
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(key: &str, text: &str) -> ExtensionStatusItem {
        ExtensionStatusItem {
            key: key.to_string(),
            text: text.to_string(),
        }
    }

    #[test]
    fn module_and_prefix_match_source() {
        assert_eq!(EXTENSION_STATUS_COMMAND_PREFIX, "command:");
        assert_eq!(FOOTER_RESIZE_DELAY_MS, 120);
    }

    #[test]
    fn commands_need_a_slash_and_more_than_one_character() {
        assert_eq!(
            extension_status_command("command:/mode toggle").as_deref(),
            Some("/mode toggle")
        );
        // Trimmed first.
        assert_eq!(
            extension_status_command("command:  /mode  ").as_deref(),
            Some("/mode")
        );
        // A lone slash, no slash, another prefix: no command.
        assert_eq!(extension_status_command("command:/"), None);
        assert_eq!(extension_status_command("command:mode"), None);
        assert_eq!(extension_status_command("model:gpt"), None);
        assert_eq!(extension_status_command(""), None);
    }

    #[test]
    fn sanitizing_normalizes_lines_and_spaces() {
        assert_eq!(
            sanitize_extension_status_text(" a\t b \r\n c  d "),
            "a b\nc d"
        );
        assert_eq!(sanitize_extension_status_text("one\r\rtwo"), "one\n\ntwo");
        assert_eq!(sanitize_extension_status_text("   "), "");
    }

    #[test]
    fn the_line_is_sorted_and_joined() {
        let statuses = vec![status("b", "Second"), status("a", "First")];
        assert_eq!(format_extension_status_line(&statuses), "First Second");
        assert_eq!(format_extension_status_line(&[]), "");
        // Sanitized per status before joining.
        assert_eq!(
            format_extension_status_line(&[status("a", " x\t y ")]),
            "x y"
        );
    }

    #[test]
    fn cells_skip_what_shows_nothing() {
        let cells = build_extension_status_cells(
            &[status("a", "\u{1b}[31m\u{1b}[0m"), status("b", "Build")],
            false,
        );
        assert_eq!(
            cells,
            vec![StatusCell::Text {
                text: "Build".into()
            }]
        );
    }

    #[test]
    fn a_custom_footer_keeps_only_commands() {
        let statuses = vec![status("a", "Build"), status("command:/go", "Go there")];
        let plain = build_extension_status_cells(&statuses, false);
        assert_eq!(plain.len(), 2);
        let custom = build_extension_status_cells(&statuses, true);
        assert_eq!(
            custom,
            vec![StatusCell::Command {
                command: "/go".into(),
                label: "Go there".into()
            }]
        );
        // A command with no visible text is labelled by the command itself.
        let custom = build_extension_status_cells(&[status("command:/go", "  ")], true);
        assert_eq!(
            custom,
            vec![StatusCell::Command {
                command: "/go".into(),
                label: "/go".into()
            }]
        );
    }

    #[test]
    fn cells_are_in_key_order() {
        let cells = build_extension_status_cells(
            &[status("z", "Zed"), status("a", "Aye"), status("m", "Em")],
            false,
        );
        let texts: Vec<String> = cells
            .iter()
            .map(|cell| match cell {
                StatusCell::Text { text } => text.clone(),
                StatusCell::Command { label, .. } => label.clone(),
            })
            .collect();
        assert_eq!(texts, vec!["Aye", "Em", "Zed"]);
    }

    #[test]
    fn a_blank_footer_draws_nothing() {
        assert_eq!(extension_footer_text(None), None);
        // `[].every(...)` is true, so an empty footer is no footer at all.
        assert_eq!(extension_footer_text(Some(&[])), None);
        assert_eq!(
            extension_footer_text(Some(&["  ".to_string(), "\t".to_string()])),
            None
        );
        assert_eq!(
            extension_footer_text(Some(&["a".to_string(), "b".to_string()])).as_deref(),
            Some("a\nb")
        );
        assert_eq!(extension_header_text(None), None);
        assert_eq!(
            extension_header_text(Some(&[" \u{1b}[0m".to_string()])),
            None
        );
        assert_eq!(
            extension_header_text(Some(&["x".to_string()])).as_deref(),
            Some("x")
        );
    }

    #[test]
    fn nothing_to_draw_draws_nothing() {
        assert_eq!(extension_status_bar_view(&[], 0, None), None);
        // A footer of only blank lines is no reason to draw.
        assert_eq!(
            extension_status_bar_view(&[], 0, Some(&["  ".to_string()])),
            None
        );
        let view = extension_status_bar_view(&[], 0, Some(&["f".to_string()])).unwrap();
        assert_eq!(view.classes, vec!["has-footer"]);
    }

    #[test]
    fn the_shelf_classes_match_the_source() {
        let view = extension_status_bar_view(
            &[status("a", "Build"), status("command:/go", "Go")],
            2,
            Some(&["footer".to_string()]),
        )
        .unwrap();
        assert_eq!(
            view.classes,
            vec!["has-widgets", "has-status", "has-commands", "has-footer"]
        );
        // A custom footer leaves only the command buttons: `Build` is skipped.
        assert_eq!(view.plain_status_line, "Go");
        // A status line without widgets: no `has-widgets`.
        let view = extension_status_bar_view(&[status("a", "Build")], 0, None).unwrap();
        assert_eq!(view.classes, vec!["has-status"]);
        assert_eq!(view.footer_text, None);
    }

    #[test]
    fn the_plain_line_strips_ansi_from_text_cells() {
        let view =
            extension_status_bar_view(&[status("a", "\u{1b}[32mGreen\u{1b}[0m")], 0, None).unwrap();
        // The cell keeps its escapes (it is drawn as ANSI); only the plain
        // line is stripped.
        assert_eq!(view.plain_status_line, "Green");
        assert_eq!(
            view.cells,
            vec![StatusCell::Text {
                text: "\u{1b}[32mGreen\u{1b}[0m".into()
            }]
        );
    }

    #[test]
    fn command_buttons_match_source() {
        assert_eq!(
            command_button_title("Build", "/mode toggle"),
            "Build · /mode toggle"
        );
        assert_eq!(
            command_button_label("Build", "/mode toggle"),
            "Build (/mode toggle)"
        );
        assert!(command_button_disabled(false, false));
        assert!(command_button_disabled(true, true));
        assert!(!command_button_disabled(true, false));
    }
}
