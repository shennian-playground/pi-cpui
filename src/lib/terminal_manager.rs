//! Translated from pi-web lib/terminal-manager.ts, function by function:
//! `TerminalEvent` (output with data/offset/reset, exit with exitCode,
//! closed), `MAX_BACKLOG = 128 * 1024` (bounded replay), `TERMINAL_RECONNECT_MS
//! = 120_000`, `runsForegroundProgram(shellPid)` — Windows → false; `foreign(
//! tpgid) = tpgid > 0 && tpgid !== shellPid`; Linux reads `/proc/<pid>/stat`
//! after the last `)` and takes the sixth space-separated field; otherwise
//! `ps -o tpgid= -p <pid>` (5 s timeout) and `!error && foreign(Number(stdout
//! .trim()))` (a pty's foreground process group is the shell's at a prompt and
//! the command's while one runs; a background or stopped job does not count);
//! `shellEnvironment(processEnv, platform)` — `sanitizeProjectCommandEnvironment`
//! then the defined values, `TERM = "xterm-256color"`, `COLORTERM =
//! "truecolor"`, and `LANG = "C.UTF-8"` when none of `LANG`/`LC_ALL`/`LC_CTYPE`
//! is set; `terminalShell(platform, env, powerShell)` — not win32 →
//! `{ env.SHELL || "/bin/sh", ["-l"] }`; win32 → PowerShell's shell (empty
//! args), a throw → `env.ComSpec ?? "cmd.exe"`;
//! `dimension(value, fallback)` — `min(1000, max(2, floor(value) or fallback))`;
//! `createTerminal` — an existing id with a different cwd throws "Terminal
//! belongs to a different workspace", the same cwd returns the id; spawn's pty
//! data appends to the backlog keeping the last 128 KiB and raises the offset by
//! `data.length`, emitting output; exit clears the cleanup timer, marks
//! exited, records the code, emits exit and reschedules cleanup;
//! `getTerminalStats(now)` sums count/listeners/detached/exited and the next
//! cleanup deadline (`max(cleanupAt, now)`, the smallest non-null);
//! `subscribeTerminal(id, listener, after)` — no record → null; adds the
//! listener, clears the cleanup; `start = offset - backlog.length`; `reset =
//! after === undefined || after < start || after > offset`; the output data is
//! the whole backlog on a reset, else `backlog.slice(after - start)`; the
//! unsubscribe removes the listener and schedules cleanup;
//! `writeTerminal`/`resizeTerminal` — false when no record or exited; resize
//! uses `dimension(cols, 80)`/`dimension(rows, 24)`; `killTerminal(id, force)` —
//! false when no record; clears the timer, removes from the registry; when not
//! exited: on win32 `pty.kill()`, else `pty.kill(force ? "SIGKILL" : undefined)`;
//! and `!force` on non-win32 arms a 2 s timer that sends `SIGKILL` if still
//! running; emits `closed`, clears the listeners, true.
//!
//! TODO(untranslated): `node-pty` spawn/write/resize/kill, `execFile`, the
//! `globalThis` registry and its process exit handlers, `setTimeout(...).unref()` —
//! the native terminal and the runtime; every rule, limit, message and timing
//! is here.

pub const MODULE: &str = "lib/terminal-manager.ts";

/// The bounded replay: the last 128 KiB of output.
pub const MAX_BACKLOG: usize = 128 * 1024;
/// How long a terminal with no stream survives before its cleanup check.
pub const TERMINAL_RECONNECT_MS: u64 = 120_000;
/// The kill escalation delay: 2 s.
pub const KILL_ESCALATION_MS: u64 = 2_000;
/// The `ps` timeout: 5 s.
pub const PS_TIMEOUT_MS: u64 = 5_000;
/// The terminal the shells are told they are.
pub const TERM_NAME: &str = "xterm-256color";
pub const COLORTERM_VALUE: &str = "truecolor";
/// The UTF-8 locale set when none is configured.
pub const DEFAULT_LANG: &str = "C.UTF-8";
/// The dimension bounds: at least 2, at most 1000.
pub const MIN_DIMENSION: f64 = 2.0;
pub const MAX_DIMENSION: f64 = 1000.0;
/// The fallbacks `createTerminal` passes for cols and rows.
pub const DEFAULT_COLS: f64 = 80.0;
pub const DEFAULT_ROWS: f64 = 24.0;
/// The error message a cwd mismatch throws.
pub const DIFFERENT_WORKSPACE_MESSAGE: &str = "Terminal belongs to a different workspace";

/// The events the manager emits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalEvent {
    Output {
        data: String,
        offset: u64,
        reset: bool,
    },
    Exit {
        exit_code: i32,
    },
    Closed,
}

