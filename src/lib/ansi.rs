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

/// Terminal columns of one grapheme, as pi-tui's `visibleWidth()` counts them.
/// A wide character takes two columns; an emoji presentation, a ZWJ sequence
/// and a regional indicator take two; everything else ASCII is one.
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
    if base.contains('\u{fe0f}') || base.contains('\u{200d}') || (0x1f1e6..=0x1f1ff).contains(&code)
    {
        return 2;
    }
    east_asian_width(code)
}

/// The East Asian Width table's `W`/`F` ranges: two terminal columns.
fn east_asian_width(code: u32) -> usize {
    const WIDE: &[(u32, u32)] = &[
        (0x1100, 0x115f),
        (0x2e80, 0x303e),
        (0x3041, 0x33ff),
        (0x3400, 0x4dbf),
        (0x4e00, 0x9fff),
        (0xa000, 0xa4cf),
        (0xa960, 0xa97f),
        (0xac00, 0xd7a3),
        (0xf900, 0xfaff),
        (0xfe10, 0xfe19),
        (0xfe30, 0xfe6f),
        (0xff00, 0xff60),
        (0xffe0, 0xffe6),
        (0x16fe0, 0x16fe4),
        (0x17000, 0x18cd5),
        (0x1b000, 0x1b2fb),
        (0x1f004, 0x1f004),
        (0x1f0cf, 0x1f0cf),
        (0x1f18e, 0x1f18e),
        (0x1f191, 0x1f19a),
        (0x1f200, 0x1f320),
        (0x1f32d, 0x1f335),
        (0x1f337, 0x1f37c),
        (0x1f37e, 0x1f393),
        (0x1f3a0, 0x1f3ca),
        (0x1f3cf, 0x1f3d3),
        (0x1f3e0, 0x1f3f0),
        (0x1f3f4, 0x1f3f4),
        (0x1f3f8, 0x1f43e),
        (0x1f440, 0x1f440),
        (0x1f442, 0x1f4fc),
        (0x1f4ff, 0x1f53d),
        (0x1f54b, 0x1f54e),
        (0x1f550, 0x1f567),
        (0x1f57a, 0x1f57a),
        (0x1f595, 0x1f596),
        (0x1f5a4, 0x1f5a4),
        (0x1f5fb, 0x1f64f),
        (0x1f680, 0x1f6c5),
        (0x1f6cc, 0x1f6cc),
        (0x1f6d0, 0x1f6d2),
        (0x1f6d5, 0x1f6d7),
        (0x1f6eb, 0x1f6ec),
        (0x1f6f4, 0x1f6fc),
        (0x1f7e0, 0x1f7eb),
        (0x1f90c, 0x1f93a),
        (0x1f93c, 0x1f945),
        (0x1f947, 0x1f978),
        (0x1f97a, 0x1f9cb),
        (0x1f9cd, 0x1f9ff),
        (0x1fa70, 0x1fa74),
        (0x1fa78, 0x1fa7a),
        (0x1fa80, 0x1fa86),
        (0x1fa90, 0x1faa8),
        (0x1fab0, 0x1fab6),
        (0x1fac0, 0x1fac2),
        (0x1fad0, 0x1fad6),
        (0x20000, 0x2fffd),
        (0x30000, 0x3fffd),
    ];
    if WIDE
        .iter()
        .any(|(low, high)| (*low..=*high).contains(&code))
    {
        2
    } else {
        1
    }
}

/// `\p{Default_Ignorable_Code_Point}` as far as this file needs it: the joiners
/// and variation selectors a grapheme may start with.
fn is_default_ignorable(ch: char) -> bool {
    matches!(ch as u32, 0x00ad | 0x034f | 0x061c | 0x115f | 0x1160 | 0x17b4 | 0x17b5
        | 0x180b..=0x180f | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f
        | 0x3164 | 0xfe00..=0xfe0f | 0xfeff | 0xffa0 | 0xfff0..=0xfff8
        | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a | 0xe0000..=0xe0fff)
}

