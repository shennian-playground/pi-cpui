//! Translated from pi-web components/AnsiText.tsx, plus the two `lib/ansi.ts`
//! functions the component body runs (`splitReverseVideo`,
//! `wrapTerminalCells`) and their SGR helpers.
//!
//! TODO(untranslated): `AnsiText`'s `ansi_up` render (`new AnsiUp()`,
//! `use_classes = true`, `ansi_to_html`) and its `useMemo`/React mount — the
//! `ansi_up` package is a browser library with no Rust port here, so the
//! component's HTML comes out of `ansi_html` with the runs already joined and
//! the links already given `target="_blank"`, ready for a renderer to insert.
//!
//! `split_reverse_video` and `wrap_terminal_cells` belong in `lib/ansi.rs`
//! (another line's file): they are copied here so this file's translation is
//! complete, and integration should move them and have the component call the
//! lib's versions.

pub const MODULE: &str = "components/AnsiText.tsx";
pub const ANSI_TEXT_COMPONENT: &str = "AnsiText";

/// One run of terminal text: its escapes, and whether it is drawn in reverse
/// video (its SGR colours are already swapped).
#[derive(Clone, Debug, PartialEq)]
pub struct AnsiRun {
    pub text: String,
    pub reverse: bool,
}

// ── SGR parsing (lib/ansi.ts, private helpers) ──

/// An SGR sequence's parameters, one entry per attribute. An extended colour
/// keeps its arguments, written with `;` (`38;5;n`, `38;2;r;g;b`, also from
/// the `38:2::r:g:b` form); any other attribute with `:` sub-parameters (`4:3`,
/// a curly underline) stays one entry, as written.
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
            // `String(Number(group))`: a non-number is "NaN", as in the source.
            match group.parse::<f64>() {
                Ok(number) => attributes.push(format!("{}", number)),
                Err(_) => attributes.push("NaN".to_string()),
            }
        }
        i += 1;
    }
    attributes
}

fn attribute_code(attribute: &str) -> f64 {
    attribute
        .split(';')
        .next()
        .and_then(|code| code.parse::<f64>().ok())
        .unwrap_or(f64::NAN)
}

fn is_foreground(attribute: &str) -> bool {
    let code = attribute_code(attribute);
    (30.0..=38.0).contains(&code) || (90.0..=97.0).contains(&code)
}

fn is_background(attribute: &str) -> bool {
    let code = attribute_code(attribute);
    (40.0..=48.0).contains(&code) || (100.0..=107.0).contains(&code)
}

/// The same colour drawn on the other plane: `31` and `41`, `38;5;n` and
/// `48;5;n`, `91` and `101`.
fn swap_plane(attribute: &str) -> String {
    let mut parts = attribute.split(';');
    let code = parts.next().unwrap_or("");
    let number: f64 = code.parse().unwrap_or(f64::NAN);
    let shifted = number
        + if is_foreground(attribute) {
            10.0
        } else {
            -10.0
        };
    let code = if shifted.is_nan() {
        "NaN".to_string()
    } else {
        format!("{}", shifted)
    };
    std::iter::once(code)
        .chain(parts.map(|part| part.to_string()))
        .collect::<Vec<String>>()
        .join(";")
}

