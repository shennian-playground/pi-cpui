//! Minimal markdown rendering for the chat core: headings, bold,
//! inline code, code fences, lists, quotes, tables, plain lines.
//! Selectable text throughout.

use cpui::Ui;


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

pub fn render(ui: &mut Ui<'_>, text: &str) {
    let mut in_code = false;
    for raw_line in text.lines() {
        let owned = strip_links(raw_line);
        let line = owned.as_str();
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            ui.rich_text::<()>(|t| {
                t.code(line);
            })
            .w_fill()
            .selectable();
            continue;
        }
        if let Some(head) = line.strip_prefix("# ") {
            ui.heading(head.to_owned());
            continue;
        }
        if let Some(head) = line.strip_prefix("## ").or_else(|| line.strip_prefix("### ")) {
            ui.rich_text::<()>(|t| {
                t.bold(head.to_owned());
            })
            .w_fill()
            .selectable();
            continue;
        }
        let trimmed = line.trim();
        if trimmed == "---" || trimmed == "***" {
            ui.separator();
            continue;
        }
        if line.is_empty() {
            ui.text(" ").text_sm();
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
                    ui.text(cell).text_sm().truncate();
                }
            });
            continue;
        }
        let (prefix, body) = if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            ("•  ", rest)
        } else if numbered_item(line).is_some() {
            ("", line)
        } else if let Some(rest) = line.strip_prefix("> ") {
            ("▌ ", rest)
        } else {
            ("", line)
        };
        let runs = parse_inline(body);
        ui.rich_text::<()>(|t| {
            if !prefix.is_empty() {
                t.text(prefix.to_owned());
            }
            for (kind, chunk) in &runs {
                match kind {
                    1 => {
                        t.bold(chunk.clone());
                    }
                    2 => {
                        t.code(chunk.clone());
                    }
                    _ => {
                        t.text(chunk.clone());
                    }
                }
            }
        })
        .w_fill()
        .selectable();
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
                    runs.push((1, inner[..end].to_owned()));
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
