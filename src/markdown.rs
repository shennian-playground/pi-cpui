//! Markdown rendering for the chat core. Parsing by pulldown-cmark
//! (mature CommonMark + GFM); layout numbers from pi-web:
//! MarkdownBody.tsx (fence -> CodeBlock in MermaidBlock.tsx: header
//! lang||"text" + copy action, body padding 11x13, font 12.5,
//! line-height 1.62, line numbers dim) and globals.css .markdown-body
//! (font 14, line-height 1.7, p margin-bottom 8, h1 1.16em / h2
//! 1.08em / h3 0.98em weight 600 margin 10px 0 5px, ul padding-left
//! 22, li margin 3, inline code bg-subtle radius 5 padding 1x5
//! 0.92em, blockquote border-left 3 padding 6x11 muted).
//!
//! Parse memo (Winc typeset memo pattern): immediate-mode redraws
//! every frame; parsing is a pure function of text, so blocks are
//! cached by text hash and only layout runs per frame.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

use cpui::{Color, Ui};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::theme::{self, c};

// Run style bits.
const BOLD: u8 = 1;
const CODE: u8 = 2;
const STRIKE: u8 = 4;
const LINK: u8 = 8;
const ITALIC: u8 = 16;

type Run = (u8, String);

#[derive(Clone)]
enum Block {
    Heading(i32, Vec<Run>),
    Para(Vec<Run>, bool),
    Code { lang: String, lines: Vec<String> },
    Item { nest: i32, marker: String, body: Vec<Run> },
    Table { head: Vec<Vec<Run>>, rows: Vec<Vec<Vec<Run>>> },
    Rule,
}

struct ItemFrame {
    seq: usize,
    nest: i32,
    marker: String,
    task: Option<bool>,
    body: Vec<Run>,
}

