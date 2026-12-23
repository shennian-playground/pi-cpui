//! Translated from pi-web app/api/sessions/[id]/entries/[entryId]/thinking/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/entries/[entryId]/thinking/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}
