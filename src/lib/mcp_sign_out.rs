//! Translated from pi-web lib/mcp-sign-out.ts (mcp core).

pub const MCP_SIGN_OUT_MODULE: &str = "mcp-sign-out";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_sign_out_matches_source() {
        assert_eq!(MCP_SIGN_OUT_MODULE, "mcp-sign-out");
    }
}

pub const MCP_SIGNED_OUT_MESSAGE: &str = "The server was signed out of while this connection was under way, so it stores nothing more";
pub fn mcp_oauth_url(url:Option<&str>,has_auth:bool,header_names:&[&str])->Option<String>{
    let url=url?;
    if has_auth { return None; }
    if header_names.iter().any(|header|header.eq_ignore_ascii_case("authorization")) { return None; }
    Some(url.to_string())
}
pub fn mcp_oauth_store_keys(name:&str,url:&str)->(String,String){
    (format!("mcp__{}|{}",name.replace('-',"_"),url),url.to_string())
}
pub fn mcp_sign_in_key(name:&str,url:&str)->String{ mcp_oauth_store_keys(name,url).0 }
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct McpSignOutCounts { counts: Vec<(String,usize)> }
impl McpSignOutCounts {
    pub fn count(&self,key:&str)->usize{
        self.counts.iter().find(|(item,_)|item==key).map(|(_,count)|*count).unwrap_or(0)
    }
    pub fn note_sign_out(&mut self,key:&str){
        if let Some(slot)=self.counts.iter_mut().find(|(item,_)|item==key) { slot.1+=1; }
        else { self.counts.push((key.to_string(),1)); }
    }
    pub fn guard_allows(&self,key:&str,at_start:usize)->bool{ self.count(key)==at_start }
}
#[cfg(test)]
mod mcp_sign_out_extra_tests {
    use super::*;
    #[test]
    fn oauth_url_and_guard_match_source() {
        assert_eq!(mcp_oauth_url(Some("https://x"),false,&["Content-Type"]),Some("https://x".to_string()));
        assert_eq!(mcp_oauth_url(Some("https://x"),false,&["Authorization"]),None);
        assert_eq!(mcp_sign_in_key("my-server","https://x/"),"mcp__my_server|https://x/");
        let mut counts=McpSignOutCounts::default();
        let at_start=counts.count("k");
        counts.note_sign_out("k");
        assert!(!counts.guard_allows("k",at_start));
    }
}
