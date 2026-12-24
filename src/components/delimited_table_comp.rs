//! Translated from pi-web components/DelimitedTable.tsx and the parts of
//! `lib/delimited-table.ts` it calls (`parseDelimitedTable`, which needs
//! `parseDelimitedRecords` with `lines`/`complete`, `detectCsvDelimiter`,
//! `measureColumnWidths`, `displayColumns`).
//!
//! `src/lib/delimited_table.rs` holds `delimiterForPath`, `visibleRowRange` and
//! a record parser without line numbers or the `complete`/`maxRecords` options;
//! the full functions are translated here because that file belongs to another
//! line. Integration should move them there and keep this file to the view's
//! own constants and layout.
//!
//! TODO(untranslated): the React tree (`useMemo`/`useEffect`, the passive scroll
//! listener, `requestAnimationFrame`, `ResizeObserver`, the `role="table"`
//! elements) — the decisions they make (which rows to render, each cell's
//! width and title) are the functions below. `scrollRef.current.scrollTop`
//! and `clientHeight` are DOM reads.

use crate::lib::delimited_table::{delimiter_for_path, visible_row_range};

pub const MODULE: &str = "components/DelimitedTable.tsx";

pub const ROW_HEIGHT: f64 = 26.0;
pub const GUTTER_WIDTH: f64 = 56.0;
pub const OVERSCAN_ROWS: usize = 20;

// ── lib/delimited-table.ts ──

const CSV_DELIMITER_CANDIDATES: [char; 4] = [',', ';', '\t', '|'];
const DETECT_SAMPLE_CHARS: usize = 64 * 1024;
const DETECT_SAMPLE_RECORDS: usize = 20;
const MEASURE_SAMPLE_ROWS: usize = 500;
const CHAR_WIDTH_PX: f64 = 7.4;
/// 10 px padding each side, the 1 px border, 1 px to spare.
const CELL_PADDING_PX: f64 = 22.0;
pub const MIN_COLUMN_WIDTH: f64 = 64.0;
pub const MAX_COLUMN_WIDTH: f64 = 420.0;

/// `ParsedRecords`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedRecords {
    pub records: Vec<Vec<String>>,
    /// The file line (1-based, counted by LF) each record starts on.
    pub lines: Vec<usize>,
}

/// `parseDelimitedRecords`'s `options`.
#[derive(Clone, Copy, Debug)]
pub struct ParseOptions {
    pub complete: bool,
    pub max_records: Option<usize>,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            complete: true,
            max_records: None,
        }
    }
}

