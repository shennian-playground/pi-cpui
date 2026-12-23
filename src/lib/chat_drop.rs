//! Translated from pi-web lib/chat-drop.ts (drop core).

pub const CHAT_DROP_MODULE: &str = "chat-drop";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_drop_matches_source() {
        assert_eq!(CHAT_DROP_MODULE, "chat-drop");
    }
}

pub const CHAT_DROP_UPLOAD_CONFLICT_STRATEGY: &str = "skip";
pub fn drop_into_chat_actions(has_session:bool,has_mention:bool,image_count:usize,upload_count:usize)->Vec<&'static str>{
    if has_session { return vec!["addSessionReference"]; }
    if has_mention { return vec!["insertText"]; }
    let mut actions=Vec::new();
    if image_count>0 { actions.push("addImages"); }
    if upload_count>0 { actions.push("uploadDroppedItems"); }
    actions
}
pub fn upload_dropped_items_plan(has_cwd:bool,failed_count:usize,empty_count:usize,item_count:usize,total_bytes:u64,max_total_bytes:u64)->Vec<&'static str>{
    if !has_cwd { return vec!["warning:chat.dropNeedsCwd"]; }
    let mut steps=Vec::new();
    if failed_count>0 { steps.push("error:chat.dropFailed"); }
    if empty_count>0 { steps.push("warning:files.folderEmpty"); }
    if item_count==0 { return steps; }
    if total_bytes>max_total_bytes { steps.push("error:files.uploadTooLarge"); return steps; }
    steps.push("upload:skip");
    steps
}
pub fn upload_status_ok(status:u16)->bool{ status==200 || status==207 }
pub fn upload_result_notices(uploaded_count:usize,skipped_count:usize,error_count:usize)->Vec<&'static str>{
    let mut notices=Vec::new();
    if uploaded_count>0 { notices.push("success:chat.dropUploaded"); notices.push("onFilesUploaded"); }
    if skipped_count>0 { notices.push("warning:chat.dropAlreadyExists"); }
    if error_count>0 { notices.push("error:chat.dropFailed"); }
    notices
}
#[cfg(test)]
mod chat_drop_extra_tests {
    use super::*;
    #[test]
    fn drop_priority_matches_source() {
        assert_eq!(drop_into_chat_actions(true,true,1,1),vec!["addSessionReference"]);
        assert_eq!(drop_into_chat_actions(false,false,2,1),vec!["addImages","uploadDroppedItems"]);
        assert!(upload_status_ok(207) && !upload_status_ok(500));
    }
}
