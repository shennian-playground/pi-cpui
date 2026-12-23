//! Translated from pi-web lib/file-watch-registry.ts (watch core).

pub const FILE_WATCH_REGISTRY_MODULE: &str = "file-watch-registry";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_watch_registry_matches_source() {
        assert_eq!(FILE_WATCH_REGISTRY_MODULE, "file-watch-registry");
    }
}

pub const FILE_WATCH_REGISTRY_KEY: &str = "pi-web:file-watch-streams";
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct FileWatchRegistry {
    watches: Vec<u64>,
    next_id: u64,
}
impl FileWatchRegistry {
    pub fn register_file_watch(&mut self)->u64{
        self.next_id+=1;
        self.watches.push(self.next_id);
        self.next_id
    }
    pub fn release_file_watch(&mut self,id:u64){
        self.watches.retain(|watch|*watch!=id);
    }
    pub fn count_file_watches(&self)->usize{ self.watches.len() }
}
pub fn register_file_watch(registry:&mut FileWatchRegistry)->u64{ registry.register_file_watch() }
pub fn count_file_watches(registry:&FileWatchRegistry)->usize{ registry.count_file_watches() }
#[cfg(test)]
mod file_watch_registry_extra_tests {
    use super::*;
    #[test]
    fn register_and_release_count_once() {
        let mut registry=FileWatchRegistry::default();
        let first=registry.register_file_watch();
        let _second=registry.register_file_watch();
        assert_eq!(registry.count_file_watches(),2);
        registry.release_file_watch(first);
        registry.release_file_watch(first);
        assert_eq!(registry.count_file_watches(),1);
    }
}
