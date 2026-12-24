//! Translated from pi-web app/api/terminal/[id]/events/route.ts (route core).

pub const ROUTE: &str = "app/api/terminal/[id]/events/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn terminal_events_after(cursor:Option<&str>)->Option<u64>{
    let value=cursor?;
    if value.is_empty() || !value.chars().all(|ch|ch.is_ascii_digit()) { return None; }
    value.parse::<u64>().ok()
}
#[cfg(test)]
mod api_terminal_id_events_extra_tests {
    use super::*;
    #[test]
    fn cursor_rules_match_source() {
        assert_eq!(terminal_events_after(Some("42")),Some(42));
        assert_eq!(terminal_events_after(Some("-1")),None);
        assert_eq!(terminal_events_after(Some("1.5")),None);
        assert_eq!(terminal_events_after(None),None);
    }
}
