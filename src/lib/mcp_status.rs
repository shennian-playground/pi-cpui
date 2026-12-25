//! Translated from pi-web `lib/mcp-status.ts`: the last known connection state of each
//! `mcp.json` entry, for the status dots of Settings › MCP (ADR 0006).
//!
//! `GET /api/mcp` reads files only and never connects, so what a connection did comes from
//! here: a Test writes its result, and every open session's MCP host writes what it sees, the
//! latest write for the same content winning. A server restart forgets every state, which only
//! shows the servers as untested again.
//!
//! A record is keyed by the file and the name, never the name alone: a project entry may share
//! its name with a global one, and two projects each have their own `.pi/mcp.json`. Each entry
//! holds a record per `configKey` (`mcpConfigKey()`, an HMAC of the entry's canonical JSON) it
//! was recorded for, and only the one for the entry as the file holds it now is shown: an edited
//! entry reads as untested instead of carrying the old entry's result. One record per content,
//! not per entry, because writers can be behind the file: a session syncs `mcp.json` only before
//! its prompts, so an open session still holding the entry as it was before an edit reports a
//! drop or a reconnect of that old content. That report must not replace a Test of the entry as
//! it is now, which the next read would then drop as stale, leaving the row untested.
//!
//! TODO(untranslated): `globalThis` — the source's store is process state, one `StatusStore` per
//! process, shared by the routes and the hosts; the crate passes the store in instead of reaching
//! for it. `McpServerStatus`, `McpSessionState`, `McpHostInactiveInfo` and `McpStatusEntry` live in
//! `lib/api-types.ts` (a shared file, not this line's manifest), so they are defined here for
//! integration to move.
//! TODO(untranslated): `samePath()` (`lib/paths.ts`) is a seam here, as it is across the crate:
//! `crate::lib::paths::same_path(a, b, platform_windows, root_length, normalize)` is the
//! translation, and the caller wires it into `read_inactive_host()`'s callback.

use crate::lib::mcp_config_read::{McpScope, McpServerInfo};

pub const MODULE: &str = "lib/mcp-status.ts";

/// Records held at once; the least recently written goes first.
pub const MCP_STATUS_MAX_RECORDS: usize = 500;
/// Sessions held at once; the least recently written goes first.
pub const MCP_INACTIVE_HOSTS_MAX: usize = 100;

/// `McpSessionState`: how a session's connection is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpSessionState {
    Connecting,
    Connected,
    NeedsAuth,
    Failed,
    Disconnected,
    Conflict,
    NotTrusted,
}

impl McpSessionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connecting => "connecting",
            Self::Connected => "connected",
            Self::NeedsAuth => "needs-auth",
            Self::Failed => "failed",
            Self::Disconnected => "disconnected",
            Self::Conflict => "conflict",
            Self::NotTrusted => "not-trusted",
        }
    }
}

/// `McpTestState`: how a connection test ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpTestState {
    Connected,
    NeedsAuth,
    Failed,
}

impl McpTestState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::NeedsAuth => "needs-auth",
            Self::Failed => "failed",
        }
    }
}

/// `McpServerStatus`: `{ origin: "test" } & McpTestResult`, or `McpSessionStatus`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpServerStatus {
    /// `"test"` or `"session"`.
    pub origin: &'static str,
    pub state: McpSessionState,
    /// Why it failed, as the SDK words it, without the stderr tail; at most 2,000 characters.
    pub error: Option<String>,
    /// The last 2,000 characters a stdio server wrote to stderr, when it did not connect.
    pub stderr: Option<String>,
    /// `not-registered`: the extension that registered a server of this name first.
    pub conflict: Option<String>,
    /// The server did not answer within the test's deadline, and Pi Web stopped the test.
    pub timed_out: bool,
}

impl McpServerStatus {
    /// A test's result, as `recordMcpStatus()` gets it.
    pub fn test(state: McpTestState) -> Self {
        Self {
            origin: "test",
            state: match state {
                McpTestState::Connected => McpSessionState::Connected,
                McpTestState::NeedsAuth => McpSessionState::NeedsAuth,
                McpTestState::Failed => McpSessionState::Failed,
            },
            error: None,
            stderr: None,
            conflict: None,
            timed_out: false,
        }
    }

    /// A session's report, as the MCP host records it.
    pub fn session(state: McpSessionState) -> Self {
        Self {
            origin: "session",
            state,
            error: None,
            stderr: None,
            conflict: None,
            timed_out: false,
        }
    }
}

/// Which entry a status is about: its scope, the file that defines it (as the panel names it),
/// and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpStatusEntry {
    pub scope: McpScope,
    pub source_path: String,
    pub name: String,
}

impl McpStatusEntry {
    pub fn new(scope: McpScope, source_path: &str, name: &str) -> Self {
        Self {
            scope,
            source_path: source_path.to_string(),
            name: name.to_string(),
        }
    }