/// `parseDelimitedRecords`: RFC 4180 records, lenient where files are not, and
/// — with `complete: false` — a last record no line break ends (or one that
/// stops inside a quoted field) left out rather than shown cut. Blank lines are
/// skipped.
pub fn parse_delimited_records(
    text: &str,
    delimiter: char,
    options: ParseOptions,
) -> ParsedRecords {
    let complete = options.complete;
    let max_records = options.max_records.unwrap_or(usize::MAX);
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut lines: Vec<usize> = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let length = bytes.len();
    let mut index = if bytes.first() == Some(&'\u{feff}') {
        1
    } else {
        0
    };
    let mut line = 1usize;
    let mut record: Vec<String> = Vec::new();
    let mut record_line = 1usize;
    let mut record_was_quoted = false;

    // A blank line parses as one empty field.
    let end_record = |records: &mut Vec<Vec<String>>,
                      lines: &mut Vec<usize>,
                      record: &mut Vec<String>,
                      record_was_quoted: &mut bool,
                      record_line: usize| {
        if !(record.len() == 1 && record[0].is_empty() && !*record_was_quoted) {
            records.push(std::mem::take(record));
            lines.push(record_line);
        }
        *record = Vec::new();
        *record_was_quoted = false;
    };

    while index < length && records.len() < max_records {
        let mut value = String::new();
        if bytes[index] == '"' {
            record_was_quoted = true;
            index += 1;
            let mut quoted_open = true;
            let mut segment = index;
            while index < length {
                let quote = match bytes[index..].iter().position(|ch| *ch == '"') {
                    Some(offset) => index + offset,
                    None => break,
                };
                if quote + 1 < length && bytes[quote + 1] == '"' {
                    value.extend(&bytes[segment..=quote]);
                    index = quote + 2;
                    segment = index;
                    continue;
                }
                value.extend(&bytes[segment..quote]);
                index = quote + 1;
                quoted_open = false;
                break;
            }
            if quoted_open {
                value.extend(&bytes[segment..]);
                index = length;
            }
            line += count_line_feeds(&value);
        }
        // The unquoted field, or whatever follows a closing quote, runs to the
        // next delimiter or line break.
        let mut end = index;
        while end < length {
            let ch = bytes[end];
            if ch == delimiter || ch == '\n' {
                break;
            }
            end += 1;
        }
        let stop = if end < length { Some(bytes[end]) } else { None };
        // CRLF ends a record like LF; so does a CR left at the very end of a file.
        let field_end = if stop != Some(delimiter) && end > index && bytes[end - 1] == '\r' {
            end - 1
        } else {
            end
        };
        value.extend(&bytes[index..field_end]);
        record.push(value);
        index = end;

        if stop == Some(delimiter) {
            index += 1;
            // "a,b," at the very end: the trailing delimiter opens an empty field.
            if index == length {
                record.push(String::new());
                if complete {
                    end_record(
                        &mut records,
                        &mut lines,
                        &mut record,
                        &mut record_was_quoted,
                        record_line,
                    );
                }
            }
        } else if stop == Some('\n') {
            index += 1;
            line += 1;
            end_record(
                &mut records,
                &mut lines,
                &mut record,
                &mut record_was_quoted,
                record_line,
            );
            record_line = line;
        } else if complete {
            // The end of the whole file ends the last record, even one inside an
            // unterminated quote: what it holds is shown rather than lost.
            end_record(
                &mut records,
                &mut lines,
                &mut record,
                &mut record_was_quoted,
                record_line,
            );
        }
    }

    ParsedRecords { records, lines }
}

fn count_line_feeds(value: &str) -> usize {
    value.chars().filter(|ch| *ch == '\n').count()
}

/// `detectCsvDelimiter`: the candidate whose first records split into the same
/// number (> 1) of fields most often wins; ties go to the earlier one, so an
/// ambiguous file stays comma-separated.
pub fn detect_csv_delimiter(text: &str) -> char {
    let sample: String = text.chars().take(DETECT_SAMPLE_CHARS).collect();
    let sample_complete = sample.chars().count() == text.chars().count();
    let mut best = ',';
    let mut best_score = 0usize;
    for candidate in CSV_DELIMITER_CANDIDATES {
        let parsed = parse_delimited_records(
            &sample,
            candidate,
            ParseOptions {
                complete: sample_complete,
                max_records: Some(DETECT_SAMPLE_RECORDS),
            },
        );
        let width = parsed
            .records
            .first()
            .map(|record| record.len())
            .unwrap_or(0);
        if width < 2 {
            continue;
        }
        let consistent = parsed
            .records
            .iter()
            .filter(|record| record.len() == width)
            .count();
        // Consistency first, then more columns.
        let score = consistent * 1000 + width.min(999);
        if score > best_score {
            best = candidate;
            best_score = score;
        }
    }
    best
}

/// `DelimitedTableData`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DelimitedTableData {
    /// The first record's fields, padded with "" up to the widest record.
    pub columns: Vec<String>,
    /// The line the header record starts on; 0 when there is no record at all.
    pub header_line: usize,
    pub rows: Vec<Vec<String>>,
    pub row_lines: Vec<usize>,
}