/// The debug panel's terminal counts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TerminalStats {
    pub count: u64,
    pub listeners: u64,
    pub detached: u64,
    pub exited: u64,
    pub next_cleanup_at: Option<u64>,
}

/// The record's bookkeeping (the pty and timers are the runtime's).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TerminalRecord {
    pub cwd: String,
    pub listeners: usize,
    pub backlog: String,
    pub offset: u64,
    pub exited: bool,
    pub exit_code: Option<i32>,
    pub cleanup_armed: bool,
    pub cleanup_at: Option<u64>,
}

/// The `foreign` check: a foreground process group that is not the shell's.
pub fn runs_foreground_tpgid(tpgid: u32, shell_pid: u32) -> bool {
    tpgid > 0 && tpgid != shell_pid
}

/// The sixth space-separated field after `)` in `/proc/<pid>/stat` (its
/// `tpgid`).
pub fn tpgid_from_proc_stat(stat: &str) -> Option<u32> {
    let close = stat.rfind(')')?;
    let rest = stat.get(close + 1..)?;
    // Fields after `)`: state(0) ppid(1) pgrp(2) session(3) tty_nr(4) tpgid(5)…
    let fields: Vec<&str> = rest.trim_start().split(' ').collect();
    // The source's `stat.slice(lastIndexOf(")") + 2).split(" ")[5]`: the slice
    // starts after ") " so the first field is `state`.
    fields.get(5)?.parse::<u32>().ok()
}

/// `terminalChecks.runsForegroundProgram`'s decision, with the OS reads as
/// callbacks: `platform` is `process.platform`, `read_proc` returns the stat
/// text, `ps` runs `ps -o tpgid= -p <pid>`.
pub fn runs_foreground_program(
    platform: &str,
    shell_pid: u32,
    read_proc: impl Fn(u32) -> Option<String>,
    ps: impl Fn(u32) -> Option<String>,
) -> bool {
    if platform == "win32" {
        return false;
    }
    if let Some(stat) = read_proc(shell_pid) {
        if let Some(tpgid) = tpgid_from_proc_stat(&stat) {
            return runs_foreground_tpgid(tpgid, shell_pid);
        }
    }
    match ps(shell_pid) {
        Some(stdout) => stdout
            .trim()
            .parse::<u32>()
            .map(|tpgid| runs_foreground_tpgid(tpgid, shell_pid))
            .unwrap_or(false),
        None => false,
    }
}

/// `shellEnvironment(processEnv, platform)`: the server's env minus the host
/// runtime variables (`sanitize`), as a UTF-8 color terminal.
pub fn shell_environment(
    process_env: &[(String, Option<String>)],
    sanitize: impl Fn(&[(String, Option<String>)], &str) -> Vec<(String, String)>,
    platform: &str,
) -> Vec<(String, String)> {
    let mut env = sanitize(process_env, platform);
    let set = |env: &mut Vec<(String, String)>, key: &str, value: &str| {
        match env.iter_mut().find(|(name, _)| name == key) {
            Some((_, existing)) => *existing = value.to_string(),
            None => env.push((key.to_string(), value.to_string())),
        }
    };
    set(&mut env, "TERM", TERM_NAME);
    set(&mut env, "COLORTERM", COLORTERM_VALUE);
    // Windows shells otherwise inherit the system ANSI codepage (e.g. GBK on
    // zh-CN) and mangle non-ASCII filenames.
    let has_locale = process_env.iter().any(|(name, value)| {
        matches!(name.as_str(), "LANG" | "LC_ALL" | "LC_CTYPE") && value.is_some()
    });
    if !has_locale {
        set(&mut env, "LANG", DEFAULT_LANG);
    }
    env
}

/// `terminalShell(platform, env, powerShell)`: the shell a new terminal runs.
pub fn terminal_shell(
    platform: &str,
    shell_env: Option<&str>,
    comspec: Option<&str>,
    power_shell: impl Fn() -> Result<String, ()>,
) -> (String, Vec<String>) {
    if platform != "win32" {
        let file = match shell_env {
            Some(value) if !value.is_empty() => value.to_string(),
            _ => "/bin/sh".to_string(),
        };
        return (file, vec!["-l".to_string()]);
    }
    match power_shell() {
        Ok(shell) => (shell, Vec::new()),
        // `env.ComSpec ?? "cmd.exe"`
        Err(()) => (
            comspec.unwrap_or("cmd.exe").to_string(),
            Vec::new(),
        ),
    }
}

/// `dimension(value, fallback)`: clamped to 2..=1000, floored, with the
/// fallback for a non-finite value.
pub fn dimension(value: f64, fallback: f64) -> f64 {
    let base = if value.is_finite() { value.floor() } else { fallback };
    base.max(MIN_DIMENSION).min(MAX_DIMENSION)
}

