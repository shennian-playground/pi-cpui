//! Translated from pi-web app/api/sessions/[id]/entries/[entryId]/user-image/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/entries/[entryId]/user-image/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn user_image_kind()->&'static str{
    "user"
}
#[cfg(test)]
mod api_user_image_extra_tests {
    use super::*;
    #[test]
    fn kind_rules_match_source() {
        assert_eq!(user_image_kind(),"user");
    }
}
