//! Laid-out rich paragraphs kept from the last pass: breaking a paragraph into lines and
//! placing its pieces costs more than the rest of layout, and scrolling redraws the same
//! paragraphs at the same width every frame.
//!
//! The cache is keyed by the paragraph's text, its runs' layout-relevant fields and its
//! paragraph font; each entry keeps the widths and the line/piece layouts at each width,
//! wrap, clamp and alignment it was laid out at. Entries not seen in the last pass are
//! dropped, so scrolling releases paragraphs that left the viewport.

use std::hash::{Hash, Hasher};

use cpui_render::Font;

use crate::rich::{Piece, Run, RunKind};
use crate::style::Align;

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct RunSig {
    pub(crate) text: (u32, u32),
    pub(crate) kind: u8,
    pub(crate) font: u64,
    pub(crate) pad: u32,
}

fn kind_id(kind: RunKind) -> u8 {
    match kind {
        RunKind::Text => 0,
        RunKind::Code => 1,
        RunKind::Link => 2,
        RunKind::Tag => 3,
    }
}

fn run_sig(run: &Run, base: u32) -> RunSig {
    RunSig {
        text: (run.text.0 - base, run.text.1 - base),
        kind: kind_id(run.kind),
        font: crate::wrap::font_key(run.look.font),
        pad: run.look.pad.to_bits(),
    }
}

/// Hash of a paragraph's signature: paragraph font, text and runs' layout fields.
pub(crate) fn signature_hash(font: Font, text: &str, base: u32, runs: &[Run]) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    crate::wrap::font_key(font).hash(&mut h);
    text.hash(&mut h);
    runs.len().hash(&mut h);
    for run in runs {
        let sig = run_sig(run, base);
        sig.text.hash(&mut h);
        sig.kind.hash(&mut h);
        sig.font.hash(&mut h);
        sig.pad.hash(&mut h);
    }
    h.finish()
}

#[derive(Clone, Copy)]
pub(crate) struct CachedPiece {
    pub(crate) text: (u32, u32),
    pub(crate) run: u32,
    pub(crate) row: u32,
    pub(crate) x: f32,
    pub(crate) w: f32,
    pub(crate) rtl: bool,
    pub(crate) pads: (f32, f32),
    pub(crate) grouped: bool,
}

pub(crate) struct LayoutAt {
    width: u32,
    wrap: bool,
    clamp: Option<u32>,
    align: Align,
    pub(crate) lines: Vec<(u32, u32)>,
    pub(crate) pieces: Vec<CachedPiece>,
    pub(crate) ellipsis: Option<f32>,
    seen: u64,
}

struct Entry {
    paragraph_font: u64,
    text: String,
    runs: Vec<RunSig>,
    widths: Option<(f32, f32)>,
    layouts: Vec<LayoutAt>,
    seen: u64,
}

#[derive(Default)]
pub(crate) struct RichCache {
    revision: u64,
    pass: u64,
    buckets: std::collections::HashMap<u64, Vec<Entry>>,
}

impl RichCache {
    /// Starts pass `pass` with the fonts at `revision`: entries and layouts the last pass did
    /// not use are dropped, and all of them once the fonts change.
    pub(crate) fn begin(&mut self, revision: u64, pass: u64) {
        if revision != self.revision {
            (self.revision, self.buckets) = (revision, Default::default());
        }
        let last = self.pass;
        self.buckets.retain(|_, entries| {
            entries.retain_mut(|entry| {
                entry.layouts.retain(|layout| layout.seen == last);
                entry.seen == last
            });
            !entries.is_empty()
        });
        self.pass = pass;
    }

    fn matches(entry: &Entry, font: Font, text: &str, base: u32, runs: &[Run]) -> bool {
        entry.paragraph_font == crate::wrap::font_key(font)
            && entry.text == text
            && entry.runs.len() == runs.len()
            && entry
                .runs
                .iter()
                .zip(runs)
                .all(|(sig, run)| {
                    *sig == RunSig {
                        text: (run.text.0 - base, run.text.1 - base),
                        kind: kind_id(run.kind),
                        font: crate::wrap::font_key(run.look.font),
                        pad: run.look.pad.to_bits(),
                    }
                })
    }