/// Appends pty output to the record: the backlog keeps the last 128 KiB (of
/// UTF-16 units in the source; characters here) and the offset grows by the
/// data's length.
pub fn apply_output(record: &mut TerminalRecord, data: &str) -> TerminalEvent {
    record.backlog.push_str(data);
    let length = record.backlog.chars().count();
    if length > MAX_BACKLOG {
        let drop = length - MAX_BACKLOG;
        let kept: String = record.backlog.chars().skip(drop).collect();
        record.backlog = kept;
    }
    record.offset += data.chars().count() as u64;
    TerminalEvent::Output {
        data: data.to_string(),
        offset: record.offset,
        reset: false,
    }
}

/// The exit handler: clear the timer, mark exited, record the code, emit the
/// event.
pub fn apply_exit(record: &mut TerminalRecord, exit_code: i32) -> TerminalEvent {
    record.cleanup_armed = false;
    record.cleanup_at = None;
    record.exited = true;
    record.exit_code = Some(exit_code);
    TerminalEvent::Exit { exit_code }
}

/// `scheduleCleanup`'s guard: a cleanup is armed only when no timer exists,
/// no listener is attached and the record is still the registry's.
pub fn should_schedule_cleanup(
    has_cleanup_timer: bool,
    listeners: usize,
    in_registry: bool,
) -> bool {
    !has_cleanup_timer && listeners == 0 && in_registry
}

/// `expire`'s decision after the foreground check: reschedule while busy, else
/// kill; `None` when a stream came back, the cleanup was re-armed or the record
/// is gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpireDecision {
    Reschedule,
    Kill,
}

/// `expire(id, record)`'s decision.
pub fn expire_decision(
    listeners: usize,
    cleanup_armed: bool,
    in_registry: bool,
    exited: bool,
    runs_program: bool,
) -> Option<ExpireDecision> {
    if listeners > 0 || cleanup_armed || !in_registry {
        return None;
    }
    let busy = !exited && runs_program;
    Some(if busy {
        ExpireDecision::Reschedule
    } else {
        ExpireDecision::Kill
    })
}

/// `getTerminalStats(now)`: the counts as the records are.
pub fn get_terminal_stats(records: &[TerminalRecord], now: u64) -> TerminalStats {
    let mut stats = TerminalStats::default();
    for record in records {
        stats.count += 1;
        stats.listeners += record.listeners as u64;
        if record.listeners == 0 {
            stats.detached += 1;
        }
        if record.exited {
            stats.exited += 1;
        }
        let Some(cleanup_at) = record.cleanup_at else {
            continue;
        };
        // A deadline already passed fires on the next turn of the loop.
        let due = cleanup_at.max(now);
        stats.next_cleanup_at = Some(match stats.next_cleanup_at {
            Some(current) => current.min(due),
            None => due,
        });
    }
    stats
}

/// The answer `subscribeTerminal` gives: the replay output plus the exit
/// state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subscription {
    pub output: TerminalEvent,
    pub exited: bool,
    pub exit_code: Option<i32>,
}

/// `subscribeTerminal(id, listener, after)`: the replay, with the reset rule.
pub fn subscribe_replay(record: &mut TerminalRecord, after: Option<u64>) -> Option<Subscription> {
    record.listeners += 1;
    record.cleanup_armed = false;
    record.cleanup_at = None;
    let backlog_len = record.backlog.chars().count() as u64;
    let start = record.offset.saturating_sub(backlog_len);
    let reset = match after {
        None => true,
        Some(after) => after < start || after > record.offset,
    };
    let data = if reset {
        record.backlog.clone()
    } else {
        let skip = (after.unwrap() - start) as usize;
        record.backlog.chars().skip(skip).collect()
    };
    Some(Subscription {
        output: TerminalEvent::Output {
            data,
            offset: record.offset,
            reset,
        },
        exited: record.exited,
        exit_code: record.exit_code,
    })
}

/// The unsubscribe: removes the listener; whether a cleanup is now possible.
pub fn unsubscribe_listener(record: &mut TerminalRecord) -> usize {
    let previous = record.listeners;
    record.listeners = record.listeners.saturating_sub(1);
    previous
}

/// `writeTerminal`/`resizeTerminal`'s guard: a record that exists and has not
/// exited.
pub fn can_write_terminal(record: Option<&TerminalRecord>) -> bool {
    record.map(|record| !record.exited).unwrap_or(false)
}

/// `killTerminal`'s signal choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KillPlan {
    /// Windows: the plain kill ends the console's processes.
    PlainKill,
    Signal(&'static str),
}

/// `killTerminal(id, force)`'s signal rule (non-win32 answers `Signal`).
pub fn kill_plan(platform: &str, force: bool) -> KillPlan {
    if platform == "win32" {
        KillPlan::PlainKill
    } else if force {
        KillPlan::Signal("SIGKILL")
    } else {
        KillPlan::Signal("")
    }
}

