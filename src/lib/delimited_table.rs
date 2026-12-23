//! Translated from pi-web lib/delimited-table.ts (layout core).

pub const MIN_COLUMN_WIDTH: f64 = 64.0;
pub const MAX_COLUMN_WIDTH: f64 = 420.0;

pub fn delimiter_for_path(file_path: &str) -> Option<char> {
    let lower = file_path.to_lowercase();
    if lower.ends_with(".tsv") {
        Some('\t')
    } else if lower.ends_with(".csv") {
        Some(',')
    } else {
        None
    }
}

pub fn visible_row_range(row_count: usize, row_height: f64, scroll_top: f64, viewport_height: f64, overscan: usize) -> (usize, usize) {
    if row_count == 0 {
        return (0, 0);
    }
    let top = if scroll_top.is_finite() { scroll_top.max(0.0) } else { 0.0 };
    let height = if viewport_height.is_finite() && viewport_height > 0.0 { viewport_height } else { 800.0 };
    let start = ((top / row_height).floor() as i64 - overscan as i64).max(0) as usize;
    let end = (((top + height) / row_height).ceil() as usize + overscan).min(row_count);
    (start.min(end), end)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delimited_matches_source() {
        assert_eq!(delimiter_for_path("a.tsv"), Some('\t'));
        assert_eq!(visible_row_range(100, 20.0, 0.0, 200.0, 2), (0, 12));
    }
}
