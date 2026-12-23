//! Translated from pi-web lib/file-tree-expansion.ts (expansion core).

pub const EXPANDED_PATHS_MEMORY_LIMIT: usize = 20;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_tree_expansion_matches_source() {
        assert_eq!(EXPANDED_PATHS_MEMORY_LIMIT, 20);
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ExpandedPathsMemory {
    limit: usize,
    by_cwd: Vec<(String,Vec<String>)>,
}
impl ExpandedPathsMemory {
    pub fn save(&mut self,cwd:&str,paths:&[&str]){
        self.by_cwd.retain(|(key,_)|key!=cwd);
        if paths.is_empty() { return; }
        let mut unique:Vec<String>=Vec::new();
        for path in paths {
            if !unique.iter().any(|existing|existing==path) { unique.push(path.to_string()); }
        }
        self.by_cwd.push((cwd.to_string(),unique));
        while self.by_cwd.len()>self.limit { self.by_cwd.remove(0); }
    }
    pub fn restore(&self,cwd:&str)->Vec<String>{
        self.by_cwd.iter().find(|(key,_)|key==cwd).map(|(_,paths)|paths.clone()).unwrap_or_default()
    }
}
pub fn create_expanded_paths_memory(limit:Option<usize>)->ExpandedPathsMemory{
    ExpandedPathsMemory{limit:limit.unwrap_or(EXPANDED_PATHS_MEMORY_LIMIT),by_cwd:Vec::new()}
}
#[cfg(test)]
mod file_tree_expansion_extra_tests {
    use super::*;
    #[test]
    fn expanded_paths_memory_evicts_oldest() {
        let mut memory=create_expanded_paths_memory(Some(2));
        memory.save("/a",&["x"]);
        memory.save("/b",&["y"]);
        memory.save("/a",&["z"]);
        memory.save("/c",&["w"]);
        assert!(memory.restore("/b").is_empty());
        assert_eq!(memory.restore("/a"),vec!["z"]);
        memory.save("/a",&[]);
        assert!(memory.restore("/a").is_empty());
    }
}
