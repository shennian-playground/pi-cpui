//! Translated from pi-web lib/ansi.ts (strip + cursor markers;
//! SGR run splitting for ansi_up is web-render specific, later).

/// pi-tui zero-width APC markers: `\x1B_pi:c\x07` etc. A marker
/// never spans a line.
fn strip_tui_markers(text: &str) -> String {
    let mut out = String::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if text[i..].starts_with("\u{1b}_pi:") {
            let rest = &text[i + 5..];
            let end = rest.find(['\u{7}', '\u{1b}', '\n']);
            match end {
                Some(at) if rest.as_bytes()[at] == 0x07 => {
                    i += 5 + at + 1;
                    continue;
                }
                Some(at) if rest[at..].starts_with("\u{1b}\\") => {
                    i += 5 + at + 2;
                    continue;
                }
                _ => {}
            }
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// The fake cursor in reverse video, no markers.
pub fn resolve_tui_cursor_markers(text: &str) -> String {
    if !text.contains("\u{1b}_pi:") {
        return text.to_string();
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("\u{1b}_pi:fc\u{7}") {
        out.push_str(&rest[..at]);
        let after = &rest[at + 8..];
        let line_end = after.find('\n').unwrap_or(after.len());
        let end_marker = after[..line_end].find("\u{1b}_pi:/fc\u{7}");
        let (inner, consumed) = match end_marker {
            Some(m) => (&after[..m], m + 9),
            None => (&after[..line_end], line_end),
        };
        out.push_str(&format!("\u{1b}[7m{inner}\u{1b}[27m"));
        rest = &after[consumed..];
    }
    out.push_str(rest);
    strip_tui_markers(&out)
}

pub fn strip_ansi(text: &str) -> String {
    if !text.contains('\u{1b}') {
        return text.to_string();
    }
    let text = strip_tui_markers(text);
    let mut out = String::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b']' => {
                    // OSC until BEL or ST
                    let mut j = i + 2;
                    while j < bytes.len() && bytes[j] != 0x07 && bytes[j] != 0x1b {
                        j += 1;
                    }
                    if j < bytes.len() && bytes[j] == 0x07 {
                        i = j + 1;
                        continue;
                    }
                    if j + 1 < bytes.len() && bytes[j + 1] == b'\\' {
                        i = j + 2;
                        continue;
                    }
                }
                b'[' => {
                    let mut j = i + 2;
                    while j < bytes.len() && (0x30..=0x3f).contains(&bytes[j]) {
                        j += 1;
                    }
                    while j < bytes.len() && (0x20..=0x2f).contains(&bytes[j]) {
                        j += 1;
                    }
                    if j < bytes.len() && (0x40..=0x7e).contains(&bytes[j]) {
                        i = j + 1;
                        continue;
                    }
                }
                0x40..=0x5a | 0x5c..=0x5f => {
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strip_matches_source() {
        assert_eq!(strip_ansi("plain"), "plain");
        assert_eq!(strip_ansi("\u{1b}[31mred\u{1b}[0m"), "red");
        assert_eq!(strip_ansi("\u{1b}]8;;http://x\u{7}link\u{1b}]8;;\u{7}"), "link");
        assert_eq!(strip_ansi("a\u{1b}_pi:c\u{7}b"), "ab");
        assert_eq!(resolve_tui_cursor_markers("\u{1b}_pi:fc\u{7}x\u{1b}_pi:/fc\u{7}y"), "\u{1b}[7mx\u{1b}[27my");
    }
}
