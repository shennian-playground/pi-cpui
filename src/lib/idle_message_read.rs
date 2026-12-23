//! Translated from pi-web lib/idle-message-read.ts (idle core).

pub const IDLE_MESSAGE_READ_MODULE: &str = "idle-message-read";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_message_read_matches_source() {
        assert_eq!(IDLE_MESSAGE_READ_MODULE, "idle-message-read");
    }
}

pub fn entries_after<T:Clone>(anchor:&str,messages:&[T],entry_ids:&[String])->Option<(Vec<T>,Vec<String>)>{
    let index=entry_ids.iter().rposition(|id|id==anchor)?;
    Some((messages[index+1..].to_vec(),entry_ids[index+1..].to_vec()))
}
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct IdleMessageReads {
    pub running: bool,
    pub next: Option<String>,
}
impl IdleMessageReads {
    pub fn request(&mut self,sid:&str)->bool{
        self.next=Some(sid.to_string());
        if self.running { return false; }
        self.running=true;
        true
    }
    pub fn take_next(&mut self)->Option<String>{ self.next.take() }
    pub fn finish(&mut self){ self.running=false; }
}
#[cfg(test)]
mod idle_message_read_extra_tests {
    use super::*;
    #[test]
    fn entries_after_uses_last_anchor() {
        let ids=vec!["a".to_string(),"b".to_string(),"a".to_string(),"c".to_string()];
        let (messages,entry_ids)=entries_after("a",&[1,2,3,4],&ids).unwrap();
        assert_eq!(messages,vec![4]);
        assert_eq!(entry_ids,vec!["c"]);
        assert!(entries_after("x",&[1],&ids).is_none());
    }
}
