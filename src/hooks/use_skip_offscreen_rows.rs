//! Translated from pi-web hooks/useSkipOffscreenRows.ts (timing core).

pub const NEAR_MARGIN: &str = "100% 0px";
pub const FAR_MARGIN: &str = "125% 0px";
pub const RESIZE_SETTLE_MS: u64 = 200;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skip_rows_matches_source() {
        assert_eq!(RESIZE_SETTLE_MS, 200);
    }
}
