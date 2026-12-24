//! Translated from pi-web lib/ansi.ts.
//!
//! Terminal text for the page: strip escapes and pi's zero-width cursor
//! markers, draw the fake cursor in reverse video, and split reverse-video
//! runs with their colours swapped.

pub const TUI_CURSOR_MARKER_PREFIX: &str = "\u{1b}_pi:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnsiRun {
    pub text: String,
    /// Whether the run is drawn in reverse video; its SGR colours are already swapped.
    pub reverse: bool,
}

/// `resolveTuiCursorMarkers`: fake-cursor spans become SGR 7/27; remaining APC
/// markers are removed.
pub fn resolve_tui_cursor_markers(text: &str) -> String {
    if !text.contains("\u{1b}_pi:") {
        return text.to_string();
    }
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        if starts_with(&chars, index, "\u{1b}_pi:fc\u{7}") {
            index += "\u{1b}_pi:fc\u{7}".chars().count();
            let start = index;
            let mut end = None;
            let mut cursor = index;
            while cursor < chars.len() {
                if starts_with(&chars, cursor, "\u{1b}_pi:/fc\u{7}") {
                    end = Some(cursor);
                    cursor += "\u{1b}_pi:/fc\u{7}".chars().count();
                    break;
                }
                if chars[cursor] == '\n' {
                    end = Some(cursor);
                    break;
                }
                cursor += 1;
            }
            let end = end.unwrap_or(chars.len());
            out.push_str("\u{1b}[7m");
            out.extend(&chars[start..end]);
            out.push_str("\u{1b}[27m");
            index = cursor;
            continue;
        }
        out.push(chars[index]);
        index += 1;
    }
    strip_markers(&out)
}

fn starts_with(chars: &[char], index: usize, prefix: &str) -> bool {
    let prefix: Vec<char> = prefix.chars().collect();
    index + prefix.len() <= chars.len() && chars[index..index + prefix.len()] == prefix[..]
}

fn strip_markers(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '\u{1b}' && index + 1 < chars.len() && chars[index + 1] == '_' {
            // APC marker: from `ESC _` to BEL or ST, never across a newline.
            let mut cursor = index + 2;
            while cursor < chars.len() && chars[cursor] != '\u{7}' && chars[cursor] != '\n' {
                if chars[cursor] == '\u{1b}' && chars.get(cursor + 1) == Some(&'\\') {
                    cursor += 2;
                    break;
                }
                cursor += 1;
            }
            if cursor < chars.len() && chars[cursor] == '\u{7}' {
                cursor += 1;
            } else if cursor < chars.len() && chars[cursor] == '\u{1b}' {
                cursor += 2.min(chars.len() - cursor);
            }
            index = cursor;
            continue;
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// `stripAnsi`: remove TUI markers and every ANSI escape.
pub fn strip_ansi(text: &str) -> String {
    if !text.contains('\u{1b}') {
        return text.to_string();
    }
    let stripped = strip_markers(text);
    let chars: Vec<char> = stripped.chars().collect();
    let mut out = String::new();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] != '\u{1b}' {
            out.push(chars[index]);
            index += 1;
            continue;
        }
        let next = chars.get(index + 1).copied();
        match next {
            Some(']') => {
                // OSC until BEL or ST.
                let mut cursor = index + 2;
                while cursor < chars.len() {
                    if chars[cursor] == '\u{7}' {
                        cursor += 1;
                        break;
                    }
                    if chars[cursor] == '\u{1b}' && chars.get(cursor + 1) == Some(&'\\') {
                        cursor += 2;
                        break;
                    }
                    cursor += 1;
                }
                index = cursor;
            }
            Some('[') => {
                // CSI: parameter/intermediate bytes then a final byte @-~.
                let mut cursor = index + 2;
                while cursor < chars.len() && !('@'..='~').contains(&chars[cursor]) {
                    cursor += 1;
                }
                index = (cursor + 1).min(chars.len());
            }
            Some(character) if ('@'..='Z').contains(&character) || ('\\'..='_').contains(&character) => {
                index += 2;
            }
            _ => {
                index += 1;
            }
        }
    }
    out
}

