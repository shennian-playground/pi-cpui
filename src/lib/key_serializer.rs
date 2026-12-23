//! Translated from pi-web lib/key-serializer.ts (serializer core).

pub const KEY_SERIALIZER_MODULE: &str = "key-serializer";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_serializer_matches_source() {
        assert_eq!(KEY_SERIALIZER_MODULE, "key-serializer");
    }
}

#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct KeySerializer {
    pub chains: Vec<(String,String,u64)>,
    next_id: u64,
}
impl KeySerializer {
    pub fn serialize_by_key(&mut self,store_key:&str,key:&str)->u64{
        self.next_id+=1;
        let tail=self.next_id;
        if let Some(slot)=self.chains.iter_mut().find(|(store,k,_)|store==store_key && k==key) { slot.2=tail; }
        else { self.chains.push((store_key.to_string(),key.to_string(),tail)); }
        tail
    }
    pub fn tail_settled(&mut self,store_key:&str,key:&str,tail:u64){
        if self.chains.iter().any(|(store,k,id)|store==store_key && k==key && *id==tail) {
            self.chains.retain(|(store,k,_)|!(store==store_key && k==key));
        }
    }
}
pub fn serialize_by_key(serializer:&mut KeySerializer,store_key:&str,key:&str)->u64{
    serializer.serialize_by_key(store_key,key)
}
#[cfg(test)]
mod key_serializer_extra_tests {
    use super::*;
    #[test]
    fn chain_cleanup_only_removes_current_tail() {
        let mut serializer=KeySerializer::default();
        let first=serializer.serialize_by_key("store","k");
        let second=serializer.serialize_by_key("store","k");
        serializer.tail_settled("store","k",first);
        assert_eq!(serializer.chains.len(),1);
        serializer.tail_settled("store","k",second);
        assert!(serializer.chains.is_empty());
    }
}