/// `\p{M}`: a combining mark, which a grapheme may start with after cutting.
fn is_mark(ch: char) -> bool {
    matches!(ch as u32, 0x0300..=0x036f | 0x0483..=0x0489 | 0x0591..=0x05bd
        | 0x0610..=0x061a | 0x064b..=0x065f | 0x0670 | 0x06d6..=0x06dc
        | 0x0900..=0x0903 | 0x093a..=0x094f | 0x0e31 | 0x0e34..=0x0e3a
        | 0x0e47..=0x0e4e | 0x1ab0..=0x1aff | 0x1dc0..=0x1dff | 0x20d0..=0x20f0
        | 0xfe20..=0xfe2f)
}

/// `\p{S}`: a symbol, as far as `boxed_cells` asks (a symbol a fallback face
/// may draw at its own width, e.g. ☑ or ✓).
fn is_symbol(grapheme: &str) -> bool {
    let Some(code) = grapheme.chars().next().map(|ch| ch as u32) else {
        return false;
    };
    matches!(code, 0x00a2..=0x00a6 | 0x00a9 | 0x00ae | 0x00b0 | 0x00b1 | 0x00b6 | 0x00d7 | 0x00f7
        | 0x2044 | 0x2052 | 0x207a..=0x207c | 0x208a..=0x208c | 0x2100..=0x214f
        | 0x2190..=0x2bff | 0x1f000..=0x1faff)
}

/// The cells a grapheme must be boxed in to keep its terminal columns, or 0 to
/// leave it as text. Wide characters, and symbols a fallback face may draw at
/// its own width. Letters stay text; box drawing and arrows come from the
/// "Terminal Drawing" faces, already sized to the column.
fn boxed_cells(grapheme: &str) -> usize {
    let cells = grapheme_cells(grapheme);
    if cells == 2 {
        return 2;
    }
    if cells != 1 || !is_symbol(grapheme) {
        return 0;
    }
    let code = grapheme.chars().next().unwrap() as u32;
    if (0x2190..=0x21ff).contains(&code) || (0x2500..=0x259f).contains(&code) {
        0
    } else {
        1
    }
}

/// A text's graphemes, as `Intl.Segmenter` would give them: a base character
/// plus the marks and joiners after it.
fn graphemes(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut prev_zwj = false;
    for ch in text.chars() {
        let joins = prev_zwj
            || matches!(ch as u32, 0x0300..=0x036f | 0xfe00..=0xfe0f | 0x200d | 0x0483..=0x0489);
        prev_zwj = ch as u32 == 0x200d;
        match out.last_mut() {
            Some(last) if joins => last.push(ch),
            _ => out.push(ch.to_string()),
        }
    }
    out
}

/// Terminal columns of a line without escapes.
pub fn terminal_width(text: &str) -> usize {
    if text.is_ascii() {
        return text.chars().count();
    }
    graphemes(text)
        .iter()
        .map(|grapheme| grapheme_cells(grapheme))
        .sum()
}

/// Puts the characters of `ansi_up`'s HTML that a font may draw off the column
/// grid in a box of their terminal width (`.ansi-cell-1` / `.ansi-cell-2`).
/// Tags and their attributes are left alone; entities are ASCII and never
/// wrapped.
pub fn wrap_terminal_cells(html: &str) -> String {
    if html.is_ascii() {
        return html.to_string();
    }
    // `html.split(/(<[^>]*>)/)`: the tags land at odd indices.
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    let mut text = String::new();
    for ch in html.chars() {
        if in_tag {
            tag.push(ch);
            if ch == '>' {
                out.push_str(&wrap_text(&text));
                text.clear();
                out.push_str(&tag);
                tag.clear();
                in_tag = false;
            }
            continue;
        }
        if ch == '<' {
            out.push_str(&wrap_text(&text));
            text.clear();
            in_tag = true;
            tag.push(ch);
            continue;
        }
        text.push(ch);
    }
    out.push_str(&wrap_text(&text));
    if !tag.is_empty() {
        out.push_str(&tag);
    }
    out
}

fn wrap_text(part: &str) -> String {
    if part.is_ascii() {
        return part.to_string();
    }
    let mut out = String::new();
    for segment in graphemes(part) {
        let cells = if segment.is_ascii() {
            0
        } else {
            boxed_cells(&segment)
        };
        if cells > 0 {
            out.push_str(&format!(
                "<span class=\"ansi-cell-{cells}\">{segment}</span>"
            ));
        } else {
            out.push_str(&segment);
        }
    }
    out
}