    /// The same entry as a listed server, so its status can be looked up.
    pub fn of(server: &McpServerInfo) -> Self {
        Self {
            scope: server.scope,
            source_path: server.source_path.clone(),
            name: server.name.clone(),
        }
    }
}

/// `scope\0sourcePath\0name`: a NUL appears in none of them, so the key cannot be ambiguous.
pub fn mcp_status_key(entry: &McpStatusEntry) -> String {
    format!(
        "{}\0{}\0{}",
        entry.scope.as_str(),
        entry.source_path,
        entry.name
    )
}

/// An open session whose MCP host hands no server to the SDK, because the session's `/mcp`
/// command comes from another extension than Pi's built-in MCP extension (which may then connect
/// them its own way). Only a session can tell: it takes loading the extensions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpHostInactiveInfo {
    /// The extension the `/mcp` command comes from.
    pub owner: String,
    /// The session's folder.
    pub cwd: String,
    pub updated_at: u64,
}

/// A held status with the identity of the write, which is what `is_current` and `replace` compare:
/// the source compares the status object itself.
#[derive(Clone, Debug, PartialEq)]
pub struct McpStatusRecord {
    pub id: u64,
    pub status: McpServerStatus,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct EntryRecords {
    key: String,
    /// In write order: what was written again goes last.
    held: Vec<(String, McpStatusRecord)>,
}

/// The status store: the records, the inactive sessions, and who hears about a test's
/// connection.
#[derive(Default)]
pub struct StatusStore {
    /// Entry key, each in write order: what was written again goes last.
    records: Vec<EntryRecords>,
    inactive: Vec<(String, McpHostInactiveInfo)>,
    listeners: Vec<(u64, Box<dyn Fn(&McpStatusEntry, &str)>)>,
    next_listener_id: u64,
    next_id: u64,
}

impl StatusStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn entry(&self, key: &str) -> Option<&EntryRecords> {
        self.records.iter().find(|entry| entry.key == key)
    }

    fn entry_mut(&mut self, key: &str) -> Option<&mut EntryRecords> {
        self.records.iter_mut().find(|entry| entry.key == key)
    }

    fn count(&self) -> usize {
        self.records.iter().map(|entry| entry.held.len()).sum()
    }