fn is_foreground(attribute: &str) -> bool {
    let code: u32 = attribute.split(';').next().unwrap_or("").parse().unwrap_or(0);
    (30..=38).contains(&code) || (90..=97).contains(&code)
}

fn is_background(attribute: &str) -> bool {
    let code: u32 = attribute.split(';').next().unwrap_or("").parse().unwrap_or(0);
    (40..=48).contains(&code) || (100..=107).contains(&code)
}

/// `sgrAttributes`: one entry per attribute; extended colours keep their args.
pub fn sgr_attributes(params: &str) -> Vec<String> {
    let groups: Vec<&str> = params.split(';').collect();
    let mut attributes = Vec::new();
    let mut index = 0usize;
    while index < groups.len() {
        let group = groups[index];
        if group.contains(':') {
            let parts: Vec<&str> = group.split(':').collect();
            let code = parts.first().copied().unwrap_or("");
            let mode = parts.get(1).copied().unwrap_or("");
            if matches!(code, "38" | "48" | "58") && mode == "5" {
                attributes.push(format!("{code};5;{}", parts.get(2).copied().unwrap_or("")));
            } else if matches!(code, "38" | "48" | "58") && mode == "2" {
                let args: Vec<&str> = parts.iter().skip(2).rev().take(3).rev().copied().collect();
                attributes.push(format!("{code};2;{}", args.join(";")));
            } else {
                attributes.push(group.to_string());
            }
            index += 1;
            continue;
        }
        if matches!(group, "38" | "48" | "58")
            && matches!(groups.get(index + 1).copied(), Some("5") | Some("2"))
        {
            let length = if groups[index + 1] == "5" { 3 } else { 5 };
            attributes.push(groups[index..(index + length).min(groups.len())].join(";"));
            index += length;
            continue;
        }
        attributes.push(if group.is_empty() {
            "0".to_string()
        } else {
            group.parse::<u32>().map(|code| code.to_string()).unwrap_or_else(|_| group.to_string())
        });
        index += 1;
    }
    attributes
}

fn swap_plane(attribute: &str) -> String {
    let mut parts = attribute.split(';');
    let code: u32 = parts.next().unwrap_or("").parse().unwrap_or(0);
    let shifted = if is_foreground(attribute) { code + 10 } else { code.saturating_sub(10) };
    let rest: Vec<&str> = parts.collect();
    if rest.is_empty() {
        shifted.to_string()
    } else {
        format!("{shifted};{}", rest.join(";"))
    }
}

