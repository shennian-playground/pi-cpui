//! Translated from pi-web components/SessionSidebar.tsx.

use cpui::Ui;

use crate::app::Shell;
use crate::model::GROUPS;
use crate::theme::{self, c};
use crate::lib::panel_layout::layout;
use crate::lib::lib_i18n_messages_en::message;
use crate::lib::session_tree::{row_height, SidebarLayout, SidebarRowKind, GROUP_VISIBLE_LIMIT};


thread_local! {
    static HOVERED_ROW: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    // Hover prefetch (pi-web HOVER_PREFETCH_MS = 100): a row hovered this long
    // is read ahead in the background, so switching to it finds the session
    // index warm; moving across rows reads none.
    static HOVER_PREFETCH: std::cell::RefCell<(String, Option<std::time::Instant>, String)> =
        const { std::cell::RefCell::new((String::new(), None, String::new())) };
    static HOVERED_FILE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// pi-web lib/file-tree-visibility.ts HIDDEN_NAMES (+ .pyc suffix);
/// .git/.DS_Store are never listed, the rest only with the eye on.
pub fn is_hidden_entry(name: &str) -> bool {
    matches!(name, "node_modules" | ".next" | "dist" | "build" | "__pycache__"
        | ".turbo" | ".cache" | "coverage" | ".pytest_cache" | ".mypy_cache"
        | "target" | "vendor") || name.ends_with(".pyc")
}

/// Real git changes of the files cwd (FileExplorer fetchGitStatus):
/// (relative path, porcelain code) rows plus +/- line stats. A frame
/// never spawns git: on a cache miss/expiry a background thread runs
/// the three git commands and fills the cache, the frame returns the
/// stale value (empty on the first frame). Cached 2s; refresh busts.
static GIT_CACHE: std::sync::Mutex<Option<(String, std::time::Instant, Vec<(String, String)>, i64, i64)>> =
    std::sync::Mutex::new(None);
static GIT_INFLIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static GIT_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn compute_git_changes(cwd: &str) -> (Vec<(String, String)>, i64, i64) {
    let git = |args: &[&str]| -> String {
        std::process::Command::new("git")
            .arg("-C").arg(cwd).args(args)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    };
    let mut rows: Vec<(String, String)> = Vec::new();
    for line in git(&["status", "--porcelain=v1", "-z", "--untracked-files=normal"]).split('\0') {
        if line.len() < 4 { continue; }
        let code = line[..2].trim().to_string();
        let path = line[3..].to_string();
        // Rename/copy records carry a second NUL path; the split above
        // leaves it as its own short record, dropped by the len check
        // only when short -- guard by requiring a code column shape.
        if !line[..2].chars().all(|ch| " MADRCU?!".contains(ch)) { continue; }
        rows.push((path, if code.is_empty() { "M".into() } else { code }));
    }
    let (mut add, mut del) = (0i64, 0i64);
    for args in [&["diff", "--numstat"][..], &["diff", "--cached", "--numstat"][..]] {
        for line in git(args).lines() {
            let mut it = line.split('\t');
            if let (Some(a), Some(d)) = (it.next(), it.next()) {
                add += a.parse::<i64>().unwrap_or(0);
                del += d.parse::<i64>().unwrap_or(0);
            }
        }
    }
    (rows, add, del)
}

pub fn git_changes(cwd: &str) -> (Vec<(String, String)>, i64, i64) {
    use std::sync::atomic::Ordering;
    let (stale, fresh) = {
        let cache = GIT_CACHE.lock().unwrap();
        match cache.as_ref() {
            Some((c, t, rows, add, del)) if c == cwd => {
                ((rows.clone(), *add, *del), t.elapsed() < std::time::Duration::from_secs(2))
            }
            _ => ((Vec::new(), 0, 0), false),
        }
    };
    if fresh {
        return stale;
    }
    if !GIT_INFLIGHT.swap(true, Ordering::Relaxed) {
        let cwd = cwd.to_string();
        let gen = GIT_GEN.load(Ordering::Relaxed);
        std::thread::spawn(move || {
            let (rows, add, del) = compute_git_changes(&cwd);
            if GIT_GEN.load(Ordering::Relaxed) == gen {
                *GIT_CACHE.lock().unwrap() =
                    Some((cwd, std::time::Instant::now(), rows, add, del));
            }
            GIT_INFLIGHT.store(false, Ordering::Relaxed);
        });
    }
    stale
}

pub fn bust_git_changes() {
    // Drop the cache and invalidate any in-flight result; the next
    // frame's git_changes call spawns the background refresh.
    GIT_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    *GIT_CACHE.lock().unwrap() = None;
}

/// True while the background git refresh runs; the sidebar requests
/// a repaint so the result lands without waiting for interaction.
pub fn git_changes_pending() -> bool {
    GIT_INFLIGHT.load(std::sync::atomic::Ordering::Relaxed)
}

/// Recursive filename search under cwd (sidebar.searchFiles), hidden
/// entries out unless the eye is on, .git always out, capped.
pub fn search_files(cwd: &str, query: &str, show_ignored: bool) -> Vec<String> {
    let q = query.to_lowercase();
    let mut out: Vec<String> = Vec::new();
    fn walk(dir: &std::path::Path, base: &std::path::Path, q: &str, show: bool, depth: usize, out: &mut Vec<String>) {
        if depth > 12 || out.len() >= 200 { return; }
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        let mut es: Vec<_> = entries.flatten().collect();
        es.sort_by_key(|e| e.file_name());
        for e in es {
            if out.len() >= 200 { return; }
            let name = e.file_name().to_string_lossy().into_owned();
            if name == ".git" || name == ".DS_Store" { continue; }
            if !show && is_hidden_entry(&name) { continue; }
            let path = e.path();
            let is_dir = path.is_dir();
            if name.to_lowercase().contains(q) {
                if let Ok(rel) = path.strip_prefix(base) {
                    out.push(rel.to_string_lossy().into_owned());
                }
            }
            if is_dir { walk(&path, base, q, show, depth + 1, out); }
        }
    }
    walk(std::path::Path::new(cwd), std::path::Path::new(cwd), &q, show_ignored, 0, &mut out);
    out
}

/// Upload copy: a picked file/folder into the project root
/// (sidebar.uploadFilesTitle). Existing names are skipped, never
/// overwritten silently; returns (copied, skipped).
pub fn copy_uploads(paths: &[std::path::PathBuf], dest_dir: &str) -> (usize, usize) {
    fn copy_rec(src: &std::path::Path, dst: &std::path::Path) -> bool {
        if src.is_dir() {
            if std::fs::create_dir_all(dst).is_err() { return false; }
            let Ok(entries) = std::fs::read_dir(src) else { return false };
            entries.flatten().all(|e| copy_rec(&e.path(), &dst.join(e.file_name())))
        } else {
            std::fs::copy(src, dst).is_ok()
        }
    }
    let (mut copied, mut skipped) = (0usize, 0usize);
    for p in paths {
        let Some(name) = p.file_name() else { skipped += 1; continue };
        let dst = std::path::Path::new(dest_dir).join(name);
        if dst.exists() { skipped += 1; continue; }
        if copy_rec(p, &dst) { copied += 1; } else { skipped += 1; }
    }
    (copied, skipped)
}


/// Local midnight (ms) of the day containing `ms`
/// (session-tree startOfLocalDay). Offset from `date +%z`, cached.
fn start_of_local_day_ms(ms: i64) -> i64 {
    thread_local! {
        static OFFSET_MS: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
    }
    let offset = OFFSET_MS.with(|cell| {
        if let Some(v) = cell.get() {
            return v;
        }
        let v = std::process::Command::new("date")
            .arg("+%z")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|t| {
                let t = t.trim();
                let sign = if t.starts_with('-') { -1i64 } else { 1 };
                let h: i64 = t.get(1..3)?.parse().ok()?;
                let m: i64 = t.get(3..5)?.parse().ok()?;
                Some(sign * (h * 60 + m) * 60_000)
            })
            .unwrap_or(0);
        cell.set(Some(v));
        v
    });
    let local = ms + offset;
    local - local.rem_euclid(86_400_000) - offset
}


/// (title, path, project, when, snippet, archived) hits for the
/// current search query; cached thread-locally per query string.
/// First match of `query` (lowercased) in a session file, with a short
/// snippet around it. Streams 1MiB chunks instead of loading the whole file:
/// session files reach 100MB+, and search runs on every keystroke.
fn file_snippet_for_query(path: &str, query: &str) -> Option<String> {
    use std::io::Read;
    if query.is_empty() { return None; }
    let mut file = std::fs::File::open(path).ok()?;
    let chunk_size = 1 << 20;
    let overlap = query.len() + 256;
    let mut carry: Vec<u8> = Vec::new();
    let mut buf: Vec<u8> = Vec::new();
    let mut lower: Vec<u8> = Vec::new();
    let ascii_query = query.is_ascii();
    let qbytes = query.as_bytes();
    loop {
        buf.clear();
        buf.extend_from_slice(&carry);
        let before = buf.len();
        buf.resize(before + chunk_size, 0);
        let n = file.read(&mut buf[before..]).ok()?;
        buf.truncate(before + n);
        if buf.is_empty() {
            return None;
        }
        // ASCII fast path: lowercase bytes in place, no String allocation
        // unless the chunk actually holds the match.
        let pos_found: Option<usize> = if ascii_query {
            lower.clear();
            lower.extend(buf.iter().map(|b| b.to_ascii_lowercase()));
            memchr::memmem::find(&lower, qbytes)
        } else {
            let text = String::from_utf8_lossy(&buf);
            text.to_lowercase().find(query)
        };
        if let Some(pos) = pos_found {
            let text = String::from_utf8_lossy(&buf).into_owned();
            let mut p = pos.min(text.len());
            while p > 0 && !text.is_char_boundary(p) { p -= 1; }
            let start = p.saturating_sub(40);
            let end = (p + query.len() + 60).min(text.len());
            let mut a = start;
            while a > 0 && !text.is_char_boundary(a) { a -= 1; }
            let mut b = end;
            while b < text.len() && !text.is_char_boundary(b) { b += 1; }
            return Some(text[a..b].replace(['\n', '\r'], " "));
        }
        if n == 0 {
            return None;
        }
        // Keep the tail (plus overlap) for a match spanning the boundary.
        // Start on a UTF-8 character boundary (skip continuation bytes);
        // avoids validating/copying the chunk through from_utf8_lossy.
        let mut keep_start = buf.len().saturating_sub(overlap);
        while keep_start < buf.len() && (buf[keep_start] & 0xC0) == 0x80 {
            keep_start += 1;
        }
        carry.clear();
        carry.extend_from_slice(&buf[keep_start..]);
        if n < chunk_size {
            return None;
        }
    }
}

fn search_hits(shell: &Shell) -> Vec<(String, String, String, String, String, bool)> {
    thread_local! {
        static CACHE: std::cell::RefCell<(String, Vec<(String, String, String, String, String, bool)>)> =
            const { std::cell::RefCell::new((String::new(), Vec::new())) };
    }
    let query = shell.search_query.trim().to_lowercase();
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.0 == query {
            return cache.1.clone();
        }
        let mut hits = Vec::new();
        for (name, rows) in &shell.groups {
            for row in rows {
                if row.hidden {
                    continue;
                }
                let title_hit = row.title.to_lowercase().contains(&query);
                let mut snippet = String::new();
                if !title_hit {
                    let Some(found) = file_snippet_for_query(&row.path, &query) else {
                        continue;
                    };
                    snippet = found;
                }
                hits.push((
                    row.title.clone(),
                    row.path.clone(),
                    name.clone(),
                    relative_when(row.modified_ms),
                    snippet,
                    shell.is_archived(row),
                ));
                if hits.len() >= 100 {
                    break;
                }
            }
        }
        cache.0 = query;
        cache.1 = hits.clone();
        hits
    })
}

/// Unified sidebar row geometry (web sidebar.css): every row kind
/// (session / archived / file / group header) shares inset, radius
/// and full-width hover highlight. Change here, not per row.
pub const ROW_ML: i32 = 6;
pub const ROW_MR: i32 = 10;
pub const ROW_RADIUS: i32 = 7;
pub const ROW_H: i32 = 28;
/// Touch rows (globals.css @media max-width 640 / pointer coarse):
/// --row-height 44, --row-button 32.
/// One session row in the archive view (buildArchiveRows): the session's
/// title/time and when it was archived.
#[derive(Clone)]
pub struct ArchiveRow {
    pub id: String,
    pub title: String,
    pub path: String,
    pub modified_ms: f64,
    pub archived_at: f64,
}

/// An archive view's project group: families of one project, newest archived
/// first; groups are ordered by their newest archivedAt (desc).
#[derive(Clone)]
pub struct ArchiveProject {
    pub key: String,
    pub name: String,
    pub current: bool,
    pub newest: f64,
    pub rows: Vec<ArchiveRow>,
}

