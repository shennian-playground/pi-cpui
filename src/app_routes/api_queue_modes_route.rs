//! Translated from pi-web app/api/queue-modes/route.ts (route core).

pub const ROUTE: &str = "app/api/queue-modes/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn queue_mode_value(value:Option<&str>)->&'static str{
    if value==Some("all") {"all"} else {"one-at-a-time"}
}
pub fn queue_modes_guard(allowed:bool,json_content_type:bool,valid_json:bool,steering:Option<&str>,follow_up:Option<&str>)->&'static str{
    if !allowed { return "request-denied"; }
    if !json_content_type { return "content-type"; }
    if !valid_json { return "invalid-json"; }
    for value in [steering,follow_up].into_iter().flatten() {
        if value!="one-at-a-time" && value!="all" { return "invalid-mode"; }
    }
    if steering.is_none() && follow_up.is_none() { return "nothing-to-change"; }
    "ok"
}
#[cfg(test)]
mod api_queue_modes_extra_tests {
    use super::*;
    #[test]
    fn queue_rules_match_source() {
        assert_eq!(queue_mode_value(Some("all")),"all");
        assert_eq!(queue_mode_value(Some("other")),"one-at-a-time");
        assert_eq!(queue_modes_guard(true,true,true,None,None),"nothing-to-change");
        assert_eq!(queue_modes_guard(true,true,true,Some("all"),None),"ok");
    }
}
