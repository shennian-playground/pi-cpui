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

use cpui::{Color, LineCap, LineJoin, Path, Rect, StrokeStyle, Ui};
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
    Item { nest: i32, marker: String, body: Vec<Run>, task: Option<bool> },
    Table { head: Vec<Vec<Run>>, rows: Vec<Vec<Vec<Run>>> },
    Image { src: String, alt: String },
    Math(String),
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
    opts.insert(Options::ENABLE_MATH);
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
    let mut image: Option<(String, String)> = None;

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
                            task: frame.task,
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
            Event::Start(Tag::Image { dest_url, .. }) => {
                image = Some((dest_url.to_string(), String::new()));
            }
            Event::End(TagEnd::Image) => {
                if let Some((src, alt)) = image.take() {
                    let s = next_seq();
                    blocks.push((s, Block::Image { src, alt }));
                }
            }
            Event::InlineMath(t) => {
                sink!().push((style | ITALIC, tex_to_unicode(&t)));
            }
            Event::DisplayMath(t) => {
                let s = next_seq();
                blocks.push((s, Block::Math(t.into_string())));
            }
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
                } else if let Some((_, alt)) = image.as_mut() {
                    alt.push_str(&t);
                } else if style & (LINK | CODE) == 0 {
                    // Bare URL autolink (remark-gfm).
                    for (kind, chunk) in split_autolinks(&t) {
                        sink!().push((style | kind, chunk));
                    }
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

/// CSS color-mix(in srgb, a pct%, b).
fn mix(a: u32, b: u32, pct: f32) -> u32 {
    let ch = |x: u32, y: u32| ((x as f32 * pct + y as f32 * (1.0 - pct)).round() as u32).min(255);
    (ch(a >> 16 & 255, b >> 16 & 255) << 16)
        | (ch(a >> 8 & 255, b >> 8 & 255) << 8)
        | ch(a & 255, b & 255)
}

fn inline_runs(ui: &mut Ui<'_>, runs: &[Run], muted: bool, size: i32, line_height: i32) {
    inline_runs_bold(ui, runs, muted, size, line_height, false)
}

fn inline_runs_bold(ui: &mut Ui<'_>, runs: &[Run], muted: bool, size: i32, line_height: i32, force_bold: bool) {
    ui.rich_text::<()>(|t| {
        for (kind, chunk) in runs {
            let run = if kind & CODE != 0 {
                // .markdown-inline-code: bg-subtle (white 4% dark /
                // black 3% light over bg), radius 5, padding 1x5.
                let subtle = if theme::is_dark() {
                    mix(0xffffff, theme::BG(), 0.04)
                } else {
                    mix(0x000000, theme::BG(), 0.03)
                };
                t.code(chunk.clone()).bg(c(subtle))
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
                } else if kind & BOLD != 0 && !force_bold {
                    // strong: color-mix(text 88%, accent), weight 700.
                    run = run.text_color(c(mix(theme::TEXT(), theme::ACCENT(), 0.88)));
                } else if kind & ITALIC != 0 || muted {
                    // em: color text-muted. blockquote: muted.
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
    .break_words()
    .selectable();
}

fn code_body(ui: &mut Ui<'_>, lang: &str, lines: &[String]) {
    ui.column().w_fill().px(13).py(11).children(|ui| {
        let digits = lines.len().to_string().len().max(1) as i32;
        let highlighted = highlight_lines(lang, lines);
        for (i, line) in highlighted.iter().enumerate() {
            ui.row().w_fill().gap(12).children(|ui| {
                ui.column().w(digits * 8).items_end().children(|ui| {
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
}

/// One highlighted code line (syntect scopes, vscDarkPlus palette).
fn code_line(ui: &mut Ui<'_>, runs: &[(u32, String)]) {
    ui.rich_text::<()>(|t| {
        for (hex, chunk) in runs {
            t.text(chunk.clone()).mono().text_color(Color::hex(*hex));
        }
        if runs.is_empty() {
            t.text(" ");
        }
    })
    .text_size(13)
    .line_height(20)
    .w_fill()
    .break_words()
    .selectable();
}

fn copy_to_clipboard(text: String) {
    std::thread::spawn(move || {
        use std::io::Write;
        crate::clipboard::copy_text(text.to_string());
    });
}

/// Markdown layout metrics. Normal follows `.markdown-body`; compaction
/// follows `.markdown-compaction-message` (line-height 1.5, tighter
/// headings/margins) from app/globals.css.
#[derive(Clone, Copy)]
struct RenderStyle {
    line_height: i32,
    paragraph_gap: i32,
    heading_top: i32,
    heading_bottom: i32,
    heading_line_height: f32,
    list_top: i32,
    list_bottom: i32,
    list_item_y: i32,
    code_margin: i32,
    table_margin: i32,
    image_margin: i32,
    math_margin: i32,
}

const NORMAL_STYLE: RenderStyle = RenderStyle {
    line_height: 24,
    paragraph_gap: 8,
    heading_top: 10,
    heading_bottom: 5,
    heading_line_height: 1.35,
    list_top: 5,
    list_bottom: 8,
    list_item_y: 3,
    code_margin: 6,
    table_margin: 8,
    image_margin: 8,
    math_margin: 8,
};

const COMPACTION_STYLE: RenderStyle = RenderStyle {
    line_height: 21,
    paragraph_gap: 7,
    heading_top: 8,
    heading_bottom: 3,
    heading_line_height: 1.25,
    list_top: 4,
    list_bottom: 8,
    list_item_y: 2,
    code_margin: 6,
    table_margin: 6,
    image_margin: 8,
    math_margin: 8,
};

/// Vertical margins of one block; adjacent margins collapse to their max.
fn block_margins(block: &Block, style: RenderStyle) -> (i32, i32) {
    match block {
        Block::Heading(..) => (style.heading_top, style.heading_bottom),
        Block::Para(_, muted) => {
            if *muted {
                (6, 6)
            } else {
                (0, style.paragraph_gap)
            }
        }
        Block::Code { .. } => (style.code_margin, style.code_margin),
        // List item margins are folded into the list's own spacing below.
        Block::Item { .. } => (0, 0),
        Block::Table { .. } => (style.table_margin, style.table_margin),
        Block::Image { .. } => (style.image_margin, style.image_margin),
        Block::Math(_) => (style.math_margin, style.math_margin),
        Block::Rule => (12, 12),
    }
}

fn block_gap(prev: &Block, next: &Block, style: RenderStyle) -> i32 {
    let prev_item = matches!(prev, Block::Item { .. });
    let next_item = matches!(next, Block::Item { .. });
    match (prev_item, next_item) {
        (true, true) => style.list_item_y,
        (true, false) => style.list_bottom.max(block_margins(next, style).0),
        (false, true) => block_margins(prev, style).1.max(style.list_top),
        (false, false) => block_margins(prev, style).1.max(block_margins(next, style).0),
    }
}

/// The task-list checkbox from globals.css `.task-list-item > input`:
/// 14x14, radius 4, 1px border; checked is accent-tinted with a 1.5px check.
fn task_checkbox(ui: &mut Ui<'_>, checked: bool) {
    let bg = if checked {
        mix(theme::ACCENT(), theme::BG(), 0.10)
    } else {
        theme::BG()
    };
    let border = if checked {
        mix(theme::ACCENT(), theme::BORDER(), 0.55)
    } else {
        theme::BORDER()
    };
    let accent = c(theme::ACCENT());
    let bg = c(bg);
    let border = c(border);
    ui.canvas(14.0, 14.0).pointer_events_none().paint(move |p| {
        p.rounded(Rect::new(0.0, 0.0, 14.0, 14.0), 4.0, bg);
        let mut box_path = Path::new();
        box_path.rounded_rect(Rect::new(0.5, 0.5, 13.0, 13.0), 3.5);
        p.stroke_path(
            &box_path,
            StrokeStyle::new(1.0).cap(LineCap::Butt).join(LineJoin::Miter),
            border,
        );
        if checked {
            let mut check = Path::new();
            check.move_to(3.6, 7.2).line_to(6.1, 9.7).line_to(10.4, 4.8);
            p.stroke_path(
                &check,
                StrokeStyle::new(1.5).cap(LineCap::Butt).join(LineJoin::Miter),
                accent,
            );
        }
    });
}

pub fn render(ui: &mut Ui<'_>, text: &str) {
    render_styled(ui, text, NORMAL_STYLE);
}

/// Compaction summaries use `.markdown-compaction-message` spacing.
pub fn render_compaction(ui: &mut Ui<'_>, text: &str) {
    render_styled(ui, text, COMPACTION_STYLE);
}

fn render_styled(ui: &mut Ui<'_>, text: &str, style: RenderStyle) {
    let blocks = cached_blocks(text);
    for (bi, block) in blocks.iter().enumerate() {
        if bi > 0 {
            let gap = block_gap(&blocks[bi - 1], block, style);
            if gap > 0 {
                ui.column().h(gap).children(|_| {});
            }
        }
        match block {
            Block::Heading(size, head) => {
                // headings: weight 600, line-height 1.35 (compaction 1.25).
                inline_runs_bold(
                    ui,
                    head,
                    false,
                    *size,
                    (*size as f32 * style.heading_line_height).round() as i32,
                    true,
                );
            }
            Block::Para(runs, muted) => {
                if *muted {
                    // Web blockquote: border-left 3, padding 6x11, muted.
                    ui.row().w_fill().children(|ui| {
                        // border-inline-start 3px mix(border 75%, muted)
                        ui.column().w(3).h_fill()
                            .bg(c(mix(theme::BORDER(), theme::MUTED(), 0.75)))
                            .children(|_| {});
                        ui.column()
                            .w_fill()
                            .pl(11)
                            .pr(11)
                            .pt(6)
                            .pb(6)
                            .children(|ui| {
                                inline_runs(ui, runs, true, 14, style.line_height);
                            });
                    });
                } else {
                    inline_runs(ui, runs, false, 14, style.line_height);
                }
            }
            Block::Code { lang, lines } => {
                // CodeBlock: framed box, header lang + copy, line numbers.
                let lang_label = if lang.is_empty() { "text" } else { lang.as_str() };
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
                                    copy_to_clipboard(lines.join("\n"));
                                }
                            });
                        ui.separator();
                        if lang == "mermaid" {
                            enum MermaidLayout {
                                Drawn(Vec<Draw>, f32, f32),
                                Edges(Vec<(String, String)>),
                                Code,
                            }
                            let mermaid = {
                                // Real glyph widths (the estimator was off for
                                // mixed CJK/Latin labels).
                                let measure = |t: &str, size: f32| ui.measure_text(t, size, false);
                                if let Some((draws, w, h)) = flowchart_draws(lines, &measure) {
                                    MermaidLayout::Drawn(draws, w, h)
                                } else if let Some(edges) = mermaid_edges(lines) {
                                    MermaidLayout::Edges(edges)
                                } else if let Some((draws, w, h)) = diagram_draws(lines, &measure) {
                                    MermaidLayout::Drawn(draws, w, h)
                                } else {
                                    MermaidLayout::Code
                                }
                            };
                            match mermaid {
                                MermaidLayout::Drawn(draws, w, h) => {
                                    ui.column().w_fill().px(13).py(11).children(|ui| {
                                        paint_draws(ui, draws, w, h, 0.0);
                                    });
                                }
                                MermaidLayout::Edges(edges) => {
                                    ui.column().w_fill().px(13).py(11).gap(6).children(|ui| {
                                        for (a, b) in &edges {
                                            ui.row().gap(8).items_center().children(|ui| {
                                                ui.column().rounded(6).border(1, c(theme::BORDER())).px(10).py(5).children(|ui| {
                                                    ui.text(a.clone()).text_size(crate::components::mermaid_block::MERMAID_FONT_SIZE as i32).text_color(c(theme::TEXT()));
                                                });
                                                ui.text("→").text_size(13).text_color(c(theme::DIM()));
                                                ui.column().rounded(6).border(1, c(theme::BORDER())).px(10).py(5).children(|ui| {
                                                    ui.text(b.clone()).text_size(crate::components::mermaid_block::MERMAID_FONT_SIZE as i32).text_color(c(theme::TEXT()));
                                                });
                                            });
                                        }
                                    });
                                }
                                MermaidLayout::Code => code_body(ui, lang, lines),
                            }
                        } else if lang == "svg" {
                            // SvgBlock: picture only, never DOM. Bitmap
                            // cached by source hash: rendering + leaking
                            // per frame was a leak and a frame hog.
                            fn svg_bitmap(lines: &[String]) -> Option<&'static cpui::Bitmap> {
                                static CACHE: Mutex<Option<HashMap<u64, &'static cpui::Bitmap>>> = Mutex::new(None);
                                let mut h = DefaultHasher::new();
                                lines.hash(&mut h);
                                let key = h.finish();
                                if let Some(hit) = CACHE.lock().unwrap().as_ref().and_then(|m| m.get(&key)) {
                                    return Some(hit);
                                }
                                let code = lines.join("\n");
                                let tree = resvg::usvg::Tree::from_str(
                                    &code, &resvg::usvg::Options::default(), &resvg::usvg::Resolvers::default()).ok()?;
                                let size = tree.size().to_int_size();
                                let mut pixmap = resvg::tiny_skia::Pixmap::new(
                                    size.width().min(1280), size.height().min(1280))?;
                                resvg::render(&tree, resvg::tiny_skia::Transform::identity(),
                                    &mut pixmap.as_mut());
                                let bmp = cpui::Bitmap::from_rgba(pixmap.width(), pixmap.height(),
                                    pixmap.data().to_vec())?;
                                let bmp: &'static cpui::Bitmap = Box::leak(Box::new(bmp));
                                let mut guard = CACHE.lock().unwrap();
                                let map = guard.get_or_insert_with(HashMap::new);
                                if map.len() > 64 { map.clear(); }
                                map.insert(key, bmp);
                                Some(bmp)
                            }
                            if let Some(bmp) = svg_bitmap(lines) {
                                let (bw, bh) = (bmp.size().0 as i32, bmp.size().1 as i32);
                                ui.column().w_fill().px(13).py(11).items_center().children(|ui| {
                                    ui.image(bmp).size(bw.min(640), if bw > 640 { bh * 640 / bw } else { bh }).response();
                                });
                            } else { code_body(ui, lang, lines); }
                        } else if lang == "plantuml" {
                            // PlantUmlBlock: source + render-on-plantuml.com
                            // button (nothing leaves before the click).
                            code_body(ui, lang, lines);
                            let code = lines.join("\n");
                            if let Some(url) =
                                crate::components::plant_uml_block::plant_uml_svg_url(&code)
                            {
                                let (_, resp) = ui.row().px(13).py(8).children_with_response(|ui| {
                                    ui.text("在 plantuml.com 渲染").text_size(12)
                                        .text_color(c(theme::ACCENT()));
                                });
                                crate::ui::ptr(ui, &resp);
                                if resp.clicked() {
                                    let _ = std::process::Command::new("xdg-open")
                                        .arg(url).spawn();
                                }
                            }
                        } else {
                            code_body(ui, lang, lines);
                        }
                    });
            }
            Block::Item { nest, marker, body, task } => {
                // li margin 3 (compaction 2); marker mix(accent 72%, muted)
                // weight 600, anchored on the first line (items_start) like
                // CSS list-position: outside, never centered on a wrapped item.
                // ul padding 22 + li pl2 puts body text at 24; ordered lists
                // keep ~31 for a one-digit marker. task-list-item has
                // padding-inline-start 25 and a CSS-styled 14x14 checkbox.
                let lh = style.line_height;
                let font_size = (14 + crate::theme::chat_font_offset()).max(8) as u32;
                let marker_color = mix(theme::ACCENT(), theme::MUTED(), 0.72);
                if let Some(checked) = task {
                    ui.row().w_fill().pl(*nest).items_start().children(|ui| {
                        ui.column().w(25).pt(5).children(|ui| {
                            task_checkbox(ui, *checked);
                        });
                        ui.column().w_fill().children(|ui| {
                            inline_runs(ui, body, false, 14, lh);
                        });
                    });
                } else {
                    let ordered = marker.ends_with('.')
                        && marker.chars().next().is_some_and(|ch| ch.is_ascii_digit());
                    ui.row().w_fill().pl(*nest).items_start().children(|ui| {
                        if ordered {
                            ui.column().w(18).items_end().children(|ui| {
                                ui.text(marker.clone())
                                    .text_size(font_size)
                                    .line_height(lh)
                                    .font_semibold()
                                    .text_color(c(marker_color));
                            });
                            ui.column().w_fill().pl(13).children(|ui| {
                                inline_runs(ui, body, false, 14, lh);
                            });
                        } else {
                            ui.column().w(24).items_center().children(|ui| {
                                ui.text(marker.clone())
                                    .text_size(font_size)
                                    .line_height(lh)
                                    .font_semibold()
                                    .text_color(c(marker_color));
                            });
                            ui.column().w_fill().children(|ui| {
                                inline_runs(ui, body, false, 14, lh);
                            });
                        }
                    });
                }
            }
            Block::Table { head, rows } => {
                // .markdown-table-frame: one framed box, header row
                // shaded, rows divided by hairlines, equal columns.
                // .markdown-table-frame radius 7 margin 8; th bg-panel
                // mix(text 88%, muted) 650; cells padding 6x10, 13px.
                ui.column()
                    .w_fill()
                    .rounded(7)
                    .border(1, c(theme::BORDER()))
                    .children(|ui| {
                        if !head.is_empty() {
                            ui.row()
                                .w_fill()
                                .px(10)
                                .py(6)
                                .gap(12)
                                .bg(c(theme::PANEL()))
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
                            ui.row().w_fill().px(10).py(6).gap(12).children(|ui| {
                                for cell in row {
                                    ui.column().w_fill().children(|ui| {
                                        inline_runs(ui, cell, false, 13, 20);
                                    });
                                }
                            });
                        }
                    });
            }
            Block::Image { src, alt } => {
                if let Some(bmp) = image_bitmap(src) {
                    let (bw, bh) = (bmp.size().0 as i32, bmp.size().1 as i32);
                    let w = bw.min(720);
                    let h = if bw > 0 { bh * w / bw } else { 0 };
                    ui.image(bmp).size(w, h).response();
                } else {
                    ui.column()
                        .w_fill()
                        .rounded(8)
                        .border(1, c(theme::BORDER()))
                        .px(13)
                        .py(11)
                        .children(|ui| {
                            ui.text(if alt.is_empty() { src.clone() } else { alt.clone() })
                                .text_size(12)
                                .text_color(c(theme::DIM()));
                        });
                }
            }
            Block::Math(tex) => {
                // Display math: 2D layout (fractions, roots, scripts)
                // painted on canvas, centered like KaTeX display.
                let laid = layout_math(tex, 16.0);
                let (w, h, asc) = (laid.w + 8.0, laid.asc + laid.desc + 12.0, laid.asc + 6.0);
                ui.row().w_fill().justify_center().children(|ui| {
                    paint_draws(ui, laid.items, w, h, asc);
                });
            }
            Block::Rule => {
                // hr: 1px, margin 12 (collapsed with neighbouring blocks).
                ui.separator();
            }
        }
    }
}


// ── Syntax highlighting (syntect parsing, Prism vscDarkPlus palette) ──

type HlLine = Vec<(u32, String)>;

fn highlight_lines(lang: &str, lines: &[String]) -> Arc<Vec<HlLine>> {
    static CACHE: Mutex<Option<HashMap<u64, Arc<Vec<HlLine>>>>> = Mutex::new(None);
    let mut h = DefaultHasher::new();
    lang.hash(&mut h);
    for l in lines {
        l.hash(&mut h);
    }
    let key = h.finish();
    if let Some(hit) = CACHE.lock().unwrap().as_ref().and_then(|m| m.get(&key)) {
        return hit.clone();
    }
    let result = Arc::new(highlight_uncached(lang, lines));
    let mut guard = CACHE.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    if map.len() > 256 {
        map.clear();
    }
    map.insert(key, result.clone());
    result
}

fn highlight_uncached(lang: &str, lines: &[String]) -> Vec<HlLine> {
    use syntect::easy::HighlightLines;
    use syntect::highlighting::{Theme, ThemeItem, ThemeSettings};
    use syntect::highlighting::ScopeSelectors;
    use syntect::parsing::SyntaxSet;
    use std::str::FromStr;
    use std::sync::OnceLock;

    fn rgba(hex: u32) -> syntect::highlighting::Color {
        syntect::highlighting::Color {
            r: (hex >> 16) as u8,
            g: (hex >> 8) as u8,
            b: hex as u8,
            a: 255,
        }
    }
    // Prism vscDarkPlus token colors (react-syntax-highlighter).
    fn theme() -> &'static Theme {
        static THEME: OnceLock<Theme> = OnceLock::new();
        THEME.get_or_init(|| {
            let item = |scope: &str, hex: u32| ThemeItem {
                scope: ScopeSelectors::from_str(scope).unwrap(),
                style: syntect::highlighting::StyleModifier {
                    foreground: Some(rgba(hex)),
                    background: None,
                    font_style: None,
                },
            };
            Theme {
                name: Some("vscDarkPlus".into()),
                author: None,
                settings: ThemeSettings {
                    foreground: Some(rgba(0xd4d4d4)),
                    ..Default::default()
                },
                scopes: vec![
                    item("comment", 0x6a9955),
                    item("string", 0xce9178),
                    item("constant.numeric", 0xb5cea8),
                    item("constant.language", 0x569cd6),
                    item("keyword, storage.type, storage.modifier", 0x569cd6),
                    item("keyword.operator", 0xd4d4d4),
                    item("entity.name.function, support.function", 0xdcdcaa),
                    item("entity.name.type, entity.name.class, support.type, support.class", 0x4ec9b0),
                    item("variable.parameter", 0x9cdcfe),
                    item("variable", 0x9cdcfe),
                    item("entity.name.tag", 0x569cd6),
                    item("entity.other.attribute-name", 0x9cdcfe),
                    item("support.constant", 0x4fc1ff),
                    item("invalid", 0xf44747),
                ],
            }
        })
    }
    fn syntaxes() -> &'static SyntaxSet {
        static SS: OnceLock<SyntaxSet> = OnceLock::new();
        SS.get_or_init(SyntaxSet::load_defaults_newlines)
    }

    let ss = syntaxes();
    let syntax = ss
        .find_syntax_by_token(lang)
        .or_else(|| ss.find_syntax_by_extension(lang))
        .unwrap_or_else(|| ss.find_syntax_plain_text());
    let mut hl = HighlightLines::new(syntax, theme());
    lines
        .iter()
        .map(|line| {
            let with_nl = format!("{line}\n");
            match hl.highlight_line(&with_nl, ss) {
                Ok(ranges) => ranges
                    .into_iter()
                    .map(|(style, text)| {
                        let f = style.foreground;
                        let hex = ((f.r as u32) << 16) | ((f.g as u32) << 8) | f.b as u32;
                        (hex, text.trim_end_matches('\n').to_string())
                    })
                    .filter(|(_, t)| !t.is_empty())
                    .collect(),
                Err(_) => vec![(0xd4d4d4, line.clone())],
            }
        })
        .collect()
}

// ── Images (local files + remote download cache) ──

fn image_bitmap(src: &str) -> Option<&'static cpui::Bitmap> {
    static CACHE: Mutex<Option<HashMap<u64, Option<&'static cpui::Bitmap>>>> =
        Mutex::new(None);
    let mut h = DefaultHasher::new();
    src.hash(&mut h);
    let key = h.finish();
    if let Some(hit) = CACHE.lock().unwrap().as_ref().and_then(|m| m.get(&key)) {
        return *hit;
    }
    let bytes: Option<Vec<u8>> = if let Some(path) = src.strip_prefix("file://") {
        std::fs::read(path).ok()
    } else if src.starts_with("http://") || src.starts_with("https://") {
        // Download once in the background; placeholder until cached.
        let cache_path = format!("/tmp/pi-cpui-img-{key:x}");
        if let Ok(b) = std::fs::read(&cache_path) {
            Some(b)
        } else {
            let url = src.to_string();
            std::thread::spawn(move || {
                if let Ok(resp) = ureq::get(&url).call() {
                    if let Ok(body) = resp.into_body().read_to_vec() {
                        let _ = std::fs::write(&cache_path, body);
                    }
                }
            });
            None
        }
    } else {
        std::fs::read(src).ok()
    };
    let bmp = bytes.and_then(|b| {
        cpui::Bitmap::from_png(&b)
            .or_else(|_| cpui::Bitmap::from_jpeg(&b))
            .ok()
    });
    let leaked = bmp.map(|b| &*Box::leak(Box::new(b)));
    // Only cache hits; a miss may succeed after the download lands.
    if leaked.is_some() {
        let mut guard = CACHE.lock().unwrap();
        guard.get_or_insert_with(HashMap::new).insert(key, leaked);
    }
    leaked
}

/// Split bare http(s) URLs out of plain text (remark-gfm autolink).
fn split_autolinks(text: &str) -> Vec<(u8, String)> {
    let mut out: Vec<(u8, String)> = Vec::new();
    let mut rest = text;
    loop {
        let start = ["https://", "http://"]
            .iter()
            .filter_map(|p| rest.find(p))
            .min();
        let Some(start) = start else {
            if !rest.is_empty() {
                out.push((0, rest.to_string()));
            }
            break;
        };
        if start > 0 {
            out.push((0, rest[..start].to_string()));
        }
        let tail = &rest[start..];
        let end = tail
            .find(|ch: char| ch.is_whitespace() || ch == '<' || ch == '>' || ch == '"')
            .unwrap_or(tail.len());
        let mut url = &tail[..end];
        // Trailing punctuation is prose, not part of the URL (gfm).
        while let Some(last) = url.chars().last() {
            if ".,;:!?".contains(last)
                || (last == ')' && !url.contains('('))
                || (last == ']' && !url.contains('['))
            {
                url = &url[..url.len() - last.len_utf8()];
            } else {
                break;
            }
        }
        out.push((LINK, url.to_string()));
        rest = &tail[url.len()..];
    }
    out
}

/// Basic mermaid flowchart: `A[Label] --> B{Label}` edges become rows
/// of boxes joined by arrows. Other diagram kinds fall back to the
/// code block (web renders them via mermaid.js to SVG).
fn mermaid_edges(lines: &[String]) -> Option<Vec<(String, String)>> {
    let first = lines.iter().find(|l| !l.trim().is_empty())?;
    let head = first.trim();
    if !(head.starts_with("flowchart") || head.starts_with("graph")) {
        return None;
    }
    let label = |tok: &str| -> String {
        let tok = tok.trim().trim_end_matches(';');
        for (open, close) in [('[', ']'), ('{', '}'), ('(', ')')] {
            if let Some(i) = tok.find(open) {
                if let Some(j) = tok.rfind(close) {
                    if j > i {
                        return tok[i + 1..j].trim_matches('"').to_string();
                    }
                }
            }
        }
        tok.to_string()
    };
    let mut edges = Vec::new();
    for line in lines.iter().skip(1) {
        let line = line.trim();
        for arrow in ["-->", "---", "-.->", "==>"] {
            if let Some(i) = line.find(arrow) {
                let (a, b) = (&line[..i], &line[i + arrow.len()..]);
                let b = b.split('|').last().unwrap_or(b);
                edges.push((label(a), label(b)));
                break;
            }
        }
    }
    if edges.is_empty() {
        None
    } else {
        Some(edges)
    }
}


/// TeX -> Unicode for display/inline math (KaTeX layout is not ported;
/// common commands/symbols/fractions/superscripts render readably).
fn tex_to_unicode(tex: &str) -> String {
    let mut s = tex.to_string();
    // \frac{a}{b} -> (a)/(b)
    loop {
        let Some(i) = s.find("\\frac{") else { break };
        let rest = &s[i + 6..];
        let Some(j) = rest.find("}{") else { break };
        let num = &rest[..j];
        let rest2 = &rest[j + 3..];
        let Some(k) = rest2.find('}') else { break };
        let den = &rest2[..k];
        s = format!("{}({})/({}){}", &s[..i], num, den, &rest2[k + 1..]);
    }
    for (cmd, uni) in [
        ("\\int", "∫"), ("\\sum", "Σ"), ("\\prod", "Π"), ("\\infty", "∞"),
        ("\\alpha", "α"), ("\\beta", "β"), ("\\gamma", "γ"), ("\\delta", "δ"),
        ("\\epsilon", "ε"), ("\\theta", "θ"), ("\\lambda", "λ"), ("\\mu", "μ"),
        ("\\pi", "π"), ("\\sigma", "σ"), ("\\tau", "τ"), ("\\phi", "φ"),
        ("\\omega", "ω"), ("\\Delta", "Δ"), ("\\Sigma", "Σ"), ("\\Omega", "Ω"),
        ("\\times", "×"), ("\\cdot", "·"), ("\\div", "÷"), ("\\pm", "±"),
        ("\\leq", "≤"), ("\\geq", "≥"), ("\\neq", "≠"), ("\\approx", "≈"),
        ("\\rightarrow", "→"), ("\\leftarrow", "←"), ("\\Rightarrow", "⇒"),
        ("\\sqrt", "√"), ("\\partial", "∂"), ("\\nabla", "∇"), ("\\in", "∈"),
        ("\\cup", "∪"), ("\\cap", "∩"), ("\\emptyset", "∅"), ("\\forall", "∀"),
        ("\\exists", "∃"), ("\\ldots", "…"), ("\\cdots", "⋯"),
    ] {
        s = s.replace(cmd, uni);
    }
    // ^{...} / ^x superscripts, _{...} / _x subscripts.
    let sup = |ch: char| -> Option<char> {
        Some(match ch {
            '0' => '⁰', '1' => '¹', '2' => '²', '3' => '³', '4' => '⁴',
            '5' => '⁵', '6' => '⁶', '7' => '⁷', '8' => '⁸', '9' => '⁹',
            '+' => '⁺', '-' => '⁻', '=' => '⁼', '(' => '⁽', ')' => '⁾',
            'n' => 'ⁿ', 'i' => 'ⁱ', 'x' => 'ˣ', _ => return None,
        })
    };
    let sub = |ch: char| -> Option<char> {
        Some(match ch {
            '0' => '₀', '1' => '₁', '2' => '₂', '3' => '₃', '4' => '₄',
            '5' => '₅', '6' => '₆', '7' => '₇', '8' => '₈', '9' => '₉',
            '+' => '₊', '-' => '₋', '=' => '₌', '(' => '₍', ')' => '₎',
            'a' => 'ₐ', 'e' => 'ₑ', 'i' => 'ᵢ', 'n' => 'ₙ', 'x' => 'ₓ',
            _ => return None,
        })
    };
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '^' || ch == '_' {
            let map: &dyn Fn(char) -> Option<char> = if ch == '^' { &sup } else { &sub };
            if chars.peek() == Some(&'{') {
                chars.next();
                let mut inner = String::new();
                let mut ok = true;
                for c in chars.by_ref() {
                    if c == '}' {
                        break;
                    }
                    match map(c) {
                        Some(m) => inner.push(m),
                        None => {
                            ok = false;
                            inner.push(c);
                        }
                    }
                }
                if ok {
                    out.push_str(&inner);
                } else {
                    out.push(ch);
                    out.push_str(&inner);
                }
            } else if let Some(&next) = chars.peek() {
                if let Some(m) = map(next) {
                    chars.next();
                    out.push(m);
                } else {
                    out.push(ch);
                }
            } else {
                out.push(ch);
            }
        } else if ch != '{' && ch != '}' {
            out.push(ch);
        }
    }
    out
}


// ── 2D math layout (own implementation; winc-typeset shows the same
// approach: parse TeX to a tree, lay out boxes on a math axis, paint
// text + strokes on canvas. No winc code copied — it is GPL-3.0.) ──

#[derive(Clone)]
enum Draw {
    Text { x: f32, y: f32, size: f32, text: String },
    Line { x1: f32, y1: f32, x2: f32, y2: f32 },
    Rect { x: f32, y: f32, w: f32, h: f32, fill: bool },
}

#[derive(Clone, Default)]
struct MBox {
    w: f32,
    asc: f32,
    desc: f32,
    items: Vec<Draw>,
}

fn text_w(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|ch| {
            if ch == ' ' {
                size * 0.3
            } else if (ch as u32) > 0x2e7f {
                size
            } else if ch.is_ascii_punctuation() {
                size * 0.38
            } else {
                size * 0.55
            }
        })
        .sum()
}

fn atom(text: &str, size: f32) -> MBox {
    MBox {
        w: text_w(text, size),
        asc: size * 0.75,
        desc: size * 0.25,
        items: vec![Draw::Text {
            x: 0.0,
            y: 0.0,
            size,
            text: text.to_string(),
        }],
    }
}

fn hcat(boxes: Vec<MBox>, gap: f32) -> MBox {
    let mut out = MBox::default();
    let mut x = 0.0;
    for b in boxes {
        out.asc = out.asc.max(b.asc);
        out.desc = out.desc.max(b.desc);
        for item in b.items {
            out.items.push(match item {
                Draw::Text { x: ix, y, size, text } => Draw::Text { x: ix + x, y, size, text },
                Draw::Line { x1, y1, x2, y2 } => Draw::Line { x1: x1 + x, y1, x2: x2 + x, y2 },
                Draw::Rect { x: rx, y, w, h, fill } => Draw::Rect { x: rx + x, y, w, h, fill },
            });
        }
        x += b.w + gap;
    }
    out.w = if x > 0.0 { x - gap } else { 0.0 };
    out
}

fn shift(mut b: MBox, dx: f32, dy: f32) -> MBox {
    for item in &mut b.items {
        match item {
            Draw::Text { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
            Draw::Line { x1, y1, x2, y2 } => {
                *x1 += dx;
                *x2 += dx;
                *y1 += dy;
                *y2 += dy;
            }
            Draw::Rect { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
        }
    }
    b
}

struct TexParser<'a> {
    chars: Vec<char>,
    pos: usize,
    size: f32,
    _src: &'a str,
}

impl TexParser<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }
    fn group(&mut self) -> MBox {
        // assumes '{' consumed or single token
        if self.peek() == Some('{') {
            self.next();
            let b = self.sequence(true);
            if self.peek() == Some('}') {
                self.next();
            }
            b
        } else {
            self.atom()
        }
    }
    fn command(&mut self) -> String {
        // backslash consumed
        let mut name = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphabetic() {
                name.push(c);
                self.next();
            } else {
                break;
            }
        }
        if name.is_empty() {
            if let Some(c) = self.next() {
                name.push(c);
            }
        }
        name
    }
    fn atom(&mut self) -> MBox {
        let size = self.size;
        match self.next() {
            None => MBox::default(),
            Some('{') => {
                let b = self.sequence(true);
                if self.peek() == Some('}') {
                    self.next();
                }
                b
            }
            Some('\\') => {
                let name = self.command();
                match name.as_str() {
                    "frac" | "dfrac" | "tfrac" => {
                        let num = TexParser { chars: self.chars.clone(), pos: self.pos, size: size * 0.85, _src: "" }.group_at(self);
                        let den = TexParser { chars: self.chars.clone(), pos: self.pos, size: size * 0.85, _src: "" }.group_at(self);
                        let w = num.w.max(den.w) + size * 0.5;
                        let axis = -size * 0.25;
                        let (num_w, num_desc, den_w, den_asc) = (num.w, num.desc, den.w, den.asc);
                        let num = shift(num, (w - num_w) / 2.0, axis - size * 0.18 - num_desc);
                        let den = shift(den, (w - den_w) / 2.0, axis + size * 0.32 + den_asc);
                        let asc = -axis + size * 0.18 + num.asc + num.desc;
                        let desc = axis.abs() + size * 0.32 + den.asc + den.desc - size * 0.5;
                        let mut items = num.items;
                        items.extend(den.items);
                        items.push(Draw::Line { x1: 0.0, y1: axis, x2: w, y2: axis });
                        MBox { w, asc: asc.max(size * 0.75), desc: desc.max(size * 0.25), items }
                    }
                    "sqrt" => {
                        let inner = TexParser { chars: self.chars.clone(), pos: self.pos, size, _src: "" }.group_at(self);
                        let sign = atom("√", size * 1.15);
                        let top = -inner.asc - size * 0.15;
                        let inner = shift(inner, sign.w, 0.0);
                        let mut items = sign.items;
                        items.push(Draw::Line { x1: sign.w * 0.55, y1: top, x2: sign.w + inner.w + 2.0, y2: top });
                        let (w, asc, desc) = (sign.w + inner.w + 2.0, inner.asc + size * 0.2, inner.desc);
                        items.extend(inner.items);
                        MBox { w, asc, desc, items }
                    }
                    "sum" | "prod" | "int" => {
                        let sym = match name.as_str() {
                            "sum" => "Σ",
                            "prod" => "Π",
                            _ => "∫",
                        };
                        atom(sym, size * 1.35)
                    }
                    "left" | "right" => {
                        let d = self.next().unwrap_or(' ');
                        if d == '.' {
                            MBox::default()
                        } else {
                            atom(&d.to_string(), size * 1.3)
                        }
                    }
                    "hat" | "bar" | "vec" | "dot" | "tilde" | "overline" => {
                        let inner = TexParser { chars: self.chars.clone(), pos: self.pos, size, _src: "" }.group_at(self);
                        let mark = match name.as_str() {
                            "hat" => "^",
                            "vec" => "→",
                            "dot" => "˙",
                            "tilde" => "~",
                            _ => "¯",
                        };
                        let mut items = inner.items.clone();
                        items.push(Draw::Text {
                            x: (inner.w - text_w(mark, size)) / 2.0,
                            y: -inner.asc - size * 0.55,
                            size,
                            text: mark.to_string(),
                        });
                        MBox { w: inner.w, asc: inner.asc + size * 0.45, desc: inner.desc, items }
                    }
                    "binom" => {
                        let top = TexParser { chars: self.chars.clone(), pos: self.pos, size: size * 0.85, _src: "" }.group_at(self);
                        let bot = TexParser { chars: self.chars.clone(), pos: self.pos, size: size * 0.85, _src: "" }.group_at(self);
                        let w = top.w.max(bot.w) + size * 0.4;
                        let (top_w, bot_w) = (top.w, bot.w);
                        let top = shift(top, (w - top_w) / 2.0 + size * 0.3, -size * 0.55);
                        let bot = shift(bot, (w - bot_w) / 2.0 + size * 0.3, size * 0.75);
                        let mut items = vec![
                            Draw::Text { x: 0.0, y: size * 0.45, size: size * 1.9, text: "(".into() },
                            Draw::Text { x: w + size * 0.35, y: size * 0.45, size: size * 1.9, text: ")".into() },
                        ];
                        items.extend(top.items);
                        items.extend(bot.items);
                        MBox { w: w + size * 0.9, asc: size * 1.15, desc: size * 1.0, items }
                    }
                    "quad" => MBox { w: size, ..Default::default() },
                    "qquad" => MBox { w: size * 2.0, ..Default::default() },
                    "," | ";" | " " => MBox { w: size * 0.25, ..Default::default() },
                    "text" | "mathrm" | "mathbf" | "mathit" | "operatorname" => {
                        let inner = TexParser { chars: self.chars.clone(), pos: self.pos, size, _src: "" }.group_at(self);
                        inner
                    }
                    _ => {
                        let uni = tex_to_unicode(&format!("\\{name}"));
                        atom(&uni, size)
                    }
                }
            }
            Some(c) => {
                // gather run of plain chars
                let mut text = c.to_string();
                while let Some(n) = self.peek() {
                    if n.is_ascii_alphanumeric() || n == '.' || n == ',' {
                        text.push(n);
                        self.next();
                    } else {
                        break;
                    }
                }
                atom(&text, size)
            }
        }
    }
    fn group_at(mut self, parent: &mut TexParser) -> MBox {
        let b = self.group();
        parent.pos = self.pos;
        b
    }
    fn sequence(&mut self, in_group: bool) -> MBox {
        let mut boxes: Vec<MBox> = Vec::new();
        loop {
            match self.peek() {
                None => break,
                Some('}') if in_group => break,
                Some(' ') => {
                    self.next();
                    boxes.push(MBox { w: self.size * 0.3, ..Default::default() });
                }
                Some('^') | Some('_') => {
                    let is_sup = self.next() == Some('^');
                    let script = TexParser {
                        chars: self.chars.clone(),
                        pos: self.pos,
                        size: self.size * 0.7,
                        _src: "",
                    }
                    .group_at(self);
                    if let Some(base) = boxes.pop() {
                        let dy = if is_sup {
                            -base.asc * 0.75
                        } else {
                            base.desc + script.asc * 0.55
                        };
                        let script = shift(script, 0.0, dy);
                        let mut merged = hcat(vec![base, script], 1.0);
                        merged.asc = merged.asc.max(self.size * 0.75);
                        boxes.push(merged);
                    } else {
                        boxes.push(script);
                    }
                }
                Some(_) => boxes.push(self.atom()),
            }
        }
        hcat(boxes, self.size * 0.12)
    }
}

