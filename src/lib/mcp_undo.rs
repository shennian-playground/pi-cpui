//! Translated from pi-web lib/mcp-undo.ts (mcp core).

pub const MCP_UNDO_TTL_MS: u64 = 60_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_undo_matches_source() {
        assert_eq!(MCP_UNDO_TTL_MS, 60_000);
    }
}

pub const MCP_UNDO_MAX_RECORDS: usize = 100;
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct McpHeldRemoval {
    pub token: String,
    pub scope: String,
    pub name: String,
    pub path: String,
    pub cwd: Option<String>,
    pub index: usize,
    pub expires_at: i64,
}
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct McpUndoStore { pub records: Vec<McpHeldRemoval> }
impl McpUndoStore {
    fn hold(&mut self,removal:McpHeldRemoval){
        while self.records.len()>=MCP_UNDO_MAX_RECORDS {
            self.records.remove(0);
        }
        self.records.push(removal);
    }
    pub fn hold_removed_entry(&mut self,token:&str,scope:&str,name:&str,path:&str,cwd:Option<&str>,index:usize,now:i64,ttl_ms:i64)->(String,i64){
        let expires_at=now+ttl_ms;
        self.hold(McpHeldRemoval{token:token.to_string(),scope:scope.to_string(),name:name.to_string(),path:path.to_string(),cwd:cwd.map(|value|value.to_string()),index,expires_at});
        (token.to_string(),expires_at)
    }
    pub fn take_removed_entry(&mut self,token:&str,now:i64)->Option<McpHeldRemoval>{
        let position=self.records.iter().position(|record|record.token==token)?;
        let record=self.records.remove(position);
        if record.expires_at>now { Some(record) } else { None }
    }
    pub fn return_removed_entry(&mut self,removal:McpHeldRemoval,now:i64){
        if removal.expires_at<=now || self.records.iter().any(|record|record.token==removal.token) { return; }
        self.hold(removal);
    }
    pub fn held_removal_count(&self)->usize{ self.records.len() }
}
pub fn hold_removed_entry(store:&mut McpUndoStore,token:&str,now:i64)->(String,i64){
    store.hold_removed_entry(token,"","","",None,0,now,MCP_UNDO_TTL_MS as i64)
}
#[cfg(test)]
mod mcp_undo_extra_tests {
    use super::*;
    #[test]
    fn take_once_and_expiry() {
        let mut store=McpUndoStore::default();
        store.hold_removed_entry("t1","user","srv","/mcp.json",None,0,1000,60000);
        assert_eq!(store.held_removal_count(),1);
        assert!(store.take_removed_entry("t1",2000).is_some());
        assert!(store.take_removed_entry("t1",2000).is_none());
        store.hold_removed_entry("t2","user","srv","/mcp.json",None,0,1000,10);
        assert!(store.take_removed_entry("t2",2000).is_none());
    }
}
