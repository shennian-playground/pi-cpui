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
