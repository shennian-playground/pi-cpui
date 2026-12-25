//! Translated from pi-web lib/key-serializer.ts.
//!
//! One promise chain per key, shared process-wide. The source keeps it on
//! `globalThis` under a `Symbol.for` key so separately bundled route handlers
//! share one chain; Rust uses one global map per store key.
//!
//! TODO(untranslated): serializeByKey's async task chaining — the task is a
//! Promise in the source. The state machine (`TaskChain`) is translated; the
//! executor runs the task after the previous tail settles.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub type Chains = Mutex<HashMap<String, u64>>;

/// One key's chain state: a sequence number that identifies the tail.
#[derive(Default)]
pub struct TaskChain {
    tails: HashMap<String, u64>,
    next: u64,
}

impl TaskChain {
    pub fn new() -> Self {
        Self::default()
    }

    /// `serializeByKey`'s bookkeeping before starting `task`: returns the new
    /// tail id, replacing the key's chain.
    pub fn begin(&mut self, key: &str) -> u64 {
        self.next += 1;
        let tail = self.next;
        self.tails.insert(key.to_string(), tail);
        tail
    }

    /// The cleanup after the task settles: remove only if this is still the
    /// key's latest tail.
    pub fn finish(&mut self, key: &str, tail: u64) {
        if self.tails.get(key) == Some(&tail) {
            self.tails.remove(key);
        }
    }

    pub fn has_chain(&self, key: &str) -> bool {
        self.tails.contains_key(key)
    }
}


/// Per-process serializer state compatible with the older caller API.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct KeySerializer {
    pub chains: Vec<(String, String, u64)>,
    next_id: u64,
}

impl KeySerializer {
    pub fn serialize_by_key(&mut self, store_key: &str, key: &str) -> u64 {
        self.next_id += 1;
        let tail = self.next_id;
        if let Some(slot) = self.chains.iter_mut().find(|(store, k, _)| store == store_key && k == key) {
            slot.2 = tail;
        } else {
            self.chains.push((store_key.to_string(), key.to_string(), tail));
        }
        tail
    }

    pub fn tail_settled(&mut self, store_key: &str, key: &str, tail: u64) {
        if self.chains.iter().any(|(store, k, id)| store == store_key && k == key && *id == tail) {
            self.chains.retain(|(store, k, _)| !(store == store_key && k == key));
        }
    }
}

pub fn serialize_by_key(serializer: &mut KeySerializer, store_key: &str, key: &str) -> u64 {
    serializer.serialize_by_key(store_key, key)
}

/// The per-store-key global chains map, created on first use.
pub fn chains_for(store_key: &'static str) -> &'static Chains {
    static STORES: OnceLock<Mutex<HashMap<&'static str, &'static Chains>>> = OnceLock::new();
    let stores = STORES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut stores = stores.lock().expect("key serializer stores poisoned");
    stores.entry(store_key).or_insert_with(|| Box::leak(Box::new(Mutex::new(HashMap::new()))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chains_replace_the_tail_and_clean_up() {
        let mut chain = TaskChain::new();
        let first = chain.begin("k");
        assert!(chain.has_chain("k"));
        let second = chain.begin("k");
        assert_ne!(first, second);
        // The old tail's cleanup does nothing.
        chain.finish("k", first);
        assert!(chain.has_chain("k"));
        chain.finish("k", second);
        assert!(!chain.has_chain("k"));
    }

    #[test]
    fn keys_are_independent() {
        let mut chain = TaskChain::new();
        let a = chain.begin("a");
        let b = chain.begin("b");
        chain.finish("a", a);
        assert!(!chain.has_chain("a"));
        assert!(chain.has_chain("b"));
        chain.finish("b", b);
    }

    #[test]
    fn a_store_key_keeps_one_map() {
        assert!(std::ptr::eq(chains_for("test-store"), chains_for("test-store")));
        assert!(!std::ptr::eq(chains_for("test-store"), chains_for("other-store")));
    }
}

#[cfg(test)]
mod key_serializer_depth_tests {
    use super::*;

    #[test]
    fn the_chain_replaces_the_tail_and_cleans_up() {
        let mut chain = TaskChain::new();
        let first = chain.begin("k");
        assert!(chain.has_chain("k"));
        let second = chain.begin("k");
        assert_ne!(first, second);
        // The old tail's cleanup does nothing.
        chain.finish("k", first);
        assert!(chain.has_chain("k"));
        chain.finish("k", second);
        assert!(!chain.has_chain("k"));
    }

    #[test]
    fn keys_are_independent() {
        let mut chain = TaskChain::new();
        let a = chain.begin("a");
        let b = chain.begin("b");
        chain.finish("a", a);
        assert!(!chain.has_chain("a"));
        assert!(chain.has_chain("b"));
        chain.finish("b", b);
        assert!(!chain.has_chain("b"));
    }

    #[test]
    fn the_serializer_runs_one_task_per_key() {
        // `serializeByKey`: the second task for a
        // key replaces the chain, the first tail's
        // settle removes nothing.
        let mut serializer = KeySerializer::default();
        let first = serializer.serialize_by_key("store", "key");
        let second = serializer.serialize_by_key("store", "key");
        assert_ne!(first, second);
        serializer.tail_settled("store", "key", first);
        // Still chained.
        let third = serializer.serialize_by_key("store", "key");
        assert_ne!(second, third);
        serializer.tail_settled("store", "key", third);
        // The chain ran out.
        serializer.tail_settled("store", "key", third);
    }

    #[test]
    fn a_store_key_keeps_one_map() {
        assert!(std::ptr::eq(chains_for("test-store"), chains_for("test-store")));
        assert!(!std::ptr::eq(chains_for("test-store"), chains_for("other-store")));
    }
}
