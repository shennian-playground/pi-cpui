//! One incremental parse per session file, shared by every derived view
//! (stats, turn count, active time/title, system prompt sections, MCP session
//! state, tool pin, branch rows).
//!
//! Session files are append-only and can be very large (100 MB+). Before this
//! each view re-read and re-parsed the file with its own cursor (six passes
//! on a cold open); here bytes are parsed once, only the appended tail is
//! scanned on later calls, and the per-path state is kept in a bounded LRU
//! (pi-web's SessionManager cache / session-view-cache budgets).

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::components::branch_navigator as bn;

/// Per-session MCP state as the latest system prompt reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpSessionState {
    pub connected: bool,
    pub timestamp_ms: u64,
}

#[derive(Clone)]
struct BranchMeta {
    entry_type: String,
    role: Option<String>,
    label: String,
}

#[derive(Clone, Default)]
struct Index {
    consumed: u64,
    // session_stats_from_file accumulators
    input: f64,
    output: f64,
    cache_read: f64,
    cache_write: f64,
    cost: f64,
    total_messages: u64,
    user_messages: u64,
    assistant_messages: u64,
    tool_calls: u64,
    tool_results: u64,
    // active time / title
    active_ms: f64,
    prev_ts: Option<f64>,
    name: String,
    first_user: String,
    // latest system prompt sections
    sections: BTreeMap<String, String>,
    // MCP states from the latest system prompt
    mcp: HashMap<String, McpSessionState>,
    // newest pi-web:tool-selection custom entry
    tool_pin: Option<Vec<String>>,
    tool_pin_seen: bool,
    // branch flattening
    parents: HashMap<String, Option<String>>,
    children: HashMap<String, Vec<String>>,
    roots: Vec<String>,
    last_id: String,
    meta: HashMap<String, BranchMeta>,
    /// Branch rows cached for the `consumed` offset they were built from.
    branch_memo: Option<(u64, Vec<bn::BranchRow>)>,
}

struct Entry {
    index: Index,
    bytes: u64,
    used: u64,
}

struct Cache {
    map: HashMap<String, Entry>,
    total_bytes: u64,
    clock: u64,
}

/// Bounded like pi-web's read-only SessionManager cache: a count cap and a
/// summed on-disk size cap (large sessions dominate memory).
const MAX_ENTRIES: usize = 16;
const MAX_TOTAL_BYTES: u64 = 512 << 20; // 512 MB

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| {
        Mutex::new(Cache {
            map: HashMap::new(),
            total_bytes: 0,
            clock: 0,
        })
    })
}

/// One lock per path: a background prefetch and a foreground read of the same
/// large session must not parse it twice concurrently (the index is taken out
/// of the cache while parsing). The second caller waits, then finds the cache
/// warm and only scans appended bytes.
fn path_lock(path: &str) -> std::sync::Arc<Mutex<()>> {
    static LOCKS: OnceLock<Mutex<HashMap<String, std::sync::Arc<Mutex<()>>>>> = OnceLock::new();
    let mut map = LOCKS.get_or_init(|| Mutex::new(HashMap::new()))
        .lock().unwrap_or_else(|e| e.into_inner());
    if map.len() > 128 {
        map.retain(|_, v| std::sync::Arc::strong_count(v) > 1);
    }
    map.entry(path.to_string())
        .or_insert_with(|| std::sync::Arc::new(Mutex::new(())))
        .clone()
}

/// Whether `path` already has an index entry in the cache (cheap check, no
/// parsing): callers use it to decide between a fast synchronous read and a
/// background prewarm (session click must not block on a cold 100MB parse).
pub fn is_cached(path: &str) -> bool {
    let len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    cache().lock().ok().is_some_and(|c| c.map.get(path).is_some_and(|e| e.index.consumed <= len))
}

/// Take the index for `path` out of the cache (so parsing happens outside the
/// lock), update it with any appended bytes, then hand it to `f` and put it
/// back with LRU bookkeeping.
fn with_index<R>(path: &str, f: impl FnOnce(&Index) -> R) -> R {
    let _serial = path_lock(path);
    let _guard = _serial.lock().unwrap_or_else(|e| e.into_inner());
    let len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let taken = cache()
        .lock()
        .ok()
        .and_then(|mut c| c.map.remove(path))
        .map(|e| e.index)
        .filter(|idx| idx.consumed <= len);
    let mut index = taken.unwrap_or_default();
    if len > 0 && index.consumed < len {
        parse_range(path, &mut index, len);
    }
    let out = f(&index);
    if len > 0 || index.consumed > 0 {
        put(path, index, len);
    }
    out
}