    /// Records the last known state of `entry` as it read `config_key`; a later record for the
    /// same entry and content replaces it. A record for other content (a writer behind the file,
    /// or ahead of the listing) is held beside it, and whichever the file holds is shown.
    /// Returns the record's id, which `is_current()`, `forget()` and `replace()` compare.
    pub fn record(
        &mut self,
        entry: &McpStatusEntry,
        config_key: &str,
        status: McpServerStatus,
    ) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        let key = mcp_status_key(entry);
        let mut held: Vec<(String, McpStatusRecord)> = self
            .entry(&key)
            .map(|held| held.held.clone())
            .unwrap_or_default();
        // Written again goes last at both levels, so eviction drops what was written longest
        // ago: the oldest record of the entry written to longest ago.
        held.retain(|(content, _)| content != config_key);
        held.push((
            config_key.to_string(),
            McpStatusRecord {
                id,
                status: status.clone(),
            },
        ));
        self.records.retain(|entry| entry.key != key);
        self.records.push(EntryRecords { key, held });
        while self.count() > MCP_STATUS_MAX_RECORDS {
            let Some(oldest) = self.records.first_mut() else {
                break;
            };
            if !oldest.held.is_empty() {
                oldest.held.remove(0);
            }
            if oldest.held.is_empty() {
                self.records.remove(0);
            }
        }
        if status.origin == "test" && status.state == McpSessionState::Connected {
            let entry = entry.clone();
            for (_, listener) in &self.listeners {
                // One session's host failing never keeps the record from the others:
                // source wraps each call in try/catch.
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    listener(&entry, config_key)
                }));
            }
        }
        id
    }

    /// The status recorded for the entry as the file holds it now, or `None`. Records made for
    /// other content are stale: they are dropped, so a changed entry reads as untested, and still
    /// does once it is changed back.
    pub fn read(&mut self, entry: &McpStatusEntry, config_key: &str) -> Option<McpServerStatus> {
        let key = mcp_status_key(entry);
        let held = self.entry_mut(&key)?;
        let status = held
            .held
            .iter()
            .find(|(content, _)| content == config_key)
            .map(|(_, record)| record.status.clone());
        held.held.retain(|(content, _)| content == config_key);
        if held.held.is_empty() {
            self.records.retain(|entry| entry.key != key);
        }
        status
    }

    /// The listing with each server's current status attached. Records of a file that was read
    /// (`read_files`, the files listed without a problem that hides their servers) whose name the
    /// file no longer defines are dropped, which keeps the map to what the files hold.
    pub fn with_statuses(
        &mut self,
        servers: &mut [McpServerInfo],
        read_files: &[(McpScope, String)],
    ) {
        let listed: Vec<String> = servers.iter().map(mcp_status_key_of).collect();
        let read: Vec<String> = read_files
            .iter()
            .map(|(scope, path)| format!("{}\0{path}\0", scope.as_str()))
            .collect();
        self.records.retain(|entry| {
            let file_key = match entry.key.rfind('\0') {
                Some(position) => entry.key[..=position].to_string(),
                None => String::new(),
            };
            !(read.contains(&file_key) && !listed.contains(&entry.key))
        });
        for server in servers.iter_mut() {
            // Source: `status ? { ...server, status } : server` — no record
            // leaves the server as it was, status included.
            if let Some(status) = self.read(&McpStatusEntry::of(server), &server.config_key) {
                server.status = Some(status);
            }
        }
    }

    /// Whether the record held for `entry` as it read `config_key` is the write `id`: what one
    /// writer wrote and nobody has replaced since.
    pub fn is_current(&self, entry: &McpStatusEntry, config_key: &str, id: u64) -> bool {
        self.entry(&mcp_status_key(entry)).and_then(|held| {
            held.held
                .iter()
                .find(|(content, _)| content == config_key)
                .map(|(_, record)| record.id)
        }) == Some(id)
    }

    /// Drops the record of `entry` as it read `config_key` when it is still the write `id`, the
    /// one the caller wrote: a session's report of something it no longer sees, which nothing
    /// would otherwise replace. A record someone wrote since stays.
    pub fn forget(&mut self, entry: &McpStatusEntry, config_key: &str, id: u64) -> bool {
        if !self.is_current(entry, config_key, id) {
            return false;
        }
        let key = mcp_status_key(entry);
        if let Some(held) = self.entry_mut(&key) {
            held.held.retain(|(content, _)| content != config_key);
            if held.held.is_empty() {
                self.records.retain(|entry| entry.key != key);
            }
        }
        true
    }

    /// Replaces the record of `entry` as it read `config_key` with `next` when it is still the
    /// write `id`, the one the caller wrote: a session amending its own report (a connection it
    /// has closed since). A record someone wrote since stays, and is the latest word.
    pub fn replace(
        &mut self,
        entry: &McpStatusEntry,
        config_key: &str,
        id: u64,
        next: McpServerStatus,
    ) -> bool {
        if !self.is_current(entry, config_key, id) {
            return false;
        }
        self.record(entry, config_key, next);
        true
    }

    /// Drops every record of `entry`, whatever content it was recorded for: what connections
    /// found before a sign-out, which signed-out connections no longer see. The entry then reads
    /// as untested until a test or a session reports.
    pub fn forget_entry(&mut self, entry: &McpStatusEntry) {
        let key = mcp_status_key(entry);
        self.records.retain(|held| held.key != key);
    }

    /// How many records are held.
    pub fn record_count(&self) -> usize {
        self.count()
    }

    /// Forgets every record and inactive session.
    pub fn clear(&mut self) {
        self.records.clear();
        self.inactive.clear();
    }

    /// Calls `listener` whenever a test's `connected` is recorded (a Settings › MCP Test, a
    /// sign-in's connection), with the entry and content it was recorded for. A listener is held
    /// until `unsubscribe` is called.
    pub fn on_test_connected(&mut self, listener: Box<dyn Fn(&McpStatusEntry, &str)>) -> u64 {
        self.next_listener_id += 1;
        let id = self.next_listener_id;
        self.listeners.push((id, listener));
        id
    }

    /// Removes the listener `id` (the unsubscribe `on_test_connected` returned);
    /// ids stay valid as others come and go, like the source's Set delete.
    pub fn unsubscribe_test_connected(&mut self, id: u64) {
        self.listeners.retain(|(held, _)| *held != id);
    }

    /// Listeners held now.
    pub fn test_connected_listener_count(&self) -> usize {
        self.listeners.len()
    }

    /// Records that the session `session_id` connects no server through Pi Web, because its
    /// `/mcp` command is another extension's. Kept while the session is open: its host forgets it
    /// when the session ends, or starts again with Pi's own `/mcp`.
    pub fn record_inactive_host(&mut self, session_id: &str, info: McpHostInactiveInfo) {
        self.inactive.retain(|(id, _)| id != session_id);
        self.inactive.push((session_id.to_string(), info));
        while self.inactive.len() > MCP_INACTIVE_HOSTS_MAX {
            self.inactive.remove(0);
        }
    }

    /// Forgets the session's record; with `info`, only while the record is still that one.
    pub fn forget_inactive_host(&mut self, session_id: &str, info: Option<&McpHostInactiveInfo>) {
        match info {
            None => self.inactive.retain(|(id, _)| id != session_id),
            Some(info) => self
                .inactive
                .retain(|(id, held)| !(id == session_id && held == info)),
        }
    }

    /// The inactive session to tell the panel about: the latest one in `cwd` when it names a
    /// folder that has one, else the latest of any folder, which names its folder.
    pub fn read_inactive_host(
        &self,
        cwd: Option<&str>,
        same_path: &dyn Fn(&str, &str) -> bool,
    ) -> Option<McpHostInactiveInfo> {
        let mut all: Vec<&McpHostInactiveInfo> =
            self.inactive.iter().map(|(_, info)| info).collect();
        all.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        let in_cwd = match cwd {
            Some(cwd) => all.iter().find(|info| same_path(&info.cwd, cwd)).copied(),
            None => None,
        };
        in_cwd.or_else(|| all.first().copied()).cloned()
    }
}