fn parse_blocks(text: &str) -> Vec<Block> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_GFM);
    let parser = Parser::new_ext(text, opts);
    // (seq, block): list items are sequenced at Item start so a parent
    // item renders before its nested children even though it ends last.
    let mut blocks: Vec<(usize, Block)> = Vec::new();
    let mut seq = 0usize;
    let mut next_seq = || {
        seq += 1;
        seq
    };
    let mut runs: Vec<Run> = Vec::new();
    let mut style: u8 = 0;
    let mut heading: Option<HeadingLevel> = None;
    let mut in_code_block = false;
    let mut code_lang = String::new();
    let mut code_text = String::new();
    let mut list_depth = 0usize;
    let mut ordered: Vec<Option<u64>> = Vec::new();
    let mut item_no: Vec<u64> = Vec::new();
    let mut items: Vec<ItemFrame> = Vec::new();
    let mut quote_depth = 0usize;
    let mut table_head: Vec<Vec<Run>> = Vec::new();
    let mut table_rows: Vec<Vec<Vec<Run>>> = Vec::new();
    let mut table_cells: Vec<Vec<Run>> = Vec::new();
    let mut cell_runs: Vec<Run> = Vec::new();
    let mut in_cell = false;
    let mut in_table = false;

    // Where inline runs currently land: table cell, innermost list
    // item, or the loose paragraph/heading buffer.
    macro_rules! sink {
        () => {
            if in_cell {
                &mut cell_runs
            } else if let Some(frame) = items.last_mut() {
                &mut frame.body
            } else {
                &mut runs
            }
        };
    }

    for ev in parser {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                heading = Some(level);
                runs.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                let size = match heading.take() {
                    Some(HeadingLevel::H1) => 16,
                    Some(HeadingLevel::H2) => 15,
                    _ => 14,
                };
                let head = std::mem::take(&mut runs);
                let s = next_seq();
                blocks.push((s, Block::Heading(size, head)));
            }
            Event::Start(Tag::Paragraph) => {
                if items.is_empty() {
                    runs.clear();
                }
            }
            Event::End(TagEnd::Paragraph) => {
                if items.is_empty() && !runs.is_empty() {
                    let s = next_seq();
                    blocks.push((s, Block::Para(std::mem::take(&mut runs), quote_depth > 0)));
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                in_code_block = true;
                code_text.clear();
                code_lang = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_lowercase(),
                    CodeBlockKind::Indented => String::new(),
                };
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                let body = code_text.strip_suffix('\n').unwrap_or(&code_text);
                let lines: Vec<String> = if body.is_empty() {
                    vec![String::new()]
                } else {
                    body.lines().map(|l| l.to_owned()).collect()
                };
                let s = next_seq();
                blocks.push((
                    s,
                    Block::Code {
                        lang: std::mem::take(&mut code_lang),
                        lines,
                    },
                ));
                code_text.clear();
            }
            Event::Start(Tag::List(first)) => {
                list_depth += 1;
                ordered.push(first);
                item_no.push(first.unwrap_or(1));
            }
            Event::End(TagEnd::List(_)) => {
                list_depth = list_depth.saturating_sub(1);
                ordered.pop();
                item_no.pop();
            }
            Event::Start(Tag::Item) => {
                let nest = ((list_depth.saturating_sub(1)).min(3) as i32) * 22;
                let is_ordered = ordered.last().copied().flatten().is_some();
                let marker = if is_ordered {
                    let n = item_no
                        .last_mut()
                        .map(|v| {
                            let cur = *v;
                            *v += 1;
                            cur
                        })
                        .unwrap_or(1);
                    format!("{n}.")
                } else {
                    "\u{2022}".to_string()
                };
                let s = next_seq();
                items.push(ItemFrame {
                    seq: s,
                    nest,
                    marker,
                    task: None,
                    body: Vec::new(),
                });
            }
            Event::End(TagEnd::Item) => {
                if let Some(frame) = items.pop() {
                    let marker = match frame.task {
                        Some(true) => "\u{2611}".to_string(),
                        Some(false) => "\u{2610}".to_string(),
                        None => frame.marker,
                    };
                    blocks.push((
                        frame.seq,
                        Block::Item {
                            nest: frame.nest,
                            marker,
                            body: frame.body,
                        },
                    ));
                }
            }
            Event::Start(Tag::BlockQuote(_)) => quote_depth += 1,
            Event::End(TagEnd::BlockQuote(_)) => {
                quote_depth = quote_depth.saturating_sub(1)
            }
            Event::Start(Tag::Table(_)) => {
                in_table = true;
                table_head.clear();
                table_rows.clear();
            }
            Event::End(TagEnd::Table) => {
                in_table = false;
                let s = next_seq();
                blocks.push((
                    s,
                    Block::Table {
                        head: std::mem::take(&mut table_head),
                        rows: std::mem::take(&mut table_rows),
                    },
                ));
            }
            Event::Start(Tag::TableHead) | Event::Start(Tag::TableRow) => {
                table_cells.clear();
            }
            Event::End(TagEnd::TableHead) => {
                table_head = std::mem::take(&mut table_cells);
            }
            Event::End(TagEnd::TableRow) => {
                table_rows.push(std::mem::take(&mut table_cells));
            }
            Event::Start(Tag::TableCell) => {
                in_cell = true;
                cell_runs.clear();
            }
            Event::End(TagEnd::TableCell) => {
                in_cell = false;
                table_cells.push(std::mem::take(&mut cell_runs));
            }
            Event::Start(Tag::Strong) => style |= BOLD,
            Event::End(TagEnd::Strong) => style &= !BOLD,
            Event::Start(Tag::Emphasis) => style |= ITALIC,
            Event::End(TagEnd::Emphasis) => style &= !ITALIC,
            Event::Start(Tag::Strikethrough) => style |= STRIKE,
            Event::End(TagEnd::Strikethrough) => style &= !STRIKE,
            Event::Start(Tag::Link { .. }) => style |= LINK,
            Event::End(TagEnd::Link) => style &= !LINK,
            Event::TaskListMarker(checked) => {
                if let Some(frame) = items.last_mut() {
                    frame.task = Some(checked);
                }
            }
            Event::Text(t) => {
                if in_code_block {
                    code_text.push_str(&t);
                } else {
                    sink!().push((style, t.into_string()));
                }
            }
            Event::Code(t) => {
                sink!().push((style | CODE, t.into_string()));
            }
            Event::SoftBreak => {
                if !in_code_block {
                    sink!().push((style, " ".to_string()));
                }
            }
            Event::HardBreak => {
                if !in_code_block {
                    sink!().push((style, "\n".to_string()));
                }
            }
            Event::Rule => {
                let s = next_seq();
                blocks.push((s, Block::Rule));
            }
            _ => {}
        }
    }
    if !runs.is_empty() {
        let s = next_seq();
        blocks.push((s, Block::Para(runs, quote_depth > 0)));
    }
    let _ = in_table;
    blocks.sort_by_key(|(s, _)| *s);
    blocks.into_iter().map(|(_, b)| b).collect()
}