    fn new_entry(font: Font, text: &str, base: u32, runs: &[Run]) -> Entry {
        Entry {
            paragraph_font: crate::wrap::font_key(font),
            text: text.to_string(),
            runs: runs.iter().map(|run| run_sig(run, base)).collect(),
            widths: None,
            layouts: Vec::new(),
            seen: 0,
        }
    }

    /// The measured widths `(content, min)` of a paragraph, or `None` when not kept.
    pub(crate) fn widths(
        &mut self,
        key: u64,
        font: Font,
        text: &str,
        base: u32,
        runs: &[Run],
    ) -> Option<(f32, f32)> {
        let pass = self.pass;
        let entries = self.buckets.get_mut(&key)?;
        let entry = entries
            .iter_mut()
            .find(|entry| Self::matches(entry, font, text, base, runs))?;
        entry.seen = pass;
        let widths = entry.widths?;
        crate::perf::paragraph_result(true);
        Some(widths)
    }

    pub(crate) fn widths_miss(
        &mut self,
        key: u64,
        font: Font,
        text: &str,
        base: u32,
        runs: &[Run],
        widths: (f32, f32),
    ) {
        let pass = self.pass;
        let entries = self.buckets.entry(key).or_default();
        let entry = match entries
            .iter_mut()
            .position(|entry| Self::matches(entry, font, text, base, runs))
        {
            Some(index) => &mut entries[index],
            None => {
                entries.push(Self::new_entry(font, text, base, runs));
                entries.last_mut().unwrap()
            }
        };
        entry.seen = pass;
        entry.widths = Some(widths);
        crate::perf::paragraph_result(false);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn layout(
        &mut self,
        key: u64,
        font: Font,
        text: &str,
        base: u32,
        runs: &[Run],
        width: u32,
        wrap: bool,
        clamp: Option<u32>,
        align: Align,
    ) -> Option<&LayoutAt> {
        let pass = self.pass;
        let entries = self.buckets.get_mut(&key)?;
        let entry = entries
            .iter_mut()
            .find(|entry| Self::matches(entry, font, text, base, runs))?;
        entry.seen = pass;
        let layout = entry.layouts.iter_mut().find(|layout| {
            layout.width == width
                && layout.wrap == wrap
                && layout.clamp == clamp
                && layout.align == align
        })?;
        layout.seen = pass;
        crate::perf::layout_result(true);
        Some(layout)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn put_layout(
        &mut self,
        key: u64,
        font: Font,
        text: &str,
        base: u32,
        runs: &[Run],
        width: u32,
        wrap: bool,
        clamp: Option<u32>,
        align: Align,
        lines: Vec<(u32, u32)>,
        pieces: Vec<CachedPiece>,
        ellipsis: Option<f32>,
    ) {
        let pass = self.pass;
        let entries = self.buckets.entry(key).or_default();
        let entry = match entries
            .iter_mut()
            .position(|entry| Self::matches(entry, font, text, base, runs))
        {
            Some(index) => &mut entries[index],
            None => {
                entries.push(Self::new_entry(font, text, base, runs));
                entries.last_mut().unwrap()
            }
        };
        entry.seen = pass;
        if let Some(layout) = entry.layouts.iter_mut().find(|layout| {
            layout.width == width
                && layout.wrap == wrap
                && layout.clamp == clamp
                && layout.align == align
        }) {
            layout.seen = pass;
            layout.lines = lines;
            layout.pieces = pieces;
            layout.ellipsis = ellipsis;
        } else {
            entry.layouts.push(LayoutAt {
                width,
                wrap,
                clamp,
                align,
                lines,
                pieces,
                ellipsis,
                seen: pass,
            });
        }
        crate::perf::layout_result(false);
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.buckets.values().map(Vec::len).sum()
    }
}

/// Converts a laid-out piece into its paragraph-relative cache form.
pub(crate) fn relative_piece(piece: &Piece, base: u32, first_run: u32) -> CachedPiece {
    CachedPiece {
        text: (piece.text.0 - base, piece.text.1 - base),
        run: piece.run - first_run,
        row: piece.row,
        x: piece.x,
        w: piece.w,
        rtl: piece.rtl,
        pads: piece.pads,
        grouped: piece.grouped,
    }
}
