//! Translated from pi-web lib/file-tree-expansion.ts.

use std::collections::{HashMap, HashSet};

/// How many folders' open directories the file tree keeps in page memory.
pub const EXPANDED_PATHS_MEMORY_LIMIT: usize = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpandedPathsMemory {
    limit: usize,
    /// A map that iterates in insertion order: the first key is the oldest.
    by_cwd: Vec<(String, HashSet<String>)>,
}

impl ExpandedPathsMemory {
    pub fn new(limit: usize) -> Self {
        Self { limit, by_cwd: Vec::new() }
    }

    /// `save(cwd, paths)`: keep `paths` as `cwd`'s open directories, most
    /// recent; an empty set forgets the folder. The oldest folder is evicted
    /// once more than `limit` are kept.
    pub fn save(&mut self, cwd: &str, paths: &HashSet<String>) {
        self.by_cwd.retain(|(existing, _)| existing != cwd);
        if paths.is_empty() {
            return;
        }
        self.by_cwd.push((cwd.to_string(), paths.clone()));
        while self.by_cwd.len() > self.limit {
            self.by_cwd.remove(0);
        }
    }

    /// `restore(cwd)`: a copy of the open directories, or an empty set.
    pub fn restore(&self, cwd: &str) -> HashSet<String> {
        self.by_cwd
            .iter()
            .find(|(existing, _)| existing == cwd)
            .map(|(_, paths)| paths.clone())
            .unwrap_or_default()
    }

    pub fn len(&self) -> usize {
        self.by_cwd.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_cwd.is_empty()
    }
}

impl Default for ExpandedPathsMemory {
    fn default() -> Self {
        Self::new(EXPANDED_PATHS_MEMORY_LIMIT)
    }
}

/// `createExpandedPathsMemory(limit)`.
pub fn create_expanded_paths_memory(limit: usize) -> ExpandedPathsMemory {
    ExpandedPathsMemory::new(limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(values: &[&str]) -> HashSet<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn saves_and_restores_per_cwd() {
        let mut memory = create_expanded_paths_memory(EXPANDED_PATHS_MEMORY_LIMIT);
        memory.save("/a", &paths(&["x", "y"]));
        assert_eq!(memory.restore("/a"), paths(&["x", "y"]));
        assert!(memory.restore("/b").is_empty());
    }

    #[test]
    fn an_empty_set_forgets_the_folder() {
        let mut memory = create_expanded_paths_memory(10);
        memory.save("/a", &paths(&["x"]));
        memory.save("/a", &HashSet::new());
        assert!(memory.restore("/a").is_empty());
        assert_eq!(memory.len(), 0);
    }

    #[test]
    fn resaving_moves_the_cwd_to_most_recent() {
        let mut memory = create_expanded_paths_memory(2);
        memory.save("/a", &paths(&["1"]));
        memory.save("/b", &paths(&["2"]));
        memory.save("/a", &paths(&["3"]));
        // Most recent is /a; adding /c evicts /b, not /a.
        memory.save("/c", &paths(&["4"]));
        assert_eq!(memory.restore("/a"), paths(&["3"]));
        assert!(memory.restore("/b").is_empty());
        assert_eq!(memory.restore("/c"), paths(&["4"]));
    }

    #[test]
    fn least_recently_left_is_evicted_first() {
        let mut memory = create_expanded_paths_memory(2);
        memory.save("/a", &paths(&["1"]));
        memory.save("/b", &paths(&["2"]));
        memory.save("/c", &paths(&["3"]));
        assert!(memory.restore("/a").is_empty());
        assert_eq!(memory.restore("/b"), paths(&["2"]));
        assert_eq!(memory.restore("/c"), paths(&["3"]));
    }

    #[test]
    fn restore_returns_a_copy() {
        let mut memory = create_expanded_paths_memory(2);
        memory.save("/a", &paths(&["x"]));
        let mut restored = memory.restore("/a");
        restored.insert("y".into());
        assert_eq!(memory.restore("/a"), paths(&["x"]));
    }
}