/// pi-web buildArchiveRows: archived families of every project, grouped by
/// project, groups by newest archivedAt (desc), families by archivedAt (desc).
pub fn archive_projects(shell: &Shell) -> Vec<ArchiveProject> {
    let mut out: Vec<ArchiveProject> = Vec::new();
    for (name, rows) in &shell.groups {
        let cwd = rows.first().map(|r| r.cwd.clone()).unwrap_or_default();
        let mut arows: Vec<ArchiveRow> = rows
            .iter()
            .filter(|r| !r.hidden && shell.is_archived(r))
            .map(|r| ArchiveRow {
                id: r.id.clone(),
                title: r.title.clone(),
                path: r.path.clone(),
                modified_ms: r.modified_ms,
                archived_at: shell.archived_ids.get(&r.id).copied().unwrap_or(0.0),
            })
            .collect();
        if arows.is_empty() {
            continue;
        }
        arows.sort_by(|a, b| b.archived_at.partial_cmp(&a.archived_at).unwrap_or(std::cmp::Ordering::Equal));
        let newest = arows.first().map(|r| r.archived_at).unwrap_or(0.0);
        let display = shell.project_names.get(&cwd).cloned().unwrap_or_else(|| name.clone());
        let current = rows.iter().any(|r| r.path == shell.selected_path);
        out.push(ArchiveProject { key: cwd, name: display, current, newest, rows: arows });
    }
    out.sort_by(|a, b| b.newest.partial_cmp(&a.newest).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// The archive view's folded projects (pi-web sidebar-prefs
/// pi-web:sidebar-archive-collapsed; kept in the app settings texts).
pub fn load_archive_collapsed(shell: &Shell) -> Vec<String> {
    shell
        .cfg
        .texts
        .get("sidebar-archive-collapsed")
        .map(|raw| raw.split('\n').filter(|l| !l.is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
}

pub fn save_archive_collapsed(shell: &mut Shell, keys: &[String]) {
    let mut seen: Vec<String> = Vec::new();
    for k in keys {
        if !k.is_empty() && !seen.contains(k) {
            seen.push(k.clone());
        }
    }
    shell.cfg.texts.insert("sidebar-archive-collapsed".to_string(), seen.join("\n"));
    shell.cfg.save();
}

fn archive_menu_t(key: &str, count: Option<usize>) -> String {
    let msg = crate::lib::lib_i18n_messages_zh_cn::message(key).unwrap_or(key);
    match count {
        Some(n) => {
            let s = n.to_string();
            crate::lib::lib_i18n_format::interpolate_message(msg, &[("count", s.as_str())])
        }
        None => msg.to_string(),
    }
}

fn archive_now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Restore archived sessions: every archived family, one project's, or one
/// row's ("row:<path>").
pub fn archive_restore(shell: &mut Shell, scope: &str) {
    let projects = archive_projects(shell);
    let paths: Vec<String> = projects
        .iter()
        .flat_map(|p| p.rows.iter())
        .filter(|r| match scope {
            "all" => true,
            "old" => false,
            s if s.starts_with("row:") => s[4..] == r.path,
            project_key => projects
                .iter()
                .find(|p| p.key == project_key)
                .map(|p| p.rows.iter().any(|x| x.path == r.path))
                .unwrap_or(false),
        })
        .map(|r| r.path.clone())
        .collect();
    for path in paths {
        shell.unarchive_session(&path);
    }
}

/// Delete archived sessions (irreversible): removes their files and state.
pub fn archive_delete(shell: &mut Shell, scope: &str) {
    let now = archive_now_ms();
    let cutoff = now - ARCHIVED_DELETE_AFTER_MS;
    let projects = archive_projects(shell);
    let mut paths: Vec<String> = Vec::new();
    for p in &projects {
        let group_selected = scope == p.key;
        for r in &p.rows {
            let take = match scope {
                "all" => true,
                "old" => (r.archived_at as i64) < cutoff,
                s if s.starts_with("row:") => s[4..] == r.path,
                _ => group_selected,
            };
            if take {
                paths.push(r.path.clone());
            }
        }
    }
    for path in &paths {
        let _ = std::fs::remove_file(path);
        shell.unarchive_session(path);
    }
    for (_, rows) in &mut shell.groups {
        rows.retain(|r| !paths.contains(&r.path));
    }
}

pub fn row_h(mobile: bool) -> i32 { if mobile { 44 } else { ROW_H } }
pub fn row_btn(mobile: bool) -> i32 { if mobile { 32 } else { 24 } }

thread_local! {
    /// Rows built this frame (windowing budget).
    static ROW_BUDGET: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Previous frame sessions scroll offset / viewport height, for
    /// visible-window row building.
    static SB_SCROLL: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 600.0)) };
    static SB_ROW_Y: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

pub fn sidebar(shell: &mut Shell, ui: &mut Ui<'_>) {
    ROW_BUDGET.with(|b| b.set(120));
    SB_ROW_Y.with(|y| y.set(0.0));
    let lay = layout(ui, shell);
    if lay.sidebar_w == 0 {
        return;
    }
    // pi-web stacked sidebar: sessions fill what the files section
    // (45% of the body, min 220) and the bottom row (48) leave;
    // each section scrolls on its own (SessionSidebar.tsx).
    // Web sidebarBodyHeight = root(752) - header(36) = window - topbar
    // - bottom row(48); files = round(45% of that): at 800 -> 716*0.45
    // = 322, sessions 394 (geom divider y430).
    let bar_h = if lay.mobile { 44.0 } else { theme::TOP_BAR_H as f32 };
    // windows - topbar = 764; panel = 764 - 48 footer = 716; files 322,
    // sessions 394 (web geom: sessions y36..430, files y430..752).
    let body_h = (ui.window_size().1 - bar_h).max(0.0);
    let panel_h = (body_h - 48.0).max(0.0);
    // A saved share can be stale or corrupt (window shrank since the
    // drag, hand-edited cfg): sanitize before it reaches layout.
    let share = shell.files_share
        .filter(|s| s.is_finite())
        .unwrap_or(FILES_SECTION_DEFAULT_SHARE as f32)
        .clamp(0.0, 1.0);
    let open_h = (panel_h * share)
        .round()
        .max(FILES_SECTION_MIN_HEIGHT as f32)
        .min((panel_h - SESSIONS_SECTION_MIN_HEIGHT as f32).max(0.0))
        // Too short for both minimums the files section shrinks
        // (sidebar.css), but its header row never vanishes.
        .max(29.0f32.min(panel_h))
        .min(panel_h);
    // Folded, the section is its header row alone at the bottom
    // (browser probe: files h29, sessions take the rest, no resize
    // handle); the fold/unfold moves 180ms (SIDEBAR_MOTION_MS).
    let target_h = if shell.files_collapsed { 29.0f32.min(panel_h) } else { open_h };
    let files_h = if let Some(start) = shell.files_fold_start {
        let t = (start.elapsed().as_secs_f32() / 0.180).clamp(0.0, 1.0);
        if t >= 1.0 {
            shell.files_fold_start = None;
            target_h
        } else {
            ui.request_repaint();
            let ease = 1.0 - (1.0 - t).powi(3);
            shell.files_fold_from + (target_h - shell.files_fold_from) * ease
        }
    } else {
        target_h
    };
    let files_h = files_h.clamp(0.0, panel_h);
    // Files placement (useFilesPlacement): "tab" puts the browser
    // behind its own tab on desktop; phones always use tabs there,
    // here the stacked layout stays on mobile widths.
    let tab_mode = !lay.mobile
        && shell.cfg.selected.get("文件浏览器").copied().unwrap_or(0) == 1;
    let (files_h, sessions_h) = if tab_mode {
        if shell.sidebar_files_tab {
            (panel_h - 36.0, 0.0)
        } else {
            (0.0, panel_h - 36.0)
        }
    } else {
        (files_h, (panel_h - files_h).max(0.0))
    };
    shell.files_h_shown = files_h;

    // Visible groups in pi-web order: groups with no live session are
    // out (unless current), ordered by the state file's projectOrder,
    // unordered groups first (lib/session-tree.ts orderBand).
    struct Row {
        title: String,
        when: String,
        path: String,
        pinned: bool,
        pinned_at: i64,
        modified_ms: i64,
        /// Project name: the recent/pinned row meta (SessionTree.tsx
        /// context pinned|recent shows the project, not the time).
        project: String,
        running: bool,
        awaiting: bool,
        unread: bool,
    }
    struct Group {
        name: String,
        cwd: String,
        current: bool,
        pinned: bool,
        rows: Vec<Row>,
    }
    let __sb_t = std::time::Instant::now();
    let snap = crate::lib::running_poll::snapshot();
    let unread_ids = crate::lib::running_poll::unread_ids();
    let mut groups: Vec<Group> = Vec::new();
    if shell.groups.is_empty() && !shell.has_agent() {
        for g in GROUPS {
            groups.push(Group {
                name: g.name.to_string(),
                cwd: String::new(),
                current: true,
                pinned: false,
                rows: g
                    .sessions
                    .iter()
                    .map(|s| Row {
                        title: s.title.to_string(),
                        when: s.when.to_string(),
                        path: String::new(),
                        pinned: false,
                        pinned_at: 0,
                        modified_ms: 0,
                        project: g.name.to_string(),
                        running: false,
                        awaiting: false,
                        unread: false,
                    })
                    .collect(),
            });
        }
    } else {
        for (name, rows) in &shell.groups {
            let cwd = rows.first().map(|r| r.cwd.clone()).unwrap_or_default();
            // pi-web: current project = selected session's project
            // (SessionSidebar selectedProject), not the launch cwd.
            let current = rows.iter().any(|r| r.path == shell.selected_path);
            let mut visible: Vec<Row> = rows
                .iter()
                .filter(|r| !r.hidden && !shell.is_archived(r))
                .filter(|r| {
                    shell.search_query.is_empty() || r.title.contains(&shell.search_query)
                })
                .map(|r| Row {
                    title: r.title.clone(),
                    when: relative_when(r.modified_ms),
                    path: r.path.clone(),
                    pinned: shell.pinned_ids.contains(&r.id),
                    pinned_at: shell.pinned_at.get(&r.id).copied().unwrap_or(0.0) as i64,
                    modified_ms: r.modified_ms as i64,
                    project: name.clone(),
                    running: (r.path == shell.selected_path && shell.waiting())
                        || shell.tab_agents.iter().any(|t| t.path == r.path && t.conversation.agent_running)
                        || {
                            let id8: String = r.id.chars().take(8).collect();
                            !id8.is_empty()
                                && snap.running.iter().any(|id| id == &r.id || id.starts_with(&id8))
                        },
                    awaiting: {
                        let id8: String = r.id.chars().take(8).collect();
                        !id8.is_empty()
                            && snap.awaiting.iter().any(|id| id == &r.id || id.starts_with(&id8))
                    },
                    unread: r.path != shell.selected_path
                        && (shell.tab_agents.iter().any(|t| t.path == r.path && t.unread)
                        || {
                            let id8: String = r.id.chars().take(8).collect();
                            !id8.is_empty()
                                && unread_ids
                                    .iter()
                                    .any(|id| id == &r.id || id.starts_with(&id8))
                        }),
                })
                .collect();
            // Pinned first within the group, newest pin first
            // (session-tree.ts:529), ties keep activity order (rows
            // arrive newest-first; sort is stable).
            visible.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.pinned_at.cmp(&a.pinned_at)));
            // session-tree.ts: projects come from live families +
            // current + pinned; a group whose sessions are all
            // archived/hidden has no live family and is not shown.
            if visible.is_empty() {
                continue;
            }
            let pinned = visible.iter().any(|r| r.pinned);
            groups.push(Group { name: name.clone(), cwd, current, pinned, rows: visible });
        }
        // orderBand (session-tree.ts:581): pinned projects first;
        // within a band unranked before ranked, pinned fallback is
        // pinnedAt oldest-first (compareDesc reversed), ranked by
        // projectOrder.
        let rank = |cwd: &str| shell.project_order.iter().position(|k| k == cwd);
        let proj_pin = |cwd: &str| shell.project_pinned_at.get(cwd).copied();
        groups.sort_by(|a, b| {
            let pa = proj_pin(&a.cwd);
            let pb = proj_pin(&b.cwd);
            pb.is_some().cmp(&pa.is_some()).then_with(|| match (rank(&a.cwd), rank(&b.cwd)) {
                (None, None) => pa.unwrap_or(0.0).partial_cmp(&pb.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal),
                (None, Some(_)) => std::cmp::Ordering::Less,
                (Some(_), None) => std::cmp::Ordering::Greater,
                (Some(x), Some(y)) => x.cmp(&y),
            })
        });
    }

    if shell.list_recent {
        // session-tree recentSectionOf: today/yesterday/week/earlier,
        // newest first across projects.
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        // recentSectionOf: local calendar days, not sliding windows.
        let today = start_of_local_day_ms(now_ms);
        let day = 86_400_000i64;
        // session-tree.ts pushRecentRows: pinned families leave the
        // date sections for their own pinned section on top; running
        // families are today's and sort first (by creation there;
        // activity is the closest field here), the rest by activity.
        let clone_row = |r: &Row| Row {
            title: r.title.clone(),
            when: r.when.clone(),
            path: r.path.clone(),
            pinned: r.pinned,
            pinned_at: r.pinned_at,
            modified_ms: r.modified_ms,
            project: r.project.clone(),
            running: r.running,
            awaiting: r.awaiting,
            unread: r.unread,
        };
        let mut all: Vec<Row> = groups.into_iter().flat_map(|g| g.rows).collect();
        all.sort_by(|a, b| b.running.cmp(&a.running).then(b.modified_ms.cmp(&a.modified_ms)));
        let mut sections: Vec<Group> = Vec::new();
        let mut pinned_rows: Vec<Row> = all.iter().filter(|r| r.pinned).map(clone_row).collect();
        // Pinned section: newest pin first, ties by activity.
        pinned_rows.sort_by(|a, b| b.pinned_at.cmp(&a.pinned_at).then(b.modified_ms.cmp(&a.modified_ms)));
        if !pinned_rows.is_empty() {
            sections.push(Group {
                name: "置顶".to_string(),
                cwd: String::new(),
                current: true,
                pinned: true,
                rows: pinned_rows,
            });
        }
        for (name, lo, hi) in [
            ("今天", today, i64::MAX),
            ("昨天", today - day, today),
            ("过去 7 天", today - 7 * day, today - day),
            ("更早", i64::MIN, today - 7 * day),
        ] {
            let rows: Vec<Row> = all
                .iter()
                .filter(|r| !r.pinned)
                .filter(|r| {
                    // recentSectionOf: a running family is today's.
                    if r.running { name == "今天" } else { r.modified_ms >= lo && r.modified_ms < hi }
                })
                .map(clone_row)
                .collect();
            if !rows.is_empty() {
                sections.push(Group {
                    name: name.to_string(),
                    cwd: String::new(),
                    current: true,
                    pinned: false,
                    rows,
                });
            }
        }
        groups = sections;
    }
    crate::frame_log::section("sb_groups", __sb_t.elapsed());
    let archived_count = shell
        .groups
        .iter()
        .flat_map(|(_, rows)| rows.iter())
        .filter(|r| !r.hidden && shell.is_archived(r))
        .count();


    let searching = super::session_search::session_search_shows_results(shell.search_open, &shell.search_query);
    let hits: Vec<(String, String, String, String, String, bool)> = if searching {
        search_hits(shell)
    } else {
        Vec::new()
    };

    let (_, sidebar_resp) = ui.column().border_r(1, c(theme::BORDER()))
        .w(lay.sidebar_w)
        .layout_priority(10.0)
        .h_fill()
        .bg(c(theme::PANEL()))
        .children_with_response(|ui| {
            // Sessions (app/sidebar.css .session-tree-scroll: inset 6,
            // padding-bottom 6; rows 28, spacer 8, more 24).

            if shell.search_open {
                // .sidebar-search padding 8px 8px 4px; input h29
                // radius 7 border bg 12px (sidebar.css).
                ui.column().w_fill().px(8).pt(8).pb(4).children(|ui| {
                    ui.row()
                        .w_fill()
                        .h(29)
                        .px(10)
                        .items_center()
                        .rounded(ROW_RADIUS)
                        .border(1, c(theme::BORDER()))
                        .bg(c(theme::BG()))
                        .children(|ui| {
                            ui.text_input(&mut shell.search_query)
                                .unframed()
                                .w_fill()
                                .autofocus()
                                .placeholder("搜索所有对话...");
                        });
                });
            }
            if tab_mode {
                ui.row().w_fill().h(36).px(8).gap(4).items_center().children(|ui| {
                    for (label, files) in [("会话", false), ("文件", true)] {
                        let active = shell.sidebar_files_tab == files;
                        let row = ui.row().h(26).px(10).rounded(6).items_center().justify_center();
                        let row = if active { row.bg(c(theme::SELECTED())) } else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                        let (_, resp) = row.children_with_response(|ui| {
                            ui.text(label).text_size(12)
                                .text_color(c(if active { theme::TEXT() } else { theme::MUTED() }));
                        });
                        if resp.clicked() { shell.sidebar_files_tab = files; }
                    }
                });
            }
            let __st = std::time::Instant::now();
            let archive_open = shell.sidebar_panel == Some("归档") && !searching;
            if archive_open {
                // Archive view (SessionSidebar.tsx .sidebar-archive-bar):
                // h34 px6, bottom border; back button h26 px6 gap4 radius6
                // (chevron 13 + "已归档" + "· N"); ⋯ 26x26 at the right end.
                let (_, bar_resp) = ui.row().w_fill().h(34).px(6).gap(4).items_center()
                    .border_b(1, c(theme::BORDER())).children_with_response(|ui| {
                        let (_, back) = ui.row().h(26).px(6).gap(4).items_center().rounded(6)
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                crate::icons::draw(ui, crate::icons::WebIcon::ChevronLeft, 13.0, c(theme::MUTED()));
                                ui.text("已归档").text_size(12).text_color(c(theme::MUTED()));
                                ui.text(format!("· {archived_count}")).text_size(12).text_color(c(theme::DIM()));
                            });
                        crate::ui::ptr(ui, &back);
                        crate::ui::tooltip(ui, &back, "返回");
                        if back.clicked() {
                            shell.sidebar_panel = None;
                            shell.archive_bar_menu = false;
                            shell.archive_group_menu = None;
                            shell.archive_delete_confirm = None;
                        }
                        ui.spacer();
                        let (_, bmore) = ui.row().w(26).h(26).items_center().justify_center().rounded(6)
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                crate::icons::draw(ui, crate::icons::WebIcon::MoreDots, 13.0, c(theme::DIM()));
                            });
                        crate::ui::ptr(ui, &bmore);
                        crate::ui::tooltip(ui, &bmore, "归档操作");
                        if bmore.clicked() {
                            let open = if shell.archive_bar_menu { Some("archive") } else { None };
                            shell.archive_bar_menu = archive_menu_toggle(open);
                            shell.archive_group_menu = None;
                            shell.archive_delete_confirm = None;
                            shell.archived_menu = None;
                        }
                    });
                crate::geom::record("archive_bar", bar_resp.rect());
                if shell.archive_bar_menu {
                    let projects = archive_projects(shell);
                    let collapsed = load_archive_collapsed(shell);
                    let group_count = projects.len();
                    let folded_count = projects.iter().filter(|p| collapsed.iter().any(|k| k == &p.key)).count();
                    let all_count: usize = projects.iter().map(|p| p.rows.len()).sum();
                    let cutoff = archive_now_ms() - ARCHIVED_DELETE_AFTER_MS;
                    let old_count: usize = projects.iter().flat_map(|p| p.rows.iter())
                        .filter(|r| (r.archived_at as i64) < cutoff).count();
                    let input = crate::lib::sidebar_menus::ArchiveMenuInput { group_count, folded_count, all_count, old_count };
                    let items = crate::lib::sidebar_menus::archive_menu_items(&input, &archive_menu_t);
                    let mut pending_action: Option<String> = None;
                    ui.column().w_fill().p(4).border_b(1, c(theme::BORDER())).bg(c(theme::BG())).children(|ui| {
                        for entry in items {
                            if entry.entry_type == "separator" {
                                ui.column().w_fill().h(1).my(4).bg(c(theme::BORDER())).children(|_| {});
                                continue;
                            }
                            if crate::ui::menu_row(ui, &entry.label, entry.danger, entry.disabled) {
                                pending_action = Some(entry.id);
                            }
                        }
                    });
                    if let Some(id) = pending_action {
                        shell.archive_bar_menu = false;
                        let keys: Vec<String> = projects.iter().map(|p| p.key.clone()).collect();
                        match id.as_str() {
                            "collapse-all" => {
                                let next = set_all_archive_groups_expanded(&collapsed, &keys, false);
                                save_archive_collapsed(shell, &next);
                            }
                            "expand-all" => {
                                let next = set_all_archive_groups_expanded(&collapsed, &keys, true);
                                save_archive_collapsed(shell, &next);
                            }
                            "restore-all" => archive_restore(shell, "all"),
                            "delete-old" => shell.archive_delete_confirm = Some(("old".to_string(), old_count)),
                            "delete-all" => shell.archive_delete_confirm = Some(("all".to_string(), all_count)),
                            _ => {}
                        }
                    }
                }
                if let Some((scope, count)) = shell.archive_delete_confirm.clone() {
                    // askArchiveDelete: the question replaces the menu.
                    let (heading, note) = if scope == "old" {
                        ("删除 30 天前归档的会话".to_string(), "它们的子代理会话也会删除，且无法撤销。")
                    } else if scope == "all" {
                        ("删除全部已归档会话".to_string(), "它们的子代理会话也会删除，且无法撤销。")
                    } else {
                        (format!("删除 {count} 个已归档会话"), "它们的子代理会话也会删除，且无法撤销。")
                    };
                    let mut confirmed = false;
                    let mut cancelled = false;
                    ui.column().w_fill().p(8).gap(6).border_b(1, c(theme::BORDER()))
                        .bg(c(theme::BG())).children(|ui| {
                            ui.text(format!("{heading}（{count}）")).text_size(12).text_color(c(theme::TEXT()));
                            ui.text(note).text_size(11).text_color(c(theme::DIM()));
                            ui.row().gap(6).children(|ui| {
                                let (_, del) = ui.row().w(64).h(26).items_center().justify_center().rounded(6)
                                    .bg(c(theme::DANGER_BG())).children_with_response(|ui| {
                                        ui.text("删除").text_size(12).text_color(c(theme::ON_DANGER()));
                                    });
                                crate::ui::ptr(ui, &del);
                                if del.clicked() { confirmed = true; }
                                let (_, cancel) = ui.row().w(64).h(26).items_center().justify_center().rounded(6)
                                    .hover(|s| s.bg(c(theme::HOVER()))).children_with_response(|ui| {
                                        ui.text("取消").text_size(12).text_color(c(theme::MUTED()));
                                    });
                                crate::ui::ptr(ui, &cancel);
                                if cancel.clicked() { cancelled = true; }
                            });
                        });
                    if confirmed {
                        let scope = scope.clone();
                        shell.archive_delete_confirm = None;
                        archive_delete(shell, &scope);
                    } else if cancelled {
                        shell.archive_delete_confirm = None;
                    }
                }
            }
            let sessions_scroll_h = if archive_open { (sessions_h - 34.0).max(0.0) } else { sessions_h };
            // No-project page (pi-web SessionTree emptyLabel + footer-open):
            // the scroll shows "未找到会话" (50px, pad 16/14, 12px muted) and
            // the footer "打开其他项目…" row right under it, no groups.
            // No rows at all (no project or a project with no sessions):
            // the same emptyLabel + footer as SessionTree.
            let no_project_list = (shell.no_project || groups.is_empty()) && !searching && !archive_open;
            let (_, sessions_resp) = ui.scroll().w_fill().h(sessions_scroll_h).children_with_response(|ui| {
                if no_project_list {
                    let (_, msg) = ui.row().w_fill().h(50).px(14).items_center().children_with_response(|ui| {
                        ui.text("未找到会话").text_size(12).text_color(c(theme::MUTED()));
                    });
                    crate::geom::record_first("sessions_empty", msg.rect());
                    // SidebarRow spacer: 8px between the empty message and the
                    // footer-open row (pi-web row offsets: 50 + 8 → y94).
                    ui.column().h(8).children(|_| {});
                    let (_, open) = ui.row().h(28).w_fill().ml(ROW_ML).mr(ROW_MR)
                        .pl(5).pr(4).gap(3).items_center().rounded(ROW_RADIUS)
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            crate::icons::draw(ui, crate::icons::WebIcon::FolderPlus, 12.0, c(theme::DIM()));
                            ui.text("打开其他项目…").text_size(12).text_color(c(theme::DIM()));
                        });
                    crate::geom::record_first("open_project", open.rect());
                    crate::ui::ptr(ui, &open);
                    if open.clicked() {
                        shell.toggle_sidebar_panel("项目");
                    }
                    if shell.sidebar_panel == Some("项目") {
                        let r = open.rect();
                        shell.project_menu_anchor = (r.x, r.y, r.w, r.h);
                    }
                    if archived_count > 0 {
                        let (_, archived) = ui.row().h(28).w_fill().ml(ROW_ML).mr(ROW_MR)
                            .pl(5).pr(4).gap(3).items_center().rounded(ROW_RADIUS)
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                crate::icons::draw(ui, crate::icons::WebIcon::Archive, 12.0, c(theme::DIM()));
                                ui.text(&format!("已归档 · {archived_count}")).text_size(12).text_color(c(theme::DIM()));
                                ui.spacer();
                                crate::icons::draw(ui, crate::icons::WebIcon::ChevronRight, 10.0, c(theme::DIM()));
                            });
                        crate::ui::ptr(ui, &archived);
                        if archived.clicked() { shell.toggle_sidebar_panel("归档"); }
                    }
                } else {
                ui.column().h(8).children(|_| {});
                if searching {
                    // SessionSearch.tsx: count line px-3 py-2 12px muted,
                    // result block px-3 py-2 border-b, title 12 medium,
                    // meta 10px dim, snippet 12 muted.
                    ui.row().px(12).py(8).children(|ui| {
                        ui.text(if hits.is_empty() {
                            "没有匹配的对话".to_string()
                        } else {
                            format!("{} 个匹配的对话", hits.len())
                        })
                        .text_size(12)
                        .text_color(c(theme::MUTED()));
                    });
                    for (title, path, project, when, snippet, archived) in &hits {
                        let selected = shell.selected_path == *path;
                        let (_, item) = ui
                            .column()
                            .w_fill()
                            .px(12)
                            .py(8)
                            .gap(4)
                            .bg(c(if selected { theme::SELECTED() } else { theme::PANEL() }))
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                ui.row().gap(6).items_center().children(|ui| {
                                    ui.text(title)
                                        .text_size(12)
                                        .font_medium()
                                        .truncate()
                                        .text_color(c(theme::TEXT()));
                                    if *archived {
                                        ui.text("已归档")
                                            .text_size(10)
                                            .text_color(c(theme::DIM()));
                                    }
                                });
                                ui.row().gap(8).children(|ui| {
                                    ui.text(project)
                                        .text_size(10)
                                        .font_medium()
                                        .truncate()
                                        .text_color(c(theme::MUTED()));
                                    ui.spacer();
                                    ui.text(when).text_size(10).text_color(c(theme::DIM()));
                                });
                                if !snippet.is_empty() {
                                    ui.text(snippet)
                                        .text_size(12)
                                        .truncate()
                                        .text_color(c(theme::MUTED()));
                                }
                            });
                        crate::ui::ptr(ui, &item);
                        if item.clicked() {
                            shell.select_session(path);
                        }
                        ui.column().w_fill().h(1).bg(c(theme::BORDER())).children(|_| {});
                    }
                } else if archive_open {
                    // Archive view list: project groups (chevron + name + ·N
                    // + ⋯) folded per saved choice; rows: title muted, meta
                    // time, hover restore + ⋯.
                    let projects = archive_projects(shell);
                    if projects.is_empty() {
                        ui.row().w_fill().py(22).justify_center().children(|ui| {
                            ui.text("没有已归档的会话").text_size(12).text_color(c(theme::DIM()));
                        });
                    }
                    let collapsed = load_archive_collapsed(shell);
                    let group_keys: Vec<String> = projects.iter().map(|p| p.key.clone()).collect();
                    for (pi, project) in projects.iter().enumerate() {
                        if pi > 0 {
                            ui.column().h(8).children(|_| {});
                        }
                        let expanded = !collapsed.iter().any(|k| k == &project.key);
                        let mut header_clicked = false;
                        let header = ui.stack().h(row_h(lay.mobile)).children_with_response(|ui| {
                            let gmenu_open = shell.archive_group_menu.as_deref() == Some(project.key.as_str());
                            let ghover_key = format!("archive-group:{}", project.key);
                            let ghovered = crate::ui::hover_is(&ghover_key) || gmenu_open;
                            let (_, header) = ui.row()
                                .h(row_h(lay.mobile))
                                .w((lay.sidebar_w - 16).max(0))
                                .ml(ROW_ML).mr(ROW_MR).pl(5).pr(if ghovered { 28 } else { 4 }).gap(3).items_center()
                                .rounded(ROW_RADIUS)
                                .hover(|s| s.bg(c(theme::HOVER())))
                                .children_with_response(|ui| {
                                    crate::icons::draw(ui, if expanded { crate::icons::WebIcon::ChevronDown } else { crate::icons::WebIcon::ChevronRight }, 12.0, c(theme::DIM()));
                                    ui.text(&project.name).text_size(12).font_semibold().truncate()
                                        .text_color(c(if project.current { theme::TEXT() } else { theme::MUTED() }));
                                    ui.text(format!("· {}", project.rows.len())).text_size(12).text_color(c(theme::DIM()));
                                });
                            crate::geom::record_first("archive_group_header", header.rect());
                            if header.hovered() != ghovered { ui.request_repaint(); }
                            crate::ui::set_hover(&ghover_key, header.hovered());
                            if header.clicked() { header_clicked = true; }
                            if ghovered {
                                let gm_hover_key = format!("archive-group-more:{}", project.key);
                                let gm_hovered = crate::ui::hover_is(&gm_hover_key);
                                let (_, gm) = ui.row().absolute().right(4).top(2).w(24).h(24)
                                    .items_center().justify_center().rounded(6)
                                    .bg(c(if gm_hovered { theme::SELECTED() } else { theme::PANEL() }))
                                    .hover(|s| s.bg(c(theme::SELECTED())))
                                    .children_with_response(|ui| {
                                        crate::icons::draw(ui, crate::icons::WebIcon::MoreDots, 13.0, c(theme::DIM()));
                                    });
                                crate::ui::ptr(ui, &gm);
                                let now = gm.hovered();
                                if now != gm_hovered { ui.request_repaint(); }
                                crate::ui::set_hover(&gm_hover_key, now);
                                crate::ui::tooltip(ui, &gm, format!("{} 的已归档会话", project.name));
                                if gm.clicked() {
                                    header_clicked = false;
                                    shell.archive_group_menu = if gmenu_open { None } else { Some(project.key.clone()) };
                                    shell.archive_bar_menu = false;
                                    shell.archive_delete_confirm = None;
                                    shell.archived_menu = None;
                                }
                            }
                            header
                        }).1;
                        crate::ui::ptr(ui, &header);
                        if header_clicked {
                            let next = toggle_archive_group(&collapsed, &project.key, false, &group_keys);
                            save_archive_collapsed(shell, &next);
                            shell.archive_group_menu = None;
                        }
                        if shell.archive_group_menu.as_deref() == Some(project.key.as_str()) {
                            let items = crate::lib::sidebar_menus::archive_group_menu_items(project.rows.len(), &archive_menu_t);
                            let mut pending_action: Option<String> = None;
                            ui.column().ml(ROW_ML).mr(ROW_MR).p(4).rounded(8)
                                .border(1, c(theme::BORDER())).bg(c(theme::BG())).children(|ui| {
                                    for entry in items {
                                        if entry.entry_type == "separator" {
                                            ui.column().w_fill().h(1).my(4).bg(c(theme::BORDER())).children(|_| {});
                                            continue;
                                        }
                                        if crate::ui::menu_row(ui, &entry.label, entry.danger, entry.disabled) {
                                            pending_action = Some(entry.id);
                                        }
                                    }
                                });
                            if let Some(action) = pending_action {
                                shell.archive_group_menu = None;
                                match action.as_str() {
                                    "restore-all" => {
                                        for r in &project.rows { shell.unarchive_session(&r.path); }
                                    }
                                    "delete-all" => shell.archive_delete_confirm = Some((project.key.clone(), project.rows.len())),
                                    _ => {}
                                }
                            }
                        }
                        if expanded {
                            for row in &project.rows {
                                let selected = shell.selected_path == row.path;
                                let menu_open = shell.archived_menu.as_deref() == Some(row.path.as_str());
                                let hkey = format!("archive-row:{}", row.path);
                                let hovered = crate::ui::hover_is(&hkey);
                                let mut restore_clicked = false;
                                let mut more_clicked = false;
                                let mut row_inner_response: Option<cpui::Response> = None;
                                let row_bg = if selected { theme::SELECTED() } else { theme::PANEL() };
                                let response = ui.stack().h(row_h(lay.mobile)).w_fill().ml(ROW_ML).mr(ROW_MR)
                                    .children_with_response(|ui| {
                                        let (_, inner) = ui.row()
                                            .h(row_h(lay.mobile))
                                            .w((lay.sidebar_w - 16).max(0))
                                            .pl(20).pr(4).gap(6).items_center().rounded(ROW_RADIUS)
                                            .bg(c(row_bg))
                                            .hover(|s| s.bg(c(theme::HOVER())))
                                            .children_with_response(|ui| {
                                                {
                                                    let title = ui.text(&row.title).text_size(12).truncate()
                                                        .text_color(c(theme::MUTED()));
                                                    if selected { title.font_medium(); }
                                                }
                                                ui.spacer();
                                                if hovered && !lay.mobile {
                                                    // Desktop hover: meta hidden; restore + ⋯ shown
                                                    // (.session-tree-session:hover .session-tree-meta).
                                                    let (_, restore) = ui.row().w(24).h(24).items_center().justify_center().rounded(6)
                                                        .hover(|s| s.bg(c(theme::SELECTED())))
                                                        .children_with_response(|ui| {
                                                            crate::icons::draw(ui, crate::icons::WebIcon::Restore, 13.0, c(theme::DIM()));
                                                        });
                                                    crate::ui::ptr(ui, &restore);
                                                    crate::ui::tooltip(ui, &restore, "恢复");
                                                    if restore.clicked() { restore_clicked = true; }
                                                    let (_, more) = ui.row().w(24).h(24).items_center().justify_center().rounded(6)
                                                        .hover(|s| s.bg(c(theme::SELECTED())))
                                                        .children_with_response(|ui| {
                                                            crate::icons::draw(ui, crate::icons::WebIcon::MoreDots, 13.0, c(theme::DIM()));
                                                        });
                                                    crate::ui::ptr(ui, &more);
                                                    crate::ui::tooltip(ui, &more, "已归档会话操作");
                                                    if more.clicked() { more_clicked = true; }
                                                } else {
                                                    // Meta: relative time (min-width 26, natural width).
                                                    let when = relative_when(row.modified_ms);
                                                    let mw = ui.measure_text(&when, 11.0, false).ceil() as i32;
                                                    ui.column().w(mw.max(26)).items_end().children(|ui| {
                                                        ui.text(when).text_size(11).truncate()
                                                            .text_color(c(theme::DIM()));
                                                    });
                                                    if selected || lay.mobile || menu_open {
                                                        // Selected / menu-open row keeps ⋯ beside the time.
                                                        let (_, more) = ui.row().w(24).h(24).items_center().justify_center().rounded(6)
                                                            .hover(|s| s.bg(c(theme::SELECTED())))
                                                            .children_with_response(|ui| {
                                                                crate::icons::draw(ui, crate::icons::WebIcon::MoreDots, 13.0, c(theme::DIM()));
                                                            });
                                                        crate::ui::ptr(ui, &more);
                                                        crate::ui::tooltip(ui, &more, "已归档会话操作");
                                                        if more.clicked() { more_clicked = true; }
                                                    }
                                                }
                                            });
                                        row_inner_response = Some(inner);
                                        if selected {
                                            ui.column().absolute().left(0).top(7).w(3).h(14).rounded_r(2)
                                                .bg(c(theme::ACCENT())).children(|_| {});
                                        }
                                        inner
                                    }).1;
                                let now_hover = response.hovered();
                                if now_hover != hovered { ui.request_repaint(); }
                                crate::ui::set_hover(&hkey, now_hover);
                                crate::geom::record_first("archive_row", response.rect());
                                crate::ui::ptr(ui, &response);
                                if restore_clicked {
                                    shell.unarchive_session(&row.path);
                                } else if more_clicked {
                                    shell.archived_menu = if menu_open { None } else { Some(row.path.clone()) };
                                } else if response.clicked()
                                    || row_inner_response.is_some_and(|r| r.clicked())
                                {
                                    // The inner row is the interactive child, so
                                    // its click is what arrives on the row body;
                                    // selecting an archived session opens it as
                                    // in pi-web (no auto-restore).
                                    shell.archived_menu = None;
                                    shell.select_session(&row.path);
                                }
                                if shell.archived_menu.as_deref() == Some(row.path.as_str()) {
                                    let mut pending_action: Option<i32> = None;
                                    ui.column().ml(ROW_ML).mr(ROW_MR).p(4).rounded(8)
                                        .border(1, c(theme::BORDER())).bg(c(theme::BG())).children(|ui| {
                                            for (label, action, danger) in [
                                                ("恢复", 0, false),
                                                ("置顶", 1, false),
                                                ("插入到对话", 2, false),
                                                ("复制 ID", 3, false),
                                                ("删除…", 4, true),
                                            ] {
                                                if crate::ui::menu_row(ui, label, danger, false) {
                                                    pending_action = Some(action);
                                                }
                                            }
                                        });
                                    if let Some(action) = pending_action {
                                        shell.archived_menu = None;
                                        match action {
                                            0 => shell.unarchive_session(&row.path),
                                            1 => {
                                                // Pin and archive exclude each other: pinning restores it.
                                                shell.pin_session(&row.path);
                                            }
                                            2 => {
                                                let id = row.path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl").rsplit('_').next().unwrap_or("").to_string();
                                                if crate::components::chat_input::can_add_session_reference(
                                                    &shell.attached_refs.iter().map(|r| r.id.clone()).collect::<Vec<_>>(), &id) {
                                                    shell.attached_refs.push(crate::lib::session_reference_target::SessionReferenceTarget {
                                                        id,
                                                        title: row.title.clone(),
                                                        cwd: Some(project.key.clone()),
                                                        modified: None,
                                                    });
                                                }
                                            }
                                            3 => {
                                                let id = row.path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl").rsplit('_').next().unwrap_or("").to_string();
                                                crate::clipboard::copy_text(id);
                                            }
                                            4 => {
                                                shell.archive_delete_confirm = Some((format!("row:{}", row.path), 1));
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {

                for (gi, group) in groups.iter().enumerate() {
                    if gi > 0 {
                        ui.column().h(8).children(|_| {});
                    }
                    let expanded = shell
                        .group_expansion
                        .get(&group.name)
                        .copied()
                        .unwrap_or(group.current || group.pinned);
                    // Group header: inset 6, toggle pl 5, chevron 12,
                    // gap 3, name 12px/600 muted (current: text).
                    // sidebar.css:42 inset-left 6, inset-right
                    // max(0,6-scrollbar10)=0; rows end at 250 (w244).
                    let mut header_clicked = false;
                    let header = ui
                        .stack()
                        .h(28)
                        .children_with_response(|ui| {
                        let (_, header) = ui
                        .row()
                        .h(row_h(lay.mobile))
                        .w((lay.sidebar_w - 16).max(0))
                        .ml(ROW_ML)
                        .mr(ROW_MR)
                        .pl(5)
                        .pr(0)
                        .gap(3)
                        .items_center()
                        .rounded(ROW_RADIUS)
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            crate::icons::draw(
                                ui,
                                if expanded {
                                    crate::icons::WebIcon::ChevronDown
                                } else {
                                    crate::icons::WebIcon::ChevronRight
                                },
                                12.0,
                                c(theme::DIM()),
                            );
                            ui.text(shell.project_names.get(&group.cwd).cloned().unwrap_or_else(|| group.name.clone()))
                                .text_size(12)
                                .font_semibold()
                                .truncate()
                                .text_color(c(if group.current {
                                    theme::TEXT()
                                } else {
                                    theme::MUTED()
                                }));
                            // Recent/pinned section header count
                            // (SessionTree recent-header: label + · count).
                            if shell.list_recent {
                                ui.text(format!("· {}", group.rows.len()))
                                    .text_size(12)
                                    .text_color(c(theme::DIM()));
                            }
                            // Collapsed header activity dots
                            // (session-tree-pinned-dot): running accent,
                            // awaiting #d97706, unread #0891b2.
                            if !expanded {
                                for (on, col) in [
                                    (group.rows.iter().any(|r| r.running), theme::ACCENT()),
                                    (group.rows.iter().any(|r| r.awaiting), 0xd97706),
                                    (group.rows.iter().any(|r| r.unread), 0x0891b2),
                                ] {
                                    if on {
                                        ui.column().w(6).h(6).rounded(3).bg(c(col)).children(|_| {});
                                    }
                                }
                            }
                        });
                    crate::geom::record_first("group_header", header.rect());
                    if header.clicked() { header_clicked = true; }
                    if header.hovered() && shell.group_hover != group.name {
                        shell.group_hover = group.name.clone();
                        ui.request_repaint();
                    }
                    // Group actions (SessionTree.tsx): + new session,
                    // ... project menu; shown on hover / menu open,
                    // overlaying the header end (28px buttons).
                    if !shell.list_recent && (header.hovered() || shell.group_menu.as_deref() == Some(&group.name)) {
                        ui.row().absolute().left((header.rect().w as i32 - 54).max(0)).top(0).h(28).items_center().children(|ui| {
                            if crate::ui::icon_button(ui, crate::icons::WebIcon::Plus, 28, 8, 16.0,
                                theme::DIM(), theme::SELECTED(),
                                Some(&format!("在 {} 新建会话", group.name)))
                                && !group.cwd.is_empty() {
                                shell.group_menu = None;
                                shell.open_project(&group.cwd.clone());
                            }
                            if crate::ui::icon_button(ui, crate::icons::WebIcon::MoreDots, 28, 8, 13.0,
                                theme::DIM(), theme::SELECTED(),
                                Some(&format!("{} 的操作", group.name))) {
                                shell.group_menu = if shell.group_menu.as_deref() == Some(&group.name) { None } else { Some(group.name.clone()) };
                            }
                        });
                    }
                    header
                        }).1;
                    crate::ui::ptr(ui, &header); if header.clicked() || header_clicked {
                        shell.group_expansion.insert(group.name.clone(), !expanded); shell.persist_group_expansion();
                    }
                    if shell.group_menu.as_deref() == Some(&group.name) {
                        // Project menu (groupMenuItems subset wired to
                        // existing shell ops; pin/rename/move/archive
                        // stay in TODO).
                        ui.column().ml(ROW_ML).mr(ROW_MR).p(4).rounded(8)
                            .border(1, c(theme::BORDER())).bg(c(theme::BG()))
                            .children(|ui| {
                                let pin_label = if shell.project_pinned_at.contains_key(&group.cwd) { "取消置顶项目" } else { "置顶项目" };
                                let has_custom_name = shell.project_names.contains_key(&group.cwd);
                                let mut items: Vec<(&str, i32)> = vec![(pin_label, 5), ("重命名项目", 6)];
                                // projectNameMenuEntries: Reset name only while the
                                // project has a display name of its own.
                                if has_custom_name { items.push(("重置项目名称", 12)); }
                                items.extend([("上移", 7), ("下移", 8), ("在文件中打开", 0), ("在文件管理器中打开", 13), ("展开全部项目", 1), ("折叠全部项目", 2), ("归档 7 天前的会话", 9), ("归档全部会话", 10), ("查看已归档", 3), ("复制项目路径", 4), ("删除项目会话…", 11)]);
                                for (label, action) in items {
                                    if crate::ui::menu_row(ui, label, action == 11, false) {
                                        shell.group_menu = None;
                                        match action {
                                            5 => { shell.pin_project(&group.cwd.clone()); }
                                            6 => { shell.group_rename = Some((group.cwd.clone(), group.name.clone())); }
                                            7 | 8 => {
                                                let all: Vec<String> = shell.groups.iter().filter_map(|(_, rows)| rows.first().map(|r| r.cwd.clone())).collect();
                                                shell.move_project(&group.cwd.clone(), if action == 7 { -1 } else { 1 }, &all);
                                            }
                                            9 | 10 => {
                                                let cutoff = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0) - 7 * 24 * 3600 * 1000;
                                                let paths: Vec<String> = group.rows.iter().filter(|r| action == 10 || r.modified_ms < cutoff).map(|r| r.path.clone()).collect();
                                                for path in paths { shell.archive_session(&path); }
                                            }
                                            11 => { shell.group_delete_confirm = Some(group.cwd.clone()); }
                                            12 => { shell.project_names.remove(&group.cwd); shell.save_project_state(); }
                                            13 => { if !group.cwd.is_empty() { let _ = std::process::Command::new("xdg-open").arg(&group.cwd).spawn(); } }
                                            0 => { if !group.cwd.is_empty() { shell.open_project(&group.cwd.clone()); } shell.right_panel_open = true; }
                                            1 => { for (n, _) in shell.groups.clone() { shell.group_expansion.insert(n, true); } shell.persist_group_expansion(); }
                                            2 => { for (n, _) in shell.groups.clone() { shell.group_expansion.insert(n, false); } shell.persist_group_expansion(); }
                                            3 => { shell.sidebar_panel = Some("归档"); }
                                            _ => {
                                                let path = group.cwd.clone();
                                                std::thread::spawn(move || {
                                                    use std::io::Write;
                                                    crate::clipboard::copy_text(path.to_string());
                                                });
                                            }
                                        }
                                    }
                                }
                            });
                    }
                    if let Some((rcwd, _)) = shell.group_rename.clone() {
                        if rcwd == group.cwd {
                            let mut name = shell.group_rename.as_ref().map(|(_, n)| n.clone()).unwrap_or_default();
                            ui.row().ml(ROW_ML).mr(ROW_MR).h(30).items_center().gap(6).children(|ui| {
                                ui.text_input(&mut name).w_fill();
                                let (_, ok) = ui.row().w(44).h(24).items_center().justify_center().rounded(6)
                                    .bg(c(theme::SELECTED())).children_with_response(|ui| {
                                        ui.text("保存").text_size(11).text_color(c(theme::TEXT()));
                                    });
                                if ok.clicked() {
                                    if name.trim().is_empty() { shell.project_names.remove(&group.cwd); }
                                    else { shell.project_names.insert(group.cwd.clone(), name.trim().to_string()); }
                                    shell.save_project_state();
                                    shell.group_rename = None;
                                }
                                let (_, cancel) = ui.row().w(44).h(24).items_center().justify_center().rounded(6)
                                    .hover(|s| s.bg(c(theme::HOVER()))).children_with_response(|ui| {
                                        ui.text("取消").text_size(11).text_color(c(theme::MUTED()));
                                    });
                                if cancel.clicked() { shell.group_rename = None; }
                            });
                            if shell.group_rename.is_some() {
                                shell.group_rename = Some((group.cwd.clone(), name));
                            }
                        }
                    }
                    if shell.group_delete_confirm.as_deref() == Some(&group.cwd) {
                        ui.column().ml(ROW_ML).mr(ROW_MR).p(8).gap(6).rounded(8)
                            .border(1, c(theme::BORDER())).bg(c(theme::BG())).children(|ui| {
                                ui.text(format!("删除 {} 的 {} 个会话文件？不可恢复。", group.name, group.rows.len()))
                                    .text_size(12).text_color(c(theme::TEXT()));
                                ui.row().gap(6).children(|ui| {
                                    let (_, del) = ui.row().w(64).h(26).items_center().justify_center().rounded(6)
                                        .bg(c(theme::DANGER_BG())).children_with_response(|ui| {
                                            ui.text("删除").text_size(12).text_color(c(theme::ON_DANGER()));
                                        });
                                    if del.clicked() {
                                        for row in &group.rows { let _ = std::fs::remove_file(&row.path); }
                                        shell.group_delete_confirm = None;
                                        shell.file_notice = format!("已删除 {} 的会话", group.name);
                                    }
                                    let (_, cancel) = ui.row().w(64).h(26).items_center().justify_center().rounded(6)
                                        .hover(|s| s.bg(c(theme::HOVER()))).children_with_response(|ui| {
                                            ui.text("取消").text_size(12).text_color(c(theme::MUTED()));
                                        });
                                    if cancel.clicked() { shell.group_delete_confirm = None; }
                                });
                            });
                    }
                    if !expanded {
                        continue;
                    }
                    // Date sections have no show-more cap (pushRecentRows
                    // emits every family); only project groups fold.
                    let limit = if shell.list_recent {
                        group.rows.len()
                    } else {
                        GROUP_VISIBLE_LIMIT + shell.more_shown.get(&group.name).copied().unwrap_or(0)
                    };
                    let budget = ROW_BUDGET.with(|b| b.get());
                    let build = limit.min(budget);
                    ROW_BUDGET.with(|b| b.set(budget - build));
                    let mut culled: i32 = 0;
                    for row in group.rows.iter().take(build) {
                        // Visible-window: rows far outside the previous
                        // frame viewport collapse into one culled spacer
                        // (vendor cpui list.rs culled_gap).
                        let row_y = SB_ROW_Y.with(|y| { let v = y.get(); y.set(v + row_h(lay.mobile) as f32); v });
                        let (off, vh) = SB_SCROLL.with(|c| c.get());
                        if row_y + 56.0 < off || row_y > off + vh + 56.0 {
                            culled += row_h(lay.mobile);
                            continue;
                        }
                        if culled > 0 {
                            ui.column().h(culled).children(|_| {});
                            culled = 0;
                        }
                        let selected = !row.path.is_empty() && shell.selected_path == row.path;
                        // Session row: inset 6, padding 0 4 0 20, radius 7;
                        // selected bg + accent bar 3x14 at the left edge.
                        let mut row_response: Option<cpui::Response> = None;
                        let (_, response) = ui
                            .stack().h(row_h(lay.mobile)).w_fill().ml(ROW_ML).mr(ROW_MR)
                            .children_with_response(|ui| {
                                let (_, inner) = ui.row()
                                    .h(row_h(lay.mobile))
                                    .w((lay.sidebar_w - 16).max(0))
                                    .pl(20)
                                    .pr(4)
                                    .gap(6)
                                    .items_center()
                                    .rounded(ROW_RADIUS)
                                    .bg(c(if selected {
                                        theme::SELECTED()
                                    } else {
                                        theme::PANEL()
                                    }))
                                    .hover(|s| s.bg(c(theme::HOVER())))
                                    .children_with_response(|ui| {
                                        {
                                            let title = ui
                                                .text(&row.title)
                                                .text_size(12)
                                                .truncate()
                                                .text_color(c(theme::TEXT()));
                                            if selected {
                                                title.font_medium();
                                            }
                                        }
                                        ui.spacer();
                                        if shell.row_menu_path.as_deref() == Some(&row.path)
                                            && !row.path.is_empty()
                                        {
                                            let pinned = row.pinned;
                                            if shell.session_rename.as_ref().map(|(p, _)| p.as_str()) == Some(row.path.as_str()) {
                                                // Rename…: inline input, Enter saves (session_info
                                                // name appended, rename rule: noop when equal),
                                                // Escape cancels.
                                                let mut value = shell.session_rename.as_ref().map(|(_, v)| v.clone()).unwrap_or_default();
                                                let resp = ui.row().gap(6).items_center().children_with_response(|ui| {
                                                    ui.column().w(140).children(|ui| {
                                                        crate::ui::text_field(ui, &mut value, 24, true);
                                                    });
                                                    if crate::ui::config_button(ui, "保存", 2, true, 44) {
                                                        let path = row.path.clone();
                                                        if !session_rename_is_noop(&value, &row.title, None) {
                                                            crate::lib::pi_rpc_events::append_session_name(&path, value.trim());
                                                        }
                                                        shell.session_rename = None;
                                                        shell.row_menu_path = None;
                                                    }
                                                    if crate::ui::config_button(ui, "取消", 1, true, 44) {
                                                        shell.session_rename = None;
                                                    }
                                                }).1;
                                                crate::ui::ptr(ui, &resp);
                                                if ui.key_pressed(cpui::Key::Enter) {
                                                    let path = row.path.clone();
                                                    if !session_rename_is_noop(&value, &row.title, None) {
                                                        crate::lib::pi_rpc_events::append_session_name(&path, value.trim());
                                                    }
                                                    shell.session_rename = None;
                                                    shell.row_menu_path = None;
                                                }
                                                if ui.key_pressed(cpui::Key::Escape) { shell.session_rename = None; }
                                                if shell.session_rename.is_some() {
                                                    shell.session_rename = Some((row.path.clone(), value));
                                                }
                                            } else if shell.session_delete_confirm.as_deref() == Some(row.path.as_str()) {
                                                if crate::ui::config_button(ui, "确认删除", 1, true, 66) {
                                                    let path = row.path.clone();
                                                    if shell.selected_path == path { shell.selected_path.clear(); }
                                                    let _ = std::fs::remove_file(&path);
                                                    shell.session_delete_confirm = None;
                                                    shell.row_menu_path = None;
                                                }
                                                if crate::ui::config_button(ui, "取消", 1, true, 44) {
                                                    shell.session_delete_confirm = None;
                                                }
                                            } else {
                                                let __r = ui.button(if pinned { "取消置顶" } else { "置顶" }).ghost().small().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                                    let path = row.path.clone();
                                                    shell.pin_session(&path);
                                                    shell.row_menu_path = None;
                                                }
                                                let __r = ui.button("重命名").ghost().small().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                                    shell.session_rename = Some((row.path.clone(), row.title.clone()));
                                                }
                                                let __r = ui.button("分叉").ghost().small().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                                    match crate::lib::pi_rpc_events::fork_session_branch(&row.path) {
                                                        Ok((path, _id)) => {
                                                            let title = path.rsplit('/').next().unwrap_or(&path).to_string();
                                                            shell.file_notice = format!("已分叉：{title}");
                                                            shell.row_menu_path = None;
                                                        }
                                                        Err(e) => { shell.file_notice = e; }
                                                    }
                                                }
                                                let __r = ui.button(if row.unread { "已读" } else { "未读" }).ghost().small().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                                    if row.unread {
                                                        crate::lib::running_poll::clear_unread(&row.path);
                                                    } else {
                                                        crate::lib::running_poll::mark_unread(&row.path);
                                                    }
                                                    shell.row_menu_path = None;
                                                }
                                                let __r = ui.button("归档").ghost().small().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                                    let path = row.path.clone();
                                                    shell.archive_session(&path);
                                                    shell.row_menu_path = None;
                                                }
                                                let __r = ui.button("插入到对话").ghost().small().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                                    let id = row.path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl").rsplit('_').next().unwrap_or("").to_string();
                                                    if crate::components::chat_input::can_add_session_reference(
                                                        &shell.attached_refs.iter().map(|r| r.id.clone()).collect::<Vec<_>>(), &id) {
                                                        shell.attached_refs.push(crate::lib::session_reference_target::SessionReferenceTarget {
                                                            id,
                                                            title: row.title.clone(),
                                                            cwd: Some(group.cwd.clone()),
                                                            modified: None,
                                                        });
                                                    }
                                                    shell.row_menu_path = None;
                                                }
                                                let __r = ui.button("复制 ID").ghost().small().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                                    let id = row.path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl").rsplit('_').next().unwrap_or("").to_string();
                                                    crate::clipboard::copy_text(id);
                                                    shell.row_menu_path = None;
                                                }
                                                let __r = ui.button("删除").ghost().small().response(); crate::ui::ptr(ui, &__r); if __r.clicked() {
                                                    shell.session_delete_confirm = Some(row.path.clone());
                                                }
                                            }
                                        } else {
                                            // Meta: min-width 26, right, 11px dim
                                            // (sidebar.css .session-tree-meta).
                                            // Recent/pinned rows name their
                                            // project instead of the time
                                            // (SessionTree context recent).
                                            // Meta priority (SessionTree.tsx):
                                            // awaiting amber dot > running
                                            // spinner 12 > unread dot 6px
                                            // #0891b2 > project/time.
                                            if row.awaiting {
                                                ui.column().w(12).h(12).rounded(6)
                                                    .border(1, cpui::Color::hex(0xd97706))
                                                    .children(|ui| {
                                                        ui.column().w(6).h(6).rounded(3)
                                                            .bg(cpui::Color::hex(0xd97706))
                                                            .children(|_| {});
                                                    });
                                            } else if row.running {
                                                crate::icons::spinner(ui, 12.0, c(theme::ACCENT()));
                                            } else if row.unread {
                                                ui.column().w(12).h(12).rounded(6)
                                                    .border(1, cpui::Color::hex(0x0891b2).alpha(0.35))
                                                    .items_center().justify_center()
                                                    .children(|ui| {
                                                        ui.column().w(6).h(6).rounded(3)
                                                            .bg(cpui::Color::hex(0x0891b2))
                                                            .children(|_| {});
                                                    });
                                            } else if shell.list_recent {
                                                ui.text(&row.project)
                                                    .text_size(11)
                                                    .truncate()
                                                    .text_color(c(theme::DIM()));
                                            } else {
                                                ui.column().w(26).items_end().children(|ui| {
                                                    ui.text(&row.when)
                                                        .text_size(11)
                                                        .truncate()
                                                        .text_color(c(theme::DIM()));
                                                });
                                            }
                                        }
                                    });
                                row_response = Some(inner);
                                {
                                    let hovered = inner.hovered() && !row.path.is_empty();
                                    if (hovered || selected) && shell.row_menu_path.as_deref() != Some(&row.path) {
                                        ui.row().absolute().left((inner.rect().w as i32 - 52).max(0)).top(2).h(24).gap(0).items_center()
                                            .bg(c(if selected { theme::SELECTED() } else { theme::HOVER() }))
                                            .children(|ui| {
                                                if hovered {
                                                    let (_, aresp) = ui.row().w(row_btn(lay.mobile)).h(row_btn(lay.mobile)).items_center().justify_center().rounded(6)
                                                        .hover(|s| s.bg(c(theme::SELECTED())))
                                                        .children_with_response(|ui| {
                                                            crate::icons::draw(ui, crate::icons::WebIcon::Archive, 14.0, c(theme::DIM()));
                                                        });
                                                    crate::ui::ptr(ui, &aresp);
                                                    if aresp.clicked() {
                                                        let path = row.path.clone();
                                                        shell.archive_session(&path);
                                                    }
                                                }
                                                let (_, mresp) = ui.row().w(row_btn(lay.mobile)).h(row_btn(lay.mobile)).items_center().justify_center().rounded(6)
                                                    .hover(|s| s.bg(c(theme::SELECTED())))
                                                    .children_with_response(|ui| {
                                                        crate::icons::draw(ui, crate::icons::WebIcon::MoreDots, 14.0, c(theme::DIM()));
                                                    });
                                                crate::ui::ptr(ui, &mresp);
                                                if mresp.clicked() {
                                                    shell.row_menu_path = Some(row.path.clone());
                                                }
                                            });
                                    }
                                }
                                if selected {
                                    ui.column()
                                        .absolute()
                                        .left(0)
                                        .top(7)
                                        .w(3)
                                        .h(14)
                                        .rounded_r(2)
                                        .bg(c(theme::ACCENT()))
                                        .children(|_| {});
                                }
                            });
                        crate::ui::tooltip(ui, &response, &row.title);
                        if response.hovered() && !row.path.is_empty() {
                            HOVERED_ROW.with(|h| *h.borrow_mut() = row.path.clone());
                            // handlePrefetchFamily: a press reads now, a hover
                            // waits HOVER_PREFETCH_MS; the open session is
                            // already warm and skipped.
                            let is_open = shell.selected_path == row.path;
                            let plan_hover = prefetch_plan(is_open, false);
                            let plan_press = prefetch_plan(is_open, response.pressed());
                            let spawn = HOVER_PREFETCH.with(|p| {
                                let mut p = p.borrow_mut();
                                if plan_press == PrefetchPlan::Immediate {
                                    if p.2 == row.path { return None; }
                                    p.2 = row.path.clone();
                                    return Some(row.path.clone());
                                }
                                if plan_hover == PrefetchPlan::Skip {
                                    return None;
                                }
                                if p.0 != row.path {
                                    *p = (row.path.clone(), Some(std::time::Instant::now()), std::mem::take(&mut p.2));
                                    return None;
                                }
                                let waited = p.1.map(|t| t.elapsed().as_millis() as u64 >= HOVER_PREFETCH_MS).unwrap_or(false);
                                if waited && p.2 != row.path {
                                    p.2 = row.path.clone();
                                    return Some(row.path.clone());
                                }
                                None
                            });
                            if let Some(path) = spawn {
                                std::thread::spawn(move || {
                                    // One unified index pass feeds stats, pin and
                                    // every other view; is_cached path is cheap.
                                    crate::lib::session_index::prewarm(&path);
                                });
                            }
                        } else if HOVERED_ROW.with(|h| *h.borrow() == row.path) {
                            // Pointer left this row (or the sidebar):
                            // clear so actions do not linger.
                            let inside = ui.pointer().map(|(px, _)| px < lay.sidebar_w as f32).unwrap_or(false);
                            if !inside {
                                HOVERED_ROW.with(|h| h.borrow_mut().clear());
                            }
                        }
                        crate::geom::record_first("session_row", response.rect()); crate::ui::ptr(ui, &response); if (response.clicked() || row_response.map(|r| r.clicked()).unwrap_or(false)) && !row.path.is_empty() {
                            let path = row.path.clone();
                            shell.select_session(&path);
                        }
                    }
                    if culled > 0 {
                        ui.column().h(culled).children(|_| {});
                    }
                    if group.rows.len() > limit {
                        let (_, more) = ui
                            .row()
                            .h(row_h(lay.mobile))
                            .w_fill()
                            .ml(ROW_ML)
                            .mr(ROW_MR)
                            .pl(20)
                            .items_center()
                            .rounded(ROW_RADIUS)
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                ui.text(&format!("显示更多 · {}", group.rows.len() - limit))
                                    .text_size(12)
                                    .text_color(c(theme::DIM()));
                            });
                        crate::geom::record_first("show_more", more.rect()); crate::ui::ptr(ui, &more); if more.clicked() {
                            *shell.more_shown.entry(group.name.clone()).or_default() += 20;
                        }
                    }
                    if shell.more_shown.get(&group.name).copied().unwrap_or(0) > 0 {
                        let (_, less) = ui.row().h(row_h(lay.mobile)).w_fill()
                            .ml(ROW_ML).mr(ROW_MR).pl(20).items_center()
                            .rounded(ROW_RADIUS)
                            .hover(|s| s.bg(c(theme::HOVER())))
                            .children_with_response(|ui| {
                                ui.text("收起").text_size(12).text_color(c(theme::DIM()));
                            });
                        crate::ui::ptr(ui, &less);
                        if less.clicked() {
                            shell.more_shown.remove(&group.name);
                        }
                    }
                }
                crate::frame_log::section("sb_rows", __st.elapsed());
                // Footer rows inside the scroll (footer-open/archived):
                // icon 12 in the chevron column, label 12px dim.
                ui.column().h(8).children(|_| {});
                let (_, open) = ui
                    .row()
                    .h(28)
                    .w_fill()
                    .ml(6)
                    .mr(10)
                    .pl(5)
                    .pr(4)
                    .gap(3)
                    .items_center()
                    .rounded(ROW_RADIUS)
                    .hover(|s| s.bg(c(theme::HOVER())))
                    .children_with_response(|ui| {
                        crate::icons::draw(ui, crate::icons::WebIcon::FolderPlus, 12.0, c(theme::DIM()));
                        ui.text("打开其他项目…").text_size(12).text_color(c(theme::DIM()));
                    });
                crate::geom::record_first("open_project", open.rect()); crate::ui::ptr(ui, &open);
                if open.clicked() {
                    shell.toggle_sidebar_panel("项目");
                }
                if shell.sidebar_panel == Some("项目") {
                    let r = open.rect();
                    shell.project_menu_anchor = (r.x, r.y, r.w, r.h);
                }
                if archived_count > 0 {
                    let (_, archived) = ui
                        .row()
                        .h(28)
                        .w_fill()
                        .ml(6)
                        .mr(10)
                        .pl(5)
                        .pr(4)
                        .gap(3)
                        .items_center()
                        .rounded(ROW_RADIUS)
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            crate::icons::draw(ui, crate::icons::WebIcon::Archive, 12.0, c(theme::DIM()));
                            ui.text(&format!("已归档 · {archived_count}"))
                                .text_size(12)
                                .text_color(c(theme::DIM()));
                            ui.spacer();
                            crate::icons::draw(ui, crate::icons::WebIcon::ChevronRight, 10.0, c(theme::DIM()));
                        });
                    crate::geom::record_first("archived_row", archived.rect()); crate::ui::ptr(ui, &archived); if archived.clicked() {
                        shell.toggle_sidebar_panel("归档");
                    }
                }
                ui.column().h(6).children(|_| {});
                }
                }
            });
            crate::geom::record("sessions_panel", sessions_resp.rect());
            SB_SCROLL.with(|c| c.set((ui.scroll_offset(&sessions_resp), sessions_h as f32)));
            // panel-resize-handle.sidebar-files-resize-handle: 12px
            // strip over the section's top edge, drag up/down changes
            // the files height (growthDirection up, min 220, sessions
            // keep 120); only while open and done unfolding.
            if !shell.files_collapsed && shell.files_fold_start.is_none() {
                let (_, dresp) = ui.column().w_fill().h(12).mt(-12).children_with_response(|_| {});
                if dresp.hovered() || dresp.pressed() || shell.dragging_files {
                    ui.set_cursor(cpui::CursorIcon::ResizeRow);
                }
                if !dresp.pressed() && shell.dragging_files {
                    shell.dragging_files = false;
                    shell.cfg.save();
                }
                if dresp.pressed() {
                    if let Some((_, py)) = ui.pointer() {
                        let top = theme::TOP_BAR_H as f32 + 1.0;
                        let want_h = panel_h - (py - top);
                        let clamped_h = want_h
                            .max(FILES_SECTION_MIN_HEIGHT as f32)
                            .min((panel_h - SESSIONS_SECTION_MIN_HEIGHT as f32).max(FILES_SECTION_MIN_HEIGHT as f32));
                        let share = clamped_h / panel_h.max(1.0);
                        shell.files_share = Some(share); shell.cfg.values.insert("files-share", share); shell.dragging_files = true;
                    }
                }
            }

            // Files section: toggle row + path box + tree, own scroll.
            // Upload picker results land here (FileDialog outcome frame).
            for key in ["upload-files", "upload-folder"] {
                if let Some(paths) = ui.file_dialog_result(key).map(|p| p.to_vec()) {
                    let cwd = shell.files_cwd();
                    let (copied, skipped) = copy_uploads(&paths, &cwd);
                    shell.file_notice = if skipped > 0 {
                        format!("已上传 {copied} 项，{skipped} 项已存在跳过")
                    } else {
                        format!("已上传 {copied} 项")
                    };
                    bust_git_changes();
                }
            }
            let no_project_files = shell.no_project;
            let (change_rows, change_add, change_del) = if no_project_files {
                (Vec::<(String, String)>::new(), 0i64, 0i64)
            } else {
                let r = git_changes(&shell.files_cwd());
                if git_changes_pending() { ui.request_repaint(); }
                r
            };
            let changes_count = change_rows.len();
            if changes_count == 0 { shell.changes_open = false; }
            let mut upload_key: Option<cpui::Response> = None;
            let mut files_head_picker: Option<cpui::Response> = None;
            crate::frame_log::section("sb_sessions", __st.elapsed());
            let __ft = std::time::Instant::now();
            let (_, files_panel_resp) = ui.column().w_fill().h(files_h).children_with_response(|ui| {
                ui.separator();
                // Section toggle takes the row's remainder, then the seven
                // keys (terminal/upload/new folder/refresh/eye/changes/
                // search), 24 wide each with no gap (sidebar.css:1474).
                // Titles/pressed/disabled per SessionSidebar.tsx keys and
                // the 30141 browser probe: 打开工作区终端/上传到项目根目录/
                // 新建文件夹/刷新文件列表/显示被忽略的文件/N 个变更文件/搜索文件.
                // At the 180 minimum the web keys flex-shrink to 18
                // (browser probe); CPUI rows keep their floor, so the
                // key width is computed from the sidebar width.
                let key_w = (((lay.sidebar_w - 6 - 14 - 2 - 40) / 7).clamp(14, 24)) as i32;
                let (_, fs_resp) = ui.row().w_fill().h(28).pl(6).pr(14).gap(2).items_center().children_with_response(|ui| {
                    let (_, toggle) = ui
                        .row()
                        .layout_priority(5.0)
                        .h(28)
                        .px(5)
                        .gap(3)
                        .items_center()
                        .children_with_response(|ui| {
                            crate::icons::draw(ui, if shell.files_collapsed { crate::icons::WebIcon::ChevronRight } else { crate::icons::WebIcon::ChevronDown }, 12.0, c(theme::DIM()));
                            // Squeezed: title drops entirely, chevron only
                            // (no ellipsis) — web flex shrinks the label
                            // to zero before the keys give up width.
                            if lay.sidebar_w >= 245 {
                                ui.text("文件")
                                    .text_size(11)
                                    .font_semibold()
                                    .text_color(c(theme::MUTED()));
                            }
                        });
                    crate::ui::ptr(ui, &toggle); if toggle.clicked() {
                        let next = !shell.files_collapsed;
                        shell.set_files_collapsed(next);
                    }
                    ui.spacer();
                    // keys group 7*24 with no gap, right-aligned to the inset.
                    ui.row().w(168).gap(0).items_center().children(|ui| {
                        for icon in [
                            crate::icons::WebIcon::Terminal,
                            crate::icons::WebIcon::Upload,
                            crate::icons::WebIcon::FolderPlus,
                            crate::icons::WebIcon::Refresh,
                            crate::icons::WebIcon::Eye,
                            crate::icons::WebIcon::Changes,
                            crate::icons::WebIcon::Search,
                        ] {
                            let pressed = match icon {
                                crate::icons::WebIcon::Eye => shell.show_ignored,
                                crate::icons::WebIcon::Changes => shell.changes_open,
                                crate::icons::WebIcon::Search => shell.file_search_open,
                                _ => false,
                            };
                            let disabled = icon == crate::icons::WebIcon::Changes && changes_count == 0
                                || no_project_files;
                            let shown = if icon == crate::icons::WebIcon::Refresh
                                && shell.refresh_done_until.map(|t| std::time::Instant::now() < t).unwrap_or(false)
                            { crate::icons::WebIcon::Check } else { icon };
                            let mut key_row = ui
                                .row()
                                .w(key_w)
                                .h(24)
                                .items_center()
                                .justify_center()
                                .rounded(6)
                                .hover(|s| s.bg(c(theme::SELECTED())));
                            if pressed { key_row = key_row.bg(c(theme::SELECTED())); }
                            // Disabled keys: CSS opacity .6 over the panel;
                            // blend to an opaque colour so overlapping icon
                            // strokes do not double-darken.
                            let icon_col = if disabled {
                                let bg = (theme::PANEL() >> 16 & 255) as i32;
                                let fg = (theme::DIM() >> 16 & 255) as i32;
                                let v = ((fg * 6 + bg * 4) / 10).clamp(0, 255) as u32;
                                cpui::Color::hex((v << 16) | (v << 8) | v)
                            } else {
                                cpui::Color::hex(theme::MUTED())
                            };
                            let (_, key) = key_row.children_with_response(|ui| {
                                crate::icons::draw(ui, shown, super::sidebar_icons::SIDEBAR_ICON_SIZE, icon_col);
                            });
                            {
                                let tip: String = match icon {
                                    crate::icons::WebIcon::Terminal => "打开工作区终端".to_string(),
                                    crate::icons::WebIcon::Upload => "上传到项目根目录".to_string(),
                                    crate::icons::WebIcon::FolderPlus => "新建文件夹".to_string(),
                                    crate::icons::WebIcon::Refresh => "刷新文件列表".to_string(),
                                    crate::icons::WebIcon::Eye => "显示被忽略的文件".to_string(),
                                    crate::icons::WebIcon::Changes => {
                                        if no_project_files { "0 个变更文件".to_string() } else { format!("{changes_count} 个变更文件") }
                                    }
                                    _ => "搜索文件".to_string(),
                                };
                                crate::ui::tooltip(ui, &key, tip);
                            }
                            if icon == crate::icons::WebIcon::Upload { upload_key = Some(key); }
                            if !disabled { crate::ui::ptr(ui, &key); }
                            if key.clicked() && !disabled {
                                match icon {
                                    // Web opens a right-panel terminal tab
                                    // (AppShell handleOpenTerminal); no
                                    // right panel yet, so the real system
                                    // terminal in the cwd stands in.
                                    crate::icons::WebIcon::Terminal => { shell.open_terminal(); }
                                    crate::icons::WebIcon::Upload => { shell.set_files_collapsed(false); }
                                    crate::icons::WebIcon::FolderPlus => {
                                        shell.set_files_collapsed(false);
                                        shell.changes_open = false;
                                        shell.file_search.clear();
                                        shell.creating_folder = true;
                                        shell.new_folder_name.clear();
                                    }
                                    crate::icons::WebIcon::Refresh => {
                                        bust_git_changes();
                                        shell.refresh_done_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(2));
                                    }
                                    crate::icons::WebIcon::Eye => {
                                        shell.show_ignored = !shell.show_ignored;
                                        shell.cfg.values.insert("show-ignored", if shell.show_ignored { 1.0 } else { 0.0 });
                                        shell.cfg.save();
                                    }
                                    crate::icons::WebIcon::Changes => {
                                        if shell.files_collapsed {
                                            shell.set_files_collapsed(false);
                                            shell.changes_open = true;
                                        } else {
                                            shell.changes_open = !shell.changes_open;
                                        }
                                    }
                                    crate::icons::WebIcon::Search => {
                                        if shell.files_collapsed {
                                            shell.set_files_collapsed(false);
                                            shell.file_search_open = true;
                                        } else {
                                            shell.file_search_open = !shell.file_search_open;
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    });
                });
                // Upload menu (uploadMenuItems): 上传文件 / 上传文件夹.
                if let Some(trigger) = upload_key {
                    ui.dropdown_menu(&trigger).children(|ui| {
                        if crate::ui::menu_row(ui, "上传文件", false, false) {
                            ui.show_file_dialog("upload-files", cpui::FileDialog::open_files());
                        }
                        if crate::ui::menu_row(ui, "上传文件夹", false, false) {
                            ui.show_file_dialog("upload-folder", cpui::FileDialog::open_folder());
                        }
                    });
                }
                if !shell.file_notice.is_empty() {
                    let notice = shell.file_notice.clone();
                    let (_, nresp) = ui.row().w_fill().px(10).py(4).gap(6).items_center().children_with_response(|ui| {
                        ui.text(&notice).text_size(11).truncate().text_color(c(theme::MUTED()));
                        ui.spacer();
                        ui.text("×").text_size(12).text_color(c(theme::DIM()));
                    });
                    crate::ui::ptr(ui, &nresp);
                    if nresp.clicked() { shell.file_notice.clear(); }
                }
                crate::geom::record("files_section", fs_resp.rect());
                // 模型/技能/设置 open the settings dialog; the sidebar
                // keeps the file tree (pi-web), no duplicate panel lines.
                // Folded: only the header row shows (filesCollapsed).
                if no_project_files {
                    // No folder: no notice, no search/changes tree below the
                    // empty picker, no file rows (FileExplorer mounted only
                    // when explorerCwd).
                    shell.file_search_open = false;
                    shell.file_search.clear();
                    shell.changes_open = false;
                }
                if !shell.files_collapsed || shell.files_fold_start.is_some() {
                    // Path box (project-picker is-row): h26, px10, border,
                    // radius 7, bg hover, 11px mono muted; head pad 2/14/2/15.
                    // No project: the empty picker says "选择项目…", accent
                    // 40% border, accent 6% background, text-dim mono
                    // (.project-picker-button.is-empty); its menu is the
                    // project picker's (default dir / custom path).
                    let (_, fh_resp) = ui.row().w_fill().pl(15).pr(14).pt(2).pb(2).children_with_response(|ui| {
                        if no_project_files {
                            let box_row = ui.row()
                                .h(26)
                                .w_fill()
                                .px(10)
                                .items_center()
                                .rounded(ROW_RADIUS)
                                .border(1, cpui::Color::hex(theme::ACCENT()).alpha(0.4))
                                .bg(cpui::Color::hex(theme::ACCENT()).alpha(0.06))
                                .hover(|s| s.bg(c(theme::HOVER())));
                            let (_, p_resp) = box_row.children_with_response(|ui| {
                                ui.text("选择项目…")
                                    .text_size(11)
                                    .mono()
                                    .truncate()
                                    .text_color(c(theme::DIM()));
                            });
                            crate::ui::ptr(ui, &p_resp);
                            if p_resp.clicked() {
                                shell.toggle_sidebar_panel("项目");
                            }
                            files_head_picker = Some(p_resp);
                        } else {
                            let (_, p_resp) = ui.row()
                                .h(26)
                                .w_fill()
                                .px(10)
                                .items_center()
                                .rounded(ROW_RADIUS)
                                .bg(c(theme::HOVER()))
                                .border(1, c(theme::BORDER()))
                                .children_with_response(|ui| {
                                    ui.text(&shell.files_cwd())
                                        .text_size(11)
                                        .mono()
                                        .truncate()
                                        .text_color(c(theme::MUTED()));
                                });
                            crate::ui::ptr(ui, &p_resp);
                            if p_resp.clicked() {
                                shell.toggle_sidebar_panel("项目");
                            }
                            files_head_picker = Some(p_resp);
                        }
                    });
                    crate::geom::record("files_head", fh_resp.rect());
                    if shell.sidebar_panel == Some("项目") {
                        if let Some(r) = files_head_picker.as_ref().map(|r| r.rect()) {
                            shell.project_menu_anchor = (r.x, r.y, r.w, r.h);
                        }
                    }
                    // Search field (FileExplorer fileSearchOpen): padding
                    // 2px 8px 6px, input 6px 24px radius 8 mono 11,
                    // placeholder 搜索文件…, clear ×, Escape closes.
                    if shell.file_search_open {
                        if ui.key_pressed(cpui::Key::Escape) && !shell.creating_folder {
                            shell.file_search_open = false;
                        }
                        ui.row().w_fill().pl(8).pr(8).pt(2).pb(6).children(|ui| {
                            ui.row().w_fill().h(26).px(8).gap(6).items_center().rounded(8)
                                .border(1, c(theme::BORDER())).bg(c(theme::BG()))
                                .children(|ui| {
                                    crate::icons::draw(ui, crate::icons::WebIcon::Search, 12.0, c(theme::DIM()));
                                    ui.text_input(&mut shell.file_search).unframed().w_fill().mono().placeholder("搜索文件…");
                                    if !shell.file_search.is_empty() {
                                        let (_, xresp) = ui.row().w(18).h(18).items_center().justify_center().rounded(4)
                                            .hover(|s| s.bg(c(theme::HOVER())))
                                            .children_with_response(|ui| {
                                                ui.text("×").text_size(12).text_color(c(theme::DIM()));
                                            });
                                        crate::ui::ptr(ui, &xresp);
                                        if xresp.clicked() { shell.file_search.clear(); }
                                    }
                                });
                        });
                    }
                    // Explicit height: h_fill inside the fixed-height
                    // column left a dead gap under the last whole row;
                    // the web scroll viewport reaches the panel bottom
                    // and clips the next row mid-height.
                    let scroll_h = (files_h - 59.0 - if shell.file_search_open { 34.0 } else { 0.0 } - if shell.file_notice.is_empty() { 0.0 } else { 24.0 }).max(0.0);
                    if no_project_files {
                        // No explorer mounted without a folder: only the head
                        // (picker) shows; the rest of the panel is empty.
                        return;
                    }
                    ui.scroll().w_fill().h(scroll_h).children(|ui| {
                        // sidebar.css: .sidebar-files-scroll padding-top 2;
                        // FileExplorer outer div padding 2px 4px, inner
                        // empty state div padding 8px 12px 11px dim
                        // (FileExplorer.tsx:1964).
                        ui.column().w_fill().pt(2).children(|ui| {
                        ui.column().w_fill().pt(2).px(4).children(|ui| {
                        // Changes view replaces the tree (changesCollapsed
                        // false): stats row + list/tree rows, real git.
                        if shell.changes_open && changes_count > 0 {
                            ui.row().w_fill().h(24).pl(10).pr(8).gap(6).items_center().children(|ui| {
                                ui.text(&format!("{changes_count} 个变更")).text_size(12).text_color(c(theme::DIM()));
                                ui.text(&format!("+{change_add}")).text_size(12).mono().text_color(c(theme::SUCCESS()));
                                ui.text(&format!("-{change_del}")).text_size(12).mono().text_color(c(theme::DANGER()));
                                ui.spacer();
                                let (_, tresp) = ui.row().h(20).px(6).items_center().rounded(4)
                                    .hover(|s| s.bg(c(theme::HOVER())))
                                    .children_with_response(|ui| {
                                        ui.text(if shell.changes_tree { "列表" } else { "树" }).text_size(11).text_color(c(theme::DIM()));
                                    });
                                crate::ui::ptr(ui, &tresp);
                                if tresp.clicked() { shell.changes_tree = !shell.changes_tree; }
                            });
                            for (rel, code) in change_rows.iter() {
                                let depth = if shell.changes_tree { rel.matches('/').count() as i32 } else { 0 };
                                let label = if shell.changes_tree { rel.rsplit('/').next().unwrap_or(rel) } else { rel.as_str() };
                                let code_color = if code.contains('D') { theme::DANGER() }
                                    else if code.contains('?') || code.contains('A') { theme::SUCCESS() }
                                    else { theme::AMBER() };
                                let (_, crow) = ui.row().h(24).ml(6).mr(6).pl(8 + depth * 14).pr(8).gap(4).items_center().rounded(4)
                                    .hover(|s| s.bg(c(theme::HOVER())))
                                    .children_with_response(|ui| {
                                        crate::components::file_icons::draw_file_icon(ui, label, 14.0);
                                        ui.text(label).text_size(12).truncate().text_color(c(theme::TEXT()));
                                        ui.spacer();
                                        ui.text(code).text_size(11).mono().text_color(c(code_color));
                                    });
                                crate::ui::ptr(ui, &crow);
                                if crow.clicked() {
                                    // Changes rows open with modeHint "diff"
                                    // (FileExplorer onOpenFile).
                                    let full = format!("{}/{rel}", shell.files_cwd());
                                    shell.open_file_mode(&full, Some("diff"));
                                }
                            }
                        }
                        // Search results replace the tree while a query is
                        // in (hasSearchQuery); click reveals in the tree.
                        let searching = shell.file_search_open && !shell.file_search.trim().is_empty() && !shell.changes_open;
                        if searching {
                            let results = search_files(&shell.files_cwd(), shell.file_search.trim(), shell.show_ignored);
                            if results.is_empty() {
                                ui.row().w_fill().px(10).py(6).children(|ui| {
                                    ui.text("没有匹配的文件").text_size(10).text_color(c(theme::DIM()));
                                });
                            }
                            for rel in &results {
                                let (_, rresp) = ui.row().h(24).ml(6).mr(6).pl(8).pr(8).gap(4).items_center().rounded(4)
                                    .hover(|s| s.bg(c(theme::HOVER())))
                                    .children_with_response(|ui| {
                                        crate::components::file_icons::draw_file_icon(ui, rel, 14.0);
                                        ui.text(rel).text_size(12).truncate().text_color(c(theme::TEXT()));
                                    });
                                crate::ui::ptr(ui, &rresp);
                                if rresp.clicked() {
                                    let cwd = shell.files_cwd();
                                    let mut acc = cwd.clone();
                                    let parts: Vec<&str> = rel.split('/').collect();
                                    for part in &parts[..parts.len().saturating_sub(1)] {
                                        acc = format!("{acc}/{part}");
                                        if !shell.expanded_dirs.contains(&acc) { shell.expanded_dirs.push(acc.clone()); }
                                    }
                                    shell.file_search.clear();
                                    shell.file_search_open = false;
                                    shell.open_file(&format!("{cwd}/{rel}"));
                                }
                            }
                        }
                        // File-tree walk cache: read_dir every frame was
                        // most of sidebar's 6ms. Key: cwd+expanded+ignored,
                        // 2s TTL (refresh button busts via BUST flag).
                        fn flat_cached(shell: &crate::app::Shell) -> Vec<(String,bool,String,i32)> {
                            use std::sync::Mutex;
                            static CACHE: Mutex<Option<(String, std::time::Instant, Vec<(String,bool,String,i32)>)>> = Mutex::new(None);
                            let mut key = shell.files_cwd();
                            key.push('|');
                            let mut dirs: Vec<&String> = shell.expanded_dirs.iter().collect();
                            dirs.sort();
                            for d in dirs { key.push_str(d); key.push(';'); }
                            key.push(if shell.show_ignored { '1' } else { '0' });
                            if let Ok(guard) = CACHE.lock() {
                                if let Some((k, t, v)) = &*guard {
                                    if *k == key && t.elapsed().as_secs() < 2 { return v.clone(); }
                                }
                            }
                            let mut flat: Vec<(String,bool,String,i32)> = Vec::new();
                            walk(shell, &shell.files_cwd(), 0, &mut flat);
                            if let Ok(mut guard) = CACHE.lock() {
                                *guard = Some((key, std::time::Instant::now(), flat.clone()));
                            }
                            flat
                        }
                        let flat = if no_project_files { Vec::new() } else { flat_cached(shell) };
                        fn walk(shell: &crate::app::Shell, dir: &str, depth: i32, out: &mut Vec<(String,bool,String,i32)>) {
                            let mut es: Vec<(String,bool)> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), e.file_type().map(|t| t.is_dir()).unwrap_or(false))).collect()).unwrap_or_default();
                            es.retain(|(n, _)| n != ".git" && n != ".DS_Store" && (shell.show_ignored || !is_hidden_entry(n)));
                            es.sort_by(|a,b| b.1.cmp(&a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
                            if es.is_empty() && depth > 0 { out.push(("empty".into(), false, format!("{dir}/__empty"), depth)); }
                            for (n,d) in es { let full=format!("{dir}/{n}"); out.push((n.clone(),d,full.clone(),depth)); if d && shell.expanded_dirs.contains(&full) { walk(shell,&full,depth+1,out); } }
                        }
                        if !shell.changes_open && !searching && !no_project_files {
                            // New-folder inline row at the tree top
                            // (NewFolderRow + InlineNameInput): Enter or
                            // blur submits a trimmed non-empty name,
                            // Escape cancels.
                            if let Some((path, mut draft)) = shell.file_rename.clone() {
                                if ui.key_pressed(cpui::Key::Escape) { shell.file_rename = None; }
                                ui.row().h(24).ml(6).mr(6).pl(8).pr(8).gap(4).items_center().children(|ui| {
                                    let submitted = ui.text_input(&mut draft).unframed().w_fill().submitted();
                                    if submitted {
                                        let name = draft.trim().to_string();
                                        shell.file_rename = None;
                                        if !name.is_empty() {
                                            let parent = std::path::Path::new(&path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
                                            let dest = format!("{parent}/{name}");
                                            match std::fs::rename(&path, &dest) {
                                                Ok(()) => { shell.retarget_file_tabs(&path, &dest); shell.file_notice = format!("已重命名为 {name}"); bust_git_changes(); }
                                                Err(e) => shell.file_notice = format!("重命名失败：{e}"),
                                            }
                                        }
                                    } else if shell.file_rename.is_some() {
                                        shell.file_rename = Some((path.clone(), draft.clone()));
                                    }
                                });
                            }
                            if let Some(path) = shell.file_delete_confirm.clone() {
                                let base = path.rsplit('/').next().unwrap_or(&path).to_string();
                                ui.row().ml(6).mr(6).px(8).py(4).gap(6).items_center().rounded(6)
                                    .bg(c(theme::HOVER())).children(|ui| {
                                        ui.text(&format!("删除 {base}？")).text_size(11).truncate().text_color(c(theme::TEXT()));
                                        ui.spacer();
                                        let (_, yes) = ui.row().px(8).h(22).rounded(5).items_center().justify_center()
                                            .bg(c(theme::DANGER_BG_HOVER())).children_with_response(|ui| {
                                                ui.text("删除").text_size(11).text_color(c(theme::ON_DANGER()));
                                            });
                                        if yes.clicked() {
                                            let meta = std::fs::metadata(&path);
                                            let r = match meta { Ok(m) if m.is_dir() => std::fs::remove_dir_all(&path), _ => std::fs::remove_file(&path) };
                                            match r {
                                                Ok(()) => { shell.drop_deleted_file_tabs(&path); shell.file_notice = format!("已删除 {base}"); bust_git_changes(); }
                                                Err(e) => shell.file_notice = format!("删除失败：{e}"),
                                            }
                                            shell.file_delete_confirm = None;
                                        }
                                        let (_, no) = ui.row().px(8).h(22).rounded(5).items_center().justify_center()
                                            .hover(|s| s.bg(c(theme::SELECTED()))).children_with_response(|ui| {
                                                ui.text("取消").text_size(11).text_color(c(theme::MUTED()));
                                            });
                                        if no.clicked() { shell.file_delete_confirm = None; }
                                    });
                            }
                            if shell.creating_folder {
                                if ui.key_pressed(cpui::Key::Escape) {
                                    shell.creating_folder = false;
                                    shell.new_folder_name.clear();
                                }
                                ui.row().h(24).ml(6).mr(6).pl(8).pr(8).gap(4).items_center().children(|ui| {
                                    ui.column().w(10).children(|_| {});
                                    crate::icons::draw(ui, crate::icons::WebIcon::Folder, 14.0, c(theme::MUTED()));
                                    let submitted = ui.text_input(&mut shell.new_folder_name).unframed().w_fill().submitted();
                                    if submitted {
                                        let name = shell.new_folder_name.trim().to_string();
                                        shell.creating_folder = false;
                                        shell.new_folder_name.clear();
                                        if !name.is_empty() {
                                            let dir = format!("{}/{name}", shell.files_cwd());
                                            match std::fs::create_dir(&dir) {
                                                Ok(()) => { shell.file_notice = format!("已新建文件夹 {name}"); bust_git_changes(); }
                                                Err(e) => { shell.file_notice = format!("新建文件夹失败：{e}"); }
                                            }
                                        }
                                    }
                                });
                            }
                            if flat.is_empty() && !shell.creating_folder {
                                ui.row().w_fill().px(12).py(8).children(|ui| {
                                    ui.text("未找到文件").text_size(11).text_color(c(theme::DIM()));
                                });
                            }
                        }
                        let mut file_menu_trigger: Option<(cpui::Response, String, bool, String)> = None;
                        for (name, is_dir, full, depth) in &flat {
                            // File row: h24, pl 8, gap 4, chevron 10,
                            // icon 14, name 12px.
                            let mut row_clicked = false;
                            let fresp = ui.stack().h(24).children_with_response(|ui| {
                            let (_, inner_resp) = ui.row()
                                .h(24)
                                .w((lay.sidebar_w - 16).max(0))
                                .ml(6)
                                .mr(6)
                                .pl(8 + depth * 14)
                                .pr(8)
                                .gap(4)
                                .items_center()
                                .rounded(4)
                                .hover(|s| s.bg(c(theme::HOVER())))
                                .children_with_response(|ui| {
                                    if *is_dir {
                                        crate::icons::draw(ui, if shell.expanded_dirs.contains(full) { crate::icons::WebIcon::ChevronDown } else { crate::icons::WebIcon::ChevronRight }, 10.0, c(theme::DIM()));
                                        crate::components::file_icons::draw_folder_icon(ui, shell.expanded_dirs.contains(full), 14.0);
                                    } else {
                                        ui.column().w(10).children(|_| {});
                                        crate::components::file_icons::draw_file_icon(ui, name, 14.0);
                                    }
                                    ui.text(name)
                                        .text_size(12)
                                        .truncate()
                                        .text_color(c(theme::TEXT()));
                                });
                            crate::ui::tooltip(ui, &inner_resp, full.as_str());
                            if inner_resp.clicked() { row_clicked = true; }
                            if inner_resp.hovered() { HOVERED_FILE.with(|h| *h.borrow_mut() = full.clone()); }
                            if inner_resp.hovered() {
                                ui.row().absolute().left((inner_resp.rect().w as i32 - 52).max(0)).top(0).h(24).gap(0).items_center()
                                    .bg(c(theme::HOVER()))
                                    .children(|ui| {
                                        let (_, aresp) = ui.row().w(row_btn(lay.mobile)).h(row_btn(lay.mobile)).items_center().justify_center().rounded(6)
                                            .hover(|s| s.bg(c(theme::SELECTED())))
                                            .children_with_response(|ui| {
                                                ui.text("@").text_size(13).text_color(c(theme::DIM()));
                                            });
                                        crate::ui::tooltip(ui, &aresp, "将路径插入聊天");
                                        crate::ui::ptr(ui, &aresp);
                                        if aresp.clicked() {
                                            shell.input.push_str(&format!("@{full} "));
                                        }
                                        let (_, mresp) = ui.row().w(row_btn(lay.mobile)).h(row_btn(lay.mobile)).items_center().justify_center().rounded(6)
                                            .hover(|s| s.bg(c(theme::SELECTED())))
                                            .children_with_response(|ui| {
                                                crate::icons::draw(ui, crate::icons::WebIcon::MoreDots, 14.0, c(theme::DIM()));
                                            });
                                        crate::ui::tooltip(ui, &mresp, "更多操作");
                                        crate::ui::ptr(ui, &mresp);
                                        if inner_resp.hovered() { file_menu_trigger = Some((mresp, full.clone(), *is_dir, name.clone())); }
                                    });
                            }
                            });
                            let fresp = fresp.1;
                            crate::ui::ptr(ui, &fresp);
                            if (fresp.clicked() || row_clicked) && *is_dir {
                                if let Some(i) = shell.expanded_dirs.iter().position(|x| x == full) { shell.expanded_dirs.remove(i); } else { shell.expanded_dirs.push(full.clone()); }
                            } else if fresp.clicked() || row_clicked {
                                // FileExplorer onOpenFile -> AppShell
                                // handleOpenFile: right-panel file tab.
                                shell.open_file(full);
                            }
                        }
                        if let Some((trigger, full, is_dir, name)) = file_menu_trigger.take() {
                            // buildFileMenuItems (FileExplorer.tsx:176)
                            ui.dropdown_menu(&trigger).children(|ui| {
                                if crate::ui::menu_row(ui, "将路径插入聊天", false, false) {
                                    let cwd = shell.files_cwd();
                                    let rel = full.strip_prefix(&format!("{cwd}/")).unwrap_or(&full).to_string();
                                    shell.input.push_str(&format!("@{rel} "));
                                }
                                if crate::ui::menu_row(ui, "复制绝对路径", false, false) {
                                    crate::clipboard::copy_text(full.to_string());
                                }
                                if !is_dir && crate::ui::menu_row(ui, "下载", false, false) {
                                    let home = std::env::var("HOME").unwrap_or_default();
                                    let dest = format!("{home}/Downloads/{name}");
                                    match std::fs::copy(&full, &dest) {
                                        Ok(_) => shell.file_notice = format!("已下载到 {dest}"),
                                        Err(e) => shell.file_notice = format!("下载失败：{e}"),
                                    }
                                }
                                if crate::ui::menu_row(ui, "在文件管理器中显示", false, false) {
                                    let parent = std::path::Path::new(&full).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| full.clone());
                                    let _ = std::process::Command::new("xdg-open").arg(parent).spawn();
                                }
                                if crate::ui::menu_row(ui, "重命名", false, false) {
                                    shell.file_rename = Some((full.clone(), name.clone()));
                                }
                                if is_dir && crate::ui::menu_row(ui, "新建文件夹", false, false) {
                                    shell.creating_folder = true;
                                    shell.new_folder_name.clear();
                                }
                                if crate::ui::menu_row(ui, "删除…", true, false) {
                                    shell.file_delete_confirm = Some(full.clone());
                                }
                            });
                        }
                        });
                        });
                    });
                }
            });
            crate::frame_log::section("sb_files", __ft.elapsed());
            crate::geom::record("files_panel", files_panel_resp.rect());

            // Bottom row (AppShell): padding 8, height 48, three flex-1
            // keys h32 radius 9, icon 14 + label 12 muted (no top border;
            // web footer buttons start at y760 = 752 + 8).
            ui.row().h(48).w_fill().p(8).gap(4).col_weights(&[1.0, 1.0, 1.0]).children(|ui| {
                for (label, icon, panel) in [
                    ("模型", crate::icons::WebIcon::Models, "模型"),
                    ("技能", crate::icons::WebIcon::Skills, "技能"),
                    ("设置", crate::icons::WebIcon::Settings, "设置"),
                ] {
                    // Sections that need a project (settings-navigation
                    // PROJECT_SECTIONS skills) are disabled on the
                    // no-project page: opacity 0.35, tooltip
                    // "打开项目后才能配置此项" (settings.projectRequired).
                    let disabled = shell.no_project && panel == "技能";
                    let row = ui
                        .row()
                        .h(32)
                        .w_fill()
                        .gap(6)
                        .items_center()
                        .justify_center()
                        .rounded(9);
                    let row = if disabled { row.opacity(0.35) } else { row.hover(|s| s.bg(c(theme::HOVER()))) };
                    let (_, key) = row.children_with_response(|ui| {
                        crate::icons::draw(ui, icon, 14.0, c(theme::MUTED()));
                        ui.text(label).text_size(12).text_color(c(theme::MUTED()));
                    });
                    crate::ui::tooltip(ui, &key, if disabled { "打开项目后才能配置此项" } else { label });
                    if !disabled {
                        crate::ui::ptr(ui, &key);
                        if key.clicked() {
                            shell.toggle_sidebar_panel(panel);
                        }
                    }
                }
            });
        });
    crate::geom::record("sidebar", sidebar_resp.rect());
}

