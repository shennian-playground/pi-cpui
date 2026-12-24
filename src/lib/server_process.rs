//! Translated from pi-web lib/server-process.ts, function by function:
//! `LAUNCHER_IPC_ENV = "PI_WEB_LAUNCHER_IPC"` (set by `bin/pi-web.js` on the
//! server it starts, together with an IPC channel), `LAUNCHER_GONE_EXIT_MS =
//! 5_000` (the launcher's own force-kill delay after it forwards SIGTERM),
//! `exitWithLauncher(proc, deadlineMs)` — no marker (`env[LAUNCHER_IPC_ENV] !==
//! "1"`) returns; the marker is deleted at once (it is for this process alone,
//! not the shells and tools it starts); without a `proc.send` function it
//! returns; then `shutDown` schedules `setTimeout(() => proc.exit(143),
//! deadlineMs).unref()` and sends `proc.kill(proc.pid, "SIGTERM")`; if the
//! launcher is already gone (`!proc.connected`) `shutDown` runs at once, else
//! on the process's `'disconnect'` — the OS closes the launcher's IPC channel
//! however it ends, SIGKILL included, so the server cannot outlive it (POSIX
//! only matters: on Windows a child ends with its parent and a SIGTERM there
//! ends it at once); `next dev` and `next start` carry no marker and are left
//! alone — and `ignoreClosedOutput(streams)` attaches an empty `'error'`
//! listener to each stream (default `[process.stdout, process.stderr]`), since
//! a write to a dead reader fails with EPIPE or EIO and Node's stdio streams
//! never stay destroyed, turning each later failed write into an unhandled
//! error event; Next logs that uncaughtException to the same dead stderr, a
//! loop that held a core at 100%.
//!
//! TODO(untranslated): `process.kill`, `process.exit`, `setTimeout().unref()`,
//! the IPC channel and the stream `'error'` events — the runtime; the marker
//! check, the deletion order, the exit code 143 and the deadline are here.

pub const MODULE: &str = "lib/server-process.ts";

/// Set by `bin/pi-web.js` on the server it starts, together with an IPC
/// channel.
pub const LAUNCHER_IPC_ENV: &str = "PI_WEB_LAUNCHER_IPC";
/// The launcher's own force-kill delay after it forwards SIGTERM.
pub const LAUNCHER_GONE_EXIT_MS: u64 = 5_000;
/// The exit code the deadline answers with: 128 + SIGTERM (15), i.e. 143.
pub const LAUNCHER_GONE_EXIT_CODE: i32 = 143;
/// The marker's value that enables the guard.
pub const LAUNCHER_IPC_MARKER: &str = "1";
/// The signal the server sends itself on disconnect.
pub const LAUNCHER_GONE_SIGNAL: &str = "SIGTERM";
/// The process event the guard listens for.
pub const LAUNCHER_GONE_EVENT: &str = "disconnect";
/// The stream event the output guard listens for.
pub const CLOSED_OUTPUT_EVENT: &str = "error";

/// What `exitWithLauncher` decides to do after inspecting the process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LauncherGuardDecision {
    /// No marker, or no IPC channel: nothing at all.
    LeaveAlone,
    /// The launcher is gone: shut down now.
    ShutDownNow { deadline_ms: u64 },
    /// The launcher may still be there: shut down on 'disconnect'.
    ShutDownOnDisconnect { deadline_ms: u64 },
}

/// `exitWithLauncher`'s decisions, with the process's env/channel read
/// through the closures so the marker's deletion is observable by the caller.
pub fn exit_with_launcher_decision(
    env_get: &mut dyn FnMut(&str) -> Option<String>,
    env_delete: &mut dyn FnMut(&str),
    has_send: bool,
    connected: bool,
    deadline_ms: u64,
) -> LauncherGuardDecision {
    if env_get(LAUNCHER_IPC_ENV).as_deref() != Some(LAUNCHER_IPC_MARKER) {
        return LauncherGuardDecision::LeaveAlone;
    }
    // The marker is for this process alone, not for the shells and tools it
    // starts.
    env_delete(LAUNCHER_IPC_ENV);
    if !has_send {
        return LauncherGuardDecision::LeaveAlone;
    }
    if connected {
        LauncherGuardDecision::ShutDownOnDisconnect { deadline_ms }
    } else {
        LauncherGuardDecision::ShutDownNow { deadline_ms }
    }
}

/// The default deadline `exitWithLauncher` uses: `LAUNCHER_GONE_EXIT_MS`.
pub fn default_deadline_ms() -> u64 {
    LAUNCHER_GONE_EXIT_MS
}