fn layout_math(tex: &str, size: f32) -> MBox {
    if tex.contains("\\begin{") {
        if let Some(b) = layout_env(tex, size) {
            return b;
        }
    }
    let mut p = TexParser {
        chars: tex.trim().chars().collect(),
        pos: 0,
        size,
        _src: tex,
    };
    p.sequence(false)
}

fn paint_draws(ui: &mut Ui<'_>, items: Vec<Draw>, w: f32, h: f32, baseline: f32) {
    let color = c(theme::TEXT());
    ui.canvas(w.max(1.0) as i32, h.max(1.0) as i32).paint(move |p| {
        for item in &items {
            match item {
                Draw::Text { x, y, size, text } => {
                    p.text(
                        cpui::Font::ui(*size),
                        (*x, baseline + y - size * 0.75),
                        text.clone(),
                        color,
                    );
                }
                Draw::Line { x1, y1, x2, y2 } => {
                    p.line((*x1, baseline + y1), (*x2, baseline + y2), 1.2, color);
                }
                Draw::Rect { x, y, w, h, fill } => {
                    let rect = cpui::Rect::new(*x, baseline + y, *w, *h);
                    if *fill {
                        p.rounded(rect, 4.0, color.alpha(0.12));
                    } else {
                        p.rounded(rect, 4.0, color.alpha(0.35));
                        let inner = cpui::Rect::new(x + 1.0, baseline + y + 1.0, w - 2.0, h - 2.0);
                        p.rounded(inner, 3.0, c(theme::BG()));
                    }
                }
            }
        }
    });
}