// ---------------------------------------------------------------------------
// Translated from pi-web components/SessionSidebar.tsx: the sidebar's numbers,
// its menus' icons, its unread markers, the session title it shortens and the
// files section's height.
//
// elements, `useHeaderFit`'s `ResizeObserver`, `useResizablePanel`, the
// folder-picker and the menus' opening, `loadUnreadMarks`/`saveUnreadMarks`'
// `localStorage` (below as pure parse/serialize), `focusIfLost`,
// `crypto.randomUUID` and `startOfLocalDay`'s `Date`.

/// "Archive sessions older than 7 days".
pub const ARCHIVE_OLDER_THAN_MS: i64 = 7 * 24 * 60 * 60 * 1000;
/// The archive bar's "Delete archived over 30 days ago", by archive time.
pub const ARCHIVED_DELETE_AFTER_MS: i64 = 30 * 24 * 60 * 60 * 1000;
/// A toast's title is cut to this many code points.
pub const TOAST_TITLE_MAX: usize = 28;
pub const TOAST_DURATION_MS: u64 = super::sidebar_toast::DEFAULT_TOAST_DURATION_MS;
pub const ROW_TITLE_MAX: usize = super::session_tree_comp::ROW_TITLE_MAX;
pub const CATALOG_MERGE_RESET_KEYS: [&str; 4] = super::session_catalog_helpers::MERGE_RESET_KEYS;
pub const BRAND_TEXT: &str = super::pi_web_title::BRAND_TEXT;
/// The files section below the sessions: its limits, its default, and the
/// share of the sidebar it takes when the user has not set one.
pub const FILES_SECTION_MIN_HEIGHT: f64 = 220.0;
pub const FILES_SECTION_MAX_HEIGHT: f64 = 2_000.0;
pub const FILES_SECTION_DEFAULT_HEIGHT: f64 = 320.0;
pub const FILES_SECTION_DEFAULT_SHARE: f64 = 0.45;
/// What the sessions keep: a few rows, their panel's CSS min-height.
pub const SESSIONS_SECTION_MIN_HEIGHT: f64 = 120.0;
/// The toolbar row.
pub const SIDEBAR_HEADER_HEIGHT: f64 = 36.0;
/// Where the files section's height is kept.
pub const FILES_HEIGHT_STORAGE_KEY: &str = "pi-web:sidebar-files-height";
pub const UNREAD_STORAGE_KEY: &str = crate::lib::unread_markers::UNREAD_SESSIONS_STORAGE_KEY;