/// `parseDelimitedTable`: the table of a delimited file, the first record as
/// the header row.
pub fn parse_delimited_table(text: &str, file_path: &str, complete: bool) -> DelimitedTableData {
    let fixed = delimiter_for_path(file_path).unwrap_or(',');
    let delimiter = if fixed == ',' {
        detect_csv_delimiter(text)
    } else {
        fixed
    };
    let ParsedRecords { records, lines } = parse_delimited_records(
        text,
        delimiter,
        ParseOptions {
            complete,
            max_records: None,
        },
    );
    if records.is_empty() {
        return DelimitedTableData::default();
    }
    let width = records.iter().map(|record| record.len()).max().unwrap_or(0);
    let mut header = records[0].clone();
    if header.len() != width {
        header.extend(std::iter::repeat_n(String::new(), width - header.len()));
    }
    DelimitedTableData {
        columns: header,
        header_line: lines[0],
        rows: records[1..].to_vec(),
        row_lines: lines[1..].to_vec(),
    }
}

/// `displayColumns`: monospace columns a value's first line takes; wide (CJK)
/// characters take two.
fn display_columns(value: &str) -> usize {
    let first_line = value.split('\n').next().unwrap_or("");
    let mut columns = 0;
    for ch in first_line.chars() {
        // Low surrogates belong to the character before them; Rust's `char` has
        // none, so only the width rule remains.
        columns += if (ch as u32) >= 0x2e80 { 2 } else { 1 };
    }
    columns
}

/// `measureColumnWidths`: each column as wide as its widest sampled value,
/// clamped between the minimum and the maximum.
pub fn measure_column_widths(columns: &[String], rows: &[Vec<String>]) -> Vec<f64> {
    let step = std::cmp::max(1, rows.len().div_ceil(MEASURE_SAMPLE_ROWS));
    columns
        .iter()
        .enumerate()
        .map(|(column_index, column)| {
            let mut widest = display_columns(column);
            let mut row_index = 0;
            while row_index < rows.len() {
                if let Some(value) = rows[row_index].get(column_index) {
                    if !value.is_empty() {
                        let used = display_columns(value);
                        if used > widest {
                            widest = used;
                        }
                    }
                }
                row_index += step;
            }
            let width = (widest as f64 * CHAR_WIDTH_PX + CELL_PADDING_PX).ceil();
            width.clamp(MIN_COLUMN_WIDTH, MAX_COLUMN_WIDTH)
        })
        .collect()
}

// ── DelimitedTable.tsx ──

/// The table's own text: 12px, monospace, in `var(--text-muted)` on
/// `var(--bg)`.
pub const TABLE_FONT_SIZE: f32 = 12.0;
pub const TABLE_FONT_FAMILY: &str = "var(--font-mono)";
pub const TABLE_FONT_WEIGHT: &str = "var(--font-mono-weight)";
pub const TABLE_COLOR: &str = "var(--text-muted)";
pub const TABLE_BACKGROUND: &str = "var(--bg)";
/// The header row: `var(--bg-panel)` and 600.
pub const HEADER_BACKGROUND: &str = "var(--bg-panel)";
pub const HEADER_COLOR: &str = "var(--text)";
pub const HEADER_FONT_WEIGHT: u32 = 600;
pub const HEADER_Z_INDEX: i32 = 2;
/// A body row's `zIndex` and the gutter's, which keeps the numbers above the
/// scrolling cells.
pub const GUTTER_Z_INDEX: i32 = 1;
pub const ROW_BORDER_BOTTOM: &str = "1px solid var(--border)";
pub const GUTTER_PADDING: (f32, f32) = (0.0, 10.0);
pub const GUTTER_COLOR: &str = "var(--text-dim)";
pub const GUTTER_BACKGROUND: &str = "var(--bg-panel)";
pub const GUTTER_BORDER_RIGHT: &str = "1px solid var(--border)";
pub const GUTTER_FONT_SIZE: f32 = 11.0;
pub const CELL_PADDING: (f32, f32) = (0.0, 10.0);
pub const CELL_BORDER_RIGHT: &str = "1px solid var(--border)";
/// `lineHeight: ROW_HEIGHT - 1`.
pub const CELL_LINE_HEIGHT: f32 = 25.0;

/// The gutter's text: the line each record starts on.
pub fn gutter_text(line: usize) -> String {
    line.to_string()
}

/// The gutter's `title`: none, as the source draws no tooltip on it.
pub fn gutter_title() -> Option<String> {
    None
}

