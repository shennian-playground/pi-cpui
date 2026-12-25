//! Minimal markdown rendering for the chat core: headings, bold,
//! inline code, code fences, lists, quotes, tables, plain lines.
//! Selectable text throughout.
//!
//! Numbers from pi-web app/globals.css .markdown-body: font 14,
//! line-height 1.7, p margin-bottom 8, h1 1.16em / h2 1.08em /
//! h3 0.98em weight 600 margin 10px 0 5px, ul padding-left 22,
//! li margin 3, inline code bg-subtle radius 5 padding 1x5
//! 0.92em, blockquote border-left 3 padding 6x11 muted.

use cpui::{Color, Ui};

use crate::theme::{self, c};

fn strip_links(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        if let Some(close) = tail.find("](") {
            if let Some(end) = tail[close + 2..].find(')') {
                out.push_str(&tail[..close]);
                rest = &tail[close + 2 + end + 1..];
                continue;
            }
        }
        out.push('[');
        rest = tail;
    }
    out.push_str(rest);
    out
}

fn inline(ui: &mut Ui<'_>, body: &str, muted: bool) {
    let runs = parse_inline(body);
    ui.rich_text::<()>(|t| {
        for (kind, chunk) in &runs {
            match kind {
                1 => {
                    t.bold(chunk.clone());
                }
                2 => {
                    // .markdown-inline-code: bg-subtle (white 4% in
                    // dark), 0.92em mono.
                    t.code(chunk.clone())
                        .bg(Color::hex(0xffffff).alpha(0.07));
                }
                _ => {
                    let run = t.text(chunk.clone());
                    if muted {
                        run.text_color(c(theme::MUTED()));
                    }
                }
            }
        }
    })
    .text_size(14)
    .line_height(24)
    .w_fill()
    .selectable();
}