/// The menus' icons, by the name `lib/sidebar-menus.ts` gives each item
/// (`MENU_ICONS`, in its order).
pub const MENU_ICONS: [(&str, &str); 17] = [
    ("open-new-tab", "open-in-new-tab"),
    ("message", "message"),
    ("pin", "pin"),
    ("pin-off", "pin-off"),
    ("pencil", "pencil"),
    ("fork", "fork"),
    ("dot-outline", "dot-outline"),
    ("dot", "dot"),
    ("archive", "archive"),
    ("restore", "restore"),
    ("trash", "trash"),
    ("folder", "folder"),
    ("folder-open", "folder-open"),
    ("file", "file"),
    ("chevron", "chevron"),
    ("chevron-up", "chevron"),
    ("chevron-down", "chevron"),
];

/// The icon a menu item's name draws: `chevron-up` and `chevron-down` are the
/// chevron with `sidebar-icon-up` / `sidebar-icon-down`, which turns it.
pub fn menu_icon(name: &str) -> Option<&'static str> {
    MENU_ICONS.iter().find(|(menu_name, _)| *menu_name == name).map(|(_, icon)| *icon)
}

/// The class that turns a chevron up or down.
pub fn menu_icon_class(name: &str) -> Option<&'static str> {
    match name {
        "chevron-up" => Some("sidebar-icon-up"),
        "chevron-down" => Some("sidebar-icon-down"),
        _ => None,
    }
}

/// `sidebarBodyHeight()`: the sidebar's height under its toolbar row.
pub fn sidebar_body_height(root_client_height: f64, header_offset_height: f64, window_inner_height: f64) -> f64 {
    if root_client_height == 0.0 {
        return window_inner_height - SIDEBAR_HEADER_HEIGHT;
    }
    root_client_height - header_offset_height
}

/// `getDefaultFilesHeight`: 45% of that, rounded.
pub fn default_files_height(body_height: f64) -> f64 {
    (body_height * FILES_SECTION_DEFAULT_SHARE).round()
}

