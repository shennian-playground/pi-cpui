//! Translated from pi-web hooks/useResizablePanel.ts (storage core).

pub fn parse_stored_width(stored: Option<&str>) -> Option<i64> {
    stored?.trim().parse::<i64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resizable_matches_source() {
        assert_eq!(parse_stored_width(Some("260")), Some(260));
        assert_eq!(parse_stored_width(Some("x")), None);
    }
}
