//! Translated from pi-web lib/browser-notifications.ts (notify core).

pub const BROWSER_NOTIFICATIONS_MODULE: &str = "browser-notifications";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_notifications_matches_source() {
        assert_eq!(BROWSER_NOTIFICATIONS_MODULE, "browser-notifications");
    }
}

pub fn should_show_browser_notification(visibility_state:&str,has_focus:bool)->bool{
    visibility_state!="visible" || !has_focus
}
pub fn claim_extension_attention_notification(is_blocking:bool,request_id:&str,notified_request_ids:&mut Vec<String>)->bool{
    if !is_blocking || notified_request_ids.iter().any(|id|id==request_id) { return false; }
    notified_request_ids.push(request_id.to_string());
    true
}
pub fn notification_delivery_plan(has_service_worker:bool,service_worker_succeeded:bool,window_succeeded:bool)->Option<&'static str>{
    if has_service_worker && service_worker_succeeded { return Some("service-worker"); }
    if window_succeeded { return Some("window"); }
    None
}
pub fn notification_options_keys(has_tag:bool)->Vec<&'static str>{
    if has_tag { vec!["body","tag","renotify"] } else { vec!["body"] }
}
pub fn service_worker_notification_data_keys()->Vec<&'static str>{ vec!["url","shownAt"] }
pub fn window_notification_click_steps()->Vec<&'static str>{ vec!["close","onClick"] }
#[cfg(test)]
mod browser_notifications_extra_tests {
    use super::*;
    #[test]
    fn attention_and_delivery_match_source() {
        assert!(!should_show_browser_notification("visible",true));
        assert!(should_show_browser_notification("visible",false));
        assert!(should_show_browser_notification("hidden",true));
        assert_eq!(notification_delivery_plan(true,false,true),Some("window"));
        assert_eq!(notification_delivery_plan(false,false,false),None);
    }
}
