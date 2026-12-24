//! Translated from pi-web lib/delimited-table.ts.
//!
//! Client-safe parsing and layout for the file viewer's table of a `.csv` /
//! `.tsv` file. RFC 4180 records: quoted fields may hold the delimiter, `""`
//! and line breaks; records end at LF or CRLF. Lenient where files are not:
//! a quote inside an unquoted field is literal, text after a closing quote is
//! kept, and ragged rows are allowed.

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ParsedRecords {
    pub records: Vec<Vec<String>>,
    /// The file line (1-based, counted by LF) each record starts on.
    pub lines: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DelimitedTableData {
    /// The first record's fields, padded with "" up to the widest record.
    pub columns: Vec<String>,
    /// The line the header record starts on; 0 when there is no record at all.
    pub header_line: usize,
    pub rows: Vec<Vec<String>>,
    pub row_lines: Vec<usize>,
}

pub const CSV_DELIMITER_CANDIDATES: [char; 4] = [',', ';', '\t', '|'];
pub const DETECT_SAMPLE_CHARS: usize = 64 * 1024;
pub const DETECT_SAMPLE_RECORDS: usize = 20;

/// `delimiterForPath`: "," for .csv, "\t" for .tsv, None otherwise.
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

pub fn is_delimited_table_path(file_path: &str) -> bool {
    delimiter_for_path(file_path).is_some()
}

fn count_line_feeds(value: &str) -> usize {
    value.bytes().filter(|byte| *byte == b'\n').count()
}

fn end_record(
    records: &mut Vec<Vec<String>>,
    lines: &mut Vec<usize>,
    record: &mut Vec<String>,
    record_line: usize,
    record_was_quoted: bool,
) {
    // A blank line parses as one empty field and is skipped.
    if !(record.len() == 1 && record[0].is_empty() && !record_was_quoted) {
        records.push(std::mem::take(record));
        lines.push(record_line);
    } else {
        record.clear();
    }
}

/// `parseDelimitedRecords`. `complete == false` means `text` is a prefix of the
/// file; a last record without a line break (or ending inside a quote) drops.
pub fn parse_delimited_records(
    text: &str,
    delimiter: char,
    complete: bool,
    max_records: Option<usize>,
) -> ParsedRecords {
    let chars: Vec<char> = text.chars().collect();
    let length = chars.len();
    let max_records = max_records.unwrap_or(usize::MAX);
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut lines: Vec<usize> = Vec::new();
    let mut index = if chars.first() == Some(&'\u{feff}') { 1 } else { 0 };
    let mut line = 1usize;
    let mut record: Vec<String> = Vec::new();
    let mut record_line = 1usize;
    let mut record_was_quoted = false;

    while index < length && records.len() < max_records {
        let mut value = String::new();
        let mut quoted_open = false;
        if chars[index] == '"' {
            record_was_quoted = true;
            index += 1;
            quoted_open = true;
            let mut segment = index;
            while index < length {
                let quote = match chars[index..].iter().position(|character| *character == '"') {
                    Some(offset) => index + offset,
                    None => break,
                };
                if chars.get(quote + 1) == Some(&'"') {
                    value.extend(chars[segment..=quote].iter());
                    index = quote + 2;
                    segment = index;
                    continue;
                }
                value.extend(chars[segment..quote].iter());
                index = quote + 1;
                quoted_open = false;
                break;
            }
            if quoted_open {
                value.extend(chars[segment..].iter());
                index = length;
            }
            line += count_line_feeds(&value);
        }

        // The unquoted field, or whatever follows a closing quote, runs to the
        // next delimiter or line break.
        let mut end = index;
        while end < length {
            let character = chars[end];
            if character == delimiter || character == '\n' {
                break;
            }
            end += 1;
        }
        let stop = if end < length { Some(chars[end]) } else { None };
        let field_end = if stop != Some(delimiter) && end > index && chars[end - 1] == '\r' {
            end - 1
        } else {
            end
        };
        value.extend(chars[index..field_end].iter());
        record.push(value);
        index = end;

        if stop == Some(delimiter) {
            index += 1;
            // "a,b," at the very end: the trailing delimiter opens an empty field.
            if index == length {
                record.push(String::new());
                if complete {
                    end_record(&mut records, &mut lines, &mut record, record_line, record_was_quoted);
                    record_was_quoted = false;
                }
            }
        } else if stop == Some('\n') {
            index += 1;
            line += 1;
            end_record(&mut records, &mut lines, &mut record, record_line, record_was_quoted);
            record_was_quoted = false;
            record_line = line;
        } else if complete {
            // The end of the whole file ends the last record, even one inside an
            // unterminated quote: what it holds is shown rather than lost.
            end_record(&mut records, &mut lines, &mut record, record_line, record_was_quoted);
            record_was_quoted = false;
        }
    }

    ParsedRecords { records, lines }
}

/// `detectCsvDelimiter`: consistency first, then more columns; ties keep the
/// earlier candidate (comma wins an ambiguous file).
pub fn detect_csv_delimiter(text: &str) -> char {
    let chars: Vec<char> = text.chars().collect();
    let sample: String = chars.iter().take(DETECT_SAMPLE_CHARS).collect();
    let sample_complete = chars.len() <= DETECT_SAMPLE_CHARS;
    let mut best = ',';
    let mut best_score = 0usize;
    for candidate in CSV_DELIMITER_CANDIDATES {
        let ParsedRecords { records, .. } =
            parse_delimited_records(&sample, candidate, sample_complete, Some(DETECT_SAMPLE_RECORDS));
        let width = records.first().map(Vec::len).unwrap_or(0);
        if width < 2 {
            continue;
        }
        let consistent = records.iter().filter(|record| record.len() == width).count();
        let score = consistent * 1000 + width.min(999);
        if score > best_score {
            best = candidate;
            best_score = score;
        }
    }
    best
}

/// `parseDelimitedTable`: the first record is the header row.
pub fn parse_delimited_table(text: &str, file_path: &str, complete: bool) -> DelimitedTableData {
    let fixed = delimiter_for_path(file_path).unwrap_or(',');
    let delimiter = if fixed == ',' { detect_csv_delimiter(text) } else { fixed };
    let ParsedRecords { records, lines } = parse_delimited_records(text, delimiter, complete, None);
    if records.is_empty() {
        return DelimitedTableData::default();
    }
    let width = records.iter().map(Vec::len).max().unwrap_or(0);
    let header = records[0].clone();
    let mut columns = header;
    columns.resize(width, String::new());
    DelimitedTableData {
        columns,
        header_line: lines[0],
        rows: records[1..].to_vec(),
        row_lines: lines[1..].to_vec(),
    }
}

pub const MEASURE_SAMPLE_ROWS: usize = 500;
pub const CHAR_WIDTH_PX: f64 = 7.4;
pub const CELL_PADDING_PX: f64 = 22.0;
pub const MIN_COLUMN_WIDTH: f64 = 64.0;
pub const MAX_COLUMN_WIDTH: f64 = 420.0;

/// `displayColumns`: monospace columns of a value's first line; wide (CJK)
/// characters take two columns.
pub fn display_columns(value: &str) -> usize {
    let first_line = value.split('\n').next().unwrap_or("");
    first_line
        .chars()
        .map(|character| if character as u32 >= 0x2e80 { 2 } else { 1 })
        .sum()
}

/// `measureColumnWidths`: each column as wide as its widest sampled value,
/// sampled every `rows/500` rows and clamped to [64, 420].
pub fn measure_column_widths(columns: &[String], rows: &[Vec<String>]) -> Vec<f64> {
    let step = (rows.len().div_ceil(MEASURE_SAMPLE_ROWS)).max(1);
    columns
        .iter()
        .enumerate()
        .map(|(column_index, column)| {
            let mut widest = display_columns(column);
            let mut row_index = 0;
            while row_index < rows.len() {
                if let Some(value) = rows[row_index].get(column_index) {
                    if !value.is_empty() {
                        widest = widest.max(display_columns(value));
                    }
                }
                row_index += step;
            }
            let width = (widest as f64 * CHAR_WIDTH_PX + CELL_PADDING_PX).ceil();
            width.clamp(MIN_COLUMN_WIDTH, MAX_COLUMN_WIDTH)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VisibleRowRange {
    pub start: usize,
    pub end: usize,
}

/// `visibleRowRange`: the viewport plus `overscan` rows each way.
pub fn visible_row_range(
    row_count: usize,
    row_height: f64,
    scroll_top: f64,
    viewport_height: f64,
    overscan: usize,
) -> VisibleRowRange {
    if row_count == 0 {
        return VisibleRowRange::default();
    }
    if row_height <= 0.0 || !row_height.is_finite() {
        return VisibleRowRange::default();
    }
    let top = if scroll_top.is_finite() { scroll_top.max(0.0) } else { 0.0 };
    let height = if viewport_height.is_finite() && viewport_height > 0.0 {
        viewport_height
    } else {
        800.0
    };
    let start = ((top / row_height).floor() as isize - overscan as isize).max(0) as usize;
    let end = (((top + height) / row_height).ceil() as usize + overscan).min(row_count);
    VisibleRowRange { start: start.min(end), end }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delimiter_comes_from_an_extension() {
        assert_eq!(delimiter_for_path("a.csv"), Some(','));
        assert_eq!(delimiter_for_path("A.TSV"), Some('\t'));
        assert_eq!(delimiter_for_path("csv"), None);
        assert_eq!(delimiter_for_path("a.csvx"), None);
        assert!(is_delimited_table_path("x.tsv"));
        assert!(!is_delimited_table_path("x.txt"));
    }

    #[test]
    fn parses_quotes_escapes_and_crlf() {
        let ParsedRecords { records, lines } = parse_delimited_records(
            "a,\"b,b\"\r\n\"x\"\"y\",z\n",
            ',',
            true,
            None,
        );
        assert_eq!(records, vec![
            vec!["a".to_string(), "b,b".to_string()],
            vec!["x\"y".to_string(), "z".to_string()],
        ]);
        assert_eq!(lines, vec![1, 2]);
    }

    #[test]
    fn quoted_fields_may_hold_line_breaks_and_advance_the_line_count() {
        let parsed = parse_delimited_records("\"a\nb\",c\nd,e\n", ',', true, None);
        assert_eq!(parsed.records, vec![
            vec!["a\nb".to_string(), "c".to_string()],
            vec!["d".to_string(), "e".to_string()],
        ]);
        assert_eq!(parsed.lines, vec![1, 3]);
    }

    #[test]
    fn skips_blank_lines_but_keeps_explicit_empty_fields() {
        let parsed = parse_delimited_records("\n,\n\na\n", ',', true, None);
        assert_eq!(parsed.records, vec![
            vec!["".to_string(), "".to_string()],
            vec!["a".to_string()],
        ]);
        assert_eq!(parsed.lines, vec![2, 4]);
    }

    #[test]
    fn incomplete_text_drops_an_unterminated_last_record() {
        let parsed = parse_delimited_records("a,b\nc,d", ',', false, None);
        assert_eq!(parsed.records, vec![vec!["a".to_string(), "b".to_string()]]);
        let parsed = parse_delimited_records("a,b\nc,d", ',', true, None);
        assert_eq!(parsed.records.len(), 2);
    }

    #[test]
    fn incomplete_text_drops_a_record_inside_a_quote() {
        let parsed = parse_delimited_records("a,b\n\"c,d", ',', false, None);
        assert_eq!(parsed.records, vec![vec!["a".to_string(), "b".to_string()]]);
    }

    #[test]
    fn trailing_delimiter_at_eof_opens_an_empty_field() {
        let parsed = parse_delimited_records("a,b,", ',', true, None);
        assert_eq!(parsed.records, vec![vec!["a".to_string(), "b".to_string(), "".to_string()]]);
        let incomplete = parse_delimited_records("a,b,", ',', false, None);
        assert!(incomplete.records.is_empty());
    }

    #[test]
    fn bom_is_skipped() {
        let parsed = parse_delimited_records("\u{feff}a,b\n", ',', true, None);
        assert_eq!(parsed.records, vec![vec!["a".to_string(), "b".to_string()]]);
    }

    #[test]
    fn max_records_stops_parsing() {
        let parsed = parse_delimited_records("a\nb\nc\n", ',', true, Some(1));
        assert_eq!(parsed.records, vec![vec!["a".to_string()]]);
    }

    #[test]
    fn detects_semicolon_and_keeps_comma_for_ambiguous_text() {
        assert_eq!(detect_csv_delimiter("a;b;c\n1;2;3\n"), ';');
        assert_eq!(detect_csv_delimiter("a,b\n1,2\n"), ',');
        assert_eq!(detect_csv_delimiter("single\ncolumn\n"), ',');
        assert_eq!(detect_csv_delimiter("a|b\n1|2|3\n"), '|');
    }

    #[test]
    fn table_pads_the_header_and_keeps_line_numbers() {
        let table = parse_delimited_table("a,b\n1,2,3\n", "x.csv", true);
        assert_eq!(table.columns, vec!["a".to_string(), "b".to_string(), "".to_string()]);
        assert_eq!(table.header_line, 1);
        assert_eq!(table.rows, vec![vec!["1".to_string(), "2".to_string(), "3".to_string()]]);
        assert_eq!(table.row_lines, vec![2]);
        assert_eq!(parse_delimited_table("", "x.csv", true), DelimitedTableData::default());
    }

    #[test]
    fn display_columns_counts_wide_characters_and_first_line_only() {
        assert_eq!(display_columns("abc"), 3);
        assert_eq!(display_columns("日本"), 4);
        assert_eq!(display_columns("ab\nlonger"), 2);
        assert_eq!(display_columns(""), 0);
    }

    #[test]
    fn column_widths_are_clamped_and_sampled() {
        let columns = vec!["a".to_string(), "b".to_string()];
        let rows = vec![vec!["x".to_string(), "y".repeat(200)]];
        let widths = measure_column_widths(&columns, &rows);
        assert_eq!(widths[0], MIN_COLUMN_WIDTH);
        assert_eq!(widths[1], MAX_COLUMN_WIDTH);
        let many: Vec<Vec<String>> = (0..1000).map(|_| vec!["x".to_string()]).collect();
        assert_eq!(measure_column_widths(&["h".to_string()], &many), vec![MIN_COLUMN_WIDTH]);
    }

    #[test]
    fn visible_range_covers_the_viewport_with_overscan() {
        assert_eq!(visible_row_range(0, 20.0, 0.0, 100.0, 2), VisibleRowRange { start: 0, end: 0 });
        assert_eq!(visible_row_range(100, 20.0, 100.0, 100.0, 2), VisibleRowRange { start: 3, end: 12 });
        assert_eq!(visible_row_range(100, 20.0, -5.0, 100.0, 0), VisibleRowRange { start: 0, end: 5 });
        assert_eq!(visible_row_range(100, 20.0, 0.0, f64::NAN, 0), VisibleRowRange { start: 0, end: 40 });
        assert_eq!(visible_row_range(100, 20.0, 0.0, 0.0, 0), VisibleRowRange { start: 0, end: 40 });
        assert_eq!(visible_row_range(10, 20.0, 1_000.0, 100.0, 5), VisibleRowRange { start: 10, end: 10 });
    }
}
