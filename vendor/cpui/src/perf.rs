//! Cache hit counters for the frame pipeline, read by the app's frame_log.
use std::cell::Cell;

thread_local! {
    static MEASURE: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static LAYOUT: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static MEASURE_PARA: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
}

/// Hits and misses of the caches, on the current thread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheStats {
    pub measure_hits: u64,
    pub measure_misses: u64,
    pub paragraph_hits: u64,
    pub paragraph_misses: u64,
    pub layout_hits: u64,
    pub layout_misses: u64,
}

pub fn cache_stats() -> CacheStats {
    let (mh, mm) = MEASURE.with(Cell::get);
    let (ph, pm) = MEASURE_PARA.with(Cell::get);
    let (lh, lm) = LAYOUT.with(Cell::get);
    CacheStats {
        measure_hits: mh,
        measure_misses: mm,
        paragraph_hits: ph,
        paragraph_misses: pm,
        layout_hits: lh,
        layout_misses: lm,
    }
}

pub fn reset_cache_stats() {
    MEASURE.with(|c| c.set((0, 0)));
    MEASURE_PARA.with(|c| c.set((0, 0)));
    LAYOUT.with(|c| c.set((0, 0)));
}

pub(crate) fn measure_result(hit: bool) {
    MEASURE.with(|c| {
        let (h, m) = c.get();
        c.set(if hit { (h + 1, m) } else { (h, m + 1) });
    });
}

pub(crate) fn paragraph_result(hit: bool) {
    MEASURE_PARA.with(|c| {
        let (h, m) = c.get();
        c.set(if hit { (h + 1, m) } else { (h, m + 1) });
    });
}

pub(crate) fn layout_result(hit: bool) {
    LAYOUT.with(|c| {
        let (h, m) = c.get();
        c.set(if hit { (h + 1, m) } else { (h, m + 1) });
    });
}