pub fn render(ui: &mut Ui<'_>, text: &str) {
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0usize;
    let mut in_code = false;
    while i < lines.len() {
        let owned = strip_links(lines[i]);
        let line = owned.as_str();
        i += 1;
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            ui.rich_text::<()>(|t| {
                t.code(line.to_owned());
            })
            .text_size(13)
            .line_height(20)
            .w_fill()
            .selectable();
            continue;
        }
        if let Some(head) = line.strip_prefix("# ") {
            ui.column().h(10).children(|_| {});
            ui.text(head.to_owned()).text_size(16).font_semibold().text_color(c(theme::TEXT()));
            ui.column().h(5).children(|_| {});
            continue;
        }
        if let Some(head) = line.strip_prefix("## ") {
            ui.column().h(10).children(|_| {});
            ui.text(head.to_owned()).text_size(15).font_semibold().text_color(c(theme::TEXT()));
            ui.column().h(5).children(|_| {});
            continue;
        }
        if let Some(head) = line.strip_prefix("### ") {
            ui.column().h(10).children(|_| {});
            ui.text(head.to_owned()).text_size(14).font_semibold().text_color(c(theme::TEXT()));
            ui.column().h(5).children(|_| {});
            continue;
        }
        let trimmed = line.trim();
        if trimmed == "---" || trimmed == "***" {
            ui.separator();
            continue;
        }
        if trimmed.is_empty() {
            // p margin-bottom 8
            ui.column().h(8).children(|_| {});
            continue;
        }
        // Table row: cells joined, separator row skipped.
        if trimmed.starts_with('|') && trimmed.ends_with('|') {
            if trimmed.chars().all(|ch| matches!(ch, '|' | '-' | ':' | ' ')) {
                continue;
            }
            let cells: Vec<&str> = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            ui.row().w_fill().gap(12).children(|ui| {
                for cell in cells {
                    ui.text(cell).text_size(13).truncate();
                }
            });
            continue;
        }
        // Blockquote: consecutive > lines in one bordered box.
        if line.starts_with("> ") || trimmed == ">" {
            let mut quote: Vec<String> = vec![line.strip_prefix("> ").unwrap_or("").to_string()];
            while i < lines.len() {
                let next = strip_links(lines[i]);
                if let Some(rest) = next.strip_prefix("> ") {
                    quote.push(rest.to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            ui.row().w_fill().my(6).children(|ui| {
                ui.column().w(3).h_fill().bg(c(theme::BORDER())).children(|_| {});
                ui.column().w_fill().pl(11).py(6).children(|ui| {
                    for qline in &quote {
                        if qline.trim().is_empty() {
                            ui.column().h(8).children(|_| {});
                        } else {
                            inline(ui, qline, true);
                        }
                    }
                });
            });
            continue;
        }
        // List items: marker in the 22px indent column; leading
        // spaces nest (two per level, capped).
        let indent = line.len() - line.trim_start().len();
        let unindented = &line[indent..];
        if let Some(rest) = unindented.strip_prefix("- ").or_else(|| unindented.strip_prefix("* ")) {
            let body = rest.to_string();
            let nest = (indent / 2).min(3) as i32 * 22;
            ui.row().w_fill().my(3).pl(nest).children(|ui| {
                ui.column().w(22).items_center().justify_start().children(|ui| {
                    ui.text("•").text_size(14).line_height(24).text_color(c(theme::ACCENT()));
                });
                ui.column().w_fill().pl(2).children(|ui| inline(ui, &body, false));
            });
            continue;
        }
        if let Some(rest) = numbered_item(line) {
            let marker = line[..line.len() - rest.len()].trim().to_string();
            let body = rest.to_string();
            ui.row().w_fill().my(3).children(|ui| {
                ui.column().w(26).items_end().justify_start().children(|ui| {
                    ui.text(&marker).text_size(14).font_semibold().text_color(c(theme::ACCENT()));
                });
                ui.column().w_fill().pl(6).children(|ui| inline(ui, &body, false));
            });
            continue;
        }
        inline(ui, line, false);
    }
}

fn parse_inline(line: &str) -> Vec<(u8, String)> {
    let mut runs = Vec::new();
    let mut rest = line;
    loop {
        let next = match (rest.find("**"), rest.find('`')) {
            (Some(b), Some(c)) => Some(b.min(c)),
            (Some(b), None) => Some(b),
            (None, Some(c)) => Some(c),
            (None, None) => None,
        };
        let Some(at) = next else {
            if !rest.is_empty() {
                runs.push((0, rest.to_owned()));
            }
            break;
        };
        if at > 0 {
            runs.push((0, rest[..at].to_owned()));
        }
        let tail = &rest[at..];
        if let Some(inner) = tail.strip_prefix("**") {
            match inner.find("**") {
                Some(end) => {
                    // Bold containing code: the code stays code.
                    let mut bold_rest = &inner[..end];
                    loop {
                        match bold_rest.find('`') {
                            Some(at) => {
                                if at > 0 {
                                    runs.push((1, bold_rest[..at].to_owned()));
                                }
                                let tail = &bold_rest[at + 1..];
                                match tail.find('`') {
                                    Some(close) => {
                                        runs.push((2, tail[..close].to_owned()));
                                        bold_rest = &tail[close + 1..];
                                    }
                                    None => {
                                        runs.push((1, bold_rest[at..].to_owned()));
                                        break;
                                    }
                                }
                            }
                            None => {
                                if !bold_rest.is_empty() {
                                    runs.push((1, bold_rest.to_owned()));
                                }
                                break;
                            }
                        }
                    }
                    rest = &inner[end + 2..];
                }
                None => {
                    runs.push((0, tail.to_owned()));
                    break;
                }
            }
        } else {
            let inner = &tail[1..];
            match inner.find('`') {
                Some(end) => {
                    runs.push((2, inner[..end].to_owned()));
                    rest = &inner[end + 1..];
                }
                None => {
                    runs.push((0, tail.to_owned()));
                    break;
                }
            }
        }
    }
    if runs.is_empty() {
        runs.push((0, String::new()));
    }
    runs
}

fn numbered_item(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let digits = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    trimmed[digits..].strip_prefix(". ")
}