/// `TUI_CURSOR_MARKER_RE`: pi-tui's zero-width APC markers, never spanning a
/// line. Exposed as its pattern text; matching is `strip_markers` above.
pub const TUI_CURSOR_MARKER_RE: &str = "\\x1B_pi:[^\\x07\\x1B\\n]*(?:\\x07|\\x1B\\\\)";

#[derive(Clone, Copy, Default)]
struct SgrPaint {
    background: bool,
    reverse: bool,
}

fn paint_after_sgr(params: &str, paint: SgrPaint) -> SgrPaint {
    let mut paint = paint;
    for attribute in sgr_attributes(params) {
        match attribute.as_str() {
            "0" => paint = SgrPaint::default(),
            "49" => paint.background = false,
            "7" => paint.reverse = true,
            "27" => paint.reverse = false,
            _ if is_background(&attribute) => paint.background = true,
            _ => {}
        }
    }
    paint
}

struct VisibleChar {
    start: usize,
    end: usize,
    ch: char,
    painted: bool,
}

/// The characters a terminal line shows, each with whether it is painted: on
/// a background colour or in reverse video, so even a space shows.
fn visible_char_positions(text: &str) -> Vec<VisibleChar> {
    let bytes = text.as_bytes();
    let mut positions = Vec::new();
    let mut paint = SgrPaint::default();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == 0x1b {
            // SGR at i?
            if bytes.get(i + 1) == Some(&b'[') {
                let mut j = i + 2;
                while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b';' || bytes[j] == b':') {
                    j += 1;
                }
                if bytes.get(j) == Some(&b'm') {
                    paint = paint_after_sgr(&text[i + 2..j], paint);
                    i = j + 1;
                    continue;
                }
            }
            // Any other escape: OSC to BEL/ST, CSI to final byte, else two bytes.
            match bytes.get(i + 1) {
                Some(b']') => {
                    let mut j = i + 2;
                    while j < bytes.len() {
                        if bytes[j] == 0x07 {
                            j += 1;
                            break;
                        }
                        if bytes[j] == 0x1b && bytes.get(j + 1) == Some(&b'\\') {
                            j += 2;
                            break;
                        }
                        j += 1;
                    }
                    i = j;
                    continue;
                }
                Some(b'[') => {
                    let mut j = i + 2;
                    while j < bytes.len() && !(0x40..=0x7e).contains(&bytes[j]) {
                        j += 1;
                    }
                    i = (j + 1).min(bytes.len());
                    continue;
                }
                Some(&b) if (0x40..=0x5f).contains(&b) => {
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        let ch = text[i..].chars().next().unwrap();
        positions.push(VisibleChar {
            start: i,
            end: i + ch.len_utf8(),
            ch,
            painted: paint.background || paint.reverse,
        });
        i += ch.len_utf8();
    }
    positions
}

/// Whether a terminal line shows nothing: no character but whitespace, and no
/// whitespace on a background colour or in reverse video either.
pub fn is_blank_ansi_line(line: &str) -> bool {
    if !line.contains('\u{1b}') {
        return line.trim().is_empty();
    }
    visible_char_positions(&resolve_tui_cursor_markers(line))
        .iter()
        .all(|position| !position.painted && position.ch.is_whitespace())
}

fn remove_visible_char_at(text: &str, index: usize) -> String {
    let positions = visible_char_positions(text);
    match positions.get(index) {
        Some(pos) => format!("{}{}", &text[..pos.start], &text[pos.end..]),
        None => text.to_string(),
    }
}

/// Drops the trailing spaces a line shows as nothing, keeping escapes between.
fn trim_end_visible_spaces(text: &str) -> String {
    let positions = visible_char_positions(text);
    let mut next = text.to_string();
    for position in positions.iter().rev() {
        if position.painted || !position.ch.is_whitespace() {
            break;
        }
        next = format!("{}{}", &next[..position.start], &next[position.end..]);
    }
    next
}

fn is_horizontal_frame_line(plain: &str) -> bool {
    let chars: Vec<char> = plain.chars().collect();
    chars.len() >= 3
        && "┌├└╭╰".contains(chars[0])
        && "┐┤┘╮╯".contains(chars[chars.len() - 1])
        && chars[1..chars.len() - 1]
            .iter()
            .all(|ch| "─┬┴┼".contains(*ch))
}

/// A custom panel's lines without its frame: horizontal frame lines dropped,
/// side borders (and one space after the left one) removed, blank painted
/// rows at the edges kept only in the middle. All-blank input falls back to
/// the lines as resolved.
pub fn normalize_custom_panel_lines(lines: &[String]) -> Vec<String> {
    let mut normalized: Vec<String> = Vec::new();
    for raw_line in lines {
        let line_without_cursor = resolve_tui_cursor_markers(raw_line);
        let plain = strip_ansi(&line_without_cursor);
        if is_horizontal_frame_line(plain.trim_end()) {
            continue;
        }
        let mut line = line_without_cursor;
        let first = visible_char_positions(&line).first().map(|pos| pos.ch);
        if first == Some('│') || first == Some('┃') {
            line = remove_visible_char_at(&line, 0);
            if visible_char_positions(&line).first().map(|pos| pos.ch) == Some(' ') {
                line = remove_visible_char_at(&line, 0);
            }
        }
        let positions = visible_char_positions(&line);
        let right = positions
            .iter()
            .rposition(|pos| !pos.ch.is_whitespace());
        if let Some(index) = right {
            if positions[index].ch == '│' || positions[index].ch == '┃' {
                line = remove_visible_char_at(&line, index);
            }
        }
        normalized.push(trim_end_visible_spaces(&line));
    }
    while normalized.first().is_some_and(|line| is_blank_ansi_line(line)) {
        normalized.remove(0);
    }
    while normalized.last().is_some_and(|line| is_blank_ansi_line(line)) {
        normalized.pop();
    }
    if normalized.is_empty() {
        lines.iter().map(|line| resolve_tui_cursor_markers(line)).collect()
    } else {
        normalized
    }
}

#[cfg(test)]
mod ansi_depth2_tests {
    use super::*;

    #[test]
    fn blank_lines_count_painted_spaces_as_shown() {
        assert!(is_blank_ansi_line("   "));
        assert!(is_blank_ansi_line("\u{1b}[31m  \u{1b}[0m"));
        assert!(!is_blank_ansi_line("\u{1b}[41m  \u{1b}[0m"));
        assert!(!is_blank_ansi_line("\u{1b}[7m \u{1b}[27m"));
        assert!(!is_blank_ansi_line(" x "));
        // Background turned off again before the spaces.
        assert!(is_blank_ansi_line("\u{1b}[41m\u{1b}[49m  "));
    }

    #[test]
    fn panel_lines_lose_their_frame() {
        let lines: Vec<String> = [
            "┌──────┐",
            "│ hello │",
            "│ world │",
            "└──────┘",
        ]
        .iter()
        .map(|line| line.to_string())
        .collect();
        assert_eq!(normalize_custom_panel_lines(&lines), ["hello", "world"]);
        // Painted blank row in the middle stays; edge blanks go.
        let lines: Vec<String> = ["", "\u{1b}[41m  \u{1b}[0m", "x", " "]
            .iter()
            .map(|line| line.to_string())
            .collect();
        let out = normalize_custom_panel_lines(&lines);
        assert_eq!(out.len(), 2);
        assert_eq!(out[1], "x");
        // All blank falls back to the resolved lines.
        let lines: Vec<String> = vec![" ".to_string(), "".to_string()];
        assert_eq!(normalize_custom_panel_lines(&lines), lines);
    }

    #[test]
    fn widths_and_cell_boxes_match_source() {
        assert_eq!(terminal_width("abc"), 3);
        assert_eq!(terminal_width("你好"), 4);
        assert_eq!(grapheme_cells("a"), 1);
        assert_eq!(grapheme_cells("🇨🇳"), 2);
        assert_eq!(
            wrap_terminal_cells("<b>你</b>✓"),
            "<b><span class=\"ansi-cell-2\">你</span></b><span class=\"ansi-cell-1\">✓</span>"
        );
    }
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