fn cached_blocks(text: &str) -> Arc<Vec<Block>> {
    static CACHE: Mutex<Option<HashMap<u64, Arc<Vec<Block>>>>> = Mutex::new(None);
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    let key = h.finish();
    if let Some(hit) = CACHE.lock().unwrap().as_ref().and_then(|m| m.get(&key)) {
        return hit.clone();
    }
    let blocks = Arc::new(parse_blocks(text));
    let mut guard = CACHE.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    if map.len() > 512 {
        map.clear();
    }
    map.insert(key, blocks.clone());
    blocks
}

fn inline_runs(ui: &mut Ui<'_>, runs: &[Run], muted: bool, size: i32, line_height: i32) {
    inline_runs_bold(ui, runs, muted, size, line_height, false)
}

fn inline_runs_bold(ui: &mut Ui<'_>, runs: &[Run], muted: bool, size: i32, line_height: i32, force_bold: bool) {
    ui.rich_text::<()>(|t| {
        for (kind, chunk) in runs {
            let run = if kind & CODE != 0 {
                // .markdown-inline-code: bg-subtle pill, 0.92em mono.
                t.code(chunk.clone()).bg(c(theme::HOVER()))
            } else {
                let mut run = t.text(chunk.clone());
                if kind & BOLD != 0 || force_bold {
                    run = run.font_bold();
                }
                if kind & ITALIC != 0 {
                    run = run.italic();
                }
                if kind & STRIKE != 0 {
                    run = run.line_through();
                }
                if kind & LINK != 0 {
                    run = run.text_color(c(theme::ACCENT())).underline();
                } else if muted {
                    run = run.text_color(c(theme::MUTED()));
                }
                run
            };
            let _ = run;
        }
    })
    .text_size(size)
    .line_height(line_height)
    .w_fill()
    .selectable();
}

/// One code line with the file viewer's comment tint; full Prism
/// highlighting is not ported yet.
fn code_line(ui: &mut Ui<'_>, line: &str) {
    let trimmed = line.trim_start();
    let is_comment = trimmed.starts_with("//")
        || trimmed.starts_with('#')
        || trimmed.starts_with("--")
        || trimmed.starts_with("/*")
        || trimmed.starts_with('*');
    let color = if is_comment {
        Color::hex(0x6a9955)
    } else {
        c(theme::TEXT())
    };
    ui.text(line.to_string())
        .text_size(13)
        .line_height(20)
        .mono()
        .text_color(color)
        .w_fill()
        .selectable();
}

fn copy_to_clipboard(text: String) {
    std::thread::spawn(move || {
        use std::io::Write;
        if let Ok(mut child) = std::process::Command::new("xclip")
            .args(["-selection", "clipboard"])
            .stdin(std::process::Stdio::piped())
            .spawn()
        {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
        }
    });
}

