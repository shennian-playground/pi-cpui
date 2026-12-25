//! Translated from pi-web lib/debug-snapshot.ts.
//!
//! What `GET /api/agent/debug` answers: the server's registries as counts,
//! states and times, with `sessionId`'s detail. Synchronous and read-only.
//!
//! TODO(untranslated): the registry getters (`getRpcSessionDebugSnapshots`,
//! `listAgentEventStreams`, `subagentDebugSnapshot`, `countFileWatches`,
//! `listPageStreams`, `getTerminalStats`, `listSessionLivenessProviders`,
//! `process.uptime()`) read Next.js/pi host state. `build_debug_snapshot`
//! takes their already-read values so the assembly stays pure and testable.

use std::collections::{HashMap, HashSet};

use crate::lib::debug_types::*;

/// `read(source, fallback)`: a throwing source reads as the fallback.
pub fn read_or<T>(source: impl FnOnce() -> T, fallback: T) -> T {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(source)) {
        Ok(value) => value,
        Err(_) => fallback,
    }
}

/// A wrapper entry as the RPC manager exposes it for the debug panel.
#[derive(Clone, Debug, PartialEq)]
pub struct RpcSessionDebugEntry {
    pub snapshot: DebugWrapperSnapshot,
    pub session_file: Option<String>,
    pub mcp: Option<DebugMcpHost>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugRegisteredProvider {
    pub session_id: String,
    pub session_file: Option<String>,
    pub provider: DebugLivenessProvider,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugSessionStream {
    pub stream: DebugEventStream,
    pub session_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageStreamKind {
    Terminal,
    FileWatch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugPageStream {
    pub holder: Option<String>,
    pub address: Option<String>,
    pub client: Option<String>,
    pub kind: PageStreamKind,
}

/// Everything `buildDebugSnapshot` reads, captured before assembly.
#[derive(Clone, Debug, Default)]
pub struct DebugSnapshotInputs {
    pub now: u64,
    pub uptime_ms: u64,
    pub idle_timeout_ms: u64,
    pub heartbeat_ms: u64,
    pub wrappers: Vec<RpcSessionDebugEntry>,
    pub starting: Vec<String>,
    /// Registered providers (the summary never asks them whether they are active).
    pub registered_providers: Vec<DebugRegisteredProvider>,
    /// Providers for the requested session's detail (asked whether active).
    pub session_providers: Option<Vec<DebugRegisteredProvider>>,
    pub streams: Vec<DebugSessionStream>,
    pub subagent_ids: HashSet<String>,
    pub page_streams: Vec<DebugPageStream>,
    pub agent_total: usize,
    pub file_watches: u32,
    pub terminals: DebugTerminalStats,
    pub lifecycles: HashMap<String, DebugSessionLifecycle>,
    /// `sessionId`'s detail inputs.
    pub subagent_runs: Vec<DebugSubagentRun>,
    pub subagent_notifications: Vec<DebugParentNotification>,
    pub subagent_active: bool,
}

/// `toEventStream`: field by field, so a row never carries more than the
/// contract names.
pub fn to_event_stream(stream: &DebugEventStream) -> DebugEventStream {
    DebugEventStream {
        holder: stream.holder.clone(),
        address: stream.address.clone(),
        client: stream.client.clone(),
        opened_at: stream.opened_at,
        connected_at: stream.connected_at,
        last_write_at: stream.last_write_at,
        dropped_events: stream.dropped_events,
        queued_bytes: stream.queued_bytes,
    }
}

/// `countBy(rows, key)`.
pub fn count_by<T>(rows: &[T], key: impl Fn(&T) -> String) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for row in rows {
        *counts.entry(key(row)).or_insert(0) += 1;
    }
    counts
}

fn build_detail(
    session_id: &str,
    entry: Option<&RpcSessionDebugEntry>,
    starting: &[String],
    streams: &[DebugSessionStream],
    inputs: &DebugSnapshotInputs,
) -> DebugSessionDetail {
    let providers = inputs.session_providers.as_ref().map(|providers| {
        providers
            .iter()
            .filter(|registered| {
                registered.session_id == session_id
                    || (entry.and_then(|entry| entry.session_file.as_deref()).is_some()
                        && registered.session_file.as_deref() == entry.and_then(|entry| entry.session_file.as_deref()))
            })
            .map(|registered| registered.provider.clone())
            .collect()
    });
    DebugSessionDetail {
        session_id: session_id.to_string(),
        wrapper: entry.map(|entry| entry.snapshot.clone()),
        lifecycle: inputs.lifecycles.get(session_id).cloned(),
        starting: starting.iter().any(|id| id == session_id),
        providers,
        event_streams: streams
            .iter()
            .filter(|stream| stream.session_id == session_id)
            .map(|stream| to_event_stream(&stream.stream))
            .collect(),
        subagents: DebugSubagentsDetail {
            active: inputs.subagent_active,
            runs: inputs.subagent_runs.clone(),
            notifications: inputs.subagent_notifications.clone(),
        },
        mcp: entry.and_then(|entry| entry.mcp.clone()),
    }
}

/// The assembled snapshot, corresponding to `buildDebugSnapshot(session_id, now)`.
pub fn build_debug_snapshot(session_id: Option<&str>, inputs: &DebugSnapshotInputs) -> DebugSnapshotResponse {
    let now = inputs.now;
    let mut wrapper_by_id: HashMap<String, &RpcSessionDebugEntry> = HashMap::new();
    for entry in &inputs.wrappers {
        wrapper_by_id.entry(entry.snapshot.session_id.clone()).or_insert(entry);
    }
    let streams_by_session = count_by(&inputs.streams, |stream| stream.session_id.clone());

    let mut ids: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for entry in &inputs.wrappers {
        let id = &entry.snapshot.session_id;
        if seen.insert(id.clone()) {
            ids.push(id.clone());
        }
    }
    for stream in &inputs.streams {
        if seen.insert(stream.session_id.clone()) {
            ids.push(stream.session_id.clone());
        }
    }

    let sessions: Vec<DebugSessionSummary> = ids
        .iter()
        .map(|id| {
            let entry = wrapper_by_id.get(id).copied();
            let snapshot = entry.map(|entry| &entry.snapshot);
            let session_file = entry.and_then(|entry| entry.session_file.as_deref());
            let state = match snapshot.map(|snapshot| snapshot.state) {
                Some(WrapperState::Alive) => DebugSessionState::Alive,
                Some(WrapperState::Closing) => DebugSessionState::Closing,
                None => DebugSessionState::None,
            };
            let providers = inputs
                .registered_providers
                .iter()
                .filter(|provider| {
                    provider.session_id == *id
                        || (session_file.is_some() && provider.session_file.as_deref() == session_file)
                })
                .count() as u32;
            DebugSessionSummary {
                session_id: id.clone(),
                state,
                running: snapshot.map(|snapshot| snapshot.run.running).unwrap_or(false),
                awaiting_input: snapshot.map(|snapshot| snapshot.awaiting_input).unwrap_or(false),
                subagent: snapshot.map(|snapshot| snapshot.subagent).unwrap_or(false)
                    || inputs.subagent_ids.contains(id),
                event_streams: streams_by_session.get(id).copied().unwrap_or(0),
                providers,
                next_idle_check_at: snapshot.and_then(|snapshot| snapshot.idle.next_check_at),
                forced_by_stop: snapshot.map(|snapshot| snapshot.idle.forced_by_stop).unwrap_or(false),
                starts: inputs.lifecycles.get(id).map(|lifecycle| lifecycle.starts).unwrap_or(0),
            }
        })
        .collect();

    // Each page with its streams of every kind, labelled by the first one's request.
    let mut pages: Vec<DebugServerPage> = Vec::new();
    let mut page_index: HashMap<Option<String>, usize> = HashMap::new();
    let mut count_for = |holder: &Option<String>, address: &Option<String>, client: &Option<String>, kind: &str| {
        let index = match page_index.get(holder) {
            Some(index) => *index,
            None => {
                let index = pages.len();
                pages.push(DebugServerPage {
                    holder: holder.clone(),
                    address: address.clone(),
                    client: client.clone(),
                    agent: 0,
                    terminal: 0,
                    file_watch: 0,
                });
                page_index.insert(holder.clone(), index);
                index
            }
        };
        let page = &mut pages[index];
        match kind {
            "agent" => page.agent += 1,
            "terminal" => page.terminal += 1,
            _ => page.file_watch += 1,
        }
    };
    for stream in &inputs.streams {
        count_for(
            &stream.stream.holder,
            &stream.stream.address,
            &stream.stream.client,
            "agent",
        );
    }
    for stream in &inputs.page_streams {
        count_for(
            &stream.holder,
            &stream.address,
            &stream.client,
            if stream.kind == PageStreamKind::Terminal { "terminal" } else { "file_watch" },
        );
    }
    drop(count_for);

    let agent_total = inputs.agent_total as u32;
    let server = DebugServerGlobal {
        started_at: now.saturating_sub(inputs.uptime_ms),
        idle_timeout_ms: inputs.idle_timeout_ms,
        heartbeat_ms: inputs.heartbeat_ms,
        wrappers: DebugWrapperCounts {
            alive: inputs
                .wrappers
                .iter()
                .filter(|entry| entry.snapshot.state == WrapperState::Alive)
                .count() as u32,
            closing: inputs
                .wrappers
                .iter()
                .filter(|entry| entry.snapshot.state == WrapperState::Closing)
                .count() as u32,
            starting: inputs.starting.len() as u32,
        },
        event_streams: DebugEventStreamTotals { total: agent_total },
        // The counters, not the page list: they also hold streams without a page id.
        sse_total: agent_total + inputs.terminals.listeners + inputs.file_watches,
        pages,
        file_watches: inputs.file_watches,
        terminals: inputs.terminals.clone(),
    };

    let session = session_id.map(|session_id| {
        build_detail(
            session_id,
            wrapper_by_id.get(session_id).copied(),
            &inputs.starting,
            &inputs.streams,
            inputs,
        )
    });

    DebugSnapshotResponse { now, server, sessions, session }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrapper(id: &str, state: WrapperState, running: bool) -> RpcSessionDebugEntry {
        RpcSessionDebugEntry {
            snapshot: DebugWrapperSnapshot {
                session_id: id.into(),
                state,
                stale: false,
                subagent: false,
                chat_only: false,
                created_at: Some(1),
                started_at: Some(2),
                closing_at: None,
                extensions: ExtensionsState::Bound,
                run: DebugWrapperRun {
                    running,
                    streaming: false,
                    prompt_running: false,
                    pending_prompts: 0,
                    bash_running: false,
                    compacting: false,
                    retrying: false,
                    queued_messages: 0,
                    waiting_for_mcp: false,
                    running_tools: 0,
                    mutating_commands: 0,
                    replacement: None,
                },
                idle: DebugWrapperIdle { timeout_ms: 0, next_check_at: None, last_reset_at: None, forced_by_stop: false },
                awaiting_input: false,
                pending_ui_requests: 0,
                custom_uis: 0,
                event_listeners: 0,
                last_event: None,
                last_command: None,
            },
            session_file: Some(format!("/sessions/{id}.jsonl")),
            mcp: None,
        }
    }

    fn stream(id: &str, holder: Option<&str>) -> DebugSessionStream {
        DebugSessionStream {
            stream: DebugEventStream {
                holder: holder.map(str::to_string),
                address: Some("127.0.0.1".into()),
                client: Some("Chrome · Linux".into()),
                opened_at: 10,
                connected_at: Some(11),
                last_write_at: None,
                dropped_events: 0,
                queued_bytes: 0,
            },
            session_id: id.into(),
        }
    }

    fn terminals() -> DebugTerminalStats {
        DebugTerminalStats { count: 1, listeners: 2, detached: 0, exited: 0, next_cleanup_at: None }
    }

    fn inputs() -> DebugSnapshotInputs {
        DebugSnapshotInputs {
            now: 1_000_000,
            uptime_ms: 5_000,
            idle_timeout_ms: 60_000,
            heartbeat_ms: 15_000,
            wrappers: vec![wrapper("a", WrapperState::Alive, true), wrapper("b", WrapperState::Closing, false)],
            starting: vec!["c".into()],
            registered_providers: vec![DebugRegisteredProvider {
                session_id: "a".into(),
                session_file: Some("/sessions/a.jsonl".into()),
                provider: DebugLivenessProvider { name: "ext".into(), active: LivenessActive::Active(true), by_file: false },
            }],
            session_providers: None,
            streams: vec![stream("a", Some("page1")), stream("b", Some("page1"))],
            subagent_ids: HashSet::new(),
            page_streams: vec![DebugPageStream {
                holder: Some("page1".into()),
                address: Some("127.0.0.1".into()),
                client: Some("Chrome · Linux".into()),
                kind: PageStreamKind::Terminal,
            }],
            agent_total: 2,
            file_watches: 3,
            terminals: terminals(),
            lifecycles: {
                let mut map = HashMap::new();
                map.insert("a".to_string(), DebugSessionLifecycle {
                    starts: 2,
                    first_started_at: 1,
                    last_started_at: 2,
                    last_closed_at: None,
                });
                map
            },
            subagent_runs: vec![],
            subagent_notifications: vec![],
            subagent_active: false,
        }
    }

    #[test]
    fn empty_snapshot_has_no_sessions_or_detail() {
        let response = build_debug_snapshot(None, &DebugSnapshotInputs::default());
        assert!(response.sessions.is_empty());
        assert!(response.session.is_none());
        assert!(response.server.pages.is_empty());
        assert_eq!(response.server.wrappers.starting, 0);
        assert_eq!(response.server.sse_total, 0);
    }

    #[test]
    fn sessions_union_wrappers_and_streams_in_insertion_order() {
        let response = build_debug_snapshot(None, &inputs());
        let ids: Vec<&str> = response.sessions.iter().map(|session| session.session_id.as_str()).collect();
        assert_eq!(ids, vec!["a", "b"]);
        let a = &response.sessions[0];
        assert_eq!(a.state, DebugSessionState::Alive);
        assert!(a.running);
        assert_eq!(a.event_streams, 1);
        assert_eq!(a.providers, 1);
        assert_eq!(a.starts, 2);
        let b = &response.sessions[1];
        assert_eq!(b.state, DebugSessionState::Closing);
        assert!(!b.running);
        assert_eq!(b.starts, 0);
    }

    #[test]
    fn a_stream_only_session_reports_state_none() {
        let mut data = inputs();
        data.wrappers.clear();
        let response = build_debug_snapshot(None, &data);
        assert!(response.sessions.iter().all(|session| session.state == DebugSessionState::None));
        assert_eq!(response.server.wrappers.alive, 0);
        assert_eq!(response.server.wrappers.closing, 0);
    }

    #[test]
    fn provider_count_matches_session_or_file() {
        let mut data = inputs();
        data.registered_providers.push(DebugRegisteredProvider {
            session_id: "other".into(),
            session_file: Some("/sessions/a.jsonl".into()),
            provider: DebugLivenessProvider { name: "file".into(), active: LivenessActive::Active(false), by_file: true },
        });
        let response = build_debug_snapshot(None, &data);
        assert_eq!(response.sessions[0].providers, 2);
    }

    #[test]
    fn subagent_flag_comes_from_snapshot_or_run_ids() {
        let mut data = inputs();
        data.subagent_ids.insert("b".into());
        let response = build_debug_snapshot(None, &data);
        assert!(!response.sessions[0].subagent);
        assert!(response.sessions[1].subagent);
    }

    #[test]
    fn server_counts_aggregate_pages_and_sse() {
        let response = build_debug_snapshot(None, &inputs());
        let server = &response.server;
        assert_eq!(server.started_at, 995_000);
        assert_eq!(server.wrappers.alive, 1);
        assert_eq!(server.wrappers.closing, 1);
        assert_eq!(server.wrappers.starting, 1);
        assert_eq!(server.event_streams.total, 2);
        // agent 2 + terminal listeners 2 + file watches 3.
        assert_eq!(server.sse_total, 7);
        assert_eq!(server.pages.len(), 1);
        assert_eq!(server.pages[0].agent, 2);
        assert_eq!(server.pages[0].terminal, 1);
        assert_eq!(server.pages[0].file_watch, 0);
    }

    #[test]
    fn detail_reports_wrapper_streams_providers_and_subagents() {
        let mut data = inputs();
        data.session_providers = Some(vec![DebugRegisteredProvider {
            session_id: "a".into(),
            session_file: Some("/sessions/a.jsonl".into()),
            provider: DebugLivenessProvider { name: "ext".into(), active: LivenessActive::Error, by_file: false },
        }]);
        data.subagent_active = true;
        let response = build_debug_snapshot(Some("a"), &data);
        let detail = response.session.unwrap();
        assert_eq!(detail.session_id, "a");
        assert!(detail.wrapper.is_some());
        assert_eq!(detail.lifecycle.as_ref().unwrap().starts, 2);
        assert!(!detail.starting);
        assert_eq!(detail.providers.as_ref().unwrap()[0].active, LivenessActive::Error);
        assert_eq!(detail.event_streams.len(), 1);
        assert!(detail.subagents.active);
    }

    #[test]
    fn detail_without_inputs_is_mostly_null() {
        let response = build_debug_snapshot(Some("missing"), &DebugSnapshotInputs::default());
        let detail = response.session.unwrap();
        assert!(detail.wrapper.is_none());
        assert!(detail.lifecycle.is_none());
        assert!(detail.providers.is_none());
        assert!(detail.event_streams.is_empty());
        assert!(detail.mcp.is_none());
        assert!(!detail.starting);
    }

    #[test]
    fn read_or_swallows_a_panicking_source() {
        assert_eq!(read_or(|| 1, 9), 1);
        assert_eq!(read_or::<u8>(|| panic!("boom"), 9), 9);
    }

    #[test]
    fn count_by_counts_matching_keys() {
        let rows = vec!["a", "b", "a"];
        let counts = count_by(&rows, |row| row.to_string());
        assert_eq!(counts.get("a"), Some(&2));
        assert_eq!(counts.get("b"), Some(&1));
    }
}

#[cfg(test)]
mod debug_snapshot_depth_tests {
    use super::*;

    fn wrapper(id: &str, state: WrapperState, running: bool) -> RpcSessionDebugEntry {
        RpcSessionDebugEntry {
            snapshot: DebugWrapperSnapshot {
                session_id: id.into(),
                state,
                stale: false,
                subagent: false,
                chat_only: false,
                created_at: Some(1),
                started_at: Some(2),
                closing_at: None,
                extensions: ExtensionsState::Bound,
                run: DebugWrapperRun {
                    running,
                    streaming: false,
                    prompt_running: false,
                    pending_prompts: 0,
                    bash_running: false,
                    compacting: false,
                    retrying: false,
                    queued_messages: 0,
                    waiting_for_mcp: false,
                    running_tools: 0,
                    mutating_commands: 0,
                    replacement: None,
                },
                idle: DebugWrapperIdle {
                    timeout_ms: 0,
                    next_check_at: None,
                    last_reset_at: None,
                    forced_by_stop: false,
                },
                awaiting_input: false,
                pending_ui_requests: 0,
                custom_uis: 0,
                event_listeners: 0,
                last_event: None,
                last_command: None,
            },
            session_file: Some(format!("/sessions/{id}.jsonl")),
            mcp: None,
        }
    }

    fn stream(id: &str, holder: Option<&str>) -> DebugSessionStream {
        DebugSessionStream {
            stream: DebugEventStream {
                holder: holder.map(str::to_string),
                address: Some("127.0.0.1".into()),
                client: Some("Chrome · Linux".into()),
                opened_at: 10,
                connected_at: Some(11),
                last_write_at: None,
                dropped_events: 0,
                queued_bytes: 0,
            },
            session_id: id.into(),
        }
    }

    #[test]
    fn the_server_start_is_now_minus_uptime() {
        // `Math.round(now - process.uptime() * 1000)`.
        let response = build_debug_snapshot(
            None,
            &DebugSnapshotInputs {
                now: 5_000,
                uptime_ms: 2_000,
                ..DebugSnapshotInputs::default()
            },
        );
        assert_eq!(response.server.started_at, 3_000);
    }

    #[test]
    fn the_wrapper_counts_split_by_state() {
        let mut inputs = DebugSnapshotInputs::default();
        inputs.wrappers = vec![
            wrapper("a", WrapperState::Alive, true),
            wrapper("b", WrapperState::Closing, false),
            wrapper("c", WrapperState::Alive, false),
        ];
        inputs.starting = vec!["d".into()];
        let response = build_debug_snapshot(None, &inputs);
        assert_eq!(response.server.wrappers.alive, 2);
        assert_eq!(response.server.wrappers.closing, 1);
        assert_eq!(response.server.wrappers.starting, 1);
    }

    #[test]
    fn a_session_detail_reports_only_the_contract_fields() {
        // `toEventStream` drops nothing but keeps the
        // contract's fields; the detail's providers come
        // from the asked session, the summary's from the
        // registered list.
        let mut inputs = DebugSnapshotInputs::default();
        inputs.wrappers = vec![wrapper("a", WrapperState::Alive, true)];
        inputs.streams = vec![stream("a", Some("page1"))];
        inputs.session_providers = Some(vec![DebugRegisteredProvider {
            session_id: "a".into(),
            session_file: Some("/sessions/a.jsonl".into()),
            provider: DebugLivenessProvider {
                name: "ext".into(),
                active: LivenessActive::Active(true),
                by_file: false,
            },
        }]);
        inputs.registered_providers = vec![DebugRegisteredProvider {
            session_id: "other".into(),
            session_file: None,
            provider: DebugLivenessProvider {
                name: "other".into(),
                active: LivenessActive::Active(false),
                by_file: false,
            },
        }];
        let response = build_debug_snapshot(Some("a"), &inputs);
        let detail = response.session.unwrap();
        assert_eq!(detail.session_id, "a");
        assert_eq!(detail.event_streams.len(), 1);
        assert_eq!(detail.event_streams[0].address.as_deref(), Some("127.0.0.1"));
        assert_eq!(detail.providers.as_ref().unwrap().len(), 1);
        // The summary counts the registered provider
        // list, not the asked one.
        assert_eq!(response.sessions[0].providers, 0);
    }

    #[test]
    fn the_sse_total_counts_the_counters_not_the_pages() {
        let mut inputs = DebugSnapshotInputs::default();
        inputs.streams = vec![stream("a", Some("page1")), stream("b", Some("page1"))];
        inputs.agent_total = 2;
        inputs.terminals = DebugTerminalStats {
            count: 0,
            listeners: 3,
            detached: 0,
            exited: 0,
            next_cleanup_at: None,
        };
        inputs.file_watches = 4;
        inputs.page_streams = vec![DebugPageStream {
            holder: Some("page1".into()),
            address: None,
            client: None,
            kind: PageStreamKind::Terminal,
        }];
        let response = build_debug_snapshot(None, &inputs);
        // agent 2 + terminal listeners 3 + file watches 4.
        assert_eq!(response.server.sse_total, 9);
        assert_eq!(response.server.event_streams.total, 2);
    }

    #[test]
    fn the_page_rows_carry_every_kind() {
        let mut inputs = DebugSnapshotInputs::default();
        inputs.streams = vec![stream("a", Some("page1"))];
        inputs.page_streams = vec![
            DebugPageStream {
                holder: Some("page1".into()),
                address: None,
                client: None,
                kind: PageStreamKind::Terminal,
            },
            DebugPageStream {
                holder: Some("page2".into()),
                address: None,
                client: None,
                kind: PageStreamKind::FileWatch,
            },
        ];
        let response = build_debug_snapshot(None, &inputs);
        let page1 = response
            .server
            .pages
            .iter()
            .find(|page| page.holder.as_deref() == Some("page1"))
            .unwrap();
        assert_eq!(page1.agent, 1);
        assert_eq!(page1.terminal, 1);
        assert_eq!(page1.file_watch, 0);
        let page2 = response
            .server
            .pages
            .iter()
            .find(|page| page.holder.as_deref() == Some("page2"))
            .unwrap();
        assert_eq!(page2.file_watch, 1);
    }
}