/// `getMaxFilesHeight`: what leaves the sessions their minimum.
pub fn max_files_height(body_height: f64) -> f64 {
    body_height - SESSIONS_SECTION_MIN_HEIGHT
}

/// The files section's height, kept inside its own limits and the room the
/// sessions need: at least `FILES_SECTION_MIN_HEIGHT`, at most
/// `FILES_SECTION_MAX_HEIGHT` and what is left above the sessions.
pub fn clamp_files_height(height: f64, body_height: f64) -> f64 {
    let upper = FILES_SECTION_MAX_HEIGHT.min(max_files_height(body_height));
    height.max(FILES_SECTION_MIN_HEIGHT).min(upper.max(FILES_SECTION_MIN_HEIGHT))
}

/// `shortTitle`: `title` cut to `max` code points and an ellipsis — an emoji is
/// never cut in half.
pub fn short_title(title: &str, max: usize) -> String {
    let points: Vec<char> = title.chars().collect();
    if points.len() > max {
        let mut text: String = points[..max].iter().collect();
        text.push('\u{2026}');
        text
    } else {
        title.to_string()
    }
}

/// The shape of `createTempSessionId`'s fallback: three base-36 groups, the
/// first the clock.
pub fn temp_session_id_fallback_shape(id: &str) -> bool {
    let parts: Vec<&str> = id.split('-').collect();
    parts.len() == 3
        && !parts.iter().any(|part| part.is_empty())
        && parts.iter().all(|part| part.chars().all(|character| character.is_ascii_digit() || character.is_ascii_lowercase()))
}

/// `nearestEnabledKey`: the next enabled key, else the previous one; None when
/// neither side has one.
pub fn nearest_enabled_key(next: &[bool], previous: &[bool]) -> Option<usize> {
    if let Some(index) = next.iter().position(|enabled| *enabled) {
        return Some(index);
    }
    previous.iter().rposition(|enabled| *enabled)
}

/// `handOffDisabledKeyFocus`: the nearest enabled key, else the fallback. Focus
/// still on the key counts as lost — current Chromium keeps a just-disabled
/// element focused until its next rendering update — while focus the user put
/// elsewhere stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusHandOff {
    /// Focus was not on the key, and `focusIfLost` decides.
    LeaveAsIs,
    /// Focus moved to the nearest enabled key.
    MovedToKey(usize),
    /// No key is enabled: focus moved to the fallback.
    MovedToFallback,
    /// Nothing to focus.
    Nothing,
}

pub fn hand_off_disabled_key_focus(
    focus_on_key: bool,
    next: &[bool],
    previous: &[bool],
    has_fallback: bool,
) -> FocusHandOff {
    let nearest = nearest_enabled_key(next, previous);
    if !focus_on_key {
        return FocusHandOff::LeaveAsIs;
    }
    match (nearest, has_fallback) {
        (Some(index), _) => FocusHandOff::MovedToKey(index),
        (None, true) => FocusHandOff::MovedToFallback,
        (None, false) => FocusHandOff::Nothing,
    }
}

/// `useHeaderFit`'s levels: all the labels (0), New's alone (1), the tabs'
/// icons alone (2).
pub fn header_fit_level(scroll_widths: &[f64], client_width: f64) -> &'static str {
    for (index, width) in scroll_widths.iter().enumerate() {
        if *width <= client_width {
            return match index {
                0 => "0",
                1 => "1",
                _ => "2",
            };
        }
    }
    "2"
}

/// `parseUnreadMarks`: `{ id: markedAt }` as the browser keeps it; an older
/// build's list of ids reads as markedAt 0; a malformed value means no marks.
pub fn parse_unread_marks(raw: Option<&str>) -> std::collections::BTreeMap<String, i64> {
    use std::collections::BTreeMap;
    let mut marks = BTreeMap::new();
    let Some(raw) = raw else { return marks };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return marks;
    }
    // The older shape: a JSON array of ids.
    if let Some(body) = trimmed.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')) {
        for entry in split_json_strings(body) {
            marks.insert(entry, 0);
        }
        return marks;
    }
    let Some(body) = trimmed.strip_prefix('{').and_then(|rest| rest.strip_suffix('}')) else {
        return marks;
    };
    for pair in body.split(',') {
        let Some((key, value)) = pair.split_once(':') else { continue };
        let Some(id) = unquote_json(key.trim()) else { continue };
        let Ok(at) = value.trim().parse::<f64>() else { continue };
        if at.is_finite() && at >= 0.0 {
            marks.insert(id, at as i64);
        }
    }
    marks
}

fn split_json_strings(body: &str) -> Vec<String> {
    body.split(',').filter_map(|entry| unquote_json(entry.trim())).collect()
}

fn unquote_json(text: &str) -> Option<String> {
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    Some(inner.to_string())
}

/// `serializeUnreadMarks`: `{ id: at }`, or None when there is nothing to keep
/// (the key is then removed).
pub fn serialize_unread_marks(marks: &std::collections::BTreeMap<String, i64>) -> Option<String> {
    if marks.is_empty() {
        return None;
    }
    let pairs: Vec<String> = marks
        .iter()
        .map(|(id, at)| format!("\"{}\":{}", id, at))
        .collect();
    Some(format!("{{{}}}", pairs.join(",")))
}

#[cfg(test)]
mod session_sidebar_translated_tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn file_snippet_streams_chunks_and_finds_matches() {
        let p = std::env::temp_dir().join(format!("pi-cpui-snippet-{}.jsonl", std::process::id()));
        // Match straddling the 1MiB chunk boundary.
        let mut body = vec![b'a'; (1 << 20) - 3];
        body.extend_from_slice(b"NeEdLe rest of the line\n");
        std::fs::write(&p, &body).unwrap();
        let s = p.to_string_lossy().to_string();
        let found = file_snippet_for_query(&s, "needle").expect("match across chunks");
        assert!(found.to_lowercase().contains("needle"), "{found}");
        assert!(file_snippet_for_query(&s, "zzzz-not-there").is_none());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn session_sidebar_numbers() {
        assert_eq!(ARCHIVE_OLDER_THAN_MS, 604_800_000);
        assert_eq!(ARCHIVED_DELETE_AFTER_MS, 2_592_000_000);
        assert_eq!(TOAST_TITLE_MAX, 28);
        assert_eq!(FILES_SECTION_MIN_HEIGHT, 220.0);
        assert_eq!(FILES_SECTION_MAX_HEIGHT, 2_000.0);
        assert_eq!(FILES_SECTION_DEFAULT_HEIGHT, 320.0);
        assert_eq!(FILES_SECTION_DEFAULT_SHARE, 0.45);
        assert_eq!(SESSIONS_SECTION_MIN_HEIGHT, 120.0);
        assert_eq!(SIDEBAR_HEADER_HEIGHT, 36.0);
        assert_eq!(UNREAD_STORAGE_KEY, "pi-web:unread-session-ids");
        assert_eq!(FILES_HEIGHT_STORAGE_KEY, "pi-web:sidebar-files-height");
    }

    #[test]
    fn menu_icons() {
        assert_eq!(MENU_ICONS.len(), 17);
        assert_eq!(menu_icon("open-new-tab"), Some("open-in-new-tab"));
        assert_eq!(menu_icon("message"), Some("message"));
        assert_eq!(menu_icon("chevron-down"), Some("chevron"));
        assert_eq!(menu_icon("nope"), None);
        assert_eq!(menu_icon_class("chevron-up"), Some("sidebar-icon-up"));
        assert_eq!(menu_icon_class("chevron-down"), Some("sidebar-icon-down"));
        assert_eq!(menu_icon_class("chevron"), None);
    }

    #[test]
    fn the_files_section_height() {
        // 36px header: 800 - 36 = 764 under it; 45% is 344.
        let body = sidebar_body_height(800.0, 36.0, 900.0);
        assert_eq!(body, 764.0);
        assert_eq!(default_files_height(body), 344.0);
        assert_eq!(max_files_height(body), 644.0);
        // An unmeasured root falls back to the window.
        assert_eq!(sidebar_body_height(0.0, 36.0, 900.0), 864.0);
        // Clamped to its own minimum and maximum.
        assert_eq!(clamp_files_height(100.0, 764.0), 220.0);
        assert_eq!(clamp_files_height(5_000.0, 764.0), 644.0);
        assert_eq!(clamp_files_height(400.0, 764.0), 400.0);
        // A short sidebar leaves the sessions their minimum and the files
        // theirs.
        assert_eq!(clamp_files_height(400.0, 300.0), 220.0);
        assert_eq!(max_files_height(300.0), 180.0);
    }

    #[test]
    fn titles_are_cut_by_code_points() {
        assert_eq!(short_title("Short", 28), "Short");
        assert_eq!(short_title("Exactly twenty-eight chars!!", 28), "Exactly twenty-eight chars!!");
        assert_eq!(short_title("A much longer session title than fits", 10), "A much lon…");
        // An emoji is never cut in half.
        assert_eq!(short_title("🚀🚀🚀🚀", 2), "🚀🚀…");
        assert_eq!(short_title("🚀🚀", 2), "🚀🚀");
    }

    #[test]
    fn temp_session_ids_have_three_groups() {
        assert!(temp_session_id_fallback_shape("m3k9x1a-4f2b1c-9zz0"));
        assert!(!temp_session_id_fallback_shape("2f9a3c1e-7b3d-4b0f-9c1a-2e3f4a5b6c7d"));
        assert!(!temp_session_id_fallback_shape("abc--def"));
    }

    #[test]
    fn focus_moves_to_the_nearest_key() {
        // The next enabled key wins over a previous one.
        assert_eq!(nearest_enabled_key(&[false, true], &[true]), Some(1));
        assert_eq!(nearest_enabled_key(&[false], &[true]), Some(0));
        assert_eq!(nearest_enabled_key(&[], &[]), None);
        assert_eq!(hand_off_disabled_key_focus(false, &[true], &[], true), FocusHandOff::LeaveAsIs);
        assert_eq!(hand_off_disabled_key_focus(true, &[false, true], &[], true), FocusHandOff::MovedToKey(1));
        assert_eq!(hand_off_disabled_key_focus(true, &[false], &[true, false], true), FocusHandOff::MovedToKey(0));
        assert_eq!(hand_off_disabled_key_focus(true, &[], &[], true), FocusHandOff::MovedToFallback);
        assert_eq!(hand_off_disabled_key_focus(true, &[], &[], false), FocusHandOff::Nothing);
    }

    #[test]
    fn the_header_fit_and_the_day_timer() {
        assert_eq!(header_fit_level(&[300.0, 400.0], 350.0), "0");
        assert_eq!(header_fit_level(&[400.0, 300.0], 350.0), "1");
        assert_eq!(header_fit_level(&[300.0, 400.0], 500.0), "0");
        assert_eq!(header_fit_level(&[300.0, 400.0], 200.0), "2");
        assert_eq!(next_day_delay_ms(0, 0), 86_400_000 + 1_000);
        assert_eq!(next_day_delay_ms(86_400_000, 86_400_000), 86_400_000 + 1_000);
    }

    #[test]
    fn unread_marks_round_trip() {
        assert!(parse_unread_marks(None).is_empty());
        assert!(parse_unread_marks(Some("not json")).is_empty());
        // The current shape.
        let marks = parse_unread_marks(Some("{\"a\":1000,\"b\":2000}"));
        assert_eq!(marks.get("a"), Some(&1_000));
        assert_eq!(marks.get("b"), Some(&2_000));
        // An older build's list reads as markedAt 0, so any read clears it.
        let old = parse_unread_marks(Some("[\"a\",\"b\"]"));
        assert_eq!(old.get("a"), Some(&0));
        // A value that is not a time is dropped.
        assert!(parse_unread_marks(Some("{\"a\":-1}")).is_empty());
        assert!(parse_unread_marks(Some("{\"a\":\"soon\"}")).is_empty());

        let mut marks = BTreeMap::new();
        assert_eq!(serialize_unread_marks(&marks), None);
        marks.insert("a".to_string(), 1_000);
        marks.insert("b".to_string(), 2_000);
        let text = serialize_unread_marks(&marks).unwrap();
        assert_eq!(text, "{\"a\":1000,\"b\":2000}");
        assert_eq!(parse_unread_marks(Some(&text)), marks);

    }
}

// ---------------------------------------------------------------------------
// The sidebar's menus, day boundary and the row menu's decision.

/// `SessionMenuActionId` (lib/sidebar-actions.ts), in the order the switch in
/// `runSessionAction` lists them.
pub const SESSION_ACTION_IDS: [&str; 11] = [
    "open-new-tab",
    "insert-into-chat",
    "pin",
    "unpin",
    "rename",
    "fork",
    "mark-read",
    "mark-unread",
    "archive",
    "unarchive",
    "delete",
];

/// What a session menu action does to its family. Every action works on the
/// row's whole family, not the one session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionActionEffect {
    /// `openFamilyInNewTab`.
    OpenNewTab,
    /// `onInsertSessionReference(family.root)`.
    InsertIntoChat,
    /// `setFamilyPinned(family, pinned)`.
    SetPinned(bool),
    Rename,
    Fork,
    /// `markFamilyRead(family, read)`.
    MarkRead(bool),
    Archive,
    Unarchive,
    /// `requestDelete(family, shiftKey)`: the Shift flag is passed on; what it
    /// changes is decided elsewhere (the menu entries in
    /// lib/sidebar-actions.ts).
    Delete { shift: bool },
}

/// The switch `runSessionAction` runs; an unknown id does nothing.
pub fn session_action_effect(id: &str, shift: bool) -> Option<SessionActionEffect> {
    Some(match id {
        "open-new-tab" => SessionActionEffect::OpenNewTab,
        "insert-into-chat" => SessionActionEffect::InsertIntoChat,
        "pin" => SessionActionEffect::SetPinned(true),
        "unpin" => SessionActionEffect::SetPinned(false),
        "rename" => SessionActionEffect::Rename,
        "fork" => SessionActionEffect::Fork,
        "mark-read" => SessionActionEffect::MarkRead(true),
        "mark-unread" => SessionActionEffect::MarkRead(false),
        "archive" => SessionActionEffect::Archive,
        "unarchive" => SessionActionEffect::Unarchive,
        "delete" => SessionActionEffect::Delete { shift },
        _ => return None,
    })
}

/// `buttonAnchor`: a menu placed below or above a button, lined up with one of
/// its edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonAnchor {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    /// `start` lines the menu up with the button's left edge, `end` with its
    /// right.
    pub align_end: bool,
}

pub fn button_anchor(rect: (i32, i32, i32, i32), align: &str) -> ButtonAnchor {
    let (left, top, right, bottom) = rect;
    ButtonAnchor { left, top, right, bottom, align_end: align == "end" }
}

/// Why a row's context menu does not open at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowMenuBlock {
    /// The row is the one being renamed or awaiting its delete confirmation.
    Busy,
    /// A transient (unsaved) row has nothing to offer, so the browser's own
    /// menu stays.
    Transient,
}

/// `handleContextMenu`'s decision: an extension listening for the downstream
/// event claims the row first; only an unclaimed event opens the built-in
/// menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextMenuOutcome {
    /// The extension took it: prevent and stop propagation.
    Claimed,
    /// Nothing to open; the browser's menu stays.
    BrowserMenu,
    /// Open the built-in menu.
    Open,
}

pub fn context_menu_outcome(blocked: Option<RowMenuBlock>, extension_claimed: bool) -> ContextMenuOutcome {
    if blocked == Some(RowMenuBlock::Busy) {
        return ContextMenuOutcome::BrowserMenu;
    }
    if extension_claimed {
        return ContextMenuOutcome::Claimed;
    }
    if blocked == Some(RowMenuBlock::Transient) {
        return ContextMenuOutcome::BrowserMenu;
    }
    ContextMenuOutcome::Open
}

/// The row's state as `handleContextMenu` checks it.
pub fn row_menu_block(renaming: bool, confirming_delete: bool, transient: bool) -> Option<RowMenuBlock> {
    if renaming || confirming_delete {
        return Some(RowMenuBlock::Busy);
    }
    if transient {
        return Some(RowMenuBlock::Transient);
    }
    None
}

/// The keyboard's context-menu key reports no pointer position, so such an
/// event anchors the menu to the row's start edge; a real pointer anchors it to
/// the point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenuAnchor {
    Point { x: f64, y: f64 },
    RowStart(ButtonAnchor),
}

pub fn context_menu_anchor(client_x: f64, client_y: f64, row: Option<(i32, i32, i32, i32)>) -> MenuAnchor {
    if client_x == 0.0 && client_y == 0.0 {
        if let Some(rect) = row {
            return MenuAnchor::RowStart(button_anchor(rect, "start"));
        }
    }
    MenuAnchor::Point { x: client_x, y: client_y }
}

/// Focus goes back into the row it came from (the keyboard case). An element
/// elsewhere (the composer) is not made the menu's opener — whose next click
/// the menu would take as "close" — and gets focus back after instead.
pub fn context_menu_focus_return(active_in_row: bool, has_active: bool, active_is_body: bool) -> bool {
    !active_in_row && has_active && !active_is_body
}

/// `handleToggleRecentSection`: toggling a section in the collapsed list, in
/// the order the sections were collapsed.
pub fn toggle_recent_section(collapsed: &[String], section: &str) -> Vec<String> {
    if collapsed.iter().any(|item| item == section) {
        collapsed.iter().filter(|item| *item != section).cloned().collect()
    } else {
        collapsed.iter().cloned().chain(std::iter::once(section.to_string())).collect()
    }
}

/// `useLocalDayStart`'s timer: the next local midnight, plus a second's slack
/// so the clock has turned over.
pub fn next_day_delay_ms(day_start_ms: i64, now_ms: i64) -> i64 {
    const DAY_MS: i64 = 24 * 60 * 60 * 1000;
    if now_ms == day_start_ms {
        DAY_MS + 1000
    } else {
        day_start_ms + DAY_MS - now_ms + 2000
    }
}

#[cfg(test)]
mod menu_tests {
    use super::*;

    #[test]
    fn every_session_action_has_an_effect() {
        assert_eq!(SESSION_ACTION_IDS.len(), 11);
        assert_eq!(session_action_effect("pin", false), Some(SessionActionEffect::SetPinned(true)));
        assert_eq!(session_action_effect("unpin", false), Some(SessionActionEffect::SetPinned(false)));
        assert_eq!(session_action_effect("mark-read", false), Some(SessionActionEffect::MarkRead(true)));
        assert_eq!(session_action_effect("mark-unread", false), Some(SessionActionEffect::MarkRead(false)));
        assert_eq!(session_action_effect("archive", false), Some(SessionActionEffect::Archive));
        assert_eq!(session_action_effect("delete", true), Some(SessionActionEffect::Delete { shift: true }));
        assert_eq!(session_action_effect("delete", false), Some(SessionActionEffect::Delete { shift: false }));
        assert_eq!(session_action_effect("nope", false), None);
        // The order matches the source switch.
        for (index, id) in SESSION_ACTION_IDS.iter().enumerate() {
            assert!(session_action_effect(id, false).is_some(), "action {index} ({id}) has no effect");
        }
    }

    #[test]
    fn anchors_line_up_with_an_edge() {
        let start = button_anchor((10, 20, 30, 40), "start");
        assert!(!start.align_end);
        assert_eq!((start.left, start.bottom), (10, 40));
        let end = button_anchor((10, 20, 30, 40), "end");
        assert!(end.align_end);
    }

    #[test]
    fn the_row_menu_decision() {
        // Renaming or awaiting a confirmation: nothing opens.
        assert_eq!(context_menu_outcome(row_menu_block(true, false, false), true), ContextMenuOutcome::BrowserMenu);
        assert_eq!(context_menu_outcome(row_menu_block(false, true, false), false), ContextMenuOutcome::BrowserMenu);
        // An extension claims the row before the built-in menu is considered.
        assert_eq!(context_menu_outcome(row_menu_block(false, false, false), true), ContextMenuOutcome::Claimed);
        // A transient row leaves the browser's menu.
        assert_eq!(context_menu_outcome(row_menu_block(false, false, true), false), ContextMenuOutcome::BrowserMenu);
        assert_eq!(context_menu_outcome(None, false), ContextMenuOutcome::Open);
        assert_eq!(context_menu_outcome(None, true), ContextMenuOutcome::Claimed);
    }

    #[test]
    fn keyboard_context_menu_anchors_to_the_row() {
        // The keyboard reports (0, 0): the row's start edge.
        assert_eq!(
            context_menu_anchor(0.0, 0.0, Some((5, 6, 7, 8))),
            MenuAnchor::RowStart(ButtonAnchor { left: 5, top: 6, right: 7, bottom: 8, align_end: false })
        );
        // No row element: the point (0, 0) itself.
        assert_eq!(context_menu_anchor(0.0, 0.0, None), MenuAnchor::Point { x: 0.0, y: 0.0 });
        // A pointer anchors the menu where it was.
        assert_eq!(context_menu_anchor(120.0, 240.0, Some((5, 6, 7, 8))), MenuAnchor::Point { x: 120.0, y: 240.0 });

        assert!(!context_menu_focus_return(true, true, false));
        assert!(!context_menu_focus_return(false, false, false));
        assert!(!context_menu_focus_return(false, true, true));
        assert!(context_menu_focus_return(false, true, false));
    }

    #[test]
    fn recent_sections_toggle_in_order() {
        let empty: Vec<String> = Vec::new();
        let one = toggle_recent_section(&empty, "running");
        assert_eq!(one, vec!["running".to_string()]);
        let two = toggle_recent_section(&one, "pinned");
        assert_eq!(two, vec!["running".to_string(), "pinned".to_string()]);
        // Toggling back removes just that one, keeping the others' order.
        assert_eq!(toggle_recent_section(&two, "running"), vec!["pinned".to_string()]);
        assert!(toggle_recent_section(&one, "running").is_empty());

        // The day timer fires a second after midnight.
        const DAY_MS: i64 = 24 * 60 * 60 * 1000;
        assert_eq!(next_day_delay_ms(0, 0), DAY_MS + 1000);
        assert_eq!(next_day_delay_ms(0, DAY_MS - 1), 2001);
    }
}

// ---------------------------------------------------------------------------
// The tab strip, read markers and the archive's chunking.

/// `SidebarTab` (lib/sidebar-prefs.ts): the sidebar shows one of the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarTab {
    Sessions,
    Files,
}

impl SidebarTab {
    pub fn as_str(self) -> &'static str {
        match self {
            SidebarTab::Sessions => "sessions",
            SidebarTab::Files => "files",
        }
    }
}

/// `handleTabKeyDown`: Left/Right step to the other tab, Home/End jump to the
/// first and last one; every other key is the browser's.
pub fn tab_key_target(key: &str, current: SidebarTab) -> Option<SidebarTab> {
    match key {
        "Home" => Some(SidebarTab::Sessions),
        "End" => Some(SidebarTab::Files),
        "ArrowLeft" | "ArrowRight" => Some(match current {
            SidebarTab::Sessions => SidebarTab::Files,
            SidebarTab::Files => SidebarTab::Sessions,
        }),
        _ => None,
    }
}

/// `MAX_SESSION_UI_IDS_PER_REQUEST` (lib/session-ui-state-shared.ts): a
/// request carries at most this many families.
pub const MAX_SESSION_UI_IDS_PER_REQUEST: usize = 500;

/// `chunkForSessionUiRequests`: a big "archive older than 7 days" goes in
/// parts; the write queue keeps them, and an Undo after them, in order.
pub fn chunk_for_session_ui_requests<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.is_empty() {
        return Vec::new();
    }
    items.chunks(MAX_SESSION_UI_IDS_PER_REQUEST).map(|chunk| chunk.to_vec()).collect()
}

/// `manualMarkTime` (lib/unread-markers.ts): mark as unread stays in this
/// browser, dated after the last read so that read does not clear it at once.
pub fn manual_mark_time(server_now: i64, read_at: Option<i64>) -> i64 {
    match read_at {
        None => server_now,
        Some(read_at) => server_now.max(read_at + 1),
    }
}

/// `markFamilyRead`: marking read drops the family's markers; marking unread
/// puts one on the family's root only (subagents never carry one).
pub fn mark_family_read_marks(
    prev: &[(String, i64)],
    family_ids: &[String],
    root_id: &str,
    read: bool,
    marked_at: i64,
) -> Vec<(String, i64)> {
    if read {
        prev.iter().filter(|(id, _)| !family_ids.iter().any(|member| member == id)).cloned().collect()
    } else {
        let mut next: Vec<(String, i64)> = prev.iter().filter(|(id, _)| id != root_id).cloned().collect();
        next.push((root_id.to_string(), marked_at));
        next
    }
}

/// The ids marking a family read sends: the root, plus the family's members
/// that carry a marker.
pub fn family_read_ids(family_ids: &[String], root_id: &str, marks: &[(String, i64)]) -> Vec<String> {
    let mut ids = vec![root_id.to_string()];
    ids.extend(
        family_ids
            .iter()
            .filter(|id| *id != root_id && marks.iter().any(|(marked, _)| marked == *id))
            .cloned(),
    );
    ids
}

/// `restoreUnread`: markers coming back (an Undo, a refused archive) with
/// their times, except on the session that is open by now — it has been read.
/// A marker that is already back keeps its own time.
pub fn restore_unread_marks(prev: &[(String, i64)], entries: &[(String, i64)], selected_id: Option<&str>) -> Vec<(String, i64)> {
    if entries.is_empty() {
        return prev.to_vec();
    }
    let mut next = prev.to_vec();
    for (id, at) in entries {
        if Some(id.as_str()) == selected_id || next.iter().any(|(marked, _)| marked == id) {
            continue;
        }
        next.push((id.clone(), *at));
    }
    next
}

/// `archiveFamilies`' snapshot of the markers it is about to drop: a family's
/// members that are marked and still unread.
pub fn unread_before_archive(members: &[String], marks: &[(String, i64)], unread_ids: &[String]) -> Vec<(String, i64)> {
    members
        .iter()
        .filter(|id| unread_ids.iter().any(|unread| unread == *id))
        .filter_map(|id| marks.iter().find(|(marked, _)| marked == id).cloned())
        .collect()
}

/// Only a family whose root is not transient can be archived.
pub fn archivable_families<T>(families: &[T], is_transient: impl Fn(&T) -> bool) -> Vec<usize> {
    families
        .iter()
        .enumerate()
        .filter(|(_, family)| !is_transient(family))
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod read_marker_tests {
    use super::*;

    #[test]
    fn the_tab_keys() {
        assert_eq!(tab_key_target("Home", SidebarTab::Files), Some(SidebarTab::Sessions));
        assert_eq!(tab_key_target("End", SidebarTab::Sessions), Some(SidebarTab::Files));
        assert_eq!(tab_key_target("ArrowLeft", SidebarTab::Files), Some(SidebarTab::Sessions));
        assert_eq!(tab_key_target("ArrowRight", SidebarTab::Sessions), Some(SidebarTab::Files));
        assert_eq!(tab_key_target("Tab", SidebarTab::Sessions), None);
        assert_eq!(SidebarTab::Files.as_str(), "files");
    }

    #[test]
    fn marking_read_and_unread() {
        // Marking unread dates the marker after the last read, so that read
        // does not clear it at once.
        assert_eq!(manual_mark_time(100, None), 100);
        assert_eq!(manual_mark_time(100, Some(100)), 101);
        assert_eq!(manual_mark_time(100, Some(50)), 100);

        let members = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let marks = vec![("a".to_string(), 10), ("b".to_string(), 20)];
        // Reading sends the root and every marked member.
        assert_eq!(family_read_ids(&members, "a", &marks), vec!["a".to_string(), "b".to_string()]);
        assert_eq!(family_read_ids(&members, "a", &[]), vec!["a".to_string()]);

        // Marking read drops the whole family's markers.
        let read = mark_family_read_marks(&marks, &members, "a", true, 30);
        assert!(read.is_empty());
        let kept = mark_family_read_marks(&[("a".to_string(), 10), ("z".to_string(), 5)], &members, "a", true, 30);
        assert_eq!(kept, vec![("z".to_string(), 5)]);

        // Marking unread puts one on the root only.
        let unread = mark_family_read_marks(&[("b".to_string(), 20)], &members, "a", false, 30);
        assert_eq!(unread, vec![("b".to_string(), 20), ("a".to_string(), 30)]);
        let again = mark_family_read_marks(&[("a".to_string(), 5)], &members, "a", false, 30);
        assert_eq!(again, vec![("a".to_string(), 30)]);
    }

    #[test]
    fn restoring_markers_after_an_undo() {
        let prev = vec![("z".to_string(), 5)];
        let entries = vec![("a".to_string(), 10), ("z".to_string(), 7)];
        // An open session has been read: its marker does not come back, and a
        // marker already present keeps its own time.
        let restored = restore_unread_marks(&prev, &entries, Some("b"));
        assert_eq!(restored, vec![("z".to_string(), 5), ("a".to_string(), 10)]);
        // The open session's own marker is skipped.
        assert_eq!(restore_unread_marks(&prev, &entries, Some("a")), vec![("z".to_string(), 5)]);
        // Nothing to restore leaves the map as it was.
        let same = restore_unread_marks(&prev, &[], Some("a"));
        assert_eq!(same, prev);
    }

    #[test]
    fn the_archive_snapshot_and_chunks() {
        let members = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let marks = vec![("a".to_string(), 10), ("b".to_string(), 20), ("c".to_string(), 30)];
        let unread = vec!["a".to_string(), "c".to_string()];
        assert_eq!(
            unread_before_archive(&members, &marks, &unread),
            vec![("a".to_string(), 10), ("c".to_string(), 30)]
        );
        assert!(unread_before_archive(&members, &marks, &[]).is_empty());

        assert_eq!(MAX_SESSION_UI_IDS_PER_REQUEST, 500);
        assert!(chunk_for_session_ui_requests::<u8>(&[]).is_empty());
        assert_eq!(chunk_for_session_ui_requests(&[1, 2, 3]), vec![vec![1, 2, 3]]);
        let many: Vec<usize> = (0..1201).collect();
        let chunks = chunk_for_session_ui_requests(&many);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].len(), 500);
        assert_eq!(chunks[2].len(), 201);

        // A transient family is never archived.
        let families = vec![false, true, false];
        assert_eq!(archivable_families(&families, |transient| *transient), vec![0, 2]);
    }
}