// ── Mermaid diagram kinds beyond flowchart (own layout on canvas;
// winc-typeset diagram/ covers the same set: sequence, pie, class,
// er, mindmap, git, gantt) ──

/// classDiagram / erDiagram: class/entity boxes (title + members) and the
/// relationship lines between them (connector token + optional `: label`),
/// laid out in layers like the flowchart.
fn class_diagram_draws(
    lines: &[String],
    er: bool,
    measure: &dyn Fn(&str, f32) -> f32,
) -> Option<(Vec<Draw>, f32, f32)> {
    let mut nodes: Vec<(String, Vec<String>)> = Vec::new();
    let mut edges: Vec<(usize, usize, String, String)> = Vec::new();
    let ensure = |nodes: &mut Vec<(String, Vec<String>)>, name: &str| -> usize {
        if let Some(i) = nodes.iter().position(|(n, _)| n == name) {
            i
        } else {
            nodes.push((name.to_string(), Vec::new()));
            nodes.len() - 1
        }
    };
    let clean_name = |raw: &str| raw.trim_matches(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-')).to_string();
    let mut in_block: Option<usize> = None;
    for line in lines.iter().skip(1) {
        let l = line.trim();
        if l.is_empty() || l.starts_with("%%") {
            continue;
        }
        if l == "}" {
            in_block = None;
            continue;
        }
        if let Some(idx) = in_block {
            nodes[idx].1.push(l.to_string());
            continue;
        }
        let keyword = if er { "entity " } else { "class " };
        if let Some(rest) = l.strip_prefix(keyword) {
            let name = clean_name(rest.trim_end_matches('{'));
            if !name.is_empty() {
                let i = ensure(&mut nodes, &name);
                if l.ends_with('{') {
                    in_block = Some(i);
                }
            }
            continue;
        }
        // Relationship: `A <connector> B [: label]`
        let tokens: Vec<&str> = l.split_whitespace().collect();
        if tokens.len() >= 3 {
            let connector = tokens[1];
            let is_connector = connector.len() >= 2
                && connector.chars().all(|c| "-.<>|o*{}".contains(c))
                && (connector.contains('-') || connector.contains('.'));
            if is_connector {
                let a = clean_name(tokens[0]);
                let b = clean_name(tokens[2]);
                if !a.is_empty() && !b.is_empty() {
                    let label = l.split_once(':').map(|(_, v)| v.trim().to_string()).unwrap_or_default();
                    let (ai, bi) = (ensure(&mut nodes, &a), ensure(&mut nodes, &b));
                    edges.push((ai, bi, connector.to_string(), label));
                    continue;
                }
            }
        }
        if !er {
            // `ClassName : member`
            if let Some((name, member)) = l.split_once(':') {
                let name = clean_name(name);
                if !name.is_empty() {
                    let i = ensure(&mut nodes, &name);
                    nodes[i].1.push(member.trim().to_string());
                }
            }
        }
    }
    if nodes.is_empty() {
        return None;
    }
    let size = 12.0f32;
    let mem_size = 11.0f32;
    let pad = 10.0f32;
    let header_h = 26.0f32;
    let mem_line = 16.0f32;
    let box_size = |i: usize| -> (f32, f32) {
        let (name, members) = &nodes[i];
        let w = members.iter().map(|m| measure(m, mem_size)).fold(measure(name, size), f32::max) + pad * 2.0;
        let h = header_h + members.len() as f32 * mem_line + if members.is_empty() { 0.0 } else { pad * 0.5 };
        (w.max(60.0), h)
    };
    // Layers: longest path over edges.
    let mut layer = vec![0usize; nodes.len()];
    for _ in 0..nodes.len() {
        let mut changed = false;
        for &(a, b, _, _) in &edges {
            if layer[b] < layer[a] + 1 {
                layer[b] = layer[a] + 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let layers = layer.iter().max().copied().unwrap_or(0) + 1;
    let gap_x = 36.0f32;
    let gap_y = 46.0f32;
    let mut layer_w = vec![0.0f32; layers];
    let mut layer_h = vec![0.0f32; layers];
    for i in 0..nodes.len() {
        let (w, h) = box_size(i);
        layer_w[layer[i]] += w + gap_x;
        layer_h[layer[i]] = layer_h[layer[i]].max(h);
    }
    let max_w = layer_w.iter().copied().fold(0.0f32, f32::max) - gap_x;
    let max_w = max_w.max(0.0);
    let mut pos: Vec<(f32, f32)> = vec![(0.0, 0.0); nodes.len()];
    let mut y = 0.0f32;
    for l in 0..layers {
        let row_w = (layer_w[l] - gap_x).max(0.0);
        let mut x = (max_w - row_w) / 2.0;
        for i in 0..nodes.len() {
            if layer[i] != l {
                continue;
            }
            let (w, h) = box_size(i);
            pos[i] = (x, y + (layer_h[l] - h) / 2.0);
            x += w + gap_x;
        }
        y += layer_h[l] + gap_y;
    }
    let total_h = (y - gap_y).max(0.0);
    let mut items: Vec<Draw> = Vec::new();
    let center = |i: usize| -> (f32, f32) {
        let (w, h) = box_size(i);
        (pos[i].0 + w / 2.0, pos[i].1 + h / 2.0)
    };
    for &(a, b, ref connector, ref label) in &edges {
        let (ax, ay) = center(a);
        let (bx, by) = center(b);
        let (aw, ah) = box_size(a);
        let (bw, bh) = box_size(b);
        // Clip the segment to the box borders so the line meets the boxes.
        let clip = |cx: f32, cy: f32, w: f32, h: f32, tx: f32, ty: f32| -> (f32, f32) {
            let (dx, dy) = (tx - cx, ty - cy);
            if dx.abs() < 1e-3 && dy.abs() < 1e-3 {
                return (cx, cy);
            }
            let sx = if dx.abs() > 1e-3 { (w / 2.0) / dx.abs() } else { f32::MAX };
            let sy = if dy.abs() > 1e-3 { (h / 2.0) / dy.abs() } else { f32::MAX };
            let s = sx.min(sy).min(1.0);
            (cx + dx * s, cy + dy * s)
        };
        let (x1, y1) = clip(ax, ay, aw, ah, bx, by);
        let (x2, y2) = clip(bx, by, bw, bh, ax, ay);
        items.push(Draw::Line { x1, y1, x2, y2 });
        // Arrow on the target side for directed connectors.
        let target_arrow = connector.ends_with('>') || connector.ends_with('}') && er;
        if target_arrow || connector.ends_with("|>") || connector.ends_with('>') {
            let (dx, dy) = (x2 - x1, y2 - y1);
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let (ux, uy) = (dx / len, dy / len);
            items.push(Draw::Line { x1: x2, y1: y2, x2: x2 - 8.0 * ux + 4.0 * uy, y2: y2 - 8.0 * uy - 4.0 * ux });
            items.push(Draw::Line { x1: x2, y1: y2, x2: x2 - 8.0 * ux - 4.0 * uy, y2: y2 - 8.0 * uy + 4.0 * ux });
        } else if connector.starts_with('<') || connector.starts_with("||") && er {
            let (dx, dy) = (x1 - x2, y1 - y2);
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let (ux, uy) = (dx / len, dy / len);
            items.push(Draw::Line { x1, y1, x2: x1 - 8.0 * ux + 4.0 * uy, y2: y1 - 8.0 * uy - 4.0 * ux });
            items.push(Draw::Line { x1, y1, x2: x1 - 8.0 * ux - 4.0 * uy, y2: y1 - 8.0 * uy + 4.0 * ux });
        }
        if !label.is_empty() {
            let lw = measure(label, mem_size);
            let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
            items.push(Draw::Text { x: mx - lw / 2.0, y: my - mem_size * 0.75 - 3.0, size: mem_size, text: label.clone() });
        }
    }
    for (i, (name, members)) in nodes.iter().enumerate() {
        let (x, y) = pos[i];
        let (w, h) = box_size(i);
        items.push(Draw::Rect { x, y, w, h, fill: false });
        items.push(Draw::Text { x: x + pad, y: y + 18.0, size, text: name.clone() });
        if !members.is_empty() {
            items.push(Draw::Line { x1: x, y1: y + header_h, x2: x + w, y2: y + header_h });
            let mut my = y + header_h + mem_line;
            for m in members {
                items.push(Draw::Text { x: x + pad, y: my - mem_size * 0.75 + 1.0, size: mem_size, text: m.clone() });
                my += mem_line;
            }
        }
    }
    Some((items, max_w + 4.0, total_h + 4.0))
}

fn diagram_draws(lines: &[String], measure: &dyn Fn(&str, f32) -> f32) -> Option<(Vec<Draw>, f32, f32)> {
    let first = lines.iter().find(|l| !l.trim().is_empty())?.trim().to_string();
    let size = 12.0f32;
    let mut items: Vec<Draw> = Vec::new();
    let text = |items: &mut Vec<Draw>, x: f32, y: f32, t: &str| {
        items.push(Draw::Text { x, y: y - size * 0.75, size, text: t.to_string() });
    };
    if first.starts_with("sequenceDiagram") {
        let mut actors: Vec<String> = Vec::new();
        let mut msgs: Vec<(usize, usize, String)> = Vec::new();
        for line in lines.iter().skip(1) {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("participant ") {
                actors.push(rest.trim().to_string());
            } else if line.contains("->>") || line.contains("-->>") || line.contains("->") {
                let arrow = if line.contains("-->>") { "-->>" } else if line.contains("->>") { "->>" } else { "->" };
                let (a, rest) = line.split_once(arrow)?;
                let (b, msg) = rest.split_once(':').unwrap_or((rest, ""));
                let idx = |actors: &mut Vec<String>, name: &str| {
                    let name = name.trim().to_string();
                    actors.iter().position(|x| *x == name).unwrap_or_else(|| {
                        actors.push(name);
                        actors.len() - 1
                    })
                };
                let (ai, bi) = (idx(&mut actors, a), idx(&mut actors, b));
                msgs.push((ai, bi, msg.trim().to_string()));
            }
        }
        if actors.is_empty() {
            return None;
        }
        let col_w = 150.0;
        let w = col_w * actors.len() as f32;
        for (i, a) in actors.iter().enumerate() {
            let x = i as f32 * col_w + 10.0;
            items.push(Draw::Rect { x, y: 0.0, w: col_w - 20.0, h: 26.0, fill: false });
            text(&mut items, x + 8.0, 18.0, a);
            items.push(Draw::Line { x1: x + (col_w - 20.0) / 2.0, y1: 26.0, x2: x + (col_w - 20.0) / 2.0, y2: 40.0 + msgs.len() as f32 * 30.0 });
        }
        for (i, (ai, bi, msg)) in msgs.iter().enumerate() {
            let y = 56.0 + i as f32 * 30.0;
            let x1 = *ai as f32 * col_w + col_w / 2.0;
            let x2 = *bi as f32 * col_w + col_w / 2.0;
            items.push(Draw::Line { x1, y1: y, x2, y2: y });
            let dir = if x2 >= x1 { 1.0 } else { -1.0 };
            items.push(Draw::Line { x1: x2, y1: y, x2: x2 - 7.0 * dir, y2: y - 4.0 });
            items.push(Draw::Line { x1: x2, y1: y, x2: x2 - 7.0 * dir, y2: y + 4.0 });
            text(&mut items, x1.min(x2) + 6.0, y - 4.0, msg);
        }
        return Some((items, w, 48.0 + msgs.len() as f32 * 30.0));
    }
    if first.starts_with("pie") {
        let mut rows: Vec<(String, f32)> = Vec::new();
        for line in lines.iter().skip(1) {
            let line = line.trim();
            if let Some((label, val)) = line.rsplit_once(':') {
                if let Ok(v) = val.trim().parse::<f32>() {
                    rows.push((label.trim().trim_matches('"').to_string(), v));
                }
            }
        }
        if rows.is_empty() {
            return None;
        }
        let total: f32 = rows.iter().map(|r| r.1).sum();
        for (i, (label, v)) in rows.iter().enumerate() {
            let y = i as f32 * 26.0;
            let frac = if total > 0.0 { v / total } else { 0.0 };
            text(&mut items, 0.0, y + 16.0, label);
            items.push(Draw::Rect { x: 170.0, y: y + 3.0, w: 300.0 * frac, h: 14.0, fill: true });
            text(&mut items, 478.0, y + 16.0, &format!("{:.0}%", frac * 100.0));
        }
        return Some((items, 540.0, rows.len() as f32 * 26.0 + 6.0));
    }
    if first.starts_with("gantt") {
        let mut rows: Vec<(String, f32, f32)> = Vec::new();
        for line in lines.iter().skip(1) {
            let line = line.trim();
            if line.starts_with("title") || line.starts_with("dateFormat") || line.starts_with("section") || !line.contains(':') {
                continue;
            }
            let (label, rest) = line.split_once(':')?;
            let nums: Vec<f32> = rest
                .split(',')
                .filter_map(|p| p.trim().trim_end_matches('d').parse::<f32>().ok())
                .collect();
            if nums.len() >= 2 {
                rows.push((label.trim().to_string(), nums[nums.len() - 2], nums[nums.len() - 1]));
            }
        }
        if rows.is_empty() {
            return None;
        }
        let max_end = rows.iter().map(|r| r.1 + r.2).fold(1.0f32, f32::max);
        for (i, (label, start, dur)) in rows.iter().enumerate() {
            let y = i as f32 * 26.0;
            text(&mut items, 0.0, y + 16.0, label);
            items.push(Draw::Rect {
                x: 170.0 + 320.0 * start / max_end,
                y: y + 3.0,
                w: (320.0 * dur / max_end).max(4.0),
                h: 14.0,
                fill: true,
            });
        }
        return Some((items, 510.0, rows.len() as f32 * 26.0 + 6.0));
    }
    if first.starts_with("classDiagram") || first.starts_with("erDiagram") {
        let layout = class_diagram_draws(lines, first.starts_with("erDiagram"), measure)?;
        return Some(layout);
    }
    if first.starts_with("mindmap") || first.starts_with("gitGraph") || first.starts_with("stateDiagram") {
        // Indented tree / statement rows with connector lines.
        let mut y = 0.0;
        let mut max_w = 0.0f32;
        for line in lines.iter().skip(1) {
            if line.trim().is_empty() {
                continue;
            }
            let indent = (line.len() - line.trim_start().len()) as f32;
            let x = indent * 6.0;
            let label = line.trim().trim_matches(|c| c == '(' || c == ')');
            let lw = measure(label, size);
            items.push(Draw::Rect { x, y, w: lw + 16.0, h: 24.0, fill: false });
            text(&mut items, x + 8.0, y + 16.0, label);
            max_w = max_w.max(x + lw + 16.0);
            y += 30.0;
        }
        if y == 0.0 {
            return None;
        }
        return Some((items, max_w, y));
    }
    None
}


/// \begin{matrix|pmatrix|bmatrix|vmatrix|cases|aligned} grid layout.
fn layout_env(tex: &str, size: f32) -> Option<MBox> {
    let begin = tex.find("\\begin{")?;
    let env_start = begin + 7;
    let env_end = tex[env_start..].find('}')? + env_start;
    let env = &tex[env_start..env_end];
    let end_marker = format!("\\end{{{env}}}");
    let body_end = tex.find(&end_marker)?;
    let body = &tex[env_end + 1..body_end];
    let rows: Vec<Vec<MBox>> = body
        .split("\\\\")
        .map(|row| {
            row.split('&')
                .map(|cell| layout_math(cell.trim().trim_start_matches('=').trim(), size * 0.92))
                .collect()
        })
        .filter(|r: &Vec<MBox>| !r.is_empty())
        .collect();
    if rows.is_empty() {
        return None;
    }
    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let col_w: Vec<f32> = (0..cols)
        .map(|c| {
            rows.iter()
                .filter_map(|r| r.get(c))
                .map(|b| b.w)
                .fold(0.0f32, f32::max)
        })
        .collect();
    let row_h: Vec<f32> = rows
        .iter()
        .map(|r| r.iter().map(|b| b.asc + b.desc).fold(size, f32::max) + size * 0.35)
        .collect();
    let grid_w: f32 = col_w.iter().sum::<f32>() + (cols.saturating_sub(1)) as f32 * size * 0.8;
    let grid_h: f32 = row_h.iter().sum();
    let (open, close) = match env {
        "pmatrix" => ("(", ")"),
        "bmatrix" => ("[", "]"),
        "vmatrix" => ("|", "|"),
        "cases" => ("{", ""),
        _ => ("", ""),
    };
    let bracket_w = if open.is_empty() { 0.0 } else { size * 0.55 };
    let mut items: Vec<Draw> = Vec::new();
    let top = -grid_h / 2.0;
    if !open.is_empty() {
        items.push(Draw::Text {
            x: 0.0,
            y: grid_h / 2.0 - size * 0.35,
            size: grid_h * 0.92,
            text: open.to_string(),
        });
    }
    if !close.is_empty() {
        items.push(Draw::Text {
            x: bracket_w + grid_w + size * 0.2,
            y: grid_h / 2.0 - size * 0.35,
            size: grid_h * 0.92,
            text: close.to_string(),
        });
    }
    let mut y = top;
    for (ri, row) in rows.into_iter().enumerate() {
        let baseline = y + row_h[ri] * 0.68;
        let mut x = bracket_w + size * 0.2;
        for (ci, cell) in row.into_iter().enumerate() {
            let cx = x + (col_w[ci] - cell.w) / 2.0;
            let cell = shift(cell, cx, baseline);
            items.extend(cell.items);
            x += col_w[ci] + size * 0.8;
        }
        y += row_h[ri];
    }
    let total_w = bracket_w * 2.0 + grid_w + size * 0.4;
    // Text before/after the environment.
    let mut parts: Vec<MBox> = Vec::new();
    let before = tex[..begin].trim();
    if !before.is_empty() {
        parts.push(layout_math(before, size));
    }
    parts.push(MBox {
        w: total_w,
        asc: grid_h / 2.0,
        desc: grid_h / 2.0,
        items,
    });
    let after = tex[body_end + end_marker.len()..].trim();
    if !after.is_empty() {
        parts.push(layout_math(after, size));
    }
    Some(hcat(parts, size * 0.15))
}

/// Layered flowchart layout: BFS layers from roots, boxes centered
/// per layer, straight arrows between layers.
fn flowchart_draws(lines: &[String], measure: &dyn Fn(&str, f32) -> f32) -> Option<(Vec<Draw>, f32, f32)> {
    let first = lines.iter().find(|l| !l.trim().is_empty())?.trim();
    if !(first.starts_with("flowchart") || first.starts_with("graph")) {
        return None;
    }
    let lr = first.contains("LR") || first.contains("RL");
    let label_of = |tok: &str| -> (String, String) {
        let tok = tok.trim().trim_end_matches(';');
        for (open, close) in [('[', ']'), ('{', '}'), ('(', ')')] {
            if let Some(i) = tok.find(open) {
                if let Some(j) = tok.rfind(close) {
                    if j > i {
                        return (
                            tok[..i].trim().to_string(),
                            tok[i + 1..j].trim_matches('"').to_string(),
                        );
                    }
                }
            }
        }
        (tok.to_string(), tok.to_string())
    };
    let mut nodes: Vec<(String, String)> = Vec::new();
    let mut edges: Vec<(usize, usize, String)> = Vec::new();
    let idx = |nodes: &mut Vec<(String, String)>, tok: &str| -> usize {
        let (id, label) = label_of(tok);
        if let Some(i) = nodes.iter().position(|(n, _)| *n == id) {
            if label != id {
                nodes[i].1 = label;
            }
            i
        } else {
            nodes.push((id, label));
            nodes.len() - 1
        }
    };
    for line in lines.iter().skip(1) {
        let line = line.trim();
        if line.is_empty() || line.starts_with("subgraph") || line == "end" {
            continue;
        }
        let mut found = false;
        for arrow in ["-->", "---", "-.->", "==>", "--"] {
            if let Some(i) = line.find(arrow) {
                let a = idx(&mut nodes, &line[..i]);
                let rest = &line[i + arrow.len()..];
                // `-->|label| B` carries an edge label between the pipes.
                let (label, rest) = if let Some(rest) = rest.strip_prefix('|') {
                    match rest.split_once('|') {
                        Some((label, after)) => (label.trim().to_string(), after),
                        None => (String::new(), rest),
                    }
                } else {
                    (String::new(), rest.split('|').last().unwrap_or(rest))
                };
                let b = idx(&mut nodes, rest);
                edges.push((a, b, label));
                found = true;
                break;
            }
        }
        if !found && !line.contains(':') {
            idx(&mut nodes, line);
        }
    }
    if nodes.is_empty() {
        return None;
    }
    // Layer by longest path from roots.
    let mut layer = vec![0usize; nodes.len()];
    for _ in 0..nodes.len() {
        let mut changed = false;
        for &(a, b, _) in &edges {
            if layer[b] < layer[a] + 1 {
                layer[b] = layer[a] + 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let layers = layer.iter().max().copied().unwrap_or(0) + 1;
    let size = 12.0f32;
    let box_w = |label: &str| measure(label, size) + 24.0;
    let box_h = 30.0f32;
    let gap_main = 44.0f32;
    let gap_cross = 24.0f32;
    // Cross size per layer.
    let mut layer_cross = vec![0.0f32; layers];
    for (i, (_, label)) in nodes.iter().enumerate() {
        layer_cross[layer[i]] += if lr { box_h } else { box_w(label) } + gap_cross;
    }
    let cross_total = layer_cross.iter().copied().fold(0.0f32, f32::max);
    let main_total = layers as f32 * (if lr { 130.0 } else { box_h }) + (layers - 1) as f32 * gap_main;
    let mut pos: Vec<(f32, f32)> = vec![(0.0, 0.0); nodes.len()];
    let mut cursor = vec![0.0f32; layers];
    for l in 0..layers {
        cursor[l] = (cross_total - layer_cross[l]) / 2.0;
    }
    for (i, (_, label)) in nodes.iter().enumerate() {
        let l = layer[i];
        let main = l as f32 * ((if lr { 130.0 } else { box_h }) + gap_main);
        let cross = cursor[l];
        cursor[l] += if lr { box_h } else { box_w(label) } + gap_cross;
        pos[i] = if lr { (main, cross) } else { (cross, main) };
    }
    let mut items: Vec<Draw> = Vec::new();
    let center = |i: usize| -> (f32, f32) {
        let (x, y) = pos[i];
        (x + box_w(&nodes[i].1) / 2.0, y + box_h / 2.0)
    };
    for (a, b, label) in &edges {
        let (a, b) = (*a, *b);
        let (ax, ay) = center(a);
        let (bx, by) = center(b);
        let (x1, y1, x2, y2) = if lr {
            (pos[a].0 + box_w(&nodes[a].1), ay, pos[b].0, by)
        } else {
            (ax, pos[a].1 + box_h, bx, pos[b].1)
        };
        items.push(Draw::Line { x1, y1, x2, y2 });
        let (dx, dy) = (x2 - x1, y2 - y1);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / len, dy / len);
        items.push(Draw::Line { x1: x2, y1: y2, x2: x2 - 8.0 * ux + 4.0 * uy, y2: y2 - 8.0 * uy - 4.0 * ux });
        items.push(Draw::Line { x1: x2, y1: y2, x2: x2 - 8.0 * ux - 4.0 * uy, y2: y2 - 8.0 * uy + 4.0 * ux });
        if !label.is_empty() {
            let lw = measure(label, 11.0);
            let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
            items.push(Draw::Text { x: mx - lw / 2.0, y: my - 11.0 * 0.75 - 4.0, size: 11.0, text: label.clone() });
        }
    }
    for (i, (_, label)) in nodes.iter().enumerate() {
        let (x, y) = pos[i];
        items.push(Draw::Rect { x, y, w: box_w(label), h: box_h, fill: false });
        items.push(Draw::Text {
            x: x + 12.0,
            y: y + box_h / 2.0 - size * 0.75 + 4.0,
            size,
            text: label.clone(),
        });
    }
    let (w, h) = if lr {
        (main_total, cross_total)
    } else {
        (cross_total, main_total)
    };
    Some((items, w, h + 4.0))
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
                Block::Image { src, .. } => format!("img:{src}"),
                Block::Math(t) => format!("math:{t}"),
                Block::Rule => "---".to_string(),
            })
            .collect()
    }

    #[test]
    fn compaction_uses_tighter_line_height_and_collapsed_margins() {
        let parse = "para\n\n## head\n\n- a\n- b\n";
        let blocks = parse_blocks(parse);
        assert_eq!(COMPACTION_STYLE.line_height, 21);
        assert_eq!(NORMAL_STYLE.line_height, 24);
        let para = blocks.iter().find(|b| matches!(b, Block::Para(..))).unwrap();
        let heading = blocks.iter().find(|b| matches!(b, Block::Heading(..))).unwrap();
        assert_eq!(block_gap(para, heading, NORMAL_STYLE), 10);
        assert_eq!(block_gap(para, heading, COMPACTION_STYLE), 8);
        let items: Vec<&Block> = blocks.iter().filter(|b| matches!(b, Block::Item { .. })).collect();
        assert_eq!(items.len(), 2);
        assert_eq!(block_gap(items[0], items[1], NORMAL_STYLE), 3);
        assert_eq!(block_gap(items[0], items[1], COMPACTION_STYLE), 2);
    }

    #[test]
    fn task_list_items_keep_the_checked_state_for_css_checkboxes() {
        let blocks = parse_blocks("- [x] done\n- [ ] todo\n- plain\n");
        let tasks: Vec<Option<bool>> = blocks.iter().filter_map(|b| match b {
            Block::Item { task, .. } => Some(*task),
            _ => None,
        }).collect();
        assert_eq!(tasks, vec![Some(true), Some(false), None]);
    }

    #[test]
    fn flowchart_edge_labels_and_box_widths_use_measure() {
        let lines: Vec<String> = ["flowchart LR", "A[Start] -->|go| B[结束]"].iter().map(|s| s.to_string()).collect();
        let measure = |t: &str, size: f32| t.chars().count() as f32 * size; // fake: 1em per char
        let (items, w, h) = flowchart_draws(&lines, &measure).expect("flowchart");
        assert!(items.iter().any(|d| matches!(d, Draw::Text { text, .. } if text == "go")), "edge label drawn");
        assert!(items.iter().any(|d| matches!(d, Draw::Text { text, .. } if text == "结束")));
        assert!(w > 0.0 && h > 0.0);
    }

    #[test]
    fn class_diagram_draws_boxes_and_relations() {
        let lines: Vec<String> = [
            "classDiagram", "class Animal {", "+String name", "}", "class Dog", "Animal <|-- Dog", "Dog : bark()",
        ].iter().map(|s| s.to_string()).collect();
        let measure = |t: &str, size: f32| t.chars().count() as f32 * size * 0.6;
        let (items, w, h) = class_diagram_draws(&lines, false, &measure).expect("class");
        assert!(w > 0.0 && h > 0.0);
        let texts: Vec<&str> = items.iter().filter_map(|d| match d {
            Draw::Text { text, .. } => Some(text.as_str()),
            _ => None,
        }).collect();
        assert!(texts.contains(&"Animal"));
        assert!(texts.contains(&"Dog"));
        assert!(texts.contains(&"+String name"));
        assert!(texts.contains(&"bark()"));
        assert!(items.iter().any(|d| matches!(d, Draw::Line { .. })));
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
