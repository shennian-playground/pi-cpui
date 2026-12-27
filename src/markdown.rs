//! Markdown rendering for the chat core. Parsing by pulldown-cmark
//! (mature CommonMark); layout numbers from pi-web globals.css
//! .markdown-body: font 14, line-height 1.7, p margin-bottom 8,
//! h1 1.16em / h2 1.08em / h3 0.98em weight 600 margin 10px 0 5px,
//! ul padding-left 22, li margin 3, inline code bg-subtle radius 5
//! padding 1x5 0.92em, blockquote border-left 3 padding 6x11 muted.

use cpui::{Color, Ui};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::theme::{self, c};

type Run = (u8, String); // 0 text, 1 bold, 2 code

fn inline_runs(ui: &mut Ui<'_>, runs: &[Run], muted: bool) {
    ui.rich_text::<()>(|t| {
        for (kind, chunk) in runs {
            match kind {
                1 => { t.bold(chunk.clone()); }
                2 => {
                    t.code(chunk.clone())
                        .bg(Color::hex(0xffffff).alpha(0.07));
                }
                3 => { t.text(chunk.clone()).text_color(c(theme::MUTED())); }
                4 => { t.text(chunk.clone()).text_color(c(theme::ACCENT())); }
                _ => {
                    let run = t.text(chunk.clone());
                    if muted { run.text_color(c(theme::MUTED())); }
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
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_GFM);
    let parser = Parser::new_ext(text, opts);
    let mut runs: Vec<Run> = Vec::new();
    let mut bold = 0usize;
    let mut strike = 0usize;
    let mut link = 0usize;
    let mut task: Option<bool> = None;
    let mut heading: Option<HeadingLevel> = None;
    let mut in_code_block = false;
    let mut code_text = String::new();
    let mut list_depth = 0usize;
    let mut ordered: Vec<Option<u64>> = Vec::new();
    let mut item_no: Vec<u64> = Vec::new();
    let mut in_item = false;
    let mut quote_depth = 0usize;
    let mut table_cells: Vec<String> = Vec::new();
    let mut in_table = false;
    let mut cell_text = String::new();
    let mut in_cell = false;

    let flush = |ui: &mut Ui<'_>, runs: &mut Vec<Run>, muted: bool| {
        if !runs.is_empty() {
            inline_runs(ui, runs, muted);
            runs.clear();
        }
    };

    for ev in parser {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => { heading = Some(level); runs.clear(); }
            Event::End(TagEnd::Heading(_)) => {
                let size = match heading.take() {
                    Some(HeadingLevel::H1) => 16,
                    Some(HeadingLevel::H2) => 15,
                    _ => 14,
                };
                let head: String = runs.drain(..).map(|(_, s)| s).collect();
                ui.column().h(10).children(|_| {});
                ui.text(head).text_size(size).font_semibold().text_color(c(theme::TEXT()));
                ui.column().h(5).children(|_| {});
            }
            Event::Start(Tag::Paragraph) => { runs.clear(); }
            Event::End(TagEnd::Paragraph) => {
                if in_item {
                    // rendered by item end
                } else if quote_depth > 0 {
                    flush(ui, &mut runs, true);
                    ui.column().h(8).children(|_| {});
                } else {
                    flush(ui, &mut runs, false);
                    ui.column().h(8).children(|_| {});
                }
            }
            Event::Start(Tag::CodeBlock(_)) => { in_code_block = true; code_text.clear(); }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                for line in code_text.lines() {
                    let line = line.to_owned();
                    ui.rich_text::<()>(|t| { t.code(line); })
                        .text_size(13).line_height(20).w_fill().selectable();
                }
                code_text.clear();
            }
            Event::Start(Tag::List(first)) => {
                list_depth += 1;
                ordered.push(first);
                item_no.push(first.unwrap_or(1));
            }
            Event::End(TagEnd::List(_)) => {
                list_depth = list_depth.saturating_sub(1);
                ordered.pop(); item_no.pop();
            }
            Event::Start(Tag::Item) => { in_item = true; runs.clear(); }
            Event::End(TagEnd::Item) => {
                in_item = false;
                let nest = ((list_depth.saturating_sub(1)).min(3) as i32) * 22;
                let is_ordered = ordered.last().copied().flatten().is_some();
                let mut body = std::mem::take(&mut runs);
                if let Some(checked) = task.take() {
                    body.insert(0, (0, if checked { "☑ ".to_string() } else { "☐ ".to_string() }));
                }
                if is_ordered {
                    let n = item_no.last_mut().map(|v| { let cur = *v; *v += 1; cur }).unwrap_or(1);
                    let marker = format!("{n}.");
                    ui.row().w_fill().my(3).pl(nest).children(|ui| {
                        ui.column().w(26).items_end().justify_start().children(|ui| {
                            ui.text(&marker).text_size(14).font_semibold().text_color(c(theme::ACCENT()));
                        });
                        ui.column().w_fill().pl(6).children(|ui| inline_runs(ui, &body, false));
                    });
                } else {
                    ui.row().w_fill().my(3).pl(nest).children(|ui| {
                        ui.column().w(22).items_center().justify_start().children(|ui| {
                            ui.text("\u{2022}").text_size(14).line_height(24).text_color(c(theme::ACCENT()));
                        });
                        ui.column().w_fill().pl(2).children(|ui| inline_runs(ui, &body, false));
                    });
                }
            }
            Event::Start(Tag::BlockQuote(_)) => { quote_depth += 1; }
            Event::End(TagEnd::BlockQuote(_)) => { quote_depth = quote_depth.saturating_sub(1); }
            Event::Start(Tag::Table(_)) => { in_table = true; }
            Event::End(TagEnd::Table) => { in_table = false; }
            Event::Start(Tag::TableHead) | Event::Start(Tag::TableRow) => { table_cells.clear(); }
            Event::End(TagEnd::TableHead) => {
                let cells = std::mem::take(&mut table_cells);
                ui.row().w_fill().gap(12).py(4).children(|ui| {
                    for cell in cells { ui.text(cell).text_size(13).font_semibold().truncate(); }
                });
                ui.separator();
            }
            Event::End(TagEnd::TableRow) => {
                let cells = std::mem::take(&mut table_cells);
                ui.row().w_fill().gap(12).py(3).children(|ui| {
                    for cell in cells { ui.text(cell).text_size(13).truncate(); }
                });
                ui.separator();
            }
            Event::Start(Tag::TableCell) => { in_cell = true; cell_text.clear(); }
            Event::End(TagEnd::TableCell) => { in_cell = false; table_cells.push(std::mem::take(&mut cell_text)); }
            Event::Start(Tag::Strong) => { bold += 1; }
            Event::Start(Tag::Strikethrough) => { strike += 1; }
            Event::End(TagEnd::Strikethrough) => { strike = strike.saturating_sub(1); }
            Event::Start(Tag::Link { .. }) => { link += 1; }
            Event::End(TagEnd::Link) => { link = link.saturating_sub(1); }
            Event::TaskListMarker(checked) => { task = Some(checked); }
            Event::End(TagEnd::Strong) => { bold = bold.saturating_sub(1); }
            Event::Text(t) => {
                if in_code_block { code_text.push_str(&t); }
                else if in_cell { cell_text.push_str(&t); }
                else { runs.push((if link > 0 { 4 } else if strike > 0 { 3 } else if bold > 0 { 1 } else { 0 }, t.into_string())); }
            }
            Event::Code(t) => {
                if in_cell { cell_text.push_str(&t); }
                else { runs.push((2, t.into_string())); }
            }
            Event::SoftBreak | Event::HardBreak => {
                if !in_code_block && !in_cell { runs.push((0, " ".to_string())); }
            }
            Event::Rule => { ui.separator(); }
            _ => {}
        }
    }
    flush(ui, &mut runs, quote_depth > 0);
}