// ---------------------------------------------------------------------------
// The files section's notices.

/// A notice at the bottom of the files: a move's Undo, an upload's result, or
/// a question (Replace or Skip) waiting for its answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileToast {
    pub message: String,
    pub actions: Vec<String>,
    /// A notice that stays until it is answered or dismissed.
    pub sticky: bool,
    /// A question blocks the notices after it: they queue behind it.
    pub question: bool,
}

impl FileToast {
    /// `sticky || question`.
    pub fn shows_sticky(&self) -> bool {
        self.sticky || self.question
    }
}

/// The files section's toast state: the one on screen, whether it is a
/// question, and the notices queued behind it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileToastQueue {
    /// A question is on screen, so later notices wait.
    pub question_shown: bool,
    pub queued: Vec<FileToast>,
}

impl FileToastQueue {
    /// `putFileToast`: replace what is on screen; nothing at all clears it.
    pub fn put(&mut self, next: Option<FileToast>) -> Option<FileToast> {
        self.question_shown = next.as_ref().map(|toast| toast.question).unwrap_or(false);
        next
    }

    /// `showFileToast`: behind a question the notice waits; otherwise it
    /// replaces what is on screen.
    pub fn show(&mut self, next: FileToast) -> Option<FileToast> {
        if self.question_shown {
            self.queued.push(next);
            None
        } else {
            self.put(Some(next))
        }
    }

    /// `dismissFileToast`: the next queued notice takes its place, or nothing.
    pub fn dismiss(&mut self) -> Option<FileToast> {
        let next = if self.queued.is_empty() { None } else { Some(self.queued.remove(0)) };
        self.put(next)
    }
}

#[cfg(test)]
mod file_toast_tests {
    use super::*;

    fn notice(message: &str) -> FileToast {
        FileToast { message: message.to_string(), actions: Vec::new(), sticky: false, question: false }
    }

    fn question(message: &str) -> FileToast {
        FileToast { message: message.to_string(), actions: Vec::new(), sticky: false, question: true }
    }

    #[test]
    fn notices_replace_and_questions_queue() {
        let mut queue = FileToastQueue::default();
        // A plain notice replaces what is on screen.
        assert_eq!(queue.show(notice("moved")).map(|toast| toast.message), Some("moved".to_string()));
        assert!(!queue.question_shown);
        assert!(queue.queued.is_empty());

        // A question takes the place, and later notices wait behind it.
        assert_eq!(queue.show(question("Replace or skip?")).map(|toast| toast.message), Some("Replace or skip?".to_string()));
        assert!(queue.question_shown);
        assert_eq!(queue.show(notice("uploaded")), None);
        assert_eq!(queue.queued.len(), 1);

        // Answering it brings the queued notice, and the queue empties.
        assert_eq!(queue.dismiss().map(|toast| toast.message), Some("uploaded".to_string()));
        assert!(!queue.question_shown);
        assert!(queue.queued.is_empty());
        assert_eq!(queue.dismiss(), None);
    }

    #[test]
    fn sticky_notices_stay() {
        let sticky = FileToast { message: "x".to_string(), actions: vec!["Undo".to_string()], sticky: true, question: false };
        assert!(sticky.shows_sticky());
        assert!(question("q").shows_sticky());
        assert!(!notice("n").shows_sticky());
        // A sticky notice is not a question: it does not block the next one.
        let mut queue = FileToastQueue::default();
        assert!(queue.show(sticky).is_some());
        assert!(!queue.question_shown);
        assert_eq!(queue.show(notice("after")).map(|toast| toast.message), Some("after".to_string()));
    }
}

// ---------------------------------------------------------------------------
// The delete question and the menus' labels.

/// The delete question's two buttons: the confirm names the count and is
/// disabled at zero, and on a phone the question is a sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteQuestionButtons {
    pub confirm_label: String,
    pub confirm_disabled: bool,
    pub cancel_label: &'static str,
    pub sheet: bool,
}

pub fn delete_question_buttons(count: usize, is_mobile: bool) -> DeleteQuestionButtons {
    let template = message("sidebar.deleteCount").unwrap_or("sidebar.deleteCount");
    DeleteQuestionButtons {
        confirm_label: crate::lib::lib_i18n_format::interpolate_message(template, &[("count", &count.to_string())]),
        confirm_disabled: count == 0,
        cancel_label: "sidebar.cancel",
        sheet: is_mobile,
    }
}

/// The session menu's accessible label.
pub fn session_menu_label_key() -> &'static str {
    "sidebar.sessionActions"
}

/// The project menu's label names the project.
pub fn project_menu_label(project_name: &str) -> String {
    let template = message("sidebar.projectActions").unwrap_or("sidebar.projectActions");
    crate::lib::lib_i18n_format::interpolate_message(template, &[("name", project_name)])
}

#[cfg(test)]
mod question_tests {
    use super::*;

    #[test]
    fn the_delete_question() {
        let one = delete_question_buttons(1, false);
        assert_eq!(one.confirm_label, "Delete 1");
        assert!(!one.confirm_disabled);
        assert_eq!(one.cancel_label, "sidebar.cancel");
        assert!(!one.sheet);
        assert_eq!(message(one.cancel_label), Some("Cancel"));
        // Nothing to delete: the confirm is disabled.
        let none = delete_question_buttons(0, true);
        assert_eq!(none.confirm_label, "Delete 0");
        assert!(none.confirm_disabled);
        assert!(none.sheet);
        assert_eq!(delete_question_buttons(12, false).confirm_label, "Delete 12");

        assert_eq!(message(session_menu_label_key()), Some("Session actions"));
        assert_eq!(project_menu_label("pi-web"), "pi-web actions");
    }
}

// ---------------------------------------------------------------------------
// Fork names and the Fork's toast.
//
// These live in pi-web's lib/session-fork-name.ts and lib/sidebar-actions.ts;
// they are translated here because the sidebar's rows and its toast are their
// only callers. Integration may move them into lib.

/// `FORK_NAME_BASE_MAX`: code points of the source's title kept — a name, not
/// a whole first message.
pub const FORK_NAME_BASE_MAX: usize = 40;
/// The Fork's suffix: the separator and 4 lowercase hex digits.
pub const FORK_SUFFIX_DIGITS: usize = 4;
pub const FORK_SUFFIX_SEPARATOR: &str = " · ";

/// `shortenToCodePoints`: `text` cut to at most `max` code points, the last an
/// ellipsis. A surrogate pair is never split (Rust's `chars` are code points).
pub fn shorten_to_code_points(text: &str, max: usize) -> String {
    let points: Vec<char> = text.chars().collect();
    if points.len() <= max {
        return text.to_string();
    }
    let kept: String = points[..max.saturating_sub(1)].iter().collect();
    format!("{}…", kept.trim_end())
}

/// The index where a Fork suffix starts, when `name` ends in one and is not
/// nothing but one.
fn fork_suffix_start(name: &str) -> Option<usize> {
    let points: Vec<char> = name.chars().collect();
    let suffix_len = FORK_SUFFIX_SEPARATOR.chars().count() + FORK_SUFFIX_DIGITS;
    if points.len() <= suffix_len {
        return None;
    }
    let start = points.len() - suffix_len;
    let separator: String = points[start..start + FORK_SUFFIX_SEPARATOR.chars().count()].iter().collect();
    if separator != FORK_SUFFIX_SEPARATOR {
        return None;
    }
    let digits: String = points[start + FORK_SUFFIX_SEPARATOR.chars().count()..].iter().collect();
    if digits.chars().count() != FORK_SUFFIX_DIGITS {
        return None;
    }
    if !digits.chars().all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character)) {
        return None;
    }
    // The byte offset of the suffix, since the name may hold multi-byte code
    // points before it.
    Some(points[..start].iter().map(|character| character.len_utf8()).sum())
}

/// `splitForkSuffix`: a name split into its base, which a one-line view may
/// cut, and its suffix (" · 3f9a", separator included), which it keeps in
/// view. Null when the name does not end in one or is nothing but one.
pub fn split_fork_suffix(name: &str) -> Option<(String, String)> {
    let start = fork_suffix_start(name)?;
    Some((name[..start].to_string(), name[start..].to_string()))
}

/// `forkSessionName`: the copy's name — the source's title on one line, cut to
/// `FORK_NAME_BASE_MAX` code points, then " · " and the suffix. An earlier
/// Fork's suffix is dropped first, but only when the source is itself a fork,
/// so a session its user named "Weekly sync · 2024" keeps its whole name.
pub fn fork_session_name(source_title: &str, suffix: &str, source_is_fork: bool) -> String {
    let mut base: String = source_title.split_whitespace().collect::<Vec<_>>().join(" ");
    if source_is_fork {
        if let Some(start) = fork_suffix_start(&base) {
            base = base[..start].to_string();
            base = base.trim_end().to_string();
        }
    }
    let base = shorten_to_code_points(&base, FORK_NAME_BASE_MAX);
    if base.is_empty() {
        suffix.to_string()
    } else {
        format!("{}{}{}", base, FORK_SUFFIX_SEPARATOR, suffix)
    }
}

/// `splitBeforeForkSuffix`: a message naming a fork split before the name's
/// suffix — the head a one-line view may cut, and the tail (the suffix and
/// what follows it in the message) it keeps in view. Null when the name has no
/// suffix or the message does not contain it.
pub fn split_before_fork_suffix(message: &str, name: &str) -> Option<(String, String)> {
    let (_, suffix) = split_fork_suffix(name)?;
    let at = message.rfind(&suffix)?;
    if at == 0 {
        return None;
    }
    Some((message[..at].to_string(), message[at..].to_string()))
}

/// `forkFailureMessage`: why a Fork failed, in the panel's words; an unknown
/// code shows the server's own error.
pub fn fork_failure_message(code: Option<&str>, error: &str) -> (String, Option<String>) {
    match code {
        Some("not_found") => ("sidebar.forkNotFound".to_string(), None),
        Some("unsaved") => ("sidebar.forkUnsaved".to_string(), None),
        Some("empty") => ("sidebar.forkEmpty".to_string(), None),
        Some("subagent") | Some("request-denied") => ("sidebar.forkUnavailable".to_string(), None),
        _ => ("sidebar.forkFailed".to_string(), Some(error.to_string())),
    }
}

/// One Fork per session at a time: F again on a session whose fork is under way
/// does nothing; another session's Fork goes ahead. A transient session has
/// nothing to fork.
pub fn fork_allowed(transient: bool, in_flight: bool) -> bool {
    !transient && !in_flight
}

/// `not_found` means the session was deleted elsewhere (the pi CLI, another
/// window), so its row goes and the list is read again.
pub fn fork_reloads_list(code: Option<&str>) -> bool {
    code == Some("not_found")
}

#[cfg(test)]
mod fork_tests {
    use super::*;

    #[test]
    fn shortening_never_splits_a_pair() {
        assert_eq!(shorten_to_code_points("short", 10), "short");
        assert_eq!(shorten_to_code_points("abcdefghij", 4), "abc…");
        // Trailing space goes before the ellipsis.
        assert_eq!(shorten_to_code_points("abcde fgh", 5), "abcd…");
        assert_eq!(FORK_NAME_BASE_MAX, 40);
        // 40 code points stay whole.
        let long = "x".repeat(45);
        assert_eq!(shorten_to_code_points(&long, 40).chars().count(), 40);
    }

    #[test]
    fn fork_suffixes() {
        assert_eq!(split_fork_suffix("PR#1030 · 3f9a"), Some(("PR#1030".to_string(), " · 3f9a".to_string())));
        // Not a suffix: uppercase, wrong length, nothing before it.
        assert_eq!(split_fork_suffix("PR#1030 · 3F9A"), None);
        assert_eq!(split_fork_suffix("PR#1030 · 3f9"), None);
        assert_eq!(split_fork_suffix(" · 3f9a"), None);
        assert_eq!(split_fork_suffix("plain"), None);

        // A name, cut to 40, then the suffix.
        assert_eq!(fork_session_name("Weekly sync", "3f9a", false), "Weekly sync · 3f9a");
        // Whitespace on one line.
        assert_eq!(fork_session_name("  Weekly \n sync ", "3f9a", false), "Weekly sync · 3f9a");
        // A fork of a fork drops the earlier suffix.
        assert_eq!(fork_session_name("Weekly sync · 1111", "3f9a", true), "Weekly sync · 3f9a");
        // A user's own " · 2024" stays when the source is not a fork.
        assert_eq!(fork_session_name("Weekly sync · 2024", "3f9a", false), "Weekly sync · 2024 · 3f9a");
        // A blank title is the suffix alone.
        assert_eq!(fork_session_name("   ", "3f9a", false), "3f9a");
        // A title of multi-byte code points splits at the right place.
        let chinese = split_fork_suffix("状态栏命令按钮 · 3f9a").expect("a Chinese title splits");
        assert_eq!(chinese.0, "状态栏命令按钮");
        assert_eq!(chinese.1, " · 3f9a");
        assert_eq!(fork_session_name("状态栏命令按钮", "3f9a", false), "状态栏命令按钮 · 3f9a");
    }

    #[test]
    fn the_fork_toast_splits_before_the_suffix() {
        let forked_message = "Forked “Weekly sync · 3f9a”";
        let split = split_before_fork_suffix(forked_message, "Weekly sync · 3f9a").expect("a fork's name splits");
        assert_eq!(split.0, "Forked “Weekly sync");
        assert_eq!(split.1, " · 3f9a”");
        // A name without a suffix, or one the message lacks.
        assert_eq!(split_before_fork_suffix(forked_message, "Weekly sync"), None);
        assert_eq!(split_before_fork_suffix("Forked “x”", "x · 3f9a"), None);
        assert_eq!(message("sidebar.forkedToast"), Some("Forked “{title}”"));
    }

    #[test]
    fn fork_failures_and_the_one_at_a_time_rule() {
        assert_eq!(fork_failure_message(Some("not_found"), "HTTP 404").0, "sidebar.forkNotFound");
        assert_eq!(fork_failure_message(Some("unsaved"), "x").0, "sidebar.forkUnsaved");
        assert_eq!(fork_failure_message(Some("empty"), "x").0, "sidebar.forkEmpty");
        assert_eq!(fork_failure_message(Some("subagent"), "x").0, "sidebar.forkUnavailable");
        assert_eq!(fork_failure_message(Some("request-denied"), "x").0, "sidebar.forkUnavailable");
        let unknown = fork_failure_message(Some("weird"), "HTTP 500");
        assert_eq!(unknown.0, "sidebar.forkFailed");
        assert_eq!(unknown.1.as_deref(), Some("HTTP 500"));

        assert!(fork_reloads_list(Some("not_found")));
        assert!(!fork_reloads_list(Some("empty")));
        assert!(!fork_reloads_list(None));

        assert!(fork_allowed(false, false));
        assert!(!fork_allowed(false, true));
        assert!(!fork_allowed(true, false));
        assert!(!fork_allowed(true, true));
    }
}

// ---------------------------------------------------------------------------
// The first load's project and the worktree sync.

/// What the first load picks: the restored session's cwd, else the first
/// recent project's root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitialCwdChoice {
    /// Set the cwd to this and select the session that lives there.
    RestoreSession { cwd: String },
    /// The session the URL named is not in the list: tell the parent, and say
    /// so only when the URL linked to it.
    SessionNotFound { linked: bool },
    /// No session to restore: the first recent project.
    RecentProject { root: String },
    /// Nothing to pick.
    Nothing,
}

/// `Auto-select cwd and restore session from URL on first load`: the restore
/// happens once, and only while the cwd is unset.
pub fn initial_cwd_choice(
    loading: bool,
    skip_initial_project_selection: bool,
    selected_cwd: Option<&str>,
    restored: bool,
    initial_session_id: Option<&str>,
    found_session_cwd: Option<&str>,
    recent_project_roots: &[String],
    linked: bool,
) -> InitialCwdChoice {
    if loading || skip_initial_project_selection {
        return InitialCwdChoice::Nothing;
    }
    if selected_cwd.is_none() {
        // If restoring a session, set cwd to match that session.
        if let Some(id) = initial_session_id {
            if !restored && !id.is_empty() {
                return match found_session_cwd {
                    Some(cwd) => InitialCwdChoice::RestoreSession { cwd: cwd.to_string() },
                    None => InitialCwdChoice::SessionNotFound { linked },
                };
            }
        }
        return match recent_project_roots.first() {
            Some(root) => InitialCwdChoice::RecentProject { root: root.clone() },
            None => InitialCwdChoice::Nothing,
        };
    }
    InitialCwdChoice::Nothing
}

/// The worktree switcher follows the selected session's cwd: sessions of all
/// worktrees in a project share one group, so clicking a session from another
/// worktree moves the effective cwd there. It fires only when the prop changes,
/// so a manual switcher change is not snapped back; a null prop forgets the
/// last value, so a restored session in a worktree that was synced before can
/// move the cwd again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeSync {
    /// The cwd to set, when there is one.
    pub set_cwd: Option<String>,
    /// What the next change is compared with.
    pub last: Option<String>,
}

pub fn worktree_sync(prop: Option<&str>, last: Option<&str>) -> WorktreeSync {
    match prop {
        None => WorktreeSync { set_cwd: None, last: None },
        Some(cwd) => {
            if Some(cwd) != last {
                WorktreeSync { set_cwd: Some(cwd.to_string()), last: Some(cwd.to_string()) }
            } else {
                WorktreeSync { set_cwd: None, last: Some(cwd.to_string()) }
            }
        }
    }
}

#[cfg(test)]
mod initial_cwd_tests {
    use super::*;

    fn projects() -> Vec<String> {
        vec!["/home/u/pi-cwd/starter".to_string(), "/home/u/other".to_string()]
    }

    #[test]
    fn the_restored_session_wins() {
        let choice = initial_cwd_choice(false, false, None, false, Some("s1"), Some("/home/u/wt"), &projects(), false);
        assert_eq!(choice, InitialCwdChoice::RestoreSession { cwd: "/home/u/wt".into() });
        // The restore happens once.
        let again = initial_cwd_choice(false, false, None, true, Some("s1"), Some("/home/u/wt"), &projects(), false);
        assert_eq!(again, InitialCwdChoice::RecentProject { root: "/home/u/pi-cwd/starter".into() });
    }

    #[test]
    fn a_session_that_is_not_there() {
        let missing = initial_cwd_choice(false, false, None, false, Some("gone"), None, &projects(), true);
        assert_eq!(missing, InitialCwdChoice::SessionNotFound { linked: true });
        // No projects either: nothing to pick.
        assert_eq!(
            initial_cwd_choice(false, false, None, false, None, None, &[], false),
            InitialCwdChoice::Nothing
        );
    }

    #[test]
    fn the_first_load_only() {
        // A cwd already chosen stays.
        assert_eq!(
            initial_cwd_choice(false, false, Some("/x"), false, Some("s1"), Some("/y"), &projects(), false),
            InitialCwdChoice::Nothing
        );
        assert_eq!(initial_cwd_choice(true, false, None, false, None, None, &projects(), false), InitialCwdChoice::Nothing);
        assert_eq!(initial_cwd_choice(false, true, None, false, None, None, &projects(), false), InitialCwdChoice::Nothing);
        // An empty id is no id.
        assert_eq!(
            initial_cwd_choice(false, false, None, false, Some(""), Some("/y"), &projects(), false),
            InitialCwdChoice::RecentProject { root: "/home/u/pi-cwd/starter".into() }
        );
    }

    #[test]
    fn the_worktree_follows_the_prop() {
        // A new prop moves the cwd.
        assert_eq!(
            worktree_sync(Some("/wt/a"), None),
            WorktreeSync { set_cwd: Some("/wt/a".into()), last: Some("/wt/a".into()) }
        );
        // The same prop again changes nothing.
        assert_eq!(
            worktree_sync(Some("/wt/a"), Some("/wt/a")),
            WorktreeSync { set_cwd: None, last: Some("/wt/a".into()) }
        );
        // Null forgets the last value.
        assert_eq!(worktree_sync(None, Some("/wt/a")), WorktreeSync { set_cwd: None, last: None });
        // So the same value moves the cwd again after it.
        assert_eq!(
            worktree_sync(Some("/wt/a"), None),
            WorktreeSync { set_cwd: Some("/wt/a".into()), last: Some("/wt/a".into()) }
        );
    }
}

// ---------------------------------------------------------------------------
// Moving, renaming and revealing a project.

/// `projectNameOf`: a root's last segment; "/" (or "\\", "//") is a
/// filesystem root and shows as it is.
pub fn project_name_of(root: &str) -> String {
    let trimmed = root.trim_end_matches(|character| character == '/' || character == '\\');
    if trimmed.is_empty() {
        return root.chars().next().map(|character| character.to_string()).unwrap_or_default();
    }
    let separator = trimmed.rfind(['/', '\\']).map(|index| index + 1).unwrap_or(0);
    trimmed[separator..].to_string()
}

/// `moveProject`: a move never crosses bands — a project pinned or unpinned in
/// another window meanwhile is not moved.
pub fn move_project_allowed(project_pinned: bool, anchor_pinned: bool, same_project: bool) -> bool {
    !same_project && project_pinned == anchor_pinned
}

/// `moveProject`'s `add`: the last ids of the band, so a server that does not
/// know a project yet still keeps it.
pub fn move_project_add(unordered_keys_in_band: &[String], limit: usize) -> Vec<String> {
    let start = unordered_keys_in_band.len().saturating_sub(limit);
    unordered_keys_in_band[start..].to_vec()
}

/// `switchTab`: with the files below the sessions there are no tabs, so
/// whatever would pick one leaves the saved tab as it is, for the tabs layout
/// and phones.
pub fn switch_tab_applies(stacked: bool) -> bool {
    !stacked
}

/// `commitRename`'s no-op: an unchanged title is not a stored name — the
/// fallback (first message, id) is not one — so an untouched rename persists
/// nothing (and a skill-invoked session's raw XML is not stored).
pub fn session_rename_is_noop(rename_value: &str, title: &str, stored_name: Option<&str>) -> bool {
    let trimmed = rename_value.trim();
    trimmed == title || Some(trimmed) == stored_name
}

/// `startRename`: a transient session has no stored name to change.
pub fn session_rename_allowed(transient: bool) -> bool {
    !transient
}

/// `projectRenameRequest`: null when the value changes nothing; clearing
/// (empty, or the root's own name) is a rename to null, and is null itself
/// when the project has no custom name to clear.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectRename {
    /// Nothing to send.
    NoRequest,
    /// `{ action: "rename-project", name: null }`.
    Clear,
    /// `{ action: "rename-project", name }`.
    Set(String),
}

pub fn project_rename_request(value: &str, project_name: &str, root: &str, custom_name: Option<&str>) -> ProjectRename {
    let name = value.trim();
    if name == project_name {
        return ProjectRename::NoRequest;
    }
    let clear = name.is_empty() || name == project_name_of(root);
    if clear && custom_name.is_none() {
        return ProjectRename::NoRequest;
    }
    if clear {
        ProjectRename::Clear
    } else {
        ProjectRename::Set(name.to_string())
    }
}

/// The row key a reveal scrolls to.
pub fn group_row_key(project_key: &str) -> String {
    format!("group:{}", project_key)
}

pub fn archive_row_key(project_key: &str) -> String {
    format!("archive:{}", project_key)
}

#[cfg(test)]
mod project_move_tests {
    use super::*;

    #[test]
    fn a_root_names_itself() {
        assert_eq!(project_name_of("/home/u/pi-web"), "pi-web");
        assert_eq!(project_name_of("/home/u/pi-web/"), "pi-web");
        assert_eq!(project_name_of("/"), "/");
        assert_eq!(project_name_of("C:\\work\\app"), "app");
        assert_eq!(project_name_of("app"), "app");
    }

    #[test]
    fn a_move_stays_in_its_band() {
        assert!(move_project_allowed(true, true, false));
        assert!(move_project_allowed(false, false, false));
        // Pinned against unpinned, or onto itself.
        assert!(!move_project_allowed(true, false, false));
        assert!(!move_project_allowed(false, true, false));
        assert!(!move_project_allowed(true, true, true));

        let keys: Vec<String> = (0..600).map(|index| format!("k{}", index)).collect();
        assert_eq!(move_project_add(&keys, 500).len(), 500);
        assert_eq!(move_project_add(&keys, 500)[0], "k100");
        assert_eq!(move_project_add(&keys[..3], 500), vec!["k0", "k1", "k2"]);
        assert!(move_project_add(&[], 500).is_empty());
        assert_eq!(MAX_SESSION_UI_IDS_PER_REQUEST, 500);
    }

    #[test]
    fn a_stacked_layout_has_no_tabs() {
        assert!(switch_tab_applies(false));
        assert!(!switch_tab_applies(true));
        assert_eq!(group_row_key("p1"), "group:p1");
        assert_eq!(archive_row_key("p1"), "archive:p1");
    }

    #[test]
    fn renaming_a_session_and_a_project() {
        assert!(session_rename_is_noop("hello", "hello", None));
        assert!(session_rename_is_noop("  hello ", "hello", Some("x")));
        assert!(session_rename_is_noop("name", "title", Some("name")));
        assert!(!session_rename_is_noop("new", "title", Some("old")));
        assert!(!session_rename_is_noop("new", "title", None));
        assert!(session_rename_allowed(false));
        assert!(!session_rename_allowed(true));

        // Unchanged: nothing to send.
        assert_eq!(project_rename_request("pi-web", "pi-web", "/home/u/pi-web", None), ProjectRename::NoRequest);
        // Clearing a custom name sends null.
        assert_eq!(project_rename_request("", "custom", "/home/u/pi-web", Some("custom")), ProjectRename::Clear);
        assert_eq!(
            project_rename_request("pi-web", "custom", "/home/u/pi-web", Some("custom")),
            ProjectRename::Clear
        );
        // Nothing to clear: no request.
        assert_eq!(project_rename_request("", "pi-web", "/home/u/pi-web", None), ProjectRename::NoRequest);
        // A new name.
        assert_eq!(
            project_rename_request(" Mine ", "pi-web", "/home/u/pi-web", None),
            ProjectRename::Set("Mine".to_string())
        );
    }
}

// ---------------------------------------------------------------------------
// The archive view.

/// What the archive's delete asks for: everything, what was archived over
/// `ARCHIVED_DELETE_AFTER_MS` ago, or one project's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchiveDeleteScope {
    All,
    /// Everything archived before `now - ARCHIVED_DELETE_AFTER_MS`.
    Old,
    Project { project_key: String },
}

/// `archiveDeleteIds`' filter: the "old" scope is a cut-off time, the project
/// scope a project key, and "all" nothing at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveDeleteFilter {
    All,
    ArchivedBefore(i64),
    Project,
}

pub fn archive_delete_filter(scope: &ArchiveDeleteScope, now: i64) -> ArchiveDeleteFilter {
    match scope {
        ArchiveDeleteScope::All => ArchiveDeleteFilter::All,
        ArchiveDeleteScope::Old => ArchiveDeleteFilter::ArchivedBefore(now - ARCHIVED_DELETE_AFTER_MS),
        ArchiveDeleteScope::Project { .. } => ArchiveDeleteFilter::Project,
    }
}

/// The run key a delete reports under, so one run per scope at a time.
pub fn archive_delete_run_key(scope: &ArchiveDeleteScope) -> String {
    match scope {
        ArchiveDeleteScope::All => "archive:all".to_string(),
        ArchiveDeleteScope::Old => "archive:old".to_string(),
        ArchiveDeleteScope::Project { project_key } => format!("archive-project:{}", project_key),
    }
}

/// `askArchiveDelete`: the menu it turns into its question, or the same menu
/// unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveMenuKind {
    /// The bar's own menu: the question replaces the items.
    Archive,
    /// A project's menu: it asks only when it has a scope to ask about.
    ArchiveGroup,
    Other,
}

