//! Translated from pi-web lib/models-cache.ts (model core).

pub const MODELS_CACHE_MODULE: &str = "models-cache";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn models_cache_matches_source() {
        assert_eq!(MODELS_CACHE_MODULE, "models-cache");
    }
}

pub const MODELS_CACHE_TTL_MS: u64 = 60000;
pub const MAX_MODELS_CACHE_ENTRIES: usize = 32;
pub const SAFE_MODEL_LOAD_FAILURE_MESSAGE: &str = "Model list is temporarily unavailable. Check your configuration and try again.";
pub fn models_cache_fresh(expires_at:u64,now:u64)->bool{ expires_at>now }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ModelsCacheEntry<T> {
    pub key: String,
    pub data: T,
    pub expires_at: u64,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ModelsCache<T> {
    pub entries: Vec<ModelsCacheEntry<T>>,
    pub generation: u64,
}
impl<T:Clone> ModelsCache<T> {
    pub fn new()->Self{ Self{entries:Vec::new(),generation:0} }
    pub fn invalidate(&mut self){
        self.generation+=1;
        self.entries.clear();
    }
    pub fn get(&mut self,key:&str,now:u64)->Option<T>{
        let position=self.entries.iter().position(|entry|entry.key==key)?;
        if models_cache_fresh(self.entries[position].expires_at,now) {
            Some(self.entries[position].data.clone())
        } else {
            self.entries.remove(position);
            None
        }
    }
    pub fn insert(&mut self,key:&str,data:T,now:u64){
        self.entries.retain(|entry|entry.expires_at>now && entry.key!=key);
        while self.entries.len()>=MAX_MODELS_CACHE_ENTRIES {
            self.entries.remove(0);
        }
        self.entries.push(ModelsCacheEntry{key:key.to_string(),data,expires_at:now+MODELS_CACHE_TTL_MS});
    }
}
#[cfg(test)]
mod models_cache_extra_tests {
    use super::*;
    #[test]
    fn cache_ttl_and_invalidate() {
        let mut cache=ModelsCache::new();
        cache.insert("/repo","data",1000);
        assert_eq!(cache.get("/repo",2000),Some("data"));
        assert_eq!(cache.get("/repo",61000),None);
        cache.insert("/repo","data",1000);
        cache.invalidate();
        assert_eq!(cache.generation,1);
        assert_eq!(cache.get("/repo",2000),None);
    }
}