fn mcp_status_key_of(server: &McpServerInfo) -> String {
    format!(
        "{}\0{}\0{}",
        server.scope.as_str(),
        server.source_path,
        server.name
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn entry(name: &str) -> McpStatusEntry {
        McpStatusEntry::new(McpScope::Global, "/agent/mcp.json", name)
    }

    fn project_entry(name: &str) -> McpStatusEntry {
        McpStatusEntry::new(McpScope::Project, "/repo/.pi/mcp.json", name)
    }

    fn server(name: &str, config_key: &str) -> McpServerInfo {
        let mut info = McpServerInfo {
            name: name.to_string(),
            scope: McpScope::Global,
            source_path: "/agent/mcp.json".to_string(),
            config_key: config_key.to_string(),
            enabled: true,
            validated: true,
            invalid_error: None,
            not_an_object: false,
            transport: None,
            exposure: None,
            tool_exposure_count: None,
            description: None,
            command: None,
            args: None,
            cwd: None,
            env_names: Vec::new(),
            url: None,
            header_names: Vec::new(),
            uses_oauth: false,
            auth_provider: None,
            signed_in: None,
            oauth_state_stored: None,
            command_fields: Vec::new(),
            variable_references: Vec::new(),
            web_password_field: None,
            masked: false,
            shadowed_by_project: false,
            replaces_global: false,
            override_keys: None,
            overridden_by_project: false,
            status: None,
        };
        info.status = None;
        info
    }

    #[test]
    fn a_key_names_the_file_and_the_name() {
        assert_eq!(
            mcp_status_key(&entry("docs")),
            "global\0/agent/mcp.json\0docs"
        );
        assert_eq!(
            mcp_status_key(&project_entry("docs")),
            "project\0/repo/.pi/mcp.json\0docs"
        );
        assert_ne!(
            mcp_status_key(&entry("docs")),
            mcp_status_key(&project_entry("docs")),
            "a project entry may share its name with a global one"
        );
        assert_eq!(MCP_STATUS_MAX_RECORDS, 500);
        assert_eq!(MCP_INACTIVE_HOSTS_MAX, 100);
        assert_eq!(McpSessionState::NeedsAuth.as_str(), "needs-auth");
        assert_eq!(McpSessionState::NotTrusted.as_str(), "not-trusted");
        assert_eq!(McpTestState::Connected.as_str(), "connected");
    }

    #[test]
    fn a_record_is_read_only_for_the_content_it_was_made_for() {
        let mut store = StatusStore::new();
        let docs = entry("docs");
        store.record(
            &docs,
            "key-1",
            McpServerStatus::test(McpTestState::Connected),
        );
        assert_eq!(
            store.read(&docs, "key-1"),
            Some(McpServerStatus::test(McpTestState::Connected))
        );
        assert_eq!(
            store.read(&docs, "key-2"),
            None,
            "an edited entry reads as untested"
        );
        assert_eq!(store.record_count(), 0, "the stale record was dropped");
        assert_eq!(
            store.read(&docs, "key-1"),
            None,
            "and still does once it is changed back"
        );
    }

    #[test]
    fn one_content_per_entry_is_shown() {
        let mut store = StatusStore::new();
        let docs = entry("docs");
        let first = store.record(
            &docs,
            "old",
            McpServerStatus::session(McpSessionState::Failed),
        );
        let second = store.record(&docs, "new", McpServerStatus::test(McpTestState::Connected));
        assert_ne!(first, second);
        assert_eq!(
            store.read(&docs, "new"),
            Some(McpServerStatus::test(McpTestState::Connected))
        );
        assert_eq!(
            store.record_count(),
            1,
            "the record for other content is stale and dropped"
        );
    }

    #[test]
    fn the_oldest_write_goes_when_the_store_is_full() {
        let mut store = StatusStore::new();
        for index in 0..MCP_STATUS_MAX_RECORDS {
            store.record(
                &entry(&format!("s{index}")),
                "k",
                McpServerStatus::session(McpSessionState::Connected),
            );
        }
        assert_eq!(store.record_count(), MCP_STATUS_MAX_RECORDS);
        store.record(
            &entry("new"),
            "k",
            McpServerStatus::session(McpSessionState::Connected),
        );
        assert_eq!(store.record_count(), MCP_STATUS_MAX_RECORDS);
        assert_eq!(store.read(&entry("s0"), "k"), None, "the oldest write went");
        assert!(store.read(&entry("new"), "k").is_some());
    }

    #[test]
    fn a_record_is_forgotten_only_while_it_is_the_latest() {
        let mut store = StatusStore::new();
        let docs = entry("docs");
        let mine = store.record(
            &docs,
            "k",
            McpServerStatus::session(McpSessionState::Failed),
        );
        assert!(store.is_current(&docs, "k", mine));
        let theirs = store.record(&docs, "k", McpServerStatus::test(McpTestState::Connected));
        assert!(!store.is_current(&docs, "k", mine));
        assert!(
            !store.forget(&docs, "k", mine),
            "a record someone wrote since stays"
        );
        assert!(store.is_current(&docs, "k", theirs));
        assert!(store.forget(&docs, "k", theirs));
        assert_eq!(store.read(&docs, "k"), None);
    }

    #[test]
    fn a_session_amends_its_own_report_only() {
        let mut store = StatusStore::new();
        let docs = entry("docs");
        let mine = store.record(
            &docs,
            "k",
            McpServerStatus::session(McpSessionState::Connected),
        );
        assert!(store.replace(
            &docs,
            "k",
            mine,
            McpServerStatus::session(McpSessionState::Disconnected)
        ));
        assert_eq!(
            store.read(&docs, "k"),
            Some(McpServerStatus::session(McpSessionState::Disconnected))
        );
        let other = store.record(&docs, "k", McpServerStatus::test(McpTestState::Connected));
        assert!(!store.replace(
            &docs,
            "k",
            mine,
            McpServerStatus::session(McpSessionState::Disconnected)
        ));
        assert!(store.is_current(&docs, "k", other));
    }

    #[test]
    fn a_test_connection_tells_the_listeners() {
        let mut store = StatusStore::new();
        let seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let captured = seen.clone();
        let listener = store.on_test_connected(Box::new(move |entry: &McpStatusEntry, config_key: &str| {
            captured
                .borrow_mut()
                .push(format!("{}@{}", entry.name, config_key));
        }));
        assert_eq!(store.test_connected_listener_count(), 1);
        store.record(
            &entry("docs"),
            "k",
            McpServerStatus::session(McpSessionState::Connected),
        );
        assert!(seen.borrow().is_empty(), "only a test's connection counts");
        store.record(
            &entry("docs"),
            "k",
            McpServerStatus::test(McpTestState::Connected),
        );
        assert_eq!(seen.borrow().as_slice(), ["docs@k".to_string()]);
        store.unsubscribe_test_connected(listener);
        assert_eq!(store.test_connected_listener_count(), 0);
    }

    #[test]
    fn a_listing_carries_its_statuses_and_drops_the_rest() {
        let mut store = StatusStore::new();
        store.record(
            &entry("docs"),
            "k1",
            McpServerStatus::test(McpTestState::Connected),
        );
        store.record(
            &entry("gone"),
            "k1",
            McpServerStatus::test(McpTestState::Failed),
        );
        store.record(
            &project_entry("repo"),
            "k2",
            McpServerStatus::test(McpTestState::Failed),
        );
        let mut servers = vec![server("docs", "k1"), server("docs", "k2")];
        store.with_statuses(
            &mut servers,
            &[(McpScope::Global, "/agent/mcp.json".to_string())],
        );
        assert_eq!(
            servers[0].status,
            Some(McpServerStatus::test(McpTestState::Connected))
        );
        assert_eq!(servers[1].status, None, "another content is untested");
        assert_eq!(
            store.read(&entry("gone"), "k1"),
            None,
            "a file that was read no longer defines it"
        );
        assert!(
            store.read(&project_entry("repo"), "k2").is_some(),
            "a file that was not read keeps its records"
        );
    }

    #[test]
    fn every_record_of_an_entry_can_be_dropped() {
        let mut store = StatusStore::new();
        let docs = entry("docs");
        store.record(&docs, "a", McpServerStatus::test(McpTestState::Failed));
        store.record(&docs, "b", McpServerStatus::test(McpTestState::Failed));
        store.forget_entry(&docs);
        assert_eq!(store.record_count(), 0, "every content is dropped");
        store.record(&docs, "a", McpServerStatus::test(McpTestState::Failed));
        store.clear();
        assert_eq!(store.record_count(), 0, "clear() forgets everything");
    }

    #[test]
    fn the_inactive_session_is_the_latest_one_in_the_folder() {
        let mut store = StatusStore::new();
        store.record_inactive_host(
            "a",
            McpHostInactiveInfo {
                owner: "other".to_string(),
                cwd: "/one".to_string(),
                updated_at: 10,
            },
        );
        store.record_inactive_host(
            "b",
            McpHostInactiveInfo {
                owner: "other".to_string(),
                cwd: "/two".to_string(),
                updated_at: 20,
            },
        );
        let same = |a: &str, b: &str| a == b;
        assert_eq!(
            store.read_inactive_host(Some("/one"), &same).unwrap().cwd,
            "/one"
        );
        assert_eq!(
            store.read_inactive_host(Some("/three"), &same).unwrap().cwd,
            "/two",
            "else the latest of any folder"
        );
        assert_eq!(store.read_inactive_host(None, &same).unwrap().cwd, "/two");
        store.forget_inactive_host(
            "b",
            Some(&McpHostInactiveInfo {
                owner: "other".to_string(),
                cwd: "/two".to_string(),
                updated_at: 20,
            }),
        );
        assert_eq!(store.read_inactive_host(None, &same).unwrap().cwd, "/one");
    }

    #[test]
    fn an_amended_record_keeps_the_newest_word() {
        let mut store = StatusStore::new();
        let docs = entry("docs");
        let mine = store.record(
            &docs,
            "k",
            McpServerStatus::session(McpSessionState::Connecting),
        );
        store.record(&docs, "k", McpServerStatus::test(McpTestState::Failed));
        assert!(!store.replace(
            &docs,
            "k",
            mine,
            McpServerStatus::session(McpSessionState::Failed)
        ));
        assert_eq!(
            store.read(&docs, "k"),
            Some(McpServerStatus::test(McpTestState::Failed))
        );
    }
}

#[cfg(test)]
mod mcp_status_depth_tests {
    //! The store `recordMcpStatus()` / `readMcpStatus()` / `withMcpStatuses()` keep: one record per
    //! entry and content, a stale record dropped on read, the identity checks `isCurrentMcpStatus()`
    //! and friends make, the eviction at the cap, and the inactive-session list.
    use super::*;

    fn entry(name: &str) -> McpStatusEntry {
        McpStatusEntry::new(McpScope::Global, "/agent/mcp.json", name)
    }

    fn project(name: &str) -> McpStatusEntry {
        McpStatusEntry::new(McpScope::Project, "/repo/.pi/mcp.json", name)
    }

    fn server(name: &str, config_key: &str) -> McpServerInfo {
        McpServerInfo {
            name: name.to_string(),
            scope: McpScope::Global,
            source_path: "/agent/mcp.json".to_string(),
            config_key: config_key.to_string(),
            enabled: true,
            validated: true,
            invalid_error: None,
            not_an_object: false,
            transport: None,
            exposure: None,
            tool_exposure_count: None,
            description: None,
            command: None,
            args: None,
            cwd: None,
            env_names: Vec::new(),
            url: None,
            header_names: Vec::new(),
            uses_oauth: false,
            auth_provider: None,
            signed_in: None,
            oauth_state_stored: None,
            command_fields: Vec::new(),
            variable_references: Vec::new(),
            web_password_field: None,
            masked: false,
            shadowed_by_project: false,
            replaces_global: false,
            override_keys: None,
            overridden_by_project: false,
            status: None,
        }
    }

    #[test]
    fn a_key_names_the_file_and_the_name() {
        // `scope\0sourcePath\0name`: the name alone would be ambiguous across files.
        assert_eq!(
            mcp_status_key(&entry("docs")),
            "global\0/agent/mcp.json\0docs"
        );
        assert_ne!(
            mcp_status_key(&entry("docs")),
            mcp_status_key(&project("docs")),
            "two files may define the same name"
        );
    }

    #[test]
    fn a_record_is_read_only_for_the_content_it_was_written_for() {
        let mut store = StatusStore::new();
        let entry = entry("docs");
        store.record(
            &entry,
            "old-key",
            McpServerStatus::test(McpTestState::Connected),
        );
        // Edited since: the record of the old content is stale and dropped, so the row reads
        // untested.
        assert_eq!(store.read(&entry, "new-key"), None);
        assert_eq!(store.record_count(), 0);
        // Even once it is edited back, the record is gone.
        assert_eq!(store.read(&entry, "old-key"), None);
    }

    #[test]
    fn one_record_per_content_is_held_beside_the_others() {
        let mut store = StatusStore::new();
        let docs_entry = entry("docs");
        store.record(&docs_entry, "a", McpServerStatus::test(McpTestState::Connected));
        store.record(&docs_entry, "b", McpServerStatus::test(McpTestState::Failed));
        assert_eq!(store.record_count(), 2);
        // Reading one drops the rest.
        assert_eq!(
            store.read(&docs_entry, "b").unwrap().state,
            McpSessionState::Failed
        );
        assert_eq!(store.record_count(), 1);
        assert_eq!(store.read(&docs_entry, "a"), None);
    }

    #[test]
    fn a_write_is_current_until_someone_writes_again() {
        let mut store = StatusStore::new();
        let entry = entry("docs");
        let first = store.record(&entry, "k", McpServerStatus::test(McpTestState::Connected));
        assert!(store.is_current(&entry, "k", first));
        assert!(!store.forget(&entry, "k", first + 1), "not this write");
        assert!(store.forget(&entry, "k", first));
        assert_eq!(store.record_count(), 0);
        assert!(!store.forget(&entry, "k", first), "already forgotten");

        // A later write replaces the first: a session's older report does not win.
        let first = store.record(&entry, "k", McpServerStatus::test(McpTestState::Connected));
        let second = store.record(
            &entry,
            "k",
            McpServerStatus::session(McpSessionState::Failed),
        );
        assert!(!store.is_current(&entry, "k", first));
        assert!(store.is_current(&entry, "k", second));
        assert!(!store.forget(&entry, "k", first));
        assert_eq!(store.record_count(), 1);
    }

    #[test]
    fn replace_amends_only_the_writers_own_record() {
        let mut store = StatusStore::new();
        let entry = entry("docs");
        let write = store.record(
            &entry,
            "k",
            McpServerStatus::session(McpSessionState::Connecting),
        );
        assert!(store.replace(
            &entry,
            "k",
            write,
            McpServerStatus::session(McpSessionState::Disconnected)
        ));
        assert_eq!(
            store.read(&entry, "k").unwrap().state,
            McpSessionState::Disconnected
        );
        // Someone wrote since: the amendment is refused and the newer record stays.
        let first = store.record(
            &entry,
            "k",
            McpServerStatus::session(McpSessionState::Connecting),
        );
        store.record(
            &entry,
            "k",
            McpServerStatus::session(McpSessionState::Failed),
        );
        assert!(!store.replace(
            &entry,
            "k",
            first,
            McpServerStatus::session(McpSessionState::Disconnected)
        ));
        assert_eq!(
            store.read(&entry, "k").unwrap().state,
            McpSessionState::Failed
        );
    }

    #[test]
    fn forget_entry_drops_every_content_of_it() {
        let mut store = StatusStore::new();
        let docs_entry = entry("docs");
        store.record(&docs_entry, "a", McpServerStatus::test(McpTestState::Connected));
        store.record(&docs_entry, "b", McpServerStatus::test(McpTestState::Connected));
        let other = entry("other");
        store.record(&other, "a", McpServerStatus::test(McpTestState::Connected));
        store.forget_entry(&docs_entry);
        assert_eq!(store.record_count(), 1);
        assert!(store.read(&other, "a").is_some());
    }

    #[test]
    fn the_oldest_record_goes_past_the_cap() {
        let mut store = StatusStore::new();
        let entry = entry("docs");
        for index in 0..(MCP_STATUS_MAX_RECORDS + 2) {
            store.record(
                &entry,
                &format!("k{index}"),
                McpServerStatus::test(McpTestState::Connected),
            );
        }
        assert_eq!(store.record_count(), MCP_STATUS_MAX_RECORDS);
        // The two oldest contents went; the newest is there.
        assert!(store
            .entry(&mcp_status_key(&entry))
            .unwrap()
            .held
            .iter()
            .all(|(content, _)| content != "k0" && content != "k1"));
        assert!(store.is_current(
            &entry,
            &format!("k{}", MCP_STATUS_MAX_RECORDS + 1),
            store
                .entry(&mcp_status_key(&entry))
                .unwrap()
                .held
                .last()
                .unwrap()
                .1
                .id
        ));
    }

    #[test]
    fn a_listing_carries_the_status_of_the_content_it_holds() {
        let mut store = StatusStore::new();
        let mut servers = vec![server("docs", "k1")];
        store.record(
            &McpStatusEntry::of(&servers[0]),
            "k1",
            McpServerStatus::test(McpTestState::Connected),
        );
        // A record for another content is dropped, and the row reads untested.
        store.record(
            &McpStatusEntry::of(&servers[0]),
            "k0",
            McpServerStatus::test(McpTestState::Failed),
        );
        store.with_statuses(
            &mut servers,
            &[(McpScope::Global, "/agent/mcp.json".to_string())],
        );
        assert_eq!(
            servers[0].status.as_ref().unwrap().state,
            McpSessionState::Connected
        );
        // A name the read file no longer defines loses its record.
        let gone = McpStatusEntry::new(McpScope::Global, "/agent/mcp.json", "gone");
        store.record(&gone, "k", McpServerStatus::test(McpTestState::Connected));
        assert_eq!(store.record_count(), 2);
        store.with_statuses(
            &mut servers,
            &[(McpScope::Global, "/agent/mcp.json".to_string())],
        );
        assert!(store.entry(&mcp_status_key(&gone)).is_none());
        // A file that was not read keeps its records, whatever the listing holds.
        let unread = McpStatusEntry::new(McpScope::Project, "/repo/.pi/mcp.json", "x");
        store.record(&unread, "k", McpServerStatus::test(McpTestState::Connected));
        store.with_statuses(
            &mut servers,
            &[(McpScope::Global, "/agent/mcp.json".to_string())],
        );
        assert!(store.entry(&mcp_status_key(&unread)).is_some());
    }

    #[test]
    fn an_inactive_session_is_the_latest_in_its_folder_or_the_latest_anywhere() {
        let mut store = StatusStore::new();
        let same = |a: &str, b: &str| a == b;
        store.record_inactive_host(
            "s1",
            McpHostInactiveInfo {
                owner: "other".to_string(),
                cwd: "/repo/a".to_string(),
                updated_at: 10,
            },
        );
        store.record_inactive_host(
            "s2",
            McpHostInactiveInfo {
                owner: "other".to_string(),
                cwd: "/repo/b".to_string(),
                updated_at: 20,
            },
        );
        // The folder named wins, even when another folder is newer.
        assert_eq!(
            store
                .read_inactive_host(Some("/repo/a"), &same)
                .unwrap()
                .cwd,
            "/repo/a"
        );
        // A folder without a record falls back to the latest anywhere.
        assert_eq!(
            store
                .read_inactive_host(Some("/repo/c"), &same)
                .unwrap()
                .cwd,
            "/repo/b"
        );
        // No folder: the latest anywhere.
        assert_eq!(
            store.read_inactive_host(None, &same).unwrap().cwd,
            "/repo/b"
        );
        // The same session written again moves to the end.
        store.record_inactive_host(
            "s1",
            McpHostInactiveInfo {
                owner: "other".to_string(),
                cwd: "/repo/a".to_string(),
                updated_at: 30,
            },
        );
        assert_eq!(
            store.read_inactive_host(None, &same).unwrap().cwd,
            "/repo/a"
        );
        // Forgotten with its info: only while it is still that record.
        store.forget_inactive_host(
            "s1",
            Some(&McpHostInactiveInfo {
                owner: "other".to_string(),
                cwd: "/repo/a".to_string(),
                updated_at: 10,
            }),
        );
        assert!(store.read_inactive_host(Some("/repo/a"), &same).is_some());
        store.forget_inactive_host(
            "s1",
            Some(&McpHostInactiveInfo {
                owner: "other".to_string(),
                cwd: "/repo/a".to_string(),
                updated_at: 30,
            }),
        );
        assert_eq!(store.read_inactive_host(Some("/repo/a"), &same).unwrap().cwd, "/repo/b");
    }

    #[test]
    fn a_test_that_connects_tells_the_listeners() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let mut store = StatusStore::new();
        let heard: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let sink = heard.clone();
        let index = store.on_test_connected(Box::new(move |entry, config_key| {
            sink.borrow_mut()
                .push((entry.name.clone(), config_key.to_string()));
        }));
        assert_eq!(store.test_connected_listener_count(), 1);
        let entry = entry("docs");
        // A session's report and a failed test say nothing about connecting.
        store.record(
            &entry,
            "k",
            McpServerStatus::session(McpSessionState::Connected),
        );
        store.record(&entry, "k", McpServerStatus::test(McpTestState::Failed));
        assert!(heard.borrow().is_empty());
        store.record(&entry, "k", McpServerStatus::test(McpTestState::Connected));
        assert_eq!(
            heard.borrow().as_slice(),
            &[("docs".to_string(), "k".to_string())]
        );
        store.unsubscribe_test_connected(index);
        assert_eq!(store.test_connected_listener_count(), 0);
        store.record(&entry, "k2", McpServerStatus::test(McpTestState::Connected));
        assert_eq!(heard.borrow().len(), 1);
    }
}