/// The shutdown itself: the deadline bounds Next's cleanup
/// (`setTimeout` is `.unref()`'d so it does not hold the process open), then
/// the server sends itself SIGTERM.
pub fn launcher_gone_actions(deadline_ms: u64) -> (u64, i32, &'static str) {
    (deadline_ms, LAUNCHER_GONE_EXIT_CODE, LAUNCHER_GONE_SIGNAL)
}

/// `ignoreClosedOutput`: one empty 'error' listener per stream. The port
/// returns the count of listeners attached (the runtime attaches them).
pub fn ignore_closed_output(stream_count: usize) -> usize {
    stream_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(LAUNCHER_IPC_ENV, "PI_WEB_LAUNCHER_IPC");
        assert_eq!(LAUNCHER_GONE_EXIT_MS, 5_000);
        assert_eq!(LAUNCHER_GONE_EXIT_CODE, 143);
        assert_eq!(LAUNCHER_IPC_MARKER, "1");
        assert_eq!(LAUNCHER_GONE_SIGNAL, "SIGTERM");
        assert_eq!(LAUNCHER_GONE_EVENT, "disconnect");
        assert_eq!(CLOSED_OUTPUT_EVENT, "error");
        assert_eq!(default_deadline_ms(), LAUNCHER_GONE_EXIT_MS);
    }

    /// A tiny process stand-in: env map plus a log of deletions.
    struct FakeEnv {
        vars: std::collections::HashMap<String, String>,
        deleted: Vec<String>,
    }

    impl FakeEnv {
        fn with_marker() -> Self {
            let mut vars = std::collections::HashMap::new();
            vars.insert(LAUNCHER_IPC_ENV.to_string(), "1".to_string());
            FakeEnv {
                vars,
                deleted: Vec::new(),
            }
        }
    }

    fn decide(env: &mut FakeEnv, has_send: bool, connected: bool) -> LauncherGuardDecision {
        let mut get = |key: &str| env.vars.get(key).cloned();
        exit_with_launcher_decision(
            &mut get,
            &mut |key: &str| {
                env.deleted.push(key.to_string());
            },
            has_send,
            connected,
            LAUNCHER_GONE_EXIT_MS,
        )
    }

    #[test]
    fn without_the_marker_the_process_is_left_alone() {
        let mut env = FakeEnv {
            vars: std::collections::HashMap::new(),
            deleted: Vec::new(),
        };
        assert_eq!(
            decide(&mut env, true, true),
            LauncherGuardDecision::LeaveAlone
        );
        assert!(env.deleted.is_empty());
        // A marker of another value is not "1".
        env.vars.insert(LAUNCHER_IPC_ENV.to_string(), "0".to_string());
        assert_eq!(
            decide(&mut env, true, true),
            LauncherGuardDecision::LeaveAlone
        );
        assert!(env.deleted.is_empty());
    }

    #[test]
    fn the_marker_is_deleted_before_the_send_check() {
        let mut env = FakeEnv::with_marker();
        assert_eq!(
            decide(&mut env, false, true),
            LauncherGuardDecision::LeaveAlone
        );
        // Even without an IPC channel the marker is gone, so the shells the
        // process starts do not inherit it.
        assert_eq!(env.deleted, vec![LAUNCHER_IPC_ENV.to_string()]);
    }

    #[test]
    fn a_connected_launcher_waits_for_disconnect() {
        let mut env = FakeEnv::with_marker();
        assert_eq!(
            decide(&mut env, true, true),
            LauncherGuardDecision::ShutDownOnDisconnect {
                deadline_ms: LAUNCHER_GONE_EXIT_MS
            }
        );
    }

    #[test]
    fn a_gone_launcher_is_shut_down_at_once() {
        let mut env = FakeEnv::with_marker();
        assert_eq!(
            decide(&mut env, true, false),
            LauncherGuardDecision::ShutDownNow {
                deadline_ms: LAUNCHER_GONE_EXIT_MS
            }
        );
        let (deadline, code, signal) = launcher_gone_actions(LAUNCHER_GONE_EXIT_MS);
        assert_eq!(deadline, 5_000);
        assert_eq!(code, 143);
        assert_eq!(signal, "SIGTERM");
    }

    #[test]
    fn an_empty_error_listener_is_attached_per_stream() {
        assert_eq!(ignore_closed_output(2), 2);
        assert_eq!(ignore_closed_output(0), 0);
    }
}