/// A cell's `title`: the value, or none when it is empty.
pub fn cell_title(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

/// A body row's `aria-rowindex`: the header is row 1, so the first body row is
/// row 2.
pub fn row_aria_index(index: usize) -> usize {
    index + 2
}

/// The table's `aria-rowcount`: every row plus the header.
pub fn table_aria_row_count(row_count: usize) -> usize {
    row_count + 1
}

/// The table's `aria-colcount`.
pub fn table_aria_col_count(column_count: usize) -> usize {
    column_count
}

/// The body's height: one row height per record.
pub fn body_height(row_count: usize) -> f64 {
    row_count as f64 * ROW_HEIGHT
}

/// The scroller's height and width: the table's width is `minWidth: 100%`, so
/// it never shrinks below its container.
pub fn table_width(total_width: f64) -> f64 {
    total_width
}

/// The rows to render, given the scroller's `scrollTop` and `clientHeight`.
/// The header row sits above the first body row, hence `scrollTop - ROW_HEIGHT`.
pub fn render_range(row_count: usize, scroll_top: f64, viewport_height: f64) -> (usize, usize) {
    let range = visible_row_range(
        row_count,
        ROW_HEIGHT,
        scroll_top - ROW_HEIGHT,
        viewport_height,
        OVERSCAN_ROWS,
    );
    (range.start, range.end)
}

/// The total width: every column plus the gutter.
pub fn total_width(column_widths: &[f64]) -> f64 {
    column_widths.iter().sum::<f64>() + GUTTER_WIDTH
}

/// One body row as the view draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct TableRow {
    pub index: usize,
    pub top: f64,
    pub aria_rowindex: usize,
    pub line: usize,
    pub cells: Vec<String>,
}

/// The body rows for `render_range`, each with its own `top` and its cells
/// padded to the column count (the source reads `row[cellIndex] ?? ""`).
pub fn table_rows(
    table: &DelimitedTableData,
    widths: &[f64],
    scroll_top: f64,
    viewport_height: f64,
) -> Vec<TableRow> {
    let (start, end) = render_range(table.rows.len(), scroll_top, viewport_height);
    (start..end)
        .map(|index| {
            let row = table.rows.get(index).cloned().unwrap_or_default();
            let cells = widths
                .iter()
                .enumerate()
                .map(|(cell_index, _)| row.get(cell_index).cloned().unwrap_or_default())
                .collect();
            TableRow {
                index,
                top: index as f64 * ROW_HEIGHT,
                aria_rowindex: row_aria_index(index),
                line: table.row_lines.get(index).copied().unwrap_or(0),
                cells,
            }
        })
        .collect()
}

