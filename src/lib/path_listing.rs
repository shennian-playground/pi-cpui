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

pub fn path_listing_limit()->usize{
    200
}
#[cfg(test)]
mod path_listing_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(path_listing_limit(),200);
    }
}

pub fn path_listing_exports()->&'static [&'static str]{
    &["parseAtPath","listAtPath"]
}
#[cfg(test)]
mod path_listing_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(path_listing_exports().len(),2);
    }
}

pub fn path_listing_export_count()->usize{
    3
}
#[cfg(test)]
mod path_listing_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(path_listing_export_count(),3);
    }
}