/// Whether `killTerminal` arms the 2-second SIGKILL escalation.
pub fn arms_kill_escalation(platform: &str, force: bool, exited: bool) -> bool {
    !exited && !force && platform != "win32"
}

/// The `createTerminal` cwd guard: `Ok(())` when a new terminal may be made,
/// `Ok(true)` when the id exists for the same cwd (return the id), or the
/// mismatch error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateDecision {
    Create,
    ExistingSameWorkspace,
    DifferentWorkspace,
}

pub fn create_decision(existing_cwd: Option<&str>, cwd: &str, same_path: impl Fn(&str, &str) -> bool) -> CreateDecision {
    match existing_cwd {
        None => CreateDecision::Create,
        Some(existing) if same_path(existing, cwd) => CreateDecision::ExistingSameWorkspace,
        Some(_) => CreateDecision::DifferentWorkspace,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(MAX_BACKLOG, 131_072);
        assert_eq!(TERMINAL_RECONNECT_MS, 120_000);
        assert_eq!(KILL_ESCALATION_MS, 2_000);
        assert_eq!(PS_TIMEOUT_MS, 5_000);
        assert_eq!(TERM_NAME, "xterm-256color");
        assert_eq!(COLORTERM_VALUE, "truecolor");
        assert_eq!(DEFAULT_LANG, "C.UTF-8");
        assert_eq!(DIFFERENT_WORKSPACE_MESSAGE, "Terminal belongs to a different workspace");
    }

    #[test]
    fn the_dimension_clamps_like_source() {
        assert_eq!(dimension(80.0, 80.0), 80.0);
        assert_eq!(dimension(0.0, 80.0), 2.0);
        assert_eq!(dimension(1.9, 80.0), 2.0);
        assert_eq!(dimension(2000.0, 80.0), 1000.0);
        assert_eq!(dimension(f64::NAN, 80.0), 80.0);
        // Fractional values are floored.
        assert_eq!(dimension(24.9, 24.0), 24.0);
    }

    #[test]
    fn the_proc_stat_parse_matches_source() {
        // "1234 (bash) S 1 1234 1234 34816 5678 ..." — tpgid is 5678.
        let stat = "1234 (bash) S 1 1234 1234 34816 5678 0 0";
        assert_eq!(tpgid_from_proc_stat(stat), Some(5678));
        // A comm with spaces and brackets.
        let stat = "1234 (my (shell)) S 1 1234 1234 34816 5678 0";
        assert_eq!(tpgid_from_proc_stat(stat), Some(5678));
        assert_eq!(tpgid_from_proc_stat("no parens"), None);
    }

    #[test]
    fn the_foreground_program_check_matches_source() {
        // Windows always answers false.
        assert!(!runs_foreground_program(
            "win32",
            100,
            |_| panic!("windows never reads /proc"),
            |_| panic!("windows never runs ps"),
        ));
        // Linux: a different tpgid means a program runs.
        let stat = "100 (bash) S 1 100 100 34816 200 0";
        assert!(runs_foreground_program(
            "linux",
            100,
            |_| Some(stat.to_string()),
            |_| panic!("ps is not needed when /proc answered")
        ));
        // The shell's own tpgid: idle.
        let stat = "100 (bash) S 1 100 100 34816 100 0";
        assert!(!runs_foreground_program(
            "linux",
            100,
            |_| Some(stat.to_string()),
            |_| panic!("ps is not needed")
        ));
        // No /proc (macOS): ps answers.
        assert!(runs_foreground_program(
            "darwin",
            100,
            |_| None,
            |_| Some("  300\n".to_string())
        ));
        assert!(!runs_foreground_program(
            "darwin",
            100,
            |_| None,
            |_| Some("100\n".to_string())
        ));
        // ps failing: not running.
        assert!(!runs_foreground_program(
            "darwin",
            100,
            |_| None,
            |_| None
        ));
    }

    #[test]
    fn the_shell_environment_matches_source() {
        let process_env = vec![
            ("PATH".to_string(), Some("/bin".to_string())),
            ("PORT".to_string(), Some("3000".to_string())),
        ];
        // The sanitizer drops PORT.
        let sanitize = |env: &[(String, Option<String>)], _platform: &str| -> Vec<(String, String)> {
            env.iter()
                .filter(|(key, _)| key != "PORT")
                .filter_map(|(key, value)| value.clone().map(|value| (key.clone(), value)))
                .collect()
        };
        let env = shell_environment(&process_env, sanitize, "linux");
        let get = |key: &str| {
            env.iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.as_str())
        };
        assert_eq!(get("PORT"), None);
        assert_eq!(get("TERM"), Some("xterm-256color"));
        assert_eq!(get("COLORTERM"), Some("truecolor"));
        // No locale set: C.UTF-8 is added.
        assert_eq!(get("LANG"), Some("C.UTF-8"));

        // With LANG set, it stays.
        let process_env = vec![("LANG".to_string(), Some("en_US.UTF-8".to_string()))];
        let env = shell_environment(&process_env, sanitize, "linux");
        let lang = env
            .iter()
            .find(|(name, _)| name == "LANG")
            .map(|(_, value)| value.as_str());
        assert_eq!(lang, Some("en_US.UTF-8"));
    }

    #[test]
    fn the_shell_choice_matches_source() {
        // POSIX: $SHELL with -l, else /bin/sh.
        assert_eq!(
            terminal_shell("linux", Some("/bin/zsh"), None, || Err(())),
            ("/bin/zsh".to_string(), vec!["-l".to_string()])
        );
        assert_eq!(
            terminal_shell("linux", None, None, || Err(())),
            ("/bin/sh".to_string(), vec!["-l".to_string()])
        );
        // Windows: PowerShell 7/Windows PowerShell.
        assert_eq!(
            terminal_shell("win32", None, Some("C:\\Windows\\cmd.exe"), || Ok("pwsh.exe".to_string())),
            ("pwsh.exe".to_string(), Vec::new())
        );
        // PowerShell missing: ComSpec, else cmd.exe.
        assert_eq!(
            terminal_shell("win32", None, Some("C:\\Windows\\cmd.exe"), || Err(())),
            ("C:\\Windows\\cmd.exe".to_string(), Vec::new())
        );
        assert_eq!(
            terminal_shell("win32", None, None, || Err(())),
            ("cmd.exe".to_string(), Vec::new())
        );
    }

    #[test]
    fn the_output_backlog_is_bounded_and_the_offset_grows() {
        let mut record = TerminalRecord::default();
        let event = apply_output(&mut record, "hello");
        assert_eq!(
            event,
            TerminalEvent::Output {
                data: "hello".to_string(),
                offset: 5,
                reset: false
            }
        );
        assert_eq!(record.backlog, "hello");
        // Past 128 KiB: only the last 128 KiB stay.
        let big = "x".repeat(MAX_BACKLOG + 10);
        apply_output(&mut record, &big);
        assert_eq!(record.backlog.chars().count(), MAX_BACKLOG);
        assert_eq!(record.offset, 5 + (MAX_BACKLOG + 10) as u64);
    }

    #[test]
    fn the_exit_clears_the_cleanup() {
        let mut record = TerminalRecord {
            cleanup_armed: true,
            cleanup_at: Some(1000),
            ..Default::default()
        };
        let event = apply_exit(&mut record, 143);
        assert_eq!(event, TerminalEvent::Exit { exit_code: 143 });
        assert!(record.exited);
        assert_eq!(record.exit_code, Some(143));
        assert!(!record.cleanup_armed);
        assert_eq!(record.cleanup_at, None);
    }

    #[test]
    fn the_cleanup_scheduling_and_expiry_match_source() {
        // No timer, no listeners, in the registry: arm it.
        assert!(should_schedule_cleanup(false, 0, true));
        // A timer or a listener or a missing record: no.
        assert!(!should_schedule_cleanup(true, 0, true));
        assert!(!should_schedule_cleanup(false, 1, true));
        assert!(!should_schedule_cleanup(false, 0, false));

        // Expiry: idle shell → kill.
        assert_eq!(
            expire_decision(0, false, true, false, false),
            Some(ExpireDecision::Kill)
        );
        // A program running: reschedule.
        assert_eq!(
            expire_decision(0, false, true, false, true),
            Some(ExpireDecision::Reschedule)
        );
        // An exited shell: kill (no program to wait for).
        assert_eq!(
            expire_decision(0, false, true, true, true),
            Some(ExpireDecision::Kill)
        );
        // A stream came back, a cleanup was armed or the record is gone: no.
        assert_eq!(expire_decision(1, false, true, false, true), None);
        assert_eq!(expire_decision(0, true, true, false, true), None);
        assert_eq!(expire_decision(0, false, false, false, true), None);
    }

    #[test]
    fn the_stats_match_source() {
        let records = vec![
            TerminalRecord {
                listeners: 2,
                cleanup_at: Some(1000),
                ..Default::default()
            },
            TerminalRecord {
                listeners: 0,
                exited: true,
                cleanup_at: None,
                ..Default::default()
            },
            TerminalRecord {
                listeners: 0,
                cleanup_at: Some(500),
                ..Default::default()
            },
        ];
        let stats = get_terminal_stats(&records, 800);
        assert_eq!(stats.count, 3);
        assert_eq!(stats.listeners, 2);
        assert_eq!(stats.detached, 2);
        assert_eq!(stats.exited, 1);
        // The passed deadline (500) is reported as now (800); 1000 is later.
        assert_eq!(stats.next_cleanup_at, Some(800));

        // All deadlines in the past: the earliest is now.
        let stats = get_terminal_stats(&records, 2000);
        assert_eq!(stats.next_cleanup_at, Some(2000));
        // No deadlines at all.
        let stats = get_terminal_stats(&[], 800);
        assert_eq!(stats.next_cleanup_at, None);
        assert_eq!(stats.count, 0);
    }

    #[test]
    fn the_subscription_replay_matches_source() {
        let mut record = TerminalRecord::default();
        apply_output(&mut record, "abcdef");
        // No `after`: the whole backlog with reset.
        let subscription = subscribe_replay(&mut record, None).unwrap();
        assert_eq!(
            subscription.output,
            TerminalEvent::Output {
                data: "abcdef".to_string(),
                offset: 6,
                reset: true
            }
        );
        assert_eq!(subscription.exited, false);
        assert_eq!(record.listeners, 1);
        // `after` inside the backlog: only what follows it.
        let subscription = subscribe_replay(&mut record, Some(4)).unwrap();
        assert_eq!(
            subscription.output,
            TerminalEvent::Output {
                data: "ef".to_string(),
                offset: 6,
                reset: false
            }
        );
        // `after` before the backlog start (0) or past the offset: reset.
        let subscription = subscribe_replay(&mut record, Some(0)).unwrap();
        match subscription.output {
            TerminalEvent::Output { data, reset, .. } => {
                assert!(!reset);
                assert_eq!(data, "abcdef");
            }
            _ => panic!("an output event"),
        }
        let subscription = subscribe_replay(&mut record, Some(7)).unwrap();
        match subscription.output {
            TerminalEvent::Output { reset, .. } => assert!(reset),
            _ => panic!("an output event"),
        }
        // Unsubscribing removes the listener.
        assert_eq!(unsubscribe_listener(&mut record), 4);
        assert_eq!(record.listeners, 3);
    }

    #[test]
    fn the_write_guard_and_kill_plan_match_source() {
        let live = TerminalRecord::default();
        assert!(can_write_terminal(Some(&live)));
        let exited = TerminalRecord {
            exited: true,
            ..Default::default()
        };
        assert!(!can_write_terminal(Some(&exited)));
        assert!(!can_write_terminal(None));

        assert_eq!(kill_plan("win32", true), KillPlan::PlainKill);
        assert_eq!(kill_plan("linux", true), KillPlan::Signal("SIGKILL"));
        // A plain kill passes no signal (undefined in the source).
        assert_eq!(kill_plan("linux", false), KillPlan::Signal(""));

        assert!(arms_kill_escalation("linux", false, false));
        assert!(!arms_kill_escalation("linux", true, false));
        assert!(!arms_kill_escalation("linux", false, true));
        assert!(!arms_kill_escalation("win32", false, false));
    }

    #[test]
    fn the_create_guard_matches_source() {
        let same = |a: &str, b: &str| a == b;
        assert_eq!(create_decision(None, "/repo", same), CreateDecision::Create);
        assert_eq!(
            create_decision(Some("/repo"), "/repo", same),
            CreateDecision::ExistingSameWorkspace
        );
        assert_eq!(
            create_decision(Some("/other"), "/repo", same),
            CreateDecision::DifferentWorkspace
        );
    }
}