fn put(path: &str, index: Index, len: u64) {
    let mut guard = match cache().lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    };
    // Another thread may have parsed further meanwhile: keep the longer one.
    if let Some(existing) = guard.map.get(path) {
        if existing.index.consumed > index.consumed {
            guard.clock += 1;
            let now = guard.clock;
            if let Some(e) = guard.map.get_mut(path) {
                e.used = now;
            }
            return;
        }
    }
    let bytes = index.consumed.max(len);
    if let Some(old) = guard.map.remove(path) {
        guard.total_bytes = guard.total_bytes.saturating_sub(old.bytes);
    }
    guard.clock += 1;
    let used = guard.clock;
    guard.map.insert(path.to_string(), Entry { index, bytes, used });
    guard.total_bytes += bytes;
    // Evict least-recently-used until both caps hold (never evict the entry
    // just inserted).
    while guard.map.len() > MAX_ENTRIES || (guard.total_bytes > MAX_TOTAL_BYTES && guard.map.len() > 1) {
        let Some(victim) = guard
            .map
            .iter()
            .filter(|(k, _)| k.as_str() != path)
            .min_by_key(|(_, e)| e.used)
            .map(|(k, _)| k.clone())
        else {
            break;
        };
        if let Some(old) = guard.map.remove(&victim) {
            guard.total_bytes = guard.total_bytes.saturating_sub(old.bytes);
        }
    }
}

/// Number of live index entries (tests / diagnostics).
pub fn cached_entries() -> usize {
    cache().lock().map(|c| c.map.len()).unwrap_or(0)
}

fn parse_range(path: &str, index: &mut Index, len: u64) {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = std::fs::File::open(path) else { return };
    if file.seek(SeekFrom::Start(index.consumed)).is_err() {
        return;
    }
    let mut buf = Vec::new();
    if file.read_to_end(&mut buf).is_err() {
        return;
    }
    if buf.is_empty() {
        return;
    }
    // Only consume complete lines; a half-written tail waits for the next call.
    let Some(last_nl) = buf.iter().rposition(|b| *b == b'\n') else { return };
    let text = String::from_utf8_lossy(&buf[..last_nl]);
    let base = index.consumed;
    for line in text.lines() {
        parse_line(line, index);
    }
    index.consumed = base + last_nl as u64 + 1;
    let _ = len;
}

fn conv_pin(v: &crate::lib::codemode_settings::SettingsValue) -> Option<crate::lib::session_file_references_core::EntryValue> {
    use crate::lib::session_file_references_core::EntryValue;
    use crate::lib::codemode_settings::SettingsValue as S;
    Some(match v {
        S::Undefined | S::Null => EntryValue::Null,
        S::Bool(b) => EntryValue::Bool(*b),
        S::Number(n) => EntryValue::Number(*n),
        S::String(s) => EntryValue::Text(s.clone()),
        S::Array(a) => EntryValue::Array(a.iter().filter_map(conv_pin).collect()),
        S::Object(o) => EntryValue::Object(
            o.iter().map(|(k, v)| (k.clone(), conv_pin(v).unwrap_or(EntryValue::Null))).collect(),
        ),
    })
}

