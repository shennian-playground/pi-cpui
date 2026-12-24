//! Translated from pi-web lib/workspace-memory.ts (session core).

pub const WORKSPACE_MEMORY_MODULE: &str = "workspace-memory";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workspace_memory_matches_source() {
        assert_eq!(WORKSPACE_MEMORY_MODULE, "workspace-memory");
    }
}

pub const WORKSPACE_MEMORY_STORAGE_KEY: &str = "pi-web:last-open-by-workspace";
pub fn workspace_key_of(cwd:&str,project_root:Option<&str>,project_key:Option<&str>)->String{
    project_key.or(project_root).unwrap_or(cwd).to_string()
}
pub fn get_last_open_session(map:&[(String,String)],workspace_key:&str)->Option<String>{
    map.iter().find(|(key,_)|key==workspace_key).map(|(_,id)|id.clone()).filter(|id|!id.is_empty())
}
pub fn set_last_open_session(map:&mut Vec<(String,String)>,workspace_key:&str,session_id:&str){
    if let Some(entry)=map.iter_mut().find(|(key,_)|key==workspace_key) {
        entry.1=session_id.to_string();
    } else {
        map.push((workspace_key.to_string(),session_id.to_string()));
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ClearLastOpenAction { NoChange, RemoveStorageKey, RewriteMap }
pub fn clear_last_open(map:&mut Vec<(String,String)>,workspace_key:&str)->ClearLastOpenAction{
    let before=map.len();
    map.retain(|(key,_)|key!=workspace_key);
    if map.len()==before { return ClearLastOpenAction::NoChange; }
    if map.is_empty() { ClearLastOpenAction::RemoveStorageKey } else { ClearLastOpenAction::RewriteMap }
}
#[cfg(test)]
mod workspace_memory_extra_tests {
    use super::*;
    #[test]
    fn memory_rules_match_source() {
        assert_eq!(workspace_key_of("/cwd",Some("/root"),Some("key")),"key");
        assert_eq!(workspace_key_of("/cwd",Some("/root"),None),"/root");
        let mut map=Vec::new();
        set_last_open_session(&mut map,"a","s1");
        assert_eq!(get_last_open_session(&map,"a"),Some("s1".into()));
        assert_eq!(clear_last_open(&mut map,"missing"),ClearLastOpenAction::NoChange);
        assert_eq!(clear_last_open(&mut map,"a"),ClearLastOpenAction::RemoveStorageKey);
    }
}