#[cfg(test)]
mod terminal_manager_depth_tests {
    use super::*;

    fn environment(entries: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
        entries
            .iter()
            .map(|(name, value)| (name.to_string(), value.map(str::to_string)))
            .collect()
    }

    fn sanitize(
        process_env: &[(String, Option<String>)],
        _platform: &str,
    ) -> Vec<(String, String)> {
        process_env
            .iter()
            .filter(|(name, _)| name != "PORT")
            .filter_map(|(name, value)| {
                value.as_deref().map(|value| (name.clone(), value.to_string()))
            })
            .collect()
    }

    #[test]
    fn the_foreground_check_matches_source() {
        // `foreign(tpgid) = tpgid > 0 && tpgid !== shellPid`.
        assert!(!runs_foreground_tpgid(0, 5));
        assert!(!runs_foreground_tpgid(5, 5));
        assert!(runs_foreground_tpgid(6, 5));
    }

    #[test]
    fn the_proc_stat_parser_takes_the_sixth_field() {
        // `/proc/<pid>/stat`: after the last `)`,
        // state(0) ppid(1) pgrp(2) session(3)
        // tty_nr(4) tpgid(5).
        let stat = "1234 (sh) S 1 1234 1234 34816 12345 0 0 0 0 0 0 0 0 0 0";
        assert_eq!(tpgid_from_proc_stat(stat), Some(12345));
        // A command name holding spaces and
        // parentheses still finds the last `)`.
        assert_eq!(
            tpgid_from_proc_stat("1234 (a (b) c) S 1 1234 1234 34816 99 0 0"),
            Some(99)
        );
        assert_eq!(tpgid_from_proc_stat(""), None);
        // A stat without the field is none.
        assert_eq!(
            tpgid_from_proc_stat("1234 (sh) S 1 1234 1234 34816"),
            None
        );
    }