/// Splits terminal text into runs in and out of reverse video (SGR 7), which
/// ansi_up does not draw. Inside a reversed run every colour is written on the
/// other plane, so a renderer that gives the run the default colours swapped
/// draws what a terminal does.
pub fn split_reverse_video(text: &str) -> Vec<AnsiRun> {
    if !text.contains("\u{1b}[") {
        return vec![AnsiRun {
            text: text.to_string(),
            reverse: false,
        }];
    }
    let mut runs: Vec<AnsiRun> = Vec::new();
    let mut fg: Option<String> = None;
    let mut bg: Option<String> = None;
    let mut reverse = false;
    let mut current = AnsiRun {
        text: String::new(),
        reverse: false,
    };
    let mut last = 0usize;
    for (start, sequence, params) in sgr_sequences(text) {
        current.text.push_str(&text[last..start]);
        last = start + sequence.len();
        let was_reverse = reverse;
        let mut kept: Vec<String> = Vec::new();
        for attribute in sgr_attributes(&params) {
            match attribute.as_str() {
                "0" => {
                    fg = None;
                    bg = None;
                    reverse = false;
                    kept = vec!["0".to_string()];
                }
                "7" => reverse = true,
                "27" => reverse = false,
                "39" => fg = None,
                "49" => bg = None,
                _ if is_foreground(&attribute) => fg = Some(attribute),
                _ if is_background(&attribute) => bg = Some(attribute),
                _ => kept.push(attribute),
            }
        }
        if reverse != current.reverse {
            if !current.text.is_empty() {
                runs.push(current);
            }
            current = AnsiRun {
                text: String::new(),
                reverse,
            };
        }
        if !was_reverse && !reverse {
            current.text.push_str(&sequence);
            continue;
        }
        let colours: [String; 2] = if reverse {
            [
                bg.as_deref()
                    .map(swap_plane)
                    .unwrap_or_else(|| "39".to_string()),
                fg.as_deref()
                    .map(swap_plane)
                    .unwrap_or_else(|| "49".to_string()),
            ]
        } else {
            [
                fg.clone().unwrap_or_else(|| "39".to_string()),
                bg.clone().unwrap_or_else(|| "49".to_string()),
            ]
        };
        let mut all = kept;
        all.extend(colours);
        current.text.push_str(&format!("\u{1b}[{}m", all.join(";")));
    }
    current.text.push_str(&text[last..]);
    if !current.text.is_empty() {
        runs.push(current);
    }
    runs
}

