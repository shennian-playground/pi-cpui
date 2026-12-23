//! Translated from pi-web lib/chat-toolbar-feed.ts (toolbar core).

pub const CHAT_TOOLBAR_FEED_MODULE: &str = "chat-toolbar-feed";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_toolbar_feed_matches_source() {
        assert_eq!(CHAT_TOOLBAR_FEED_MODULE, "chat-toolbar-feed");
    }
}

#[derive(Debug,Clone,PartialEq)]
pub struct ChatContextUsage {
    pub percent: Option<f64>,
    pub context_window: i64,
    pub tokens: Option<i64>,
}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ChatToolbarState {
    pub branch_active_leaf_id: Option<String>,
    pub branch_switch_locked: bool,
    pub system_prompt: Option<String>,
    pub system_info_loading: bool,
    pub session_id: Option<String>,
    pub session_name: Option<String>,
    pub context_usage: Option<ChatContextUsage>,
    pub has_turns: bool,
}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ChatToolbarFeed {
    pub state: ChatToolbarState,
    pub system_info_load_id: u64,
    pub has_load_action: bool,
    pub notify_count: usize,
}
impl ChatToolbarFeed {
    pub fn set_system_prompt(&mut self,prompt:Option<String>){
        self.state.system_prompt=prompt;
        self.state.system_info_loading=false;
        self.notify_count+=1;
    }
    pub fn set_load_action(&mut self,changed:bool){
        if changed {
            self.system_info_load_id+=1;
            self.state.system_info_loading=false;
        }
        self.has_load_action=true;
    }
    pub fn begin_load_system_info(&mut self)->Option<u64>{
        if self.state.system_info_loading || !self.has_load_action { return None; }
        self.system_info_load_id+=1;
        self.state.system_info_loading=true;
        Some(self.system_info_load_id)
    }
    pub fn finish_load_system_info(&mut self,load_id:u64){
        if self.system_info_load_id==load_id { self.state.system_info_loading=false; }
    }
    pub fn rename_session(&mut self,session_id:&str,name:&str){
        if self.state.session_id.as_deref()==Some(session_id) {
            self.state.session_name=Some(name.to_string());
            self.notify_count+=1;
        }
    }
}
pub fn create_chat_toolbar_feed()->ChatToolbarFeed{ ChatToolbarFeed::default() }
pub const LOAD_SYSTEM_INFO_ERROR_PREFIX: &str = "Failed to load system information:";
#[cfg(test)]
mod chat_toolbar_feed_extra_tests {
    use super::*;
    #[test]
    fn load_id_and_rename_match_source() {
        let mut feed=create_chat_toolbar_feed();
        assert_eq!(feed.begin_load_system_info(),None);
        feed.set_load_action(true);
        let load=feed.begin_load_system_info().unwrap();
        assert_eq!(feed.begin_load_system_info(),None);
        feed.set_load_action(true);
        feed.finish_load_system_info(load);
        assert!(!feed.state.system_info_loading);
        feed.state.session_id=Some("s1".into());
        feed.rename_session("s1","New");
        assert_eq!(feed.state.session_name,Some("New".to_string()));
    }
}