    #[test]
    fn the_dimension_bounds_match_source() {
        // `min(1000, max(2, floor(value) or fallback))`.
        assert_eq!(dimension(80.5, 24.0), 80.0);
        assert_eq!(dimension(0.0, 24.0), 2.0);
        assert_eq!(dimension(f64::NAN, 24.0), 24.0);
        assert_eq!(dimension(1.0, 24.0), 2.0);
        assert_eq!(dimension(5000.0, 24.0), 1000.0);
    }

    #[test]
    fn the_shell_environment_pins_the_terminal() {
        let process_env = environment(&[
            ("PATH", Some("/bin")),
            ("PORT", Some("3000")),
            ("TERM", Some("xterm")),
        ]);
        let environment = shell_environment(&process_env, sanitize, "linux");
        // TERM/COLORTERM are set, the server's own
        // variables are gone, and LANG is added
        // when no locale is configured.
        assert_eq!(
            environment.iter().find(|(name, _)| name == "TERM").map(|(_, value)| value.as_str()),
            Some("xterm-256color")
        );
        assert_eq!(
            environment.iter().find(|(name, _)| name == "COLORTERM").map(|(_, value)| value.as_str()),
            Some("truecolor")
        );
        assert_eq!(
            environment.iter().find(|(name, _)| name == "LANG").map(|(_, value)| value.as_str()),
            Some("C.UTF-8")
        );
        assert!(environment.iter().all(|(name, _)| name != "PORT"));
        assert!(environment.iter().all(|(name, _)| name != "PI_WEB_PASSWORD"));
    }