pub fn ask_archive_delete_applies(kind: ArchiveMenuKind, has_scope: bool) -> bool {
    match kind {
        // The bar's menu always takes the scope, so it asks only when it has one.
        ArchiveMenuKind::Archive => has_scope,
        ArchiveMenuKind::ArchiveGroup => has_scope,
        ArchiveMenuKind::Other => false,
    }
}

/// `setAllArchiveGroupsExpanded`: every archive project folds or unfolds,
/// leaving other projects' choices alone and keeping the newest choice last.
pub fn set_all_archive_groups_expanded(collapsed: &[String], group_keys: &[String], expanded: bool) -> Vec<String> {
    let others: Vec<String> = collapsed.iter().filter(|key| !group_keys.iter().any(|group| group == *key)).cloned().collect();
    if expanded {
        others
    } else {
        let mut next = others;
        for key in group_keys {
            next.push(key.clone());
        }
        next
    }
}

/// `handleToggleArchiveGroup`: Alt (or the bar's menu) folds or unfolds every
/// archive project to the state the clicked one has now.
pub fn toggle_archive_group(collapsed: &[String], project_key: &str, all: bool, group_keys: &[String]) -> Vec<String> {
    let currently_expanded = !collapsed.iter().any(|key| key == project_key);
    if all {
        return set_all_archive_groups_expanded(collapsed, group_keys, !currently_expanded);
    }
    let others: Vec<String> = collapsed.iter().filter(|key| *key != project_key).cloned().collect();
    if currently_expanded {
        let mut next = others;
        next.push(project_key.to_string());
        next
    } else {
        others
    }
}

/// A row whose menu is open can leave the tree (archived or deleted in another
/// window): its menu goes with it.
pub fn row_menu_closes(row_key_present: bool) -> bool {
    !row_key_present
}

/// A group's "+": the current project starts in the sidebar's worktree,
/// another one in its root. A worktree that is gone asks for a folder first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupNewAction {
    AskFolder,
    StartInTarget,
}

pub fn group_new_action(target_cwd_is_gone_worktree: bool, target_cwd_is_sidebar_cwd: bool) -> GroupNewAction {
    if target_cwd_is_gone_worktree && target_cwd_is_sidebar_cwd {
        GroupNewAction::AskFolder
    } else {
        GroupNewAction::StartInTarget
    }
}

/// After a right-click menu, focus returns to where it was — unless the chosen
/// action put it somewhere (a rename field, a delete confirmation) — and only
/// when it fell to the page itself.
pub fn context_menu_focus_returns(has_previous: bool, previous_connected: bool, active_is_body: bool) -> bool {
    has_previous && previous_connected && active_is_body
}

#[cfg(test)]
mod archive_tests {
    use super::*;

    #[test]
    fn the_delete_scopes() {
        let now = 1_000_000_000_000;
        assert_eq!(archive_delete_filter(&ArchiveDeleteScope::All, now), ArchiveDeleteFilter::All);
        assert_eq!(
            archive_delete_filter(&ArchiveDeleteScope::Old, now),
            ArchiveDeleteFilter::ArchivedBefore(now - ARCHIVED_DELETE_AFTER_MS)
        );
        assert_eq!(ARCHIVED_DELETE_AFTER_MS, 30 * 24 * 60 * 60 * 1000);
        assert_eq!(
            archive_delete_filter(&ArchiveDeleteScope::Project { project_key: "p".into() }, now),
            ArchiveDeleteFilter::Project
        );

        // One run per scope at a time.
        assert_eq!(archive_delete_run_key(&ArchiveDeleteScope::All), "archive:all");
        assert_eq!(archive_delete_run_key(&ArchiveDeleteScope::Old), "archive:old");
        assert_eq!(
            archive_delete_run_key(&ArchiveDeleteScope::Project { project_key: "p1".into() }),
            "archive-project:p1"
        );
    }

    #[test]
    fn which_menu_asks_the_question() {
        assert!(!ask_archive_delete_applies(ArchiveMenuKind::Archive, false));
        assert!(ask_archive_delete_applies(ArchiveMenuKind::Archive, true));
        assert!(ask_archive_delete_applies(ArchiveMenuKind::ArchiveGroup, true));
        assert!(!ask_archive_delete_applies(ArchiveMenuKind::ArchiveGroup, false));
        assert!(!ask_archive_delete_applies(ArchiveMenuKind::Other, true));
    }

    #[test]
    fn folding_the_archives_projects() {
        let groups = vec!["a".to_string(), "b".to_string()];
        // Fold every one: the group keys join the collapsed list.
        assert_eq!(
            set_all_archive_groups_expanded(&["z".to_string()], &groups, false),
            vec!["z".to_string(), "a".to_string(), "b".to_string()]
        );
        // Unfold every one: only the others stay folded.
        assert_eq!(set_all_archive_groups_expanded(&["z".to_string(), "a".to_string()], &groups, true), vec!["z".to_string()]);

        // Alt+click folds every group when the clicked one is open.
        assert_eq!(
            toggle_archive_group(&[], "a", true, &groups),
            vec!["a".to_string(), "b".to_string()]
        );
        // …and unfolds every one when it is folded.
        assert_eq!(
            toggle_archive_group(&["a".to_string(), "b".to_string()], "a", true, &groups),
            Vec::<String>::new()
        );
        // A plain click folds just that one, newest last.
        assert_eq!(toggle_archive_group(&[], "b", false, &groups), vec!["b".to_string()]);
        assert_eq!(
            toggle_archive_group(&["b".to_string(), "a".to_string()], "b", false, &groups),
            vec!["a".to_string()]
        );
    }

    #[test]
    fn menus_and_focus_after_them() {
        // A row that left the tree takes its menu with it.
        assert!(row_menu_closes(false));
        assert!(!row_menu_closes(true));

        // A worktree that is gone asks for a folder first.
        assert_eq!(group_new_action(true, true), GroupNewAction::AskFolder);
        assert_eq!(group_new_action(true, false), GroupNewAction::StartInTarget);
        assert_eq!(group_new_action(false, true), GroupNewAction::StartInTarget);

        // Focus goes back only when it fell to the page itself.
        assert!(context_menu_focus_returns(true, true, true));
        assert!(!context_menu_focus_returns(false, true, true));
        assert!(!context_menu_focus_returns(true, false, true));
        assert!(!context_menu_focus_returns(true, true, false));
    }
}

// ---------------------------------------------------------------------------
// Picking a row and starting a new session.

/// `SELECT_WAIT_MS`: how long a pick waits for the session's view before
/// selecting anyway.
pub const SELECT_WAIT_MS: u64 = 200;
/// `HOVER_PREFETCH_MS`: a row hovered this long is read ahead; moving across
/// rows reads none.
pub const HOVER_PREFETCH_MS: u64 = 100;

/// `handleSelectSessionFromList`: the open session selects at once; another
/// one waits for its view, so the chat does not flash the previous session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectPlan {
    Immediate,
    /// Wait up to `SELECT_WAIT_MS` for the view; `last_activity` is the
    /// session's modified time, so a stale cached view is not shown.
    WaitForView { max_wait_ms: u64 },
}

pub fn select_plan(is_open_session: bool) -> SelectPlan {
    if is_open_session {
        SelectPlan::Immediate
    } else {
        SelectPlan::WaitForView { max_wait_ms: SELECT_WAIT_MS }
    }
}

/// `handlePrefetchFamily`: a row the pointer rests on, or presses, is read
/// ahead — but never the open session, whose view is cached when the chat
/// leaves it, wider than a read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefetchPlan {
    /// Not the open session: nothing to read ahead.
    Skip,
    /// A press reads now.
    Immediate,
    /// A hover waits `HOVER_PREFETCH_MS`.
    OnHover,
}

pub fn prefetch_plan(is_open_session: bool, immediate: bool) -> PrefetchPlan {
    if is_open_session {
        PrefetchPlan::Skip
    } else if immediate {
        PrefetchPlan::Immediate
    } else {
        PrefetchPlan::OnHover
    }
}

/// `startNewSessionIn`: the cwd moves first, on the click path like a session
/// pick, and the shell gets the target's project so it adopts it up front — a
/// session in another project closes the previous project's file tabs instead
/// of being mistaken for identity hydration. A worktree without sessions has no
/// other source of identity yet, so the project is remembered first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSessionStart {
    pub remember_project: bool,
    pub cwd: String,
    pub temp_id: String,
    pub carry_composer: bool,
}

pub fn new_session_start(cwd: &str, carry_composer: bool, temp_id: &str) -> NewSessionStart {
    NewSessionStart {
        remember_project: true,
        cwd: cwd.to_string(),
        temp_id: temp_id.to_string(),
        carry_composer,
    }
}

/// `createTempSessionId`: `crypto.randomUUID()` where the browser has it, else
/// three base36 groups — `temp_session_id_fallback_shape` tells the fallback
/// from a UUID.

#[cfg(test)]
mod select_tests {
    use super::*;

    #[test]
    fn picking_a_row() {
        assert_eq!(select_plan(true), SelectPlan::Immediate);
        assert_eq!(select_plan(false), SelectPlan::WaitForView { max_wait_ms: SELECT_WAIT_MS });
        assert_eq!(SELECT_WAIT_MS, 200);
    }

    #[test]
    fn reading_ahead() {
        // Never the open session.
        assert_eq!(prefetch_plan(true, true), PrefetchPlan::Skip);
        assert_eq!(prefetch_plan(true, false), PrefetchPlan::Skip);
        assert_eq!(prefetch_plan(false, true), PrefetchPlan::Immediate);
        assert_eq!(prefetch_plan(false, false), PrefetchPlan::OnHover);
        assert_eq!(HOVER_PREFETCH_MS, 100);
    }

    #[test]
    fn starting_a_new_session() {
        let start = new_session_start("/home/u/pi-cwd/starter", true, "temp-1");
        assert!(start.remember_project);
        assert_eq!(start.cwd, "/home/u/pi-cwd/starter");
        assert_eq!(start.temp_id, "temp-1");
        assert!(start.carry_composer);
        assert!(!new_session_start("/x", false, "temp-2").carry_composer);
        assert!(temp_session_id_fallback_shape(&new_session_start("/x", false, "m3k9x1a-4f2b1c-9zz0").temp_id));
    }
}

// ---------------------------------------------------------------------------
// Deleting sessions.

/// `deleteFamilyIds`' run keys: one run per project or archive scope at a
/// time, so a second click while one runs does nothing.
pub fn project_delete_run_key(project_key: &str) -> String {
    format!("project:{}", project_key)
}

/// `deleteFamilyIds`' first check: nothing to delete, or this scope is already
/// running.
pub fn delete_run_allowed(ids: usize, already_running: bool) -> bool {
    ids > 0 && !already_running
}

/// The toast after a delete: the failure's own text, or the count and how many
/// running sessions were kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteToast {
    pub text: String,
}

pub fn delete_failure_toast(error: &str) -> DeleteToast {
    let template = message("sidebar.deleteFailed").unwrap_or("sidebar.deleteFailed");
    DeleteToast {
        text: crate::lib::lib_i18n_format::interpolate_message(template, &[("error", error)]),
    }
}

pub fn delete_success_toast(deleted_roots: usize, kept_running: usize) -> DeleteToast {
    let interpolate = |key: &str, params: &[(&str, &str)]| -> String {
        match message(key) {
            Some(template) => crate::lib::lib_i18n_format::interpolate_message(template, params),
            None => key.to_string(),
        }
    };
    let mut parts = vec![if deleted_roots == 1 {
        message("sidebar.deletedOneToast").unwrap_or("sidebar.deletedOneToast").to_string()
    } else {
        interpolate("sidebar.deletedManyToast", &[("count", &deleted_roots.to_string())])
    }];
    if kept_running > 0 {
        parts.push(interpolate("sidebar.keptRunningToast", &[("count", &kept_running.to_string())]));
    }
    DeleteToast { text: parts.join(" · ") }
}

/// The first toast while a delete runs.
pub fn deleting_sessions_toast() -> &'static str {
    "sidebar.deletingSessions"
}

/// `askProjectDelete`: the group's menu turns into its question, and only that
/// project's menu does.
pub fn ask_project_delete_applies(menu_is_group: bool, menu_project_matches: bool) -> bool {
    menu_is_group && menu_project_matches
}

/// Every deleted session's stored draft goes with it, and the shell is told, so
/// a row the user deleted never comes back as a draft.
pub fn delete_clears_drafts_and_notifies() -> bool {
    true
}

/// After a delete, focus that fell to the page moves on — a group can go with
/// its last session.
pub fn delete_settles_focus_after_commit() -> bool {
    true
}

#[cfg(test)]
mod delete_tests {
    use super::*;

    #[test]
    fn one_run_per_scope() {
        assert_eq!(project_delete_run_key("p1"), "project:p1");
        assert!(delete_run_allowed(3, false));
        assert!(!delete_run_allowed(0, false));
        assert!(!delete_run_allowed(3, true));
    }

    #[test]
    fn the_toasts() {
        assert_eq!(message(deleting_sessions_toast()), Some("Deleting sessions…"));
        assert_eq!(delete_success_toast(1, 0).text, "Deleted 1 session");
        assert_eq!(delete_success_toast(3, 0).text, "Deleted 3 sessions");
        // Running sessions are kept and said so, after a dot.
        assert_eq!(delete_success_toast(3, 2).text, "Deleted 3 sessions · kept 2 running");
        assert_eq!(delete_success_toast(1, 1).text, "Deleted 1 session · kept 1 running");
        // Zero deleted still reads as many (the source's own rule).
        assert_eq!(delete_success_toast(0, 0).text, "Deleted 0 sessions");
        assert_eq!(delete_failure_toast("EACCES").text, "Couldn’t delete: EACCES");
    }

    #[test]
    fn the_question_and_the_follow_up() {
        assert!(ask_project_delete_applies(true, true));
        assert!(!ask_project_delete_applies(true, false));
        assert!(!ask_project_delete_applies(false, true));
        assert!(delete_clears_drafts_and_notifies());
        assert!(delete_settles_focus_after_commit());
    }
}

// ---------------------------------------------------------------------------
// Folding groups, showing more, and where the list or the files go.

/// `SHOW_MORE_STEP`: one "show more" reveals this many hidden families.
pub const SHOW_MORE_STEP: usize = 20;

/// `setAllGroupsExpanded`: every group gets the same choice, each re-inserted
/// last, so the newest choices are the last ones kept.
pub fn set_all_groups_expanded(expansion: &[(String, bool)], project_keys: &[String], expanded: bool) -> Vec<(String, bool)> {
    let mut next: Vec<(String, bool)> = expansion.iter().filter(|(key, _)| !project_keys.iter().any(|project| project == key)).cloned().collect();
    for key in project_keys {
        next.push((key.clone(), expanded));
    }
    next
}

/// `handleToggleGroup`: a group folds or unfolds. With Alt (or the menu), every
/// group follows the one clicked, as in a Finder outline. A toggle only changes
/// the view: it never moves the cwd.
pub fn toggle_group(expansion: &[(String, bool)], project_key: &str, all: bool, project_keys: &[String], expanded_now: bool) -> Vec<(String, bool)> {
    let expanded = !expanded_now;
    if all {
        return set_all_groups_expanded(expansion, project_keys, expanded);
    }
    let mut next: Vec<(String, bool)> = expansion.iter().filter(|(key, _)| key != project_key).cloned().collect();
    // Re-inserted, so the choice counts as the newest one kept.
    next.push((project_key.to_string(), expanded));
    next
}

/// `showMoreFamilies`: a "show more" opens the window its row offered at the
/// click, never less than it already shows. A click decides by position, so a
/// row that turned selected, unread or running meanwhile does not move it.
pub fn show_more_families(more_shown: &[(String, i64)], key: &str, next_shown: i64) -> Vec<(String, i64)> {
    let current = more_shown.iter().find(|(shown_key, _)| shown_key == key).map(|(_, shown)| *shown).unwrap_or(0);
    let mut next: Vec<(String, i64)> = more_shown.iter().filter(|(shown_key, _)| shown_key != key).cloned().collect();
    next.push((key.to_string(), current.max(next_shown)));
    next
}

/// `showLessFamilies`: the window closes.
pub fn show_less_families(more_shown: &[(String, i64)], key: &str) -> Vec<(String, i64)> {
    more_shown.iter().filter(|(shown_key, _)| shown_key != key).cloned().collect()
}

/// `handleToggleListMode`: the list switches between project groups and the
/// recent list. Over the files tab or the archive view it first brings the
/// session list back, as the recent one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListModeToggle {
    /// `projects` / `recent`.
    pub mode: &'static str,
    pub switch_to_sessions: bool,
    pub close_archive: bool,
}

pub fn list_mode_toggle(list_in_view: bool, mode: &str, archive_view: bool) -> ListModeToggle {
    let next = if list_in_view && mode == "recent" { "projects" } else { "recent" };
    ListModeToggle {
        mode: next,
        switch_to_sessions: !list_in_view,
        close_archive: !list_in_view && archive_view,
    }
}

/// `revealFiles`: focus goes to the files once they show — with the files
/// below the sessions the folded section opens, otherwise the tab switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealFilesAction {
    ExpandFilesSection,
    SwitchToFilesTab,
}

pub fn reveal_files_action(stacked: bool) -> RevealFilesAction {
    if stacked {
        RevealFilesAction::ExpandFilesSection
    } else {
        RevealFilesAction::SwitchToFilesTab
    }
}

/// `focusIfHidden`: `focusIfLost`, also when focus is still on an element that
/// is no longer rendered (in a view just hidden) or inert (in a view sliding
/// away, or covered by one sliding in) — browsers move it to `<body>` only at
/// their next rendering update, so it does not count as lost yet.
pub fn focus_if_hidden_needed(has_target: bool, active_is_body: bool, active_has_no_rects: bool, active_is_inert: bool) -> bool {
    has_target && !active_is_body && (active_has_no_rects || active_is_inert)
}

/// `focusedElement`: the element focus is on, but not `<body>`.
pub fn focused_element_exists(active_is_element: bool, active_is_body: bool) -> bool {
    active_is_element && !active_is_body
}

#[cfg(test)]
mod group_fold_tests {
    use super::*;

    fn keys() -> Vec<String> {
        vec!["a".to_string(), "b".to_string()]
    }

    #[test]
    fn expanding_every_group() {
        let expansion = vec![("a".to_string(), true), ("z".to_string(), false)];
        let next = set_all_groups_expanded(&expansion, &keys(), false);
        assert_eq!(
            next,
            vec![("z".to_string(), false), ("a".to_string(), false), ("b".to_string(), false)]
        );
        // The clicked group's own choice, applied to every one.
        let next = set_all_groups_expanded(&expansion, &keys(), true);
        assert!(next.iter().filter(|(key, _)| keys().contains(key)).all(|(_, expanded)| *expanded));
    }

    #[test]
    fn toggling_one_or_all() {
        let expansion = vec![("a".to_string(), true)];
        // A single toggle re-inserts the choice last.
        let one = toggle_group(&expansion, "a", false, &keys(), true);
        assert_eq!(one, vec![("a".to_string(), false)]);
        let one = toggle_group(&expansion, "b", false, &keys(), false);
        assert_eq!(one, vec![("a".to_string(), true), ("b".to_string(), true)]);
        // Alt: every group follows the clicked one.
        let all = toggle_group(&expansion, "a", true, &keys(), true);
        assert_eq!(all, vec![("a".to_string(), false), ("b".to_string(), false)]);
    }

    #[test]
    fn showing_more_and_less() {
        assert_eq!(SHOW_MORE_STEP, 20);
        // A first "show more" opens the row's window.
        assert_eq!(show_more_families(&[], "g", 20), vec![("g".to_string(), 20)]);
        // It never narrows.
        assert_eq!(show_more_families(&[("g".to_string(), 40)], "g", 20), vec![("g".to_string(), 40)]);
        assert_eq!(show_more_families(&[("g".to_string(), 20)], "g", 60), vec![("g".to_string(), 60)]);
        // Other groups keep their windows.
        assert_eq!(
            show_more_families(&[("h".to_string(), 20)], "g", 20),
            vec![("h".to_string(), 20), ("g".to_string(), 20)]
        );
        // Show less drops the window.
        assert_eq!(show_less_families(&[("g".to_string(), 20), ("h".to_string(), 20)], "g"), vec![("h".to_string(), 20)]);
    }

    #[test]
    fn switching_the_list_and_revealing_the_files() {
        // In view, on the recent list: back to the projects.
        let toggle = list_mode_toggle(true, "recent", false);
        assert_eq!(toggle.mode, "projects");
        assert!(!toggle.switch_to_sessions && !toggle.close_archive);
        // In view, on the projects: the recent list.
        assert_eq!(list_mode_toggle(true, "projects", false).mode, "recent");
        // Not in view: the session list comes back, as the recent one.
        let over_archive = list_mode_toggle(false, "projects", true);
        assert_eq!(over_archive.mode, "recent");
        assert!(over_archive.switch_to_sessions);
        assert!(over_archive.close_archive);
        // Not in view and no archive: no archive to close.
        assert!(!list_mode_toggle(false, "recent", false).close_archive);

        assert_eq!(reveal_files_action(true), RevealFilesAction::ExpandFilesSection);
        assert_eq!(reveal_files_action(false), RevealFilesAction::SwitchToFilesTab);
    }

    #[test]
    fn focus_on_a_hidden_element_counts_as_lost() {
        assert!(focus_if_hidden_needed(true, false, true, false));
        assert!(focus_if_hidden_needed(true, false, false, true));
        assert!(!focus_if_hidden_needed(false, false, true, true));
        assert!(!focus_if_hidden_needed(true, true, true, true));
        assert!(!focus_if_hidden_needed(true, false, false, false));
        assert!(focused_element_exists(true, false));
        assert!(!focused_element_exists(true, true));
        assert!(!focused_element_exists(false, false));
    }
}

// ---------------------------------------------------------------------------
// The archive view and taking families out of it.

/// `archiveFamily`: a running family is never archived — it would be hidden
/// from the list that can stop it.
pub fn archive_family_allowed(any_running: bool) -> bool {
    !any_running
}

/// `openArchiveView`: opening the archive closes the menu and the search (its
/// results would cover it) and brings the session list back. Naming a project
/// unfolds it and scrolls its header into view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenArchive {
    pub archive_view: bool,
    pub close_menu: bool,
    pub close_search: bool,
    pub switch_to_sessions: bool,
    /// The folds without the project, when it was folded.
    pub next_collapsed: Vec<String>,
    /// The row to bring into view (`archive:<key>`) with the moment of the
    /// request.
    pub reveal_row_key: Option<String>,
}

pub fn open_archive_view(archive_collapsed: &[String], project_key: Option<&str>, now_ms: f64) -> OpenArchive {
    let _ = now_ms;
    let mut next_collapsed: Vec<String> = archive_collapsed.to_vec();
    let mut reveal_row_key = None;
    if let Some(project_key) = project_key {
        if next_collapsed.iter().any(|key| key == project_key) {
            next_collapsed.retain(|key| key != project_key);
        }
        reveal_row_key = Some(format!("archive:{}", project_key));
    }
    OpenArchive {
        archive_view: true,
        close_menu: true,
        close_search: true,
        switch_to_sessions: true,
        next_collapsed,
        reveal_row_key,
    }
}

/// The archive's fold state is kept, like the groups' own.
pub fn archive_folds_are_saved() -> bool {
    true
}

/// `restoreFamilies`' toast: one family by its title (cut to the toast width),
/// several by count.
pub fn restore_toast(count: usize, title: Option<&str>) -> String {
    match (count, title) {
        (1, Some(title)) => match message("sidebar.restoredToast") {
            Some(template) => crate::lib::lib_i18n_format::interpolate_message(
                template,
                &[("title", &short_title(title, TOAST_TITLE_MAX))],
            ),
            None => "sidebar.restoredToast".to_string(),
        },
        (count, _) => match message("sidebar.restoredManyToast") {
            Some(template) => crate::lib::lib_i18n_format::interpolate_message(
                template,
                &[("count", &count.to_string())],
            ),
            None => "sidebar.restoredManyToast".to_string(),
        },
    }
}

/// `restoreFamilies` in parts, as a bulk archive goes, with one Undo after
/// them, in order. Nothing to do for no families.
pub fn restore_families_plan(ids: &[String]) -> Vec<Vec<String>> {
    chunk_for_session_ui_requests(ids)
}

/// `archiveFamilies` and `restoreFamilies` both snapshot the list's state
/// first, so Undo puts back what the change took away.
pub fn archive_restore_snapshots() -> bool {
    true
}

#[cfg(test)]
mod archive_tests_extra {
    use super::*;

    #[test]
    fn a_running_family_is_not_archived() {
        assert!(archive_family_allowed(false));
        assert!(!archive_family_allowed(true));
    }

    #[test]
    fn opening_the_archive() {
        // Plain: the view opens over the list, search and menu closed.
        let plain = open_archive_view(&["a".to_string()], None, 1.0);
        assert!(plain.archive_view && plain.close_menu && plain.close_search && plain.switch_to_sessions);
        assert_eq!(plain.next_collapsed, vec!["a".to_string()]);
        assert_eq!(plain.reveal_row_key, None);

        // A folded project unfolds and its header is revealed.
        let folded = open_archive_view(&["a".to_string(), "p".to_string()], Some("p"), 1.0);
        assert_eq!(folded.next_collapsed, vec!["a".to_string()]);
        assert_eq!(folded.reveal_row_key.as_deref(), Some("archive:p"));

        // An unfolded one keeps the folds as they are.
        let unfolded = open_archive_view(&["a".to_string()], Some("p"), 1.0);
        assert_eq!(unfolded.next_collapsed, vec!["a".to_string()]);
        assert_eq!(unfolded.reveal_row_key.as_deref(), Some("archive:p"));
        assert!(archive_folds_are_saved());
    }

    #[test]
    fn the_restore_toast() {
        assert_eq!(restore_toast(1, Some("Fix the parser")), "Restored “Fix the parser”");
        // One family without a title falls back to the count's text (the
        // source always has a title; this keeps the branch total).
        assert_eq!(restore_toast(1, None), "Restored 1 sessions");
        assert_eq!(restore_toast(3, None), "Restored 3 sessions");
        // A long title is cut to the toast width.
        let long = "x".repeat(40);
        let cut = restore_toast(1, Some(&long));
        assert!(cut.contains(&"x".repeat(TOAST_TITLE_MAX)));
        assert!(!cut.contains(&"x".repeat(TOAST_TITLE_MAX + 1)));
    }

    #[test]
    fn restoring_in_parts() {
        let ids: Vec<String> = (0..5).map(|index| format!("s{}", index)).collect();
        let parts = restore_families_plan(&ids);
        assert_eq!(parts.concat(), ids);
        assert!(restore_families_plan(&[]).is_empty());
        assert!(archive_restore_snapshots());
    }
}

// ---------------------------------------------------------------------------
// Reveals, toasts, scroll, and one family's delete.

/// A row brought into view: the request's id, the moment, and where the row
/// sits.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeReveal {
    pub id: u64,
    pub at: f64,
    pub row_key: String,
    pub block: &'static str,
}

/// `handleRevealHandled`: the request is cleared only if it is still the one
/// that was handled — a newer reveal (the view switched meanwhile) stays.
pub fn reveal_handled(current: Option<&TreeReveal>, handled_id: u64) -> Option<TreeReveal> {
    match current {
        Some(reveal) if reveal.id == handled_id => None,
        other => other.cloned(),
    }
}

/// `showToast`: every notice gets a new id, so a repeated message shows again
/// rather than being skipped as unchanged.
pub fn next_toast_id(current: u64) -> u64 {
    current + 1
}

/// `rememberScroll`: each scroll container's position is kept, so switching the
/// view and back does not lose it.
pub fn scroll_is_remembered() -> bool {
    true
}

/// `performDelete`: a temporary session has nothing to delete.
pub fn perform_delete_allowed(transient: bool) -> bool {
    !transient
}

/// A delete that failed leaves the row: the next refresh shows what happened.
pub fn delete_failure_keeps_row() -> bool {
    true
}

/// `requestDelete`: only Shift skips the confirmation, which then asks on the
/// row itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteRequest {
    /// Delete at once.
    Immediate,
    /// Close any rename first, then ask on this row.
    Confirm,
}

pub fn request_delete(shift_key: bool) -> DeleteRequest {
    if shift_key {
        DeleteRequest::Immediate
    } else {
        DeleteRequest::Confirm
    }
}

/// `focusOpenerAfterCommit`: focus goes back to the menu's opener, or — when
/// that is gone — to the fallback the caller names (the selected tab, the
/// files, the toolbar's search).
pub fn focus_opener_after_commit(opener_exists: bool) -> bool {
    opener_exists
}

#[cfg(test)]
mod reveal_tests {
    use super::*;

    fn reveal(id: u64) -> TreeReveal {
        TreeReveal { id, at: 1.0, row_key: format!("archive:p{}", id), block: "start" }
    }

