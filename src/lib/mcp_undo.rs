//! Translated from pi-web `lib/mcp-undo.ts`: what Settings › MCP's Undo needs after a Remove
//! (ADR 0006: "Remove is undoable for 60 seconds; the removed entry is held server-side and
//! never sent back to the browser").
//!
//! A removed entry may hold literal secrets, so it stays in this process's memory, keyed by a
//! random token, and only the token reaches the browser. A server restart drops the store, which
//! only ends the undo early.
//!
//! TODO(untranslated): `randomUUID()` — the token comes in (`hold_removed_entry()` takes it), so
//! the crate needs no UUID generator.
//! TODO(untranslated): `setTimeout()`/`clearTimeout()` — a held removal expires by the clock at
//! `take()`, and `RemovalStore` drops a record once its token is taken, so no timer is needed;
//! `heldRemovalCount()` is `count()`.

use crate::lib::mcp_config_read::McpScope;
use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/mcp-undo.ts";

pub const MCP_UNDO_TTL_MS: u64 = 60_000;
/// Removals held at once; the oldest goes first. Bounded by how fast anyone removes servers.
pub const MCP_UNDO_MAX_RECORDS: usize = 100;

/// A removed `mcpServers` entry and where it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct McpRemovedEntry {
    pub scope: McpScope,
    pub name: String,
    /// The configured path it was removed from, as the panel shows it.
    pub path: String,
    /// The project folder, for a project entry; undo checks its trust again.
    pub cwd: Option<String>,
    /// The raw entry, literal values included. Never serialized.
    pub entry: ConfigValue,
    /// Its position among the file's entries, so undo puts it back where it stood.
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct McpHeldRemoval {
    pub removal: McpRemovedEntry,
    pub token: String,
    /// When the hold ends, in this process's clock.
    pub expires_at: u64,
}

/// The removals a process holds, oldest first, with the time they expire.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemovalStore {
    records: Vec<McpHeldRemoval>,
}

impl RemovalStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// How many removals are held.
    pub fn count(&self) -> usize {
        self.records.len()
    }

    /// Puts a removal in the store, dropping the oldest while it is full.
    pub fn hold(&mut self, removal: McpHeldRemoval) {
        while self.records.len() >= MCP_UNDO_MAX_RECORDS {
            self.records.remove(0);
        }
        self.records.push(removal);
    }

    /// The removal a token holds, or `None` when the token is unknown or expired.
    pub fn get(&self, token: &str) -> Option<&McpHeldRemoval> {
        self.records.iter().find(|record| record.token == token)
    }

    /// Takes the removal a token holds, once: a second undo of the same token, an expired one, or
    /// an unknown one gets `None`. A caller whose restore fails hands it back with `put_back()`.
    pub fn take(&mut self, token: &str, now: u64) -> Option<McpHeldRemoval> {
        let position = self
            .records
            .iter()
            .position(|record| record.token == token)?;
        let record = self.records.remove(position);
        if record.expires_at > now {
            Some(record)
        } else {
            None
        }
    }

    /// Puts back a removal a failed undo took, for the time it had left.
    pub fn put_back(&mut self, removal: McpHeldRemoval, now: u64) {
        if removal.expires_at <= now
            || self
                .records
                .iter()
                .any(|record| record.token == removal.token)
        {
            return;
        }
        self.hold(removal);
    }
}

/// Holds a removed entry for `ttl_ms` and returns the token that can undo it. `token` is
/// `randomUUID()`'s.
pub fn hold_removed_entry(
    store: &mut RemovalStore,
    removed: McpRemovedEntry,
    token: String,
    now: u64,
    ttl_ms: u64,
) -> (String, u64) {
    let expires_at = now + ttl_ms;
    store.hold(McpHeldRemoval {
        removal: removed,
        token: token.clone(),
        expires_at,
    });
    (token, expires_at)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn removed(name: &str, index: usize) -> McpRemovedEntry {
        McpRemovedEntry {
            scope: McpScope::Global,
            name: name.to_string(),
            path: "/agent/mcp.json".to_string(),
            cwd: None,
            entry: ConfigValue::object(vec![("command", ConfigValue::String("npx".to_string()))]),
            index,
        }
    }

    #[test]
    fn the_limits_are_the_sources() {
        assert_eq!(MCP_UNDO_TTL_MS, 60_000);
        assert_eq!(MCP_UNDO_MAX_RECORDS, 100);
    }

    #[test]
    fn a_held_entry_comes_back_once() {
        let mut store = RemovalStore::new();
        let (token, expires_at) = hold_removed_entry(
            &mut store,
            removed("docs", 1),
            "token-1".to_string(),
            1_000,
            MCP_UNDO_TTL_MS,
        );
        assert_eq!(token, "token-1");
        assert_eq!(expires_at, 61_000);
        assert_eq!(store.count(), 1);
        let taken = store.take("token-1", 1_500).unwrap();
        assert_eq!(taken.removal.name, "docs");
        assert_eq!(taken.removal.index, 1);
        assert_eq!(store.count(), 0);
        assert_eq!(store.take("token-1", 1_500), None, "an undo works once");
        assert_eq!(store.take("unknown", 1_500), None);
    }

    #[test]
    fn an_expired_hold_is_gone() {
        let mut store = RemovalStore::new();
        hold_removed_entry(&mut store, removed("docs", 0), "t".to_string(), 1_000, 500);
        assert_eq!(
            store.take("t", 1_500),
            None,
            "the hold ends at its deadline"
        );
        assert_eq!(store.count(), 0, "the expired record is dropped");
    }

    #[test]
    fn a_failed_undo_puts_the_removal_back() {
        let mut store = RemovalStore::new();
        hold_removed_entry(
            &mut store,
            removed("docs", 0),
            "t".to_string(),
            1_000,
            MCP_UNDO_TTL_MS,
        );
        let taken = store.take("t", 1_100).unwrap();
        store.put_back(taken.clone(), 1_200);
        assert_eq!(store.count(), 1);
        assert_eq!(store.take("t", 1_300), Some(taken.clone()));
        // Expired: not put back.
        store.put_back(taken.clone(), 100_000);
        assert_eq!(store.count(), 0);
        // Already held: not put back twice.
        store.hold(taken.clone());
        store.put_back(taken, 1_300);
        assert_eq!(store.count(), 1);
    }

    #[test]
    fn the_oldest_hold_goes_when_the_store_is_full() {
        let mut store = RemovalStore::new();
        for index in 0..MCP_UNDO_MAX_RECORDS {
            hold_removed_entry(
                &mut store,
                removed(&format!("s{index}"), index),
                format!("t{index}"),
                0,
                MCP_UNDO_TTL_MS,
            );
        }
        assert_eq!(store.count(), MCP_UNDO_MAX_RECORDS);
        hold_removed_entry(
            &mut store,
            removed("new", 0),
            "new".to_string(),
            0,
            MCP_UNDO_TTL_MS,
        );
        assert_eq!(store.count(), MCP_UNDO_MAX_RECORDS);
        assert_eq!(store.get("t0"), None, "the oldest went");
        assert_eq!(store.get("new").unwrap().removal.name, "new");
    }
}
