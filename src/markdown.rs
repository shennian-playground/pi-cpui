//! Minimal markdown rendering for the chat core: headings, bold,
//! inline code, code fences, plain lines. Selectable text throughout.

use cpui::Ui;

pub fn render(ui: &mut Ui<'_>, text: &str) {
    let mut in_code = false;
    for line in text.lines() {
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
        if line.is_empty() {
            ui.text(" ").text_sm();
            continue;
        }
        let runs = parse_inline(line);
        ui.rich_text::<()>(|t| {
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