/// The header's cells: each column with its width, and a title only when the
/// column has text.
pub fn header_cells(table: &DelimitedTableData, widths: &[f64]) -> Vec<(String, f64)> {
    table
        .columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            (
                column.clone(),
                widths.get(index).copied().unwrap_or(MIN_COLUMN_WIDTH),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_and_geometry_match_source() {
        assert_eq!(ROW_HEIGHT, 26.0);
        assert_eq!(GUTTER_WIDTH, 56.0);
        assert_eq!(OVERSCAN_ROWS, 20);
        assert_eq!(MIN_COLUMN_WIDTH, 64.0);
        assert_eq!(MAX_COLUMN_WIDTH, 420.0);
        assert_eq!(TABLE_FONT_SIZE, 12.0);
        assert_eq!(GUTTER_FONT_SIZE, 11.0);
        assert_eq!(CELL_LINE_HEIGHT, 25.0);
        assert_eq!(GUTTER_PADDING, (0.0, 10.0));
        assert_eq!(HEADER_FONT_WEIGHT, 600);
        assert_eq!(HEADER_Z_INDEX, 2);
        assert_eq!(GUTTER_Z_INDEX, 1);
        assert_eq!(MEASURE_SAMPLE_ROWS, 500);
        assert_eq!(DETECT_SAMPLE_RECORDS, 20);
        assert_eq!(DETECT_SAMPLE_CHARS, 64 * 1024);
    }

    #[test]
    fn records_follow_rfc_4180_leniently() {
        let parsed =
            parse_delimited_records("a,b\n\"x,y\",\"q\"\"z\"\n", ',', ParseOptions::default());
        assert_eq!(
            parsed.records,
            vec![
                vec!["a".to_string(), "b".to_string()],
                vec!["x,y".to_string(), "q\"z".to_string()],
            ]
        );
        assert_eq!(parsed.lines, vec![1, 2]);
        // Blank lines are skipped; a quote inside an unquoted field is literal.
        let parsed = parse_delimited_records("a\n\nb\"c\n", ',', ParseOptions::default());
        assert_eq!(
            parsed.records,
            vec![vec!["a".to_string()], vec!["b\"c".to_string()]]
        );
        assert_eq!(parsed.lines, vec![1, 3]);
        // CRLF ends a record like LF.
        let parsed = parse_delimited_records("a,b\r\nc,d\r\n", ',', ParseOptions::default());
        assert_eq!(
            parsed.records,
            vec![
                vec!["a".to_string(), "b".to_string()],
                vec!["c".to_string(), "d".to_string()],
            ]
        );
        // A BOM is not part of the first field.
        let parsed = parse_delimited_records("\u{feff}a,b\n", ',', ParseOptions::default());
        assert_eq!(parsed.records, vec![vec!["a".to_string(), "b".to_string()]]);
    }

    #[test]
    fn an_incomplete_read_drops_the_cut_record() {
        let options = ParseOptions {
            complete: false,
            max_records: None,
        };
        // A last record with no line break is left out.
        let parsed = parse_delimited_records("a,b\nc,d", ',', options);
        assert_eq!(parsed.records, vec![vec!["a".to_string(), "b".to_string()]]);
        // So is one that stops inside a quoted field.
        let parsed = parse_delimited_records("a,b\n\"c,d", ',', options);
        assert_eq!(parsed.records, vec![vec!["a".to_string(), "b".to_string()]]);
        // Complete, the end of the text ends the record.
        let parsed = parse_delimited_records("a,b\nc,d", ',', ParseOptions::default());
        assert_eq!(parsed.records.len(), 2);
        // A trailing delimiter opens an empty field, only when complete.
        let parsed = parse_delimited_records("a,b,\n", ',', ParseOptions::default());
        assert_eq!(
            parsed.records,
            vec![vec!["a".to_string(), "b".to_string(), String::new()]]
        );
    }

    #[test]
    fn max_records_stops_the_read() {
        let parsed = parse_delimited_records(
            "a\nb\nc\n",
            ',',
            ParseOptions {
                complete: true,
                max_records: Some(2),
            },
        );
        assert_eq!(parsed.records.len(), 2);
    }

    #[test]
    fn the_delimiter_is_detected_from_the_first_records() {
        // Excel in many locales writes `;`.
        assert_eq!(detect_csv_delimiter("a;b;c\n1;2;3\n"), ';');
        assert_eq!(detect_csv_delimiter("a\tb\n1\t2\n"), '\t');
        assert_eq!(detect_csv_delimiter("a,b\n1,2\n"), ',');
        // No candidate splits: comma.
        assert_eq!(detect_csv_delimiter("single\n"), ',');
        // Consistency beats more columns: every row of the first splits into 3.
        assert_eq!(detect_csv_delimiter("a;b;c\n1;2;3\n4;5;6\n"), ';');
        // A one-row file whose comma split is wider wins on width.
        assert_eq!(detect_csv_delimiter("a;b,c\n"), ',');
    }

    #[test]
    fn the_table_reads_the_header_and_pads_it() {
        let table = parse_delimited_table("a,b\n1,2,3\n", "x.csv", true);
        // The widest record is three fields, so the header is padded.
        assert_eq!(
            table.columns,
            vec!["a".to_string(), "b".to_string(), String::new()]
        );
        assert_eq!(table.header_line, 1);
        assert_eq!(
            table.rows,
            vec![vec!["1".to_string(), "2".to_string(), "3".to_string()]]
        );
        assert_eq!(table.row_lines, vec![2]);
        // An empty file has no table at all.
        assert_eq!(
            parse_delimited_table("", "x.csv", true),
            DelimitedTableData::default()
        );
        // A .tsv keeps its tab, whatever commas it holds.
        let table = parse_delimited_table("a\tb\n1,2\t3\n", "x.tsv", true);
        assert_eq!(table.columns, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(table.rows, vec![vec!["1,2".to_string(), "3".to_string()]]);
    }

    #[test]
    fn column_widths_are_clamped() {
        // An empty header is 1 column: 1 * 7.4 + 22 = 29.4, raised to the minimum.
        assert_eq!(measure_column_widths(&["".to_string()], &[]), vec![64.0]);
        // "abcde" is 5 columns: 5 * 7.4 + 22 = 59, still the minimum.
        assert_eq!(
            measure_column_widths(&["abcde".to_string()], &[]),
            vec![64.0]
        );
        // Ten characters: 10 * 7.4 + 22 = 96.
        assert_eq!(
            measure_column_widths(&["0123456789".to_string()], &[]),
            vec![96.0]
        );
        // Wide characters count two.
        assert_eq!(
            measure_column_widths(&["中文中文中".to_string()], &[]),
            vec![96.0]
        );
        // Only the first line of a value counts.
        assert_eq!(
            measure_column_widths(&["0123456789\nmore text".to_string()], &[]),
            vec![96.0]
        );
        // A long value stops at the maximum.
        let long = "x".repeat(200);
        assert_eq!(measure_column_widths(&[long], &[]), vec![420.0]);
        // A row's value widens its column.
        let rows = vec![vec!["0123456789".to_string()]];
        assert_eq!(measure_column_widths(&["a".to_string()], &rows), vec![96.0]);
        // Sampling takes every step-th row, the first one included.
        let rows: Vec<Vec<String>> = (0..600)
            .map(|index| {
                vec![if index == 1 {
                    "0123456789".to_string()
                } else {
                    "a".to_string()
                }]
            })
            .collect();
        // step = ceil(600 / 500) = 2, so row 1 is skipped and the column stays narrow.
        assert_eq!(measure_column_widths(&["a".to_string()], &rows), vec![64.0]);
    }

    #[test]
    fn rows_are_rendered_around_the_viewport() {
        // The header sits above the first body row: scrollTop 26 puts row 0 at the top.
        assert_eq!(render_range(1000, 26.0, 260.0), (0, 30));
        // Overscan of 20 each way: `ceil((234 + 260) / 26) + 20`.
        assert_eq!(render_range(1000, 260.0, 260.0), (0, 39));
        // The end stops at the row count.
        assert_eq!(render_range(5, 0.0, 100.0), (0, 5));
        // No rows at all.
        assert_eq!(render_range(0, 0.0, 100.0), (0, 0));
        // A row's top is its index times the height.
        let table = parse_delimited_table("a\n1\n2\n", "x.csv", true);
        let widths = measure_column_widths(&table.columns, &table.rows);
        let rows = table_rows(&table, &widths, 0.0, 100.0);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].top, 0.0);
        assert_eq!(rows[1].top, 26.0);
        assert_eq!(rows[0].aria_rowindex, 2);
        assert_eq!(rows[0].line, 2);
        assert_eq!(rows[0].cells, vec!["1".to_string()]);
    }

    #[test]
    fn counts_titles_and_widths_match_source() {
        assert_eq!(row_aria_index(0), 2);
        assert_eq!(table_aria_row_count(3), 4);
        assert_eq!(table_aria_col_count(2), 2);
        assert_eq!(body_height(3), 78.0);
        assert_eq!(total_width(&[100.0, 120.0]), 276.0);
        assert_eq!(cell_title(""), None);
        assert_eq!(cell_title("x"), Some("x".to_string()));
        assert_eq!(gutter_title(), None);
        assert_eq!(gutter_text(7), "7");
    }
}