/// `splitReverseVideo`: runs in and out of reverse video with colours swapped
/// inside reversed runs.
pub fn split_reverse_video(text: &str) -> Vec<AnsiRun> {
    if !text.contains("\u{1b}[") {
        return vec![AnsiRun { text: text.to_string(), reverse: false }];
    }
    let chars: Vec<char> = text.chars().collect();
    let mut runs: Vec<AnsiRun> = Vec::new();
    let mut foreground: Option<String> = None;
    let mut background: Option<String> = None;
    let mut reverse = false;
    let mut current = AnsiRun { text: String::new(), reverse: false };
    let mut last = 0usize;
    let mut index = 0usize;
    while index < chars.len() {
        if !starts_with(&chars, index, "\u{1b}[") {
            index += 1;
            continue;
        }
        let mut cursor = index + 2;
        while cursor < chars.len() && chars[cursor] != 'm' {
            cursor += 1;
        }
        if cursor >= chars.len() {
            break;
        }
        let sequence: String = chars[index..=cursor].iter().collect();
        let params: String = chars[index + 2..cursor].iter().collect();
        current.text.extend(&chars[last..index]);
        last = cursor + 1;
        let was_reverse = reverse;
        let mut kept: Vec<String> = Vec::new();
        for attribute in sgr_attributes(&params) {
            match attribute.as_str() {
                "0" => {
                    foreground = None;
                    background = None;
                    reverse = false;
                    kept = vec!["0".to_string()];
                }
                "7" => reverse = true,
                "27" => reverse = false,
                "39" => foreground = None,
                "49" => background = None,
                value if is_foreground(value) => foreground = Some(value.to_string()),
                value if is_background(value) => background = Some(value.to_string()),
                _ => kept.push(attribute),
            }
        }
        if reverse != current.reverse {
            if !current.text.is_empty() {
                runs.push(std::mem::replace(&mut current, AnsiRun { text: String::new(), reverse }));
            } else {
                current.reverse = reverse;
            }
        }
        if !was_reverse && !reverse {
            current.text.push_str(&sequence);
            index = cursor + 1;
            continue;
        }
        let mut colours: Vec<String> = Vec::new();
        if reverse {
            if let Some(background) = background.as_ref() {
                let swapped = swap_plane(background);
                colours.push(if is_foreground(&swapped) { swapped } else { "39".to_string() });
            }
            if let Some(foreground) = foreground.as_ref() {
                let swapped = swap_plane(foreground);
                colours.push(if is_background(&swapped) { swapped } else { "49".to_string() });
            }
        }
        if !kept.is_empty() {
            current.text.push_str(&format!("\u{1b}[{}m", kept.join(";")));
        }
        if !colours.is_empty() {
            current.text.push_str(&format!("\u{1b}[{}m", colours.join(";")));
        }
        index = cursor + 1;
    }
    current.text.extend(&chars[last..]);
    if !current.text.is_empty() {
        runs.push(current);
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_sgr_and_osc() {
        assert_eq!(strip_ansi("\x1b[31mred\x1b[0m"), "red");
        assert_eq!(strip_ansi("\x1b]0;title\x07text"), "text");
        assert_eq!(strip_ansi("\x1b]8;;https://x\x1b\\link\x1b]8;;\x1b\\"), "link");
        assert_eq!(strip_ansi("plain"), "plain");
        assert_eq!(strip_ansi("\x1b[2K\x1b[1A"), "");
    }

    #[test]
    fn strips_tui_markers() {
        assert_eq!(strip_ansi("a\x1b_pi:c\x07b"), "ab");
        assert_eq!(strip_ansi("a\x1b_pi:/fc\x07b"), "ab");
    }

    #[test]
    fn fake_cursor_becomes_reverse_video() {
        assert_eq!(
            resolve_tui_cursor_markers("a\x1b_pi:fc\x07x\x1b_pi:/fc\x07b"),
            "a\x1b[7mx\x1b[27mb"
        );
        // An unterminated cursor runs to the end of the line only.
        assert_eq!(resolve_tui_cursor_markers("a\x1b_pi:fc\x07xy\nz"), "a\x1b[7mxy\x1b[27m\nz");
        assert_eq!(resolve_tui_cursor_markers("plain"), "plain");
    }

    #[test]
    fn sgr_attributes_keep_extended_colours() {
        assert_eq!(sgr_attributes("1;31"), vec!["1", "31"]);
        assert_eq!(sgr_attributes(""), vec!["0"]);
        assert_eq!(sgr_attributes("38;5;196"), vec!["38;5;196"]);
        assert_eq!(sgr_attributes("38;2;1;2;3"), vec!["38;2;1;2;3"]);
        assert_eq!(sgr_attributes("38:5:196"), vec!["38;5;196"]);
        assert_eq!(sgr_attributes("4:3"), vec!["4:3"]);
    }

    #[test]
    fn split_reverse_video_swaps_colours() {
        let runs = split_reverse_video("a\x1b[31mred\x1b[7mrev\x1b[27mb");
        assert!(!runs[0].reverse);
        assert!(runs[0].text.starts_with('a'));
        assert!(runs[0].text.contains("\x1b[31mred"));
        let reversed: Vec<&AnsiRun> = runs.iter().filter(|run| run.reverse).collect();
        assert_eq!(reversed.len(), 1);
        assert!(reversed[0].text.contains("41"), "{}", reversed[0].text);
        assert_eq!(runs.last().unwrap().text, "b");
    }

    #[test]
    fn split_without_sgr_is_one_run() {
        assert_eq!(split_reverse_video("plain"), vec![AnsiRun { text: "plain".into(), reverse: false }]);
    }
}