fn parse_line(line: &str, index: &mut Index) {
    let Ok(root) = serde_json::from_str::<serde_json::Value>(line) else { return };
    let ty = root.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if ty == "session_info" {
        let n = root.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if !n.is_empty() {
            index.name = n.to_string();
        }
    }
    if root.get("customType").and_then(|v| v.as_str()) == Some(crate::lib::session_tool_selection::TOOL_SELECTION_TYPE) {
        parse_pin_value(&root, index);
    }
    let ts = crate::lib::session_timing::parse_timestamp(
        root.get("timestamp").and_then(|v| v.as_str()).unwrap_or(""),
    );
    let msg = root.get("message");
    let role = msg.and_then(|m| m.get("role")).and_then(|v| v.as_str()).unwrap_or("");
    // Active time (session_active_ms_and_title): every timing entry moves the
    // clock; a user message or user-initiated bash resets it (human idle).
    if crate::lib::session_timing::is_timing_entry(ty) {
        if let Some(ts) = ts {
            if role == "user" || role == "bashExecution" {
                index.prev_ts = Some(ts);
            } else {
                if let Some(p) = index.prev_ts {
                    if ts > p {
                        index.active_ms += ts - p;
                    }
                }
                index.prev_ts = Some(ts);
            }
        }
    }
    match ty {
        "message" => parse_message(&root, role, msg, ts, index),
        "compaction" | "branch_summary" | "usage" => {
            if let Some(u) = root.get("usage") {
                accumulate_usage(index, u);
            }
        }
        _ => {}
    }
    // Branch flattening: every entry that carries an id.
    if let Some(id) = root.get("id").and_then(|v| v.as_str()) {
        if !id.is_empty() {
            let id = id.to_string();
            let parent = root.get("parentId").and_then(|v| v.as_str())
                .filter(|p| !p.is_empty()).map(|p| p.to_string());
            match &parent {
                Some(p) => index.children.entry(p.clone()).or_default().push(id.clone()),
                None => index.roots.push(id.clone()),
            }
            index.parents.insert(id.clone(), parent);
            let entry_type = ty.to_string();
            let role_opt = if role.is_empty() { None } else { Some(role.to_string()) };
            let label = branch_label(&entry_type, role_opt.as_deref(), msg);
            index.meta.insert(id.clone(), BranchMeta { entry_type, role: role_opt, label });
            index.last_id = id;
        }
    }
}

fn parse_pin_value(root: &serde_json::Value, index: &mut Index) {
    use crate::lib::session_tool_selection::{
        parse_tool_selection_data, ParsedToolSelection,
    };
    fn settings_of(v: &serde_json::Value) -> crate::lib::codemode_settings::SettingsValue {
        use crate::lib::codemode_settings::SettingsValue as S;
        match v {
            serde_json::Value::Null => S::Null,
            serde_json::Value::Bool(b) => S::Bool(*b),
            serde_json::Value::Number(n) => S::Number(n.as_f64().unwrap_or(0.0)),
            serde_json::Value::String(s) => S::String(s.clone()),
            serde_json::Value::Array(a) => S::Array(a.iter().map(settings_of).collect()),
            serde_json::Value::Object(o) => {
                S::Object(o.iter().map(|(k, v)| (k.clone(), settings_of(v))).collect())
            }
        }
    }
    let data = root.get("data").map(settings_of).and_then(|sv| conv_pin(&sv));
    match parse_tool_selection_data(data.as_ref()) {
        Some(ParsedToolSelection::Tools(tools)) => {
            index.tool_pin = Some(tools);
            index.tool_pin_seen = true;
        }
        Some(ParsedToolSelection::Cleared) => {
            index.tool_pin = None;
            index.tool_pin_seen = true;
        }
        None => {}
    }
}

fn accumulate_usage(index: &mut Index, u: &serde_json::Value) {
    let num = |v: Option<&serde_json::Value>| v.and_then(|x| x.as_f64()).unwrap_or(0.0);
    index.input += num(u.get("input"));
    index.output += num(u.get("output"));
    index.cache_read += num(u.get("cacheRead"));
    index.cache_write += num(u.get("cacheWrite"));
    index.cost += num(u.get("cost").and_then(|c| c.get("total")));
}

