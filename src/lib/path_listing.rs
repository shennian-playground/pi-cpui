//! Translated from pi-web lib/path-listing.ts (path core).

pub const PATH_LISTING_LIMIT: usize = 200;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_listing_matches_source() {
        assert_eq!(PATH_LISTING_LIMIT, 200);
    }
}
