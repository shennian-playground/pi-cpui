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

pub fn parse_delimited_records(text:&str,delimiter:char)->Vec<Vec<String>>{
    let mut records=Vec::new();
    let mut record:Vec<String>=Vec::new();
    let mut field=String::new();
    let mut chars=text.chars().peekable();
    if text.starts_with('\u{feff}') { chars.next(); }
    let mut in_quotes=false;
    let mut field_started=false;
    let mut record_quoted=false;
    while let Some(ch)=chars.next() {
        if in_quotes {
            if ch=='"' {
                if chars.peek()==Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes=false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        if ch=='"' && field.is_empty() && !field_started {
            in_quotes=true;
            field_started=true;
            record_quoted=true;
        } else if ch==delimiter {
            record.push(std::mem::take(&mut field));
            field_started=false;
        } else if ch=='\n' {
            if field.ends_with('\r') { field.pop(); }
            record.push(std::mem::take(&mut field));
            field_started=false;
            if !(record.len()==1 && record[0].is_empty() && !record_quoted) {
                records.push(record);
            }
            record=Vec::new();
            record_quoted=false;
        } else {
            field.push(ch);
            field_started=true;
        }
    }
    if field_started || !field.is_empty() || !record.is_empty() {
        if field.ends_with('\r') { field.pop(); }
        record.push(field);
        if !(record.len()==1 && record[0].is_empty() && !record_quoted) {
            records.push(record);
        }
    }
    records
}
#[cfg(test)]
mod delimited_table_extra_tests {
    use super::*;
    #[test]
    fn parse_rules_match_source() {
        assert_eq!(parse_delimited_records("a,b\n\"x,y\",\"q\"\"z\"\n",','),vec![vec!["a".to_string(),"b".to_string()],vec!["x,y".to_string(),"q\"z".to_string()]]);
        assert_eq!(parse_delimited_records("a\n\nb\n",','),vec![vec!["a".to_string()],vec!["b".to_string()]]);
    }
}