fn parse_message(
    root: &serde_json::Value,
    role: &str,
    msg: Option<&serde_json::Value>,
    ts: Option<f64>,
    index: &mut Index,
) {
    let _ = root;
    // Stats counters.
    index.total_messages += 1;
    match role {
        "user" => {
            index.user_messages += 1;
            if index.first_user.is_empty() {
                if let Some(m) = msg {
                    let content = m.get("content");
                    let text = match content {
                        Some(serde_json::Value::String(t)) => t.clone(),
                        Some(serde_json::Value::Array(blocks)) => blocks.iter()
                            .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
                            .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
                            .collect::<Vec<_>>().join(""),
                        _ => String::new(),
                    };
                    index.first_user = text.lines().next().unwrap_or("").trim().to_string();
                }
            }
        }
        "toolResult" => {
            index.tool_results += 1;
            if let Some(u) = msg.and_then(|m| m.get("usage")) {
                accumulate_usage(index, u);
            }
        }
        "assistant" => {
            index.assistant_messages += 1;
            if let Some(m) = msg {
                if let Some(blocks) = m.get("content").and_then(|v| v.as_array()) {
                    for b in blocks {
                        if b.get("type").and_then(|t| t.as_str()) == Some("toolCall") {
                            index.tool_calls += 1;
                        }
                    }
                }
                if let Some(u) = m.get("usage") {
                    accumulate_usage(index, u);
                }
            }
        }
        "system" => {
            if let Some(m) = msg {
                if let Some(sections) = m.get("sections").and_then(|v| v.as_object()) {
                    for (key, value) in sections {
                        if let Some(t) = value.as_str() {
                            if !t.is_empty() {
                                index.sections.insert(key.clone(), t.to_string());
                            }
                        }
                    }
                    let mut section_text = String::new();
                    for key in ["codemode", "mcp_servers"] {
                        if let Some(t) = sections.get(key).and_then(|v| v.as_str()) {
                            section_text.push_str(t);
                            section_text.push('\n');
                        }
                    }
                    if section_text.contains("mcp__") {
                        let ts_ms = ts.map(|t| t as u64).unwrap_or(0);
                        let mut snapshot: HashMap<String, McpSessionState> = Default::default();
                        for l in section_text.lines() {
                            let Some(rest) = l.trim_start().strip_prefix("- mcp__") else { continue };
                            let name: String = rest
                                .chars()
                                .take_while(|ch| ch.is_alphanumeric() || *ch == '_' || *ch == '-' || *ch == '.')
                                .collect();
                            if name.is_empty() {
                                continue;
                            }
                            snapshot.insert(name, McpSessionState {
                                connected: !l.contains("(connecting"),
                                timestamp_ms: ts_ms,
                            });
                        }
                        index.mcp = snapshot;
                    }
                }
            }
        }
        _ => {}
    }
}

