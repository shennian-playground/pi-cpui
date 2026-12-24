//! Translated from pi-web components/DelimitedTable.tsx (table core).

pub const DELIMITED_TABLE_FONT_SIZE: f32 = 11.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delimited_table_matches_source() {
        assert_eq!(DELIMITED_TABLE_FONT_SIZE, 11.0);
    }
}

pub fn delimited_table_total_width(column_widths:&[f64])->f64{
    column_widths.iter().sum::<f64>()+56.0
}
#[cfg(test)]
mod delimited_table_comp_extra_tests {
    use super::*;
    #[test]
    fn width_rule_matches_source() {
        assert_eq!(delimited_table_total_width(&[100.0,120.0]),276.0);
        assert_eq!(delimited_table_total_width(&[]),56.0);
    }
}