/// Every `\x1B[...m` in `text`: its start, the whole sequence, its parameters.
fn sgr_sequences(text: &str) -> Vec<(usize, String, String)> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i + 2 < bytes.len() {
        if bytes[i] == 0x1b && bytes[i + 1] == b'[' {
            let mut j = i + 2;
            while j < bytes.len() && (bytes[j].is_ascii_digit() || matches!(bytes[j], b';' | b':'))
            {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'm' {
                found.push((i, text[i..=j].to_string(), text[i + 2..j].to_string()));
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    found
}

// ── The component body ──

/// What `useMemo` computes: the runs joined, the links given
/// `target="_blank"`, and — with `cells` — the non-ASCII characters boxed in
/// their terminal width.
///
/// The `ansi_up` conversion itself is the TODO at the top of this file: this
/// takes the HTML each run's `ansi_to_html` produced.
pub fn ansi_html(runs: &[AnsiRun], render: &dyn Fn(&str) -> String, cells: bool) -> String {
    let mut html = String::new();
    for run in runs {
        let part = render(&run.text);
        if run.reverse && !part.is_empty() {
            html.push_str(&format!("<span class=\"ansi-reverse\">{part}</span>"));
        } else {
            html.push_str(&part);
        }
    }
    let html = html.replace(
        "<a href=\"",
        "<a target=\"_blank\" rel=\"noopener noreferrer\" href=\"",
    );
    if cells {
        wrap_terminal_cells(&html)
    } else {
        html
    }
}

/// The whole component body: `splitReverseVideo(resolveTuiCursorMarkers(text))`,
/// one `ansi_up` for every run (it carries the colours and styles from one run
/// to the next), then the link rewrite and the cell boxes.
pub fn ansi_text_html(text: &str, render: &dyn Fn(&str) -> String, cells: bool) -> String {
    let resolved = crate::lib::ansi::resolve_tui_cursor_markers(text);
    let runs = split_reverse_video(&resolved);
    ansi_html(&runs, render, cells)
}

pub use crate::lib::ansi::{grapheme_cells, terminal_width, wrap_terminal_cells};

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> String {
        text.to_string()
    }

    #[test]
    fn module_matches_source() {
        assert_eq!(ANSI_TEXT_COMPONENT, "AnsiText");
    }

    #[test]
    fn plain_text_is_one_run() {
        let runs = split_reverse_video("hello");
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "hello");
        assert!(!runs[0].reverse);
    }

    #[test]
    fn reverse_video_splits_and_swaps_planes() {
        // `\x1b[7m` with a foreground on: the run's foreground moves to the
        // background plane and the background to the foreground.
        let runs = split_reverse_video("\u{1b}[31mred\u{1b}[7mrev\u{1b}[27mafter");
        assert_eq!(runs.len(), 3);
        assert!(!runs[0].reverse);
        // The `31` before the switch is kept on the normal plane.
        assert_eq!(runs[0].text, "\u{1b}[31mred");
        assert!(runs[1].reverse);
        // Inside: no background ("39"), the foreground 31 on the other plane (41).
        assert_eq!(runs[1].text, "\u{1b}[39;41mrev");
        assert!(!runs[2].reverse);
        // Back on the normal plane the remembered foreground returns: `fg ?? 39`,
        // `bg ?? 49` — 31 was never reset, only switched off.
        assert_eq!(runs[2].text, "\u{1b}[31;49mafter");
    }

    #[test]
    fn a_reversed_run_swaps_an_explicit_background() {
        let runs = split_reverse_video("\u{1b}[44;37m\u{1b}[7mX");
        assert_eq!(runs.len(), 2);
        // The escapes before the switch stay on the normal plane.
        assert_eq!(runs[0].text, "\u{1b}[44;37m");
        assert!(!runs[0].reverse);
        // 44 (bg) becomes 34; 37 (fg) becomes 47.
        assert_eq!(runs[1].text, "\u{1b}[34;47mX");
        assert!(runs[1].reverse);
    }

    #[test]
    fn reset_ends_the_reverse_run() {
        let runs = split_reverse_video("\u{1b}[7mA\u{1b}[0mB");
        assert_eq!(runs.len(), 2);
        assert!(runs[0].reverse);
        assert_eq!(runs[0].text, "\u{1b}[39;49mA");
        assert!(!runs[1].reverse);
        // A reset keeps its `0` and adds both planes' defaults.
        assert_eq!(runs[1].text, "\u{1b}[0;39;49mB");
    }

    #[test]
    fn sgr_attributes_read_extended_colours() {
        assert_eq!(sgr_attributes("38;5;9"), vec!["38;5;9"]);
        assert_eq!(sgr_attributes("38;2;1;2;3"), vec!["38;2;1;2;3"]);
        assert_eq!(sgr_attributes("38:5:9"), vec!["38;5;9"]);
        assert_eq!(sgr_attributes("38:2::1:2:3"), vec!["38;2;1;2;3"]);
        assert_eq!(sgr_attributes("4:3"), vec!["4:3"]);
        assert_eq!(sgr_attributes(""), vec!["0"]);
        assert_eq!(sgr_attributes("01"), vec!["1"]);
    }

    #[test]
    fn html_rewrites_links_and_wraps_cells() {
        let runs = vec![AnsiRun {
            text: "x".into(),
            reverse: false,
        }];
        assert_eq!(
            ansi_html(&runs, &|text| format!("<a href=\"{text}\">l</a>"), false),
            "<a target=\"_blank\" rel=\"noopener noreferrer\" href=\"x\">l</a>"
        );
        // A reverse run with output gets its span; an empty one does not.
        let runs = vec![AnsiRun {
            text: "y".into(),
            reverse: true,
        }];
        assert_eq!(
            ansi_html(&runs, &plain, false),
            "<span class=\"ansi-reverse\">y</span>"
        );
        assert_eq!(ansi_html(&runs, &|_| String::new(), false), "");
    }

    #[test]
    fn cells_wrap_wide_characters_only() {
        assert_eq!(wrap_terminal_cells("plain"), "plain");
        // A CJK character takes two columns; an ASCII letter none.
        assert_eq!(
            wrap_terminal_cells("a中b"),
            "a<span class=\"ansi-cell-2\">中</span>b"
        );
        // Tags and their attributes are left alone.
        assert_eq!(
            wrap_terminal_cells("<b>中</b>"),
            "<b><span class=\"ansi-cell-2\">中</span></b>"
        );
        // A check mark is a symbol: boxed in one column.
        assert_eq!(
            wrap_terminal_cells("✓"),
            "<span class=\"ansi-cell-1\">✓</span>"
        );
        // A box-drawing character is already sized to its column.
        assert_eq!(wrap_terminal_cells("─"), "─");
        // A letter stays text even when it is not ASCII.
        assert_eq!(wrap_terminal_cells("é"), "é");
    }

    #[test]
    fn widths_match_pi_tui() {
        assert_eq!(terminal_width("abc"), 3);
        assert_eq!(terminal_width("中"), 2);
        assert_eq!(terminal_width("a中"), 3);
        assert_eq!(grapheme_cells("\u{1f1e6}"), 2);
        assert_eq!(grapheme_cells("e\u{fe0f}"), 2);
    }

    #[test]
    fn the_component_body_resolves_markers_first() {
        let html = ansi_text_html("\u{1b}_pi:fc\u{7}x\u{1b}_pi:/fc\u{7}y", &plain, false);
        // The fake cursor is reverse video: one reversed span, then the rest.
        assert_eq!(
            html,
            "<span class=\"ansi-reverse\">\u{1b}[39;49mx</span>\u{1b}[39;49my"
        );
    }
}

#[cfg(test)]
mod ansi_text_depth_tests {
    use super::*;

    #[test]
    fn extended_and_reset_sgr_sequences_are_split_like_the_source() {
        assert_eq!(sgr_attributes("38;5;200"), vec!["38;5;200"]);
        assert_eq!(sgr_attributes("48;2;10;20;30"), vec!["48;2;10;20;30"]);
        assert_eq!(sgr_attributes("58:2::1:2:3"), vec!["58;2;1;2;3"]);
        assert_eq!(sgr_attributes("1;3;4:3;0"), vec!["1", "3", "4:3", "0"]);
        assert_eq!(sgr_attributes("abc"), vec!["NaN"]);
        let runs = split_reverse_video("\u{1b}[38;5;196mX\u{1b}[7mY");
        assert_eq!(runs.len(), 2);
        assert!(!runs[0].reverse);
        assert!(runs[1].reverse);
        assert_eq!(runs[0].text, "\u{1b}[38;5;196mX");
        assert_eq!(runs[1].text, "\u{1b}[39;48;5;196mY");
    }

    #[test]
    fn reverse_video_without_escapes_is_one_normal_run() {
        let runs = split_reverse_video("plain text");
        assert_eq!(runs, vec![AnsiRun { text: "plain text".into(), reverse: false }]);
        let runs = split_reverse_video("");
        assert_eq!(runs, vec![AnsiRun { text: String::new(), reverse: false }]);
    }

    #[test]
    fn cells_wrap_zwj_and_variation_sequences_as_one_bundle() {
        assert_eq!(
            wrap_terminal_cells("家"),
            "<span class=\"ansi-cell-2\">家</span>"
        );
        assert_eq!(
            wrap_terminal_cells("👨‍👩‍👧"),
            "<span class=\"ansi-cell-2\">👨‍👩‍👧</span>"
        );
        assert_eq!(wrap_terminal_cells("e\u{301}"), "e\u{301}");
        assert_eq!(terminal_width("👨‍👩‍👧"), 2);
        assert_eq!(terminal_width("e\u{301}"), 1);
    }

    #[test]
    fn ansi_html_prefixes_every_link_in_the_callback_output() {
        let runs = vec![
            AnsiRun { text: "a".into(), reverse: false },
            AnsiRun { text: "b".into(), reverse: true },
        ];
        let html = ansi_html(&runs, &|text| format!("<a href=\"{text}\">x</a>"), false);
        assert_eq!(
            html,
            "<a target=\"_blank\" rel=\"noopener noreferrer\" href=\"a\">x</a><span class=\"ansi-reverse\"><a target=\"_blank\" rel=\"noopener noreferrer\" href=\"b\">x</a></span>"
        );
        assert_eq!(ansi_html(&runs, &|_| "<i>x</i>".into(), false), "<i>x</i><span class=\"ansi-reverse\"><i>x</i></span>");
    }
}
