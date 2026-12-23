//! Translated from pi-web lib/extension-ui-queue.ts (queue core).

pub const EXTENSION_UI_QUEUE_MODULE: &str = "extension-ui-queue";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_ui_queue_matches_source() {
        assert_eq!(EXTENSION_UI_QUEUE_MODULE, "extension-ui-queue");
    }
}

pub fn is_panel_web_card_request(placement:Option<&str>)->bool{ placement==Some("panel") }
pub fn is_blocking_extension_ui_request(method:&str,closed:bool,web_card_placement:Option<&str>)->bool{
    match method {
        "select"|"confirm"|"input"|"editor"=>true,
        "custom"=>!closed && !is_panel_web_card_request(web_card_placement),
        _=>false,
    }
}
pub fn enqueue_extension_ui_request(queue:&[String],id:&str)->Vec<String>{
    if queue.iter().any(|item|item==id) { return queue.to_vec(); }
    let mut next=queue.to_vec();
    next.push(id.to_string());
    next
}
pub fn upsert_extension_ui_request(queue:&[(String,String)],id:&str,payload:&str)->Vec<(String,String)>{
    if let Some(index)=queue.iter().position(|(item,_)|item==id) {
        let mut next=queue.to_vec();
        next[index]=(id.to_string(),payload.to_string());
        next
    } else {
        let mut next=queue.to_vec();
        next.push((id.to_string(),payload.to_string()));
        next
    }
}
pub fn retain_extension_ui_requests(queue:&[String],ids:&[&str])->Vec<String>{
    queue.iter().filter(|item|ids.contains(&item.as_str())).cloned().collect()
}
pub fn remove_extension_ui_request(queue:&[String],id:&str)->Vec<String>{
    queue.iter().filter(|item|*item!=id).cloned().collect()
}
#[cfg(test)]
mod extension_ui_queue_extra_tests {
    use super::*;
    #[test]
    fn blocking_and_queue_rules_match_source() {
        assert!(is_blocking_extension_ui_request("confirm",false,None));
        assert!(!is_blocking_extension_ui_request("custom",false,Some("panel")));
        assert!(!is_blocking_extension_ui_request("notify",false,None));
        assert_eq!(enqueue_extension_ui_request(&["a".into()],"a"),vec!["a"]);
        assert_eq!(remove_extension_ui_request(&["a".into(),"b".into()],"a"),vec!["b"]);
    }
}