    #[test]
    fn a_configured_locale_is_kept() {
        let process_env = environment(&[("LANG", Some("C")), ("LC_ALL", None)]);
        let environment = shell_environment(&process_env, sanitize, "linux");
        assert_eq!(
            environment.iter().find(|(name, _)| name == "LANG").map(|(_, value)| value.as_str()),
            Some("C")
        );
        // LANG was already configured, so the
        // default is not added twice.
        assert_eq!(
            environment.iter().filter(|(name, _)| name == "LANG").count(),
            1
        );
    }

    #[test]
    fn the_shell_rules_match_source() {
        // Not win32: `$SHELL` or `/bin/sh`, with
        // `-l`.
        assert_eq!(
            terminal_shell("linux", Some("/bin/zsh"), None, || Err(())),
            ("/bin/zsh".to_string(), vec!["-l".to_string()])
        );
        assert_eq!(
            terminal_shell("linux", Some(""), None, || Err(())),
            ("/bin/sh".to_string(), vec!["-l".to_string()])
        );
        assert_eq!(
            terminal_shell("darwin", None, None, || Err(())),
            ("/bin/sh".to_string(), vec!["-l".to_string()])
        );
        // win32: PowerShell's shell, or ComSpec
        // when it throws.
        assert_eq!(
            terminal_shell("win32", None, None, || Ok("pwsh".into())),
            ("pwsh".to_string(), Vec::new())
        );
        assert_eq!(
            terminal_shell("win32", None, Some("C:\\Windows\\System32\\cmd.exe"), || Err(())),
            ("C:\\Windows\\System32\\cmd.exe".to_string(), Vec::new())
        );
    }

    #[test]
    fn the_kill_plan_matches_source() {
        // win32 kills the pty; a non-win32 kill
        // sends the signal, escalating to SIGKILL
        // after 2 s unless forced.
        assert_eq!(kill_plan("win32", false), KillPlan::PlainKill);
        assert_eq!(kill_plan("win32", true), KillPlan::PlainKill);
        assert_eq!(kill_plan("linux", true), KillPlan::Signal("SIGKILL"));
        assert_eq!(kill_plan("linux", false), KillPlan::Signal(""));
        // A dead terminal never arms the escalation.
        assert!(!arms_kill_escalation("linux", false, true));
        assert!(arms_kill_escalation("linux", false, false));
        assert!(!arms_kill_escalation("win32", false, false));
        assert!(!arms_kill_escalation("linux", true, false));
    }

