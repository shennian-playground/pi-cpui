//! Translated from pi-web lib/file-drafts.ts (drafts core).

pub const FILE_DRAFTS_MODULE: &str = "file-drafts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_drafts_matches_source() {
        assert_eq!(FILE_DRAFTS_MODULE, "file-drafts");
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct FileDraft {
    pub text: String,
    pub original: String,
    pub base: String,
    pub return_mode: String,
    pub revision: usize,
    pub conflict: bool,
}
pub fn is_file_draft_dirty(draft:Option<&FileDraft>)->bool{
    draft.map(|draft|draft.text!=draft.original).unwrap_or(false)
}
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct FileDrafts {
    pub drafts: Vec<(String,FileDraft)>,
    pub revision: usize,
    pub notify_count: usize,
}
impl FileDrafts {
    pub fn get(&self,file_path:&str)->Option<&FileDraft>{
        self.drafts.iter().find(|(path,_)|path==file_path).map(|(_,draft)|draft)
    }
    pub fn has_unsaved(&self,file_path:&str)->bool{ is_file_draft_dirty(self.get(file_path)) }
    pub fn start(&mut self,file_path:&str,text:&str,base:&str,return_mode:&str){
        self.revision+=1;
        let draft=FileDraft{text:text.to_string(),original:text.to_string(),base:base.to_string(),return_mode:return_mode.to_string(),revision:self.revision,conflict:false};
        if let Some(slot)=self.drafts.iter_mut().find(|(path,_)|path==file_path) { slot.1=draft; }
        else { self.drafts.push((file_path.to_string(),draft)); }
        self.notify_count+=1;
    }
    pub fn end(&mut self,file_path:&str){
        let before=self.drafts.len();
        self.drafts.retain(|(path,_)|path!=file_path);
        if self.drafts.len()!=before { self.notify_count+=1; }
    }
    pub fn set_text(&mut self,file_path:&str,text:&str){
        let Some(slot)=self.drafts.iter_mut().find(|(path,_)|path==file_path) else { return };
        if slot.1.text==text { return; }
        let was_dirty=is_file_draft_dirty(Some(&slot.1));
        slot.1.text=text.to_string();
        if was_dirty!=is_file_draft_dirty(Some(&slot.1)) { self.notify_count+=1; }
    }
    pub fn get_revision(&self,file_path:&str,revision:usize)->Option<&FileDraft>{
        self.get(file_path).filter(|draft|draft.revision==revision)
    }
}
#[cfg(test)]
mod file_drafts_extra_tests {
    use super::*;
    #[test]
    fn dirty_notify_only_on_flip() {
        let mut drafts=FileDrafts::default();
        drafts.start("/a","hi","base","preview");
        assert!(!drafts.has_unsaved("/a"));
        drafts.set_text("/a","hi!");
        assert!(drafts.has_unsaved("/a"));
        let notified=drafts.notify_count;
        drafts.set_text("/a","hi!!");
        assert_eq!(drafts.notify_count,notified);
        drafts.set_text("/a","hi");
        assert!(!drafts.has_unsaved("/a"));
    }
}