pub fn render(ui: &mut Ui<'_>, text: &str) {
    let blocks = cached_blocks(text);
    let total = blocks.len();
    for (bi, block) in blocks.iter().enumerate() {
        match block {
            Block::Heading(size, head) => {
                if bi > 0 {
                    ui.column().h(10).children(|_| {});
                }
                inline_runs_bold(ui, head, false, *size, size + 8, true);
                ui.column().h(5).children(|_| {});
            }
            Block::Para(runs, muted) => {
                if *muted {
                    // Web blockquote: border-left 3, padding 6x11, muted.
                    ui.row().w_fill().children(|ui| {
                        ui.column().w(3).h_fill().bg(c(theme::BORDER())).children(|_| {});
                        ui.column()
                            .w_fill()
                            .pl(11)
                            .pr(11)
                            .pt(6)
                            .pb(6)
                            .children(|ui| {
                                inline_runs(ui, runs, true, 14, 24);
                            });
                    });
                } else {
                    inline_runs(ui, runs, false, 14, 24);
                }
                if bi + 1 < total {
                    ui.column().h(8).children(|_| {});
                }
            }
            Block::Code { lang, lines } => {
                // CodeBlock: framed box, header lang + copy, line numbers.
                let lang_label = if lang.is_empty() { "text" } else { lang.as_str() };
                let code_text = lines.join("\n");
                ui.column()
                    .w_fill()
                    .rounded(8)
                    .border(1, c(theme::BORDER()))
                    .bg(c(theme::TOOL_BG()))
                    .children(|ui| {
                        ui.row()
                            .w_fill()
                            .px(13)
                            .py(7)
                            .items_center()
                            .children(|ui| {
                                ui.text(lang_label.to_string())
                                    .text_size(12)
                                    .font_semibold()
                                    .text_color(c(theme::MUTED()));
                                ui.spacer();
                                let (_, copy_resp) = ui
                                    .row()
                                    .px(6)
                                    .h(20)
                                    .items_center()
                                    .rounded(4)
                                    .children_with_response(|ui| {
                                        ui.text("\u{590d}\u{5236}")
                                            .text_size(11)
                                            .text_color(c(theme::DIM()));
                                    });
                                if copy_resp.clicked() {
                                    copy_to_clipboard(code_text.clone());
                                }
                            });
                        ui.separator();
                        ui.column().w_fill().px(13).py(11).children(|ui| {
                            let digits = lines.len().to_string().len().max(1) as i32;
                            for (i, line) in lines.iter().enumerate() {
                                ui.row().w_fill().gap(12).children(|ui| {
                                    ui.column()
                                        .w(digits * 8)
                                        .items_end()
                                        .children(|ui| {
                                            ui.text(format!("{}", i + 1))
                                                .text_size(13)
                                                .line_height(20)
                                                .mono()
                                                .text_color(c(theme::DIM()));
                                        });
                                    ui.column().w_fill().children(|ui| {
                                        code_line(ui, line);
                                    });
                                });
                            }
                        });
                    });
                if bi + 1 < total {
                    ui.column().h(8).children(|_| {});
                }
            }
            Block::Item { nest, marker, body } => {
                ui.row().w_fill().my(2).pl(*nest).children(|ui| {
                    ui.column().w(22).items_center().children(|ui| {
                        ui.text(marker.clone())
                            .text_size(14)
                            .line_height(24)
                            .text_color(c(theme::MUTED()));
                    });
                    ui.column().w_fill().children(|ui| {
                        inline_runs(ui, body, false, 14, 24)
                    });
                });
            }
            Block::Table { head, rows } => {
                // .markdown-table-frame: one framed box, header row
                // shaded, rows divided by hairlines, equal columns.
                ui.column()
                    .w_fill()
                    .rounded(8)
                    .border(1, c(theme::BORDER()))
                    .children(|ui| {
                        if !head.is_empty() {
                            ui.row()
                                .w_fill()
                                .px(12)
                                .py(8)
                                .gap(12)
                                .bg(c(theme::HOVER()))
                                .children(|ui| {
                                    for cell in head {
                                        ui.column().w_fill().children(|ui| {
                                            inline_runs_bold(ui, cell, false, 13, 20, true);
                                        });
                                    }
                                });
                        }
                        for row in rows {
                            ui.separator();
                            ui.row().w_fill().px(12).py(8).gap(12).children(|ui| {
                                for cell in row {
                                    ui.column().w_fill().children(|ui| {
                                        inline_runs(ui, cell, false, 13, 20);
                                    });
                                }
                            });
                        }
                    });
                if bi + 1 < total {
                    ui.column().h(8).children(|_| {});
                }
            }
            Block::Rule => {
                ui.column().h(6).children(|_| {});
                ui.separator();
                ui.column().h(6).children(|_| {});
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(blocks: &[Block]) -> Vec<String> {
        blocks
            .iter()
            .map(|b| match b {
                Block::Heading(_, r) | Block::Para(r, _) => {
                    r.iter().map(|(_, s)| s.as_str()).collect()
                }
                Block::Item { body, .. } => {
                    body.iter().map(|(_, s)| s.as_str()).collect()
                }
                Block::Code { lang, lines } => format!("{lang}:{}", lines.join("/")),
                Block::Table { head, rows } => format!("table {}x{}", head.len(), rows.len()),
                Block::Rule => "---".to_string(),
            })
            .collect()
    }

    #[test]
    fn nested_list_parent_survives() {
        let blocks = parse_blocks("- a\n- b\n  - b1\n  - b2\n- c\n");
        assert_eq!(texts(&blocks), vec!["a", "b", "b1", "b2", "c"]);
    }

    #[test]
    fn fence_keeps_lang_and_lines() {
        let blocks = parse_blocks("```rust\nfn main() {}\n```\n");
        assert_eq!(texts(&blocks), vec!["rust:fn main() {}"]);
    }

    #[test]
    fn inline_styles() {
        let blocks = parse_blocks("**b** *i* ~~s~~ `c` [l](https://x)\n");
        let Block::Para(runs, _) = &blocks[0] else { panic!() };
        let kinds: Vec<u8> = runs.iter().map(|(k, _)| *k).collect();
        assert!(kinds.contains(&BOLD));
        assert!(kinds.contains(&ITALIC));
        assert!(kinds.contains(&STRIKE));
        assert!(kinds.contains(&CODE));
        assert!(kinds.contains(&LINK));
    }
}