#[cfg(test)]
mod mcp_status_depth2_tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn entry(name: &str) -> McpStatusEntry {
        McpStatusEntry::new(McpScope::Global, "/agent/mcp.json", name)
    }

    #[test]
    fn a_panicking_listener_never_keeps_the_record_from_the_others() {
        let mut store = StatusStore::new();
        store.on_test_connected(Box::new(|_, _| panic!("host failed")));
        let seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let captured = seen.clone();
        store.on_test_connected(Box::new(move |entry: &McpStatusEntry, _| {
            captured.borrow_mut().push(entry.name.clone());
        }));
        store.record(&entry("docs"), "k", McpServerStatus::test(McpTestState::Connected));
        assert_eq!(seen.borrow().as_slice(), ["docs".to_string()]);
        assert_eq!(store.record_count(), 1);
    }

    #[test]
    fn unsubscribe_ids_survive_other_listeners_leaving() {
        let mut store = StatusStore::new();
        let first = store.on_test_connected(Box::new(|_, _| {}));
        let second = store.on_test_connected(Box::new(|_, _| {}));
        store.unsubscribe_test_connected(first);
        assert_eq!(store.test_connected_listener_count(), 1);
        store.unsubscribe_test_connected(second);
        assert_eq!(store.test_connected_listener_count(), 0);
        // Unsubscribing twice is a no-op, like Set.delete.
        store.unsubscribe_test_connected(second);
        assert_eq!(store.test_connected_listener_count(), 0);
    }
}