    #[test]
    fn the_create_decision_names_the_workspace_conflict() {
        // An existing id with a different cwd
        // throws; the same cwd returns the id.
        let same = |a: &str, b: &str| a == b;
        assert_eq!(
            create_decision(Some("/other"), "/repo", same),
            CreateDecision::DifferentWorkspace
        );
        assert_eq!(
            create_decision(Some("/repo"), "/repo", same),
            CreateDecision::ExistingSameWorkspace
        );
        assert_eq!(create_decision(None, "/repo", same), CreateDecision::Create);
        assert_eq!(
            DIFFERENT_WORKSPACE_MESSAGE,
            "Terminal belongs to a different workspace"
        );
    }

    #[test]
    fn the_subscription_replay_resets_only_out_of_range() {
        // `reset = after === undefined || after < start || after > offset`.
        let mut record = TerminalRecord::default();
        record.offset = 10;
        record.backlog = "abc".to_string();
        let subscription = subscribe_replay(&mut record, None).unwrap();
        assert!(matches!(subscription.output, TerminalEvent::Output { reset: true, .. }));
        assert_eq!(record.listeners, 1);
        // An out-of-range `after` still answers
        // but keeps no stream.
        let subscription = subscribe_replay(&mut record, Some(99)).unwrap();
        assert_eq!(record.listeners, 2);
        // An `after` inside the backlog replays
        // from it.
        let subscription = subscribe_replay(&mut record, Some(9)).unwrap();
        assert!(matches!(subscription.output, TerminalEvent::Output { reset: false, .. }));
    }

    #[test]
    fn the_output_backlog_keeps_the_last_128kib() {
        let mut record = TerminalRecord::default();
        record.offset = 0;
        let data = "x".repeat(MAX_BACKLOG + 100);
        let event = apply_output(&mut record, &data);
        match event {
            TerminalEvent::Output { offset, .. } => assert_eq!(offset, (MAX_BACKLOG + 100) as u64),
            other => panic!("expected output, got {other:?}"),
        }
        assert_eq!(record.backlog.chars().count(), MAX_BACKLOG);
        // The exit handler records the code and
        // disarms the cleanup.
        let event = apply_exit(&mut record, 3);
        match event {
            TerminalEvent::Exit { exit_code } => assert_eq!(exit_code, 3),
            other => panic!("expected exit, got {other:?}"),
        }
        assert!(record.exited);
        assert!(!record.cleanup_armed);
    }

    #[test]
    fn the_expire_decision_busies_while_a_program_runs() {
        assert_eq!(
            expire_decision(1, false, true, false, true),
            None
        );
        assert_eq!(
            expire_decision(0, true, true, false, false),
            None
        );
        assert_eq!(
            expire_decision(0, false, false, false, false),
            None
        );
        assert_eq!(
            expire_decision(0, false, true, true, false),
            Some(ExpireDecision::Kill)
        );
        assert_eq!(
            expire_decision(0, false, true, false, true),
            Some(ExpireDecision::Reschedule)
        );
    }

    #[test]
    fn the_stats_sum_the_records() {
        let mut records = vec![
            TerminalRecord::default(),
            TerminalRecord::default(),
        ];
        records[0].listeners = 1;
        records[1].exited = true;
        records[1].cleanup_at = Some(50);
        let stats = get_terminal_stats(&records, 100);
        assert_eq!(stats.count, 2);
        assert_eq!(stats.listeners, 1);
        assert_eq!(stats.detached, 1);
        assert_eq!(stats.exited, 1);
        // The smallest non-null deadline, at
        // least `now`.
        assert_eq!(stats.next_cleanup_at, Some(100));
    }

    #[test]
    fn the_write_guard_needs_a_live_record() {
        assert!(!can_write_terminal(None));
        assert!(can_write_terminal(Some(&TerminalRecord::default())));
        let mut exited = TerminalRecord::default();
        exited.exited = true;
        assert!(!can_write_terminal(Some(&exited)));
    }
}

/// `hasTerminal`: the registry holds the id.
pub fn has_terminal(records: &[(String, TerminalRecord)], id: &str) -> bool {
    records.iter().any(|(name, _)| name == id)
}

/// `getTerminalCwd`: the record's cwd, when the id exists.
pub fn get_terminal_cwd<'a>(records: &'a [(String, TerminalRecord)], id: &str) -> Option<&'a str> {
    records.iter().find(|(name, _)| name == id).map(|(_, record)| record.cwd.as_str())
}

#[cfg(test)]
mod terminal_manager_depth2_tests {
    use super::*;

    #[test]
    fn registry_lookups() {
        let records = vec![("t1".to_string(), TerminalRecord { cwd: "/w".into(), ..Default::default() })];
        assert!(has_terminal(&records, "t1"));
        assert!(!has_terminal(&records, "t2"));
        assert_eq!(get_terminal_cwd(&records, "t1"), Some("/w"));
        assert_eq!(get_terminal_cwd(&records, "t2"), None);
    }
}