/// `getLabel` (branch_navigator) over a parsed message: text (blocks joined
/// without a space, as the old branch walk built it), cut to 40 code points;
/// `[assistant]` for a blank assistant reply; else the entry type.
fn branch_label(entry_type: &str, role: Option<&str>, message: Option<&serde_json::Value>) -> String {
    if entry_type == "message" && role != Some("system") {
        if let Some(m) = message {
            // Only the first LABEL_MAX_CHARS code points are ever shown; never
            // materialize the whole content (a 100 MB session's messages can
            // each be huge).
            let mut taken = String::new();
            let mut count = 0usize;
            let mut more = false;
            let mut push = |text: &str, taken: &mut String, count: &mut usize, more: &mut bool| {
                for ch in text.chars() {
                    if *count >= bn::LABEL_MAX_CHARS {
                        *more = true;
                        return;
                    }
                    taken.push(ch);
                    *count += 1;
                }
            };
            match m.get("content") {
                Some(serde_json::Value::String(t)) => push(t, &mut taken, &mut count, &mut more),
                Some(serde_json::Value::Array(blocks)) => {
                    for b in blocks {
                        if b.get("type").and_then(|t| t.as_str()) == Some("text") {
                            if let Some(t) = b.get("text").and_then(|t| t.as_str()) {
                                push(t, &mut taken, &mut count, &mut more);
                                if more {
                                    break;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
            if more {
                taken.push('…');
            }
            if !taken.is_empty() {
                return taken;
            }
            if role == Some("assistant") {
                return "[assistant]".to_string();
            }
        }
    }
    entry_type.to_string()
}

// ── Accessors ────────────────────────────────────────────────────────────────

pub fn session_stats(path: &str) -> Option<crate::components::app_shell::SessionStatsView> {
    use crate::components::app_shell::{SessionStatsView, StatsTokens};
    if std::fs::metadata(path).is_err() {
        return None;
    }
    Some(with_index(path, |idx| {
        let name = std::path::Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or("");
        SessionStatsView {
            tokens: StatsTokens {
                input: idx.input as u64,
                output: idx.output as u64,
                cache_read: idx.cache_read as u64,
                cache_write: idx.cache_write as u64,
                total: (idx.input + idx.output + idx.cache_read + idx.cache_write) as u64,
            },
            cost: idx.cost,
            user_messages: idx.user_messages,
            assistant_messages: idx.assistant_messages,
            tool_calls: idx.tool_calls,
            tool_results: idx.tool_results,
            total_messages: idx.total_messages,
            total_active_ms: 0.0,
            session_id: name.rsplit('_').next().unwrap_or(name).trim_end_matches(".jsonl").to_string(),
            session_file: Some(path.to_string()),
            session_name: None,
            context_usage: None,
        }
    }))
}

/// Raw usage totals (input, output, cacheRead, cost) — `file_stats`'s shape,
/// computed by the same single index pass (no separate whole-file scan).
pub fn file_totals(path: &str) -> Option<(u64, u64, u64, f64)> {
    if std::fs::metadata(path).is_err() {
        return None;
    }
    Some(with_index(path, |idx| {
        (idx.input as u64, idx.output as u64, idx.cache_read as u64, idx.cost)
    }))
}

pub fn user_turn_count(path: &str) -> usize {
    if std::fs::metadata(path).is_err() {
        return 0;
    }
    with_index(path, |idx| idx.user_messages as usize)
}

/// `user_turn_count` from an already-cached index without parsing (None when
/// cold): the chat frame uses it for the minimap's earlier-turn count and must
/// never block on a cold 100MB parse while a session is opening.
pub fn user_turn_count_cached(path: &str) -> Option<usize> {
    let len = std::fs::metadata(path).ok()?.len();
    cache().lock().ok()?.map.get(path)
        .filter(|e| e.index.consumed <= len)
        .map(|e| e.index.user_messages as usize)
}

pub fn active_ms_and_title(path: &str) -> (f64, String) {
    if std::fs::metadata(path).is_err() {
        return (0.0, String::new());
    }
    with_index(path, |idx| {
        let title = if !idx.name.is_empty() { idx.name.clone() } else { idx.first_user.clone() };
        (idx.active_ms, title)
    })
}

pub fn system_sections(path: &str) -> Vec<(String, String)> {
    if std::fs::metadata(path).is_err() {
        return Vec::new();
    }
    const ORDER: [&str; 12] = [
        "preamble", "tools", "rules", "docs", "project_context", "skills",
        "model", "cwd", "codemode", "mcp_servers", "append", "custom",
    ];
    with_index(path, |idx| {
        let mut found = idx.sections.clone();
        let mut out: Vec<(String, String)> = ORDER.iter()
            .filter_map(|k| found.remove(*k).map(|v| (k.to_string(), v))).collect();
        out.extend(found);
        out
    })
}

pub fn mcp_states(path: &str) -> HashMap<String, McpSessionState> {
    if std::fs::metadata(path).is_err() {
        return HashMap::new();
    }
    with_index(path, |idx| idx.mcp.clone())
}

pub fn tool_selection(path: &str) -> Option<Vec<String>> {
    if std::fs::metadata(path).is_err() {
        return None;
    }
    with_index(path, |idx| if idx.tool_pin_seen { idx.tool_pin.clone() } else { None })
}

pub fn branch_rows(path: &str) -> Vec<bn::BranchRow> {
    if std::fs::metadata(path).is_err() {
        return Vec::new();
    }
    let (rows, fresh) = with_index_mut(path, |idx| {
        if let Some((consumed, rows)) = &idx.branch_memo {
            if *consumed == idx.consumed {
                return (rows.clone(), None);
            }
        }
        let rows = branch_rows_of(idx);
        idx.branch_memo = Some((idx.consumed, rows.clone()));
        (rows.clone(), Some(rows))
    });
    let _ = fresh;
    rows
}

/// Like `with_index` but lends the index mutably and puts it back.
fn with_index_mut<R>(path: &str, f: impl FnOnce(&mut Index) -> R) -> R {
    let _serial = path_lock(path);
    let _guard = _serial.lock().unwrap_or_else(|e| e.into_inner());
    let len = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let taken = cache()
        .lock()
        .ok()
        .and_then(|mut c| c.map.remove(path))
        .map(|e| e.index)
        .filter(|idx| idx.consumed <= len);
    let mut index = taken.unwrap_or_default();
    if len > 0 && index.consumed < len {
        parse_range(path, &mut index, len);
    }
    let out = f(&mut index);
    if len > 0 || index.consumed > 0 {
        put(path, index, len);
    }
    out
}

fn branch_rows_of(index: &Index) -> Vec<bn::BranchRow> {
    if index.roots.is_empty() {
        return Vec::new();
    }
    // Active path: last_id up through parent links (buildActivePath); a set so
    // each row's membership check is O(1) (a linear session's path is as long
    // as its entry count).
    let mut active: std::collections::HashSet<&str> = Default::default();
    let mut cur: Option<&str> = if index.last_id.is_empty() { None } else { Some(index.last_id.as_str()) };
    while let Some(id) = cur {
        active.insert(id);
        cur = index.parents.get(id).and_then(|p| p.as_deref());
    }
    let chain_info = |start: &str| -> (String, usize, String) {
        let mut cur: &str = start;
        let mut skipped = 0usize;
        let is_label = |id: &str| {
            index.meta.get(id).is_some_and(|m| {
                m.entry_type == "message" && m.role.as_deref() != Some("system")
            })
        };
        let mut label_id: Option<&str> = if is_label(cur) { Some(cur) } else { None };
        loop {
            let Some(kids) = index.children.get(cur) else { break };
            if kids.len() != 1 {
                break;
            }
            cur = &kids[0];
            skipped += 1;
            if label_id.is_none() && is_label(cur) {
                label_id = Some(cur);
            }
        }
        (cur.to_string(), skipped, label_id.unwrap_or(cur).to_string())
    };
    let top: Vec<String> = if index.roots.len() > 1 {
        index.roots.clone()
    } else if let Some(first) = index.roots.first() {
        let (final_id, _, _) = chain_info(first);
        let kids = index.children.get(&final_id).cloned().unwrap_or_default();
        if kids.len() > 1 { kids } else { Vec::new() }
    } else {
        Vec::new()
    };
    let count = top.len();
    let mut rows: Vec<bn::BranchRow> = Vec::new();
    let mut stack: Vec<(String, bool, Vec<bool>)> = top.iter().enumerate().rev()
        .map(|(i, id)| (id.clone(), i + 1 == count, Vec::new()))
        .collect();
    while let Some((cur, last, lines)) = stack.pop() {
        let (final_id, skipped, label_id) = chain_info(&cur);
        let label_meta = index.meta.get(&label_id);
        let label = label_meta.map(|m| m.label.clone()).unwrap_or_default();
        let role = label_meta.and_then(|m| {
            if m.entry_type != "message" || m.role.as_deref() == Some("system") {
                return None;
            }
            match m.role.as_deref() {
                Some("user") => Some(bn::RowRole::User),
                Some("assistant") => Some(bn::RowRole::Assistant),
                _ => None,
            }
        });
        let is_active = active.contains(final_id.as_str());
        let is_on_path = active.contains(cur.as_str()) || active.contains(final_id.as_str());
        rows.push(bn::BranchRow {
            id: final_id.clone(),
            label,
            active: is_active,
            on_path: is_on_path,
            skipped,
            entry_labels: Vec::new(),
            role,
            dot_background: if is_active { bn::BRANCH_ACTIVE_COLOR } else if is_on_path { bn::BRANCH_ON_PATH_COLOR } else { bn::BRANCH_BORDER },
            dot_border: if is_active { "none" } else { bn::BRANCH_DOT_BORDER },
            label_color: if is_active { bn::BRANCH_LABEL_COLOR_ACTIVE } else if is_on_path { bn::BRANCH_LABEL_COLOR_ON_PATH } else { bn::BRANCH_LABEL_COLOR },
            label_weight: if is_active { bn::BRANCH_LABEL_WEIGHT_ACTIVE } else { bn::BRANCH_LABEL_WEIGHT },
            cursor: "pointer",
            parent_lines: lines.clone(),
            is_last: last,
        });
        let kids = index.children.get(&final_id).cloned().unwrap_or_default();
        let child_count = kids.len();
        for (index_, child) in kids.into_iter().enumerate().rev() {
            let mut next = lines.clone();
            next.push(!last);
            stack.push((child, index_ + 1 == child_count, next));
        }
    }
    rows
}

/// Parse one path ahead of time (background prewarm so the first synchronous
/// access after a session switch is a cache hit).
pub fn prewarm(path: &str) {
    with_index(path, |_| ());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_temp(name: &str, body: &str) -> String {
        let p = std::env::temp_dir().join(format!("pi-cpui-idx-{}-{}.jsonl", name, std::process::id()));
        std::fs::write(&p, body).unwrap();
        p.to_string_lossy().to_string()
    }

    #[test]
    fn one_index_feeds_every_view() {
        let path = write_temp("all", concat!(
            "{\"type\":\"session\",\"id\":\"root\",\"timestamp\":\"2026-01-01T00:00:00.000Z\"}\n",
            "{\"type\":\"message\",\"id\":\"a1\",\"parentId\":null,\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"message\":{\"role\":\"user\",\"content\":\"hello\"}}\n",
            "{\"type\":\"message\",\"id\":\"a2\",\"parentId\":\"a1\",\"timestamp\":\"2026-01-01T00:00:03.000Z\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"toolCall\",\"id\":\"c1\",\"name\":\"bash\",\"arguments\":{}}],\"usage\":{\"input\":10,\"output\":5,\"cacheRead\":2,\"cacheWrite\":1,\"cost\":{\"total\":0.5}}}}\n",
            "{\"type\":\"message\",\"id\":\"s1\",\"parentId\":\"a2\",\"timestamp\":\"2026-01-01T00:05:00.000Z\",\"message\":{\"role\":\"system\",\"sections\":{\"cwd\":\"/tmp\",\"codemode\":\"<codemode>\\n- mcp__alpha: tool desc\\n- mcp__beta (connecting: x)\\n</codemode>\"}}}\n",
            "{\"type\":\"custom\",\"id\":\"p1\",\"parentId\":\"s1\",\"timestamp\":\"2026-01-01T00:05:01.000Z\",\"customType\":\"pi-web:tool-selection\",\"data\":{\"version\":1,\"tools\":[\"read\",\"bash\"]}}\n",
        ));
        let stats = session_stats(&path).expect("stats");
        assert_eq!(stats.total_messages, 3);
        assert_eq!(stats.user_messages, 1);
        assert_eq!(stats.tool_calls, 1);
        assert_eq!(stats.tokens.input, 10);
        assert!((stats.cost - 0.5).abs() < 1e-9);
        assert_eq!(user_turn_count(&path), 1);
        assert_eq!(active_ms_and_title(&path), (299000.0, "hello".to_string()));
        let sections = system_sections(&path);
        assert!(sections.iter().any(|(k, v)| k == "codemode" && v.contains("mcp__alpha")));
        let mcp = mcp_states(&path);
        assert_eq!(mcp.get("alpha").map(|s| s.connected), Some(true));
        assert_eq!(mcp.get("beta").map(|s| s.connected), Some(false));
        assert_eq!(tool_selection(&path), Some(vec!["read".to_string(), "bash".to_string()]));
        let rows = branch_rows(&path);
        assert!(!rows.is_empty());
    }

    #[test]
    fn cache_is_bounded() {
        let dir = std::env::temp_dir().join(format!("pi-cpui-idx-cap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for i in 0..(MAX_ENTRIES + 6) {
            let p = dir.join(format!("{i}.jsonl"));
            std::fs::write(&p, "{\"type\":\"message\",\"id\":\"u\",\"message\":{\"role\":\"user\",\"content\":\"x\"}}\n").unwrap();
            let _ = user_turn_count(&p.to_string_lossy());
        }
        assert!(cached_entries() <= MAX_ENTRIES, "{}", cached_entries());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cached_queries_never_parse_cold() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "pi-cpui-idx-cold-{}-{}.jsonl",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        ));
        let line = "{\"type\":\"message\",\"id\":\"u1\",\"parentId\":null,\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"message\":{\"role\":\"user\",\"content\":\"hi\"}}\n";
        std::fs::write(&path, format!("{line}{line}")).unwrap();
        let p = path.to_string_lossy().to_string();
        assert!(!is_cached(&p));
        assert_eq!(user_turn_count_cached(&p), None);
        prewarm(&p);
        assert!(is_cached(&p));
        assert_eq!(user_turn_count_cached(&p), Some(2));
        assert_eq!(file_totals(&p), Some((0, 0, 0, 0.0)));
        assert_eq!(user_turn_count_cached(&p), Some(2));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn appends_only_scan_new_bytes() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("pi-cpui-idx-app-{}.jsonl", std::process::id()));
        let line = "{\"type\":\"message\",\"id\":\"u1\",\"parentId\":null,\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"message\":{\"role\":\"user\",\"content\":\"hi\"}}\n";
        std::fs::write(&path, line).unwrap();
        let p = path.to_string_lossy().to_string();
        assert_eq!(user_turn_count(&p), 1);
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
        f.write_all(line.replacen("u1", "u2", 1).as_bytes()).unwrap();
        assert_eq!(user_turn_count(&p), 2);
        let _ = std::fs::remove_file(&path);
    }
}