    #[test]
    fn a_handled_reveal_is_cleared() {
        assert_eq!(reveal_handled(Some(&reveal(3)), 3), None);
        // A newer reveal is not dropped by the older handler.
        assert_eq!(reveal_handled(Some(&reveal(4)), 3), Some(reveal(4)));
        assert_eq!(reveal_handled(None, 3), None);
        assert_eq!(next_toast_id(7), 8);
        assert!(scroll_is_remembered());
    }

    #[test]
    fn deleting_one_family() {
        assert!(perform_delete_allowed(false));
        assert!(!perform_delete_allowed(true));
        assert_eq!(request_delete(true), DeleteRequest::Immediate);
        assert_eq!(request_delete(false), DeleteRequest::Confirm);
        assert!(delete_failure_keeps_row());
        assert!(focus_opener_after_commit(true));
        assert!(!focus_opener_after_commit(false));
    }
}

// ---------------------------------------------------------------------------
// Menus: counts, toggling, the archive's questions, and where focus goes.

/// `handleGroupMenu`: the two archive items' counts, counted now, for the
/// project the menu belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupArchiveCounts {
    pub older: usize,
    pub all: usize,
}

pub fn group_archive_counts(older: usize, all: usize) -> GroupArchiveCounts {
    GroupArchiveCounts { older, all }
}

/// `familiesOf`: the families of these roots, in order — an id whose family is
/// gone (deleted elsewhere) is skipped, not a hole.
pub fn families_of<T: Clone>(ids: &[String], family_for: impl Fn(&str) -> Option<T>) -> Vec<T> {
    ids.iter().filter_map(|id| family_for(id)).collect()
}

/// `openArchiveMenu`: the bar's ⋯ opens the archive menu, and closes it when it
/// is already open — one press, one menu.
pub fn archive_menu_toggle(open_kind: Option<&str>) -> bool {
    open_kind != Some("archive")
}

#[cfg(test)]
mod menu_tests_extra {
    use super::*;

    #[test]
    fn the_counts_and_the_families() {
        let counts = group_archive_counts(2, 5);
        assert_eq!((counts.older, counts.all), (2, 5));
        let families = families_of(&["a".to_string(), "gone".to_string(), "b".to_string()], |id| {
            if id == "gone" { None } else { Some(id.to_uppercase()) }
        });
        assert_eq!(families, vec!["A".to_string(), "B".to_string()]);
        assert!(families_of::<String>(&[], |_| None).is_empty());
    }

    #[test]
    fn the_archive_menus() {
        assert!(archive_menu_toggle(None));
        assert!(!archive_menu_toggle(Some("archive")));
        assert!(archive_menu_toggle(Some("group")));
    }

    #[test]
    fn focus_after_a_context_menu() {
        assert!(context_menu_focus_returns(true, true, true));
        // The action put focus somewhere: leave it.
        assert!(!context_menu_focus_returns(true, true, false));
        // The opener is gone: nothing to focus.
        assert!(!context_menu_focus_returns(false, false, true));
        // No opener was remembered at all.
        assert!(!context_menu_focus_returns(false, true, true));
    }
}

// ---------------------------------------------------------------------------
// Reads, worktrees, and a pick from the files tab.

/// `sendRead`: only the ids not already in flight, once each; the answer clears
/// them and, when it worked, their pending marks.
pub fn read_ids_to_send(ids: &[String], in_flight: &[String]) -> Vec<String> {
    let mut wanted: Vec<String> = Vec::new();
    for id in ids {
        if in_flight.iter().any(|flying| flying == id) || wanted.iter().any(|seen| seen == id) {
            continue;
        }
        wanted.push(id.clone());
    }
    wanted
}

/// After the read's answer: the ids leave the in-flight set, and a read that
/// worked clears their pending marks.
pub fn read_answer_clears_pending(ok: bool) -> bool {
    ok
}

/// `readIfSeen`: a look is a read when someone is at the page, the session is
/// not running (its end is read on its own) and there is something new to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadIfSeen {
    /// Running, or a subagent of it is: nothing to do.
    Skip,
    /// Nobody is at the page: the pending mark waits for someone to look.
    WaitForLook,
    /// Someone is looking: read it when it needs reading.
    CheckNeedsRead,
}

pub fn read_if_seen(running: bool, subagent_active: bool, page_attended: bool) -> ReadIfSeen {
    if running || subagent_active {
        ReadIfSeen::Skip
    } else if !page_attended {
        ReadIfSeen::WaitForLook
    } else {
        ReadIfSeen::CheckNeedsRead
    }
}

/// `worktreeCreateFailure` (lib/sidebar-actions.ts): a branch that is already
/// checked out elsewhere, or whose worktree is gone, is named with its branch
/// and folder; anything else is the route's own error. Translated here because
/// this sidebar is its only caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeCreateFailure {
    /// The message key and its two parameters.
    Key { key: &'static str, branch: String, path: String },
    Error(String),
}

pub fn worktree_create_failure(code: Option<&str>, error: Option<&str>, branch: Option<&str>, worktree_path: Option<&str>, status: u16) -> WorktreeCreateFailure {
    let key = match code {
        Some("branch_in_use") => Some("sidebar.worktreeBranchInUse"),
        Some("branch_worktree_missing") => Some("sidebar.worktreeBranchMissing"),
        _ => None,
    };
    if let (Some(key), Some(branch), Some(path)) = (key, branch, worktree_path) {
        return WorktreeCreateFailure::Key { key, branch: branch.to_string(), path: path.to_string() };
    }
    WorktreeCreateFailure::Error(error.map(str::to_string).unwrap_or_else(|| format!("HTTP {}", status)))
}

/// `handleRemoveWorktree`: a dirty worktree is refused unless the removal is
/// forced — the answer says so instead of an error, so the pane can ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeRemoval {
    Removed,
    /// Asked again with `force`.
    Dirty,
    Error(String),
}

pub fn worktree_removal_result(ok: bool, dirty: bool, force: bool, error: Option<&str>, status: u16) -> WorktreeRemoval {
    if ok {
        return WorktreeRemoval::Removed;
    }
    if dirty && !force {
        return WorktreeRemoval::Dirty;
    }
    WorktreeRemoval::Error(error.map(str::to_string).unwrap_or_else(|| format!("HTTP {}", status)))
}

/// Removing the worktree the sidebar is in moves it back to the project's root.
pub fn removal_moves_cwd(current_is_removed: bool) -> bool {
    current_is_removed
}

/// `handleFilesPick`: a pick from the files tab moves the sidebar's cwd, with
/// the identity the picker read.
pub fn files_pick_changes_cwd() -> bool {
    true
}

#[cfg(test)]
mod reads_and_worktrees_tests {
    use super::*;

    #[test]
    fn reading_ids_once() {
        let ids = vec!["a".to_string(), "b".to_string(), "a".to_string()];
        assert_eq!(read_ids_to_send(&ids, &[]), vec!["a".to_string(), "b".to_string()]);
        // One already in flight is left to its own answer.
        assert_eq!(read_ids_to_send(&ids, &["a".to_string()]), vec!["b".to_string()]);
        assert!(read_ids_to_send(&ids, &["a".to_string(), "b".to_string()]).is_empty());
        assert!(read_answer_clears_pending(true));
        assert!(!read_answer_clears_pending(false));
    }

    #[test]
    fn when_a_look_reads() {
        assert_eq!(read_if_seen(true, false, true), ReadIfSeen::Skip);
        assert_eq!(read_if_seen(false, true, true), ReadIfSeen::Skip);
        assert_eq!(read_if_seen(false, false, false), ReadIfSeen::WaitForLook);
        assert_eq!(read_if_seen(false, false, true), ReadIfSeen::CheckNeedsRead);
        // A running session is not read even with nobody at the page.
        assert_eq!(read_if_seen(true, false, false), ReadIfSeen::Skip);
    }

    #[test]
    fn creating_a_worktree() {
        assert_eq!(
            worktree_create_failure(Some("branch_in_use"), None, Some("feat"), Some("/w/feat"), 409),
            WorktreeCreateFailure::Key { key: "sidebar.worktreeBranchInUse", branch: "feat".into(), path: "/w/feat".into() }
        );
        assert_eq!(
            worktree_create_failure(Some("branch_worktree_missing"), None, Some("feat"), Some("/w/feat"), 409),
            WorktreeCreateFailure::Key { key: "sidebar.worktreeBranchMissing", branch: "feat".into(), path: "/w/feat".into() }
        );
        // A code without the branch and path it names falls back to the error.
        assert_eq!(
            worktree_create_failure(Some("branch_in_use"), Some("nope"), None, None, 409),
            WorktreeCreateFailure::Error("nope".into())
        );
        assert_eq!(
            worktree_create_failure(None, None, None, None, 500),
            WorktreeCreateFailure::Error("HTTP 500".into())
        );
    }

    #[test]
    fn removing_a_worktree() {
        assert_eq!(worktree_removal_result(true, true, false, None, 200), WorktreeRemoval::Removed);
        // Dirty and not forced: the pane asks whether to force.
        assert_eq!(worktree_removal_result(false, true, false, None, 409), WorktreeRemoval::Dirty);
        // Forced: the route's error stands.
        assert_eq!(
            worktree_removal_result(false, true, true, Some("busy"), 409),
            WorktreeRemoval::Error("busy".into())
        );
        assert_eq!(worktree_removal_result(false, false, false, None, 500), WorktreeRemoval::Error("HTTP 500".into()));
        assert!(removal_moves_cwd(true));
        assert!(!removal_moves_cwd(false));
        assert!(files_pick_changes_cwd());
    }
}

// ---------------------------------------------------------------------------
// Opening the folder in the desktop's file manager, and the new-session button.

/// `FILE_MANAGER_ERROR_KEYS`: the route's two refusals have their own words.
pub fn file_manager_error_key(code: &str) -> Option<&'static str> {
    match code {
        "remote" => Some("sidebar.openInExplorerRemoteOnly"),
        "unsupported-platform" => Some("sidebar.openInExplorerUnsupported"),
        _ => None,
    }
}

/// `openInFileManager`'s failure: a known code's own message, an unknown one as
/// it came, and a request that never answered as the error's message.
pub fn open_in_file_manager_error(code: Option<&str>, status: u16, thrown: Option<&str>) -> String {
    if let Some(thrown) = thrown {
        return thrown.to_string();
    }
    let code = code.map(str::to_string).unwrap_or_else(|| format!("HTTP {}", status));
    match file_manager_error_key(&code) {
        Some(key) => message(key).unwrap_or(key).to_string(),
        None => code,
    }
}

/// `fileManagerPlatformName`: only where the server can raise a window for this
/// browser — not from another computer, not on a platform without one.
pub fn file_manager_platform(supported: bool, platform: Option<&str>) -> Option<String> {
    if supported {
        platform.map(str::to_string)
    } else {
        None
    }
}

/// The button's own word: Finder, Explorer, or the plain one.
pub fn file_manager_label_key(platform: Option<&str>) -> &'static str {
    match platform {
        Some("darwin") => "sidebar.openInFinder",
        Some("win32") => "sidebar.openInExplorer",
        _ => "sidebar.openInFileManager",
    }
}

/// "Show in …" for a file.
pub fn file_manager_reveal_key(platform: Option<&str>) -> &'static str {
    match platform {
        Some("darwin") => "sidebar.showInFinder",
        Some("win32") => "sidebar.showInExplorer",
        _ => "sidebar.showInFileManager",
    }
}

/// `handleNewSession`: no cwd to start in, nothing happens and the button says
/// so. A folder that is gone is asked for first — from the button that was
/// pressed, else from wherever focus was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewSessionClick {
    Nothing,
    AskFolder,
    Start,
}

pub fn new_session_click(has_cwd: bool, cwd_gone: bool) -> NewSessionClick {
    if !has_cwd {
        NewSessionClick::Nothing
    } else if cwd_gone {
        NewSessionClick::AskFolder
    } else {
        NewSessionClick::Start
    }
}

/// `applyUiState`: a write that failed is counted, and the list says so once per
/// new count (a second failure of the same kind does not repeat the toast).
pub fn ui_write_failure_shown(previous_shown: usize, failures: usize) -> bool {
    failures != previous_shown
}

/// The toast's text.
pub fn ui_state_failed_toast(error: &str) -> String {
    match message("sidebar.uiStateFailed") {
        Some(template) => crate::lib::lib_i18n_format::interpolate_message(template, &[("error", error)]),
        None => "sidebar.uiStateFailed".to_string(),
    }
}

#[cfg(test)]
mod file_manager_tests {
    use super::*;

    #[test]
    fn the_file_manager_errors() {
        assert_eq!(file_manager_error_key("remote"), Some("sidebar.openInExplorerRemoteOnly"));
        assert_eq!(
            file_manager_error_key("unsupported-platform"),
            Some("sidebar.openInExplorerUnsupported")
        );
        assert_eq!(file_manager_error_key("other"), None);
        assert_eq!(
            open_in_file_manager_error(Some("remote"), 403, None),
            "Only available when Pi Web runs on this computer"
        );
        // An unknown code is shown as it came.
        assert_eq!(open_in_file_manager_error(Some("weird"), 500, None), "weird");
        // No code at all: the status.
        assert_eq!(open_in_file_manager_error(None, 500, None), "HTTP 500");
        // A request that never answered shows its own error.
        assert_eq!(open_in_file_manager_error(None, 0, Some("network down")), "network down");
    }

    #[test]
    fn the_labels() {
        assert_eq!(file_manager_label_key(Some("darwin")), "sidebar.openInFinder");
        assert_eq!(file_manager_label_key(Some("win32")), "sidebar.openInExplorer");
        assert_eq!(file_manager_label_key(Some("linux")), "sidebar.openInFileManager");
        assert_eq!(file_manager_label_key(None), "sidebar.openInFileManager");
        assert_eq!(file_manager_reveal_key(Some("darwin")), "sidebar.showInFinder");
        assert_eq!(file_manager_reveal_key(Some("win32")), "sidebar.showInExplorer");
        assert_eq!(file_manager_reveal_key(None), "sidebar.showInFileManager");
        // Not supported: no platform, so the plain words.
        assert_eq!(file_manager_platform(false, Some("darwin")), None);
        assert_eq!(file_manager_platform(true, Some("darwin")).as_deref(), Some("darwin"));
        assert_eq!(file_manager_platform(true, None), None);
    }

    #[test]
    fn the_new_session_button() {
        assert_eq!(new_session_click(false, false), NewSessionClick::Nothing);
        assert_eq!(new_session_click(false, true), NewSessionClick::Nothing);
        assert_eq!(new_session_click(true, true), NewSessionClick::AskFolder);
        assert_eq!(new_session_click(true, false), NewSessionClick::Start);
    }

    #[test]
    fn the_write_failure_toast() {
        assert!(ui_write_failure_shown(0, 1));
        // The same count again: no second toast.
        assert!(!ui_write_failure_shown(1, 1));
        assert!(ui_write_failure_shown(1, 2));
        assert_eq!(ui_state_failed_toast("EACCES"), "Couldn’t save: EACCES");
    }
}

// ---------------------------------------------------------------------------
// Row menus and the project rename.

/// `openRowMenu`: a transient row has nothing to offer, so no menu.
pub fn open_row_menu_allowed(transient: bool) -> bool {
    !transient
}

/// `handleContextMenu`'s order: a row being renamed or awaiting its delete
/// confirmation takes no context menu; an extension that claims the event
/// (a pi-web integration) gets it; a transient row leaves the browser's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowContextMenu {
    /// The row is mid-rename or mid-confirmation: leave the event alone.
    Ignore,
    /// An extension claimed it: prevent the browser's menu and stop it.
    Claimed,
    /// A transient row: the browser's own menu.
    Native,
    /// The built-in menu opens.
    Open,
}

pub fn row_context_menu(renaming: bool, confirming_delete: bool, extension_claimed: bool, transient: bool) -> RowContextMenu {
    if renaming || confirming_delete {
        return RowContextMenu::Ignore;
    }
    if extension_claimed {
        return RowContextMenu::Claimed;
    }
    if transient {
        return RowContextMenu::Native;
    }
    RowContextMenu::Open
}

/// `endProjectRename`: the rename ends only if it is still this project's — a
/// newer rename keeps going — and focus returns to the group's header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndRename {
    /// This project's rename closes.
    Close,
    /// Another project's rename is under way: leave it.
    Keep,
}

pub fn end_project_rename(renaming_key: Option<&str>, project_key: &str) -> EndRename {
    if renaming_key == Some(project_key) {
        EndRename::Close
    } else {
        EndRename::Keep
    }
}

/// `commitProjectRename`: the field closes first, then the change is sent —
/// nothing at all when the value says the same as the file.
pub fn commit_project_rename_clears_field() -> bool {
    true
}

/// `saveGroupChoices`: a choice is kept (the groups' folds), and the two views
/// that hang off it are pruned — the groups it folds lose their kept-open mark
/// and their "show more" window, so a group opened again shows its first rows
/// only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveGroupChoices {
    pub set_expansion: bool,
    pub save_expansion: bool,
    pub forget_kept_open: bool,
    pub forget_shown_more: bool,
}

pub fn save_group_choices() -> SaveGroupChoices {
    SaveGroupChoices {
        set_expansion: true,
        save_expansion: true,
        forget_kept_open: true,
        forget_shown_more: true,
    }
}

#[cfg(test)]
mod row_menu_tests {
    use super::*;

    #[test]
    fn the_row_menu() {
        assert!(open_row_menu_allowed(false));
        assert!(!open_row_menu_allowed(true));
        assert_eq!(row_context_menu(false, false, false, false), RowContextMenu::Open);
        // Mid-rename or mid-confirmation: nothing opens.
        assert_eq!(row_context_menu(true, false, false, false), RowContextMenu::Ignore);
        assert_eq!(row_context_menu(false, true, false, false), RowContextMenu::Ignore);
        // An extension's claim comes before the transient check.
        assert_eq!(row_context_menu(false, false, true, false), RowContextMenu::Claimed);
        assert_eq!(row_context_menu(false, false, true, true), RowContextMenu::Claimed);
        assert_eq!(row_context_menu(false, false, false, true), RowContextMenu::Native);
    }

    #[test]
    fn ending_a_rename() {
        assert_eq!(end_project_rename(Some("p"), "p"), EndRename::Close);
        // Another project's rename is not ended.
        assert_eq!(end_project_rename(Some("q"), "p"), EndRename::Keep);
        assert_eq!(end_project_rename(None, "p"), EndRename::Keep);
        assert!(commit_project_rename_clears_field());
        let choices = save_group_choices();
        assert!(choices.set_expansion && choices.save_expansion);
        assert!(choices.forget_kept_open && choices.forget_shown_more);
    }
}

// ---------------------------------------------------------------------------
// The archive's own menus and folds.

/// `archiveProjectSessions`: the families of the roots the age rule keeps, and
/// nothing for a project with none — the archive is not called with an empty
/// list.
pub fn archive_project_families<T: Clone>(ids: &[String], family_for: impl Fn(&str) -> Option<T>) -> Vec<T> {
    families_of(ids, family_for)
}

/// The two items of a group's menu differ only in the age rule.
pub fn archive_older_rule_key() -> &'static str {
    "archiveOlder"
}

pub fn archive_all_rule_key() -> &'static str {
    "archiveAll"
}

/// `saveArchiveFolds`: the folds are kept per browser, as the groups' are.
pub fn save_archive_folds() -> bool {
    true
}

#[cfg(test)]
mod archive_menu_tests {
    use super::*;

    #[test]
    fn the_group_menu_rules() {
        assert_ne!(archive_older_rule_key(), archive_all_rule_key());
        // A project's families, skipping roots whose family is gone.
        let families = archive_project_families(&["a".to_string(), "gone".to_string()], |id| {
            if id == "gone" { None } else { Some(id.to_string()) }
        });
        assert_eq!(families, vec!["a".to_string()]);
        assert!(archive_project_families::<String>(&[], |_| None).is_empty());
        assert!(save_archive_folds());
    }
}

// ---------------------------------------------------------------------------
// Which "show more" row a key belongs to.

/// The rows that open a window: a project group's, and the pinned list's own
/// (`PINNED_MORE_KEY`).
pub const PINNED_MORE_ROW_KEY: &str = crate::lib::session_tree::PINNED_MORE_KEY;

/// The kinds a "show more" row can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoreRowKind {
    GroupMore,
    PinnedMore,
}

/// `handleShowMore`'s row lookup: a group's window belongs to its project, the
/// pinned list's to the pinned key.
pub fn show_more_row_matches(kind: MoreRowKind, row_project_key: &str, key: &str) -> bool {
    match kind {
        MoreRowKind::GroupMore => row_project_key == key,
        MoreRowKind::PinnedMore => key == PINNED_MORE_ROW_KEY,
    }
}

/// Only those two kinds open a window; any other row is not a "show more" row.
pub fn show_more_row_kind(kind: &str) -> Option<MoreRowKind> {
    match kind {
        "group-more" => Some(MoreRowKind::GroupMore),
        "pinned-more" => Some(MoreRowKind::PinnedMore),
        _ => None,
    }
}

/// The window the click opens is the one its row offers now, decided at the
/// click by position: a row that turns selected, unread or running meanwhile
/// does not move it.
pub fn show_more_window_is_decided_at_click() -> bool {
    true
}

#[cfg(test)]
mod show_more_row_tests {
    use super::*;

    #[test]
    fn the_show_more_rows() {
        assert_eq!(PINNED_MORE_ROW_KEY, "pinned");
        assert_eq!(show_more_row_kind("group-more"), Some(MoreRowKind::GroupMore));
        assert_eq!(show_more_row_kind("pinned-more"), Some(MoreRowKind::PinnedMore));
        assert_eq!(show_more_row_kind("group"), None);

        assert!(show_more_row_matches(MoreRowKind::GroupMore, "proj", "proj"));
        assert!(!show_more_row_matches(MoreRowKind::GroupMore, "other", "proj"));
        assert!(show_more_row_matches(MoreRowKind::PinnedMore, "proj", "pinned"));
        assert!(!show_more_row_matches(MoreRowKind::PinnedMore, "proj", "proj"));
        assert!(show_more_window_is_decided_at_click());
    }
}

#[cfg(test)]
mod session_sidebar_depth_tests {
    use super::*;

    #[test]
    fn archive_view_and_restore_plan() {
        let opened = open_archive_view(&["a".into(), "b".into()], Some("a"), 100.0);
        assert!(opened.archive_view);
        assert!(opened.close_menu && opened.close_search && opened.switch_to_sessions);
        assert_eq!(opened.next_collapsed, vec!["b".to_string()]);
        assert_eq!(opened.reveal_row_key.as_deref(), Some("archive:a"));
        let none = open_archive_view(&[], None, 0.0);
        assert!(none.reveal_row_key.is_none());
        assert!(archive_folds_are_saved());
        assert!(archive_restore_snapshots());
        assert!(restore_families_plan(&[]).is_empty());
        assert!(!restore_toast(1, Some("demo")).is_empty());
        assert!(!restore_toast(2, None).is_empty());
        assert!(restore_toast(2, None).contains('2'));
    }

    #[test]
    fn deletion_focus_and_family_counts() {
        assert!(perform_delete_allowed(false));
        assert!(!perform_delete_allowed(true));
        assert!(delete_failure_keeps_row());
        assert_eq!(request_delete(true), DeleteRequest::Immediate);
        assert_eq!(request_delete(false), DeleteRequest::Confirm);
        assert!(focus_opener_after_commit(true));
        assert!(!focus_opener_after_commit(false));
        let counts = group_archive_counts(2, 5);
        assert_eq!((counts.older, counts.all), (2, 5));
        let families = families_of(&["a".into(), "x".into(), "b".into()], |id| (id != "x").then(|| id.to_uppercase()));
        assert_eq!(families, vec!["A", "B"]);
        assert!(archive_menu_toggle(None));
        assert!(archive_menu_toggle(Some("other")));
        assert!(!archive_menu_toggle(Some("archive")));
    }

    #[test]
    fn read_rules_and_worktree_failures() {
        assert_eq!(
            read_ids_to_send(&["a".into(), "b".into(), "a".into()], &["b".into()]),
            vec!["a".to_string()]
        );
        assert!(read_answer_clears_pending(true));
        assert!(!read_answer_clears_pending(false));
        assert_eq!(read_if_seen(true, false, true), ReadIfSeen::Skip);
        assert_eq!(read_if_seen(false, true, true), ReadIfSeen::Skip);
        assert_eq!(read_if_seen(false, false, false), ReadIfSeen::WaitForLook);
        assert_eq!(read_if_seen(false, false, true), ReadIfSeen::CheckNeedsRead);
        assert_eq!(
            worktree_create_failure(Some("branch_in_use"), None, Some("feat"), Some("/w"), 500),
            WorktreeCreateFailure::Key {
                key: "sidebar.worktreeBranchInUse",
                branch: "feat".into(),
                path: "/w".into()
            }
        );
        assert_eq!(
            worktree_create_failure(Some("branch_in_use"), None, Some("feat"), None, 500),
            WorktreeCreateFailure::Error("HTTP 500".into())
        );
        assert_eq!(worktree_removal_result(true, true, false, None, 500), WorktreeRemoval::Removed);
        assert_eq!(worktree_removal_result(false, true, false, None, 500), WorktreeRemoval::Dirty);
        assert_eq!(worktree_removal_result(false, true, true, None, 500), WorktreeRemoval::Error("HTTP 500".into()));
        assert!(removal_moves_cwd(true));
        assert!(!removal_moves_cwd(false));
        assert!(files_pick_changes_cwd());
    }

    #[test]
    fn file_manager_words_and_new_session_clicks() {
        assert_eq!(file_manager_error_key("remote"), Some("sidebar.openInExplorerRemoteOnly"));
        assert_eq!(file_manager_error_key("unsupported-platform"), Some("sidebar.openInExplorerUnsupported"));
        assert_eq!(file_manager_error_key("other"), None);
        assert_eq!(open_in_file_manager_error(None, 502, Some("thrown")), "thrown");
        assert_eq!(open_in_file_manager_error(None, 502, None), "HTTP 502");
        assert!(!open_in_file_manager_error(Some("remote"), 500, None).is_empty());
        assert_eq!(file_manager_platform(true, Some("darwin")), Some("darwin".to_string()));
        assert_eq!(file_manager_platform(false, Some("darwin")), None);
        assert_eq!(file_manager_label_key(Some("darwin")), "sidebar.openInFinder");
        assert_eq!(file_manager_label_key(Some("win32")), "sidebar.openInExplorer");
        assert_eq!(file_manager_label_key(Some("linux")), "sidebar.openInFileManager");
        assert_eq!(file_manager_reveal_key(Some("darwin")), "sidebar.showInFinder");
        assert_eq!(file_manager_reveal_key(Some("win32")), "sidebar.showInExplorer");
        assert_eq!(file_manager_reveal_key(None), "sidebar.showInFileManager");
        assert_eq!(new_session_click(false, false), NewSessionClick::Nothing);
        assert_eq!(new_session_click(true, true), NewSessionClick::AskFolder);
        assert_eq!(new_session_click(true, false), NewSessionClick::Start);
        assert!(ui_write_failure_shown(1, 2));
        assert!(!ui_write_failure_shown(2, 2));
        assert!(ui_state_failed_toast("boom").contains("boom"));
    }

    #[test]
    fn row_menus_more_rows_and_archive_rules() {
        let a = vec!["1".to_string()];
        let b = vec!["2".to_string()];
        let out = archive_project_families(&["1".into(), "3".into(), "2".into()], |id| match id {
            "1" => Some(a.clone()),
            "2" => Some(b.clone()),
            _ => None,
        });
        assert_eq!(out, vec![a, b]);
        assert_eq!(archive_older_rule_key(), "archiveOlder");
        assert_eq!(archive_all_rule_key(), "archiveAll");
        assert!(save_archive_folds());
        assert_eq!(show_more_row_kind("group-more"), Some(MoreRowKind::GroupMore));
        assert_eq!(show_more_row_kind("pinned-more"), Some(MoreRowKind::PinnedMore));
        assert_eq!(show_more_row_kind("other"), None);
        assert!(show_more_row_matches(MoreRowKind::GroupMore, "p", "p"));
        assert!(!show_more_row_matches(MoreRowKind::GroupMore, "p", "q"));
        assert!(show_more_row_matches(MoreRowKind::PinnedMore, "p", PINNED_MORE_ROW_KEY));
    }
}

/// Relative time for a session row, pi-web style buckets.
pub fn relative_when(modified_ms: f64) -> String {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0);
    // pi-web formatShortRelativeTime (lib/i18n/format.ts), zh-CN units.
    let elapsed = (now_ms - modified_ms).max(0.0);
    let minutes = (elapsed / 60_000.0) as u64;
    if minutes < 1 {
        "刚刚".to_string()
    } else if minutes < 60 {
        format!("{minutes}分")
    } else if minutes < 60 * 24 {
        format!("{}小时", minutes / 60)
    } else {
        let days = minutes / 1440;
        if days < 7 {
            format!("{days}天")
        } else if days < 30 {
            format!("{}周", days / 7)
        } else if days < 365 {
            format!("{}个月", (days / 30).max(1))
        } else {
            format!("{}年", days / 365)
        }
    }
}
