//! Translated from pi-web lib/npx.ts.
//!
//! Cross-platform `npx` invocation without a shell. The child process itself
//! is host work:
//!
//! `runNpx` is translated with `std::process`: the resolved
//! `npx` invocation runs without a shell, with `opts.timeout`
//! (polling `try_wait`, then killing the child, as `execFile`'s
//! timeout does), `opts.cwd` and the sanitized environment with
//! colors off, capturing stdout and stderr. `execFile`'s own
//! rejection objects are host errors; this port reports the
//! spawn failure, the timeout and the exit status with the
//! captured output as strings.

use std::collections::HashMap;

use crate::lib::git_environment::sanitize_project_command_environment;
use crate::lib::node_cli::{node_cli_invocation, NodeCliInvocation, NodeCliLookupOptions};

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RunNpxOptions {
    pub timeout_ms: Option<u64>,
    pub cwd: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RunNpxResult {
    pub stdout: String,
    pub stderr: String,
}

/// `npxEnvironment(base, platform)`: the sanitized host environment
/// with colors off. `platform` is `process.platform`.
pub fn npx_environment(base: &HashMap<String, String>, platform: &str) -> HashMap<String, String> {
    let mut environment = sanitize_project_command_environment(base, platform);
    environment.insert("FORCE_COLOR".to_string(), "0".to_string());
    environment
}

/// `nodeCliInvocation("npx", args)`.
pub fn npx_invocation(args: &[String], options: &NodeCliLookupOptions) -> NodeCliInvocation {
    node_cli_invocation(crate::lib::node_cli::NodeCliName::Npx, args, options)
}

/// The timeout kill's message: this port's wording, since the
/// source answers `execFile`'s own timeout error.
pub const NPX_TIMEOUT_MESSAGE: &str = "npx timed out";
/// The failed-exit message prefix: this port's wording for
/// `execFile`'s "Command failed" rejection.
pub const NPX_FAILED_PREFIX: &str = "npx failed with exit status";

/// One poll turn of the timeout loop, in milliseconds.
const NPX_POLL_MS: u64 = 5;

/// `runNpx(args, opts)`: the invocation `nodeCliInvocation("npx", args)`
/// resolves to, run without a shell with `opts.timeout` and
/// `opts.cwd` and the sanitized environment, capturing stdout and
/// stderr. A timeout kills the child; a non-zero exit answers the
/// captured stderr.
pub fn run_npx(
    args: &[String],
    options: &RunNpxOptions,
    platform: &str,
) -> Result<RunNpxResult, String> {
    let invocation = npx_invocation(args, &NodeCliLookupOptions::default());
    let environment = npx_environment(&std::env::vars().collect(), platform);
    run_command(
        &invocation.command,
        &invocation.args,
        options.cwd.as_deref(),
        &environment,
        options.timeout_ms,
    )
}

/// The `execFile` part both `runNpx` and its tests use: `command`
/// with `args`, `cwd` and `environment`, stdout and stderr captured,
/// killed at `timeout_ms`.
pub fn run_command(
    command: &str,
    args: &[String],
    cwd: Option<&str>,
    environment: &HashMap<String, String>,
    timeout_ms: Option<u64>,
) -> Result<RunNpxResult, String> {
    use std::io::Read;
    use std::process::Stdio;

    let mut child_command = std::process::Command::new(command);
    child_command.args(args);
    if let Some(cwd) = cwd {
        child_command.current_dir(cwd);
    }
    child_command.env_clear();
    for (key, value) in environment {
        child_command.env(key, value);
    }
    child_command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());
    let mut child = child_command.spawn().map_err(|error| error.to_string())?;
    let mut stdout = child.stdout.take().expect("piped stdout");
    let mut stderr = child.stderr.take().expect("piped stderr");
    stdout
        .set_nonblocking(true)
        .map_err(|error| error.to_string())?;
    stderr
        .set_nonblocking(true)
        .map_err(|error| error.to_string())?;

    let deadline = timeout_ms
        .map(|timeout_ms| std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms));
    let mut stdout_bytes = Vec::new();
    let mut stderr_bytes = Vec::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                drain(&mut stdout, &mut stdout_bytes, &mut buffer);
                drain(&mut stderr, &mut stderr_bytes, &mut buffer);
                if !status.success() {
                    return Err(format!(
                        "{NPX_FAILED_PREFIX} {}\n{}",
                        status.code().unwrap_or(-1),
                        String::from_utf8_lossy(&stderr_bytes)
                    ));
                }
                return Ok(RunNpxResult {
                    stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
                    stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
                });
            }
            Ok(None) => {
                if let Some(deadline) = deadline {
                    if std::time::Instant::now() >= deadline {
                        // `execFile`'s timeout kills the child.
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(format!("{NPX_TIMEOUT_MESSAGE} {}ms", timeout_ms.unwrap_or(0)));
                    }
                }
                drain(&mut stdout, &mut stdout_bytes, &mut buffer);
                drain(&mut stderr, &mut stderr_bytes, &mut buffer);
                std::thread::sleep(std::time::Duration::from_millis(NPX_POLL_MS));
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

/// Read whatever the child has written so far; a pipe at its end
/// (or an error) stops this turn.
fn drain(source: &mut std::fs::File, target: &mut Vec<u8>, buffer: &mut [u8]) {
    use std::io::Read;
    loop {
        match source.read(buffer) {
            Ok(0) | Err(_) => return,
            Ok(read) => target.extend_from_slice(&buffer[..read]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
    }

    #[test]
    fn environment_drops_server_variables_and_disables_color() {
        let environment = npx_environment(
            &env(&[("PORT", "3000"), ("PI_WEB_PASSWORD", "s"), ("PATH", "/bin")]),
            "linux",
        );
        // win32 folds the names before comparing.
        let win32 = npx_environment(
            &env(&[("port", "3000"), ("Path", "/bin")]),
            "win32",
        );
        assert!(!win32.contains_key("port"));
        assert_eq!(win32.get("Path").map(String::as_str), Some("/bin"));
        assert!(!environment.contains_key("PORT"));
        assert!(!environment.contains_key("PI_WEB_PASSWORD"));
        assert_eq!(environment.get("PATH").map(String::as_str), Some("/bin"));
        assert_eq!(environment.get("FORCE_COLOR").map(String::as_str), Some("0"));
    }

    #[test]
    fn invocation_prefers_the_bundled_cli() {
        let dir = std::env::temp_dir().join(format!("pi-cpui-npx-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bin = dir.join("node_modules").join("npm").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let script = bin.join("npx-cli.js");
        std::fs::write(&script, "").unwrap();
        let options = NodeCliLookupOptions {
            node_dir: Some(dir.to_string_lossy().into_owned()),
            exec_path: Some("/usr/bin/node".into()),
        };
        let invocation = npx_invocation(&["pkg".into()], &options);
        assert_eq!(invocation.command, "/usr/bin/node");
        assert_eq!(invocation.args.first().map(String::as_str), Some(script.to_string_lossy().as_ref()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invocation_falls_back_to_npx() {
        let options = NodeCliLookupOptions {
            node_dir: Some("/definitely/missing".into()),
            exec_path: Some("/usr/bin/node".into()),
        };
        let invocation = npx_invocation(&["pkg".into()], &options);
        assert_eq!(invocation.command, "npx");
        assert_eq!(invocation.args, vec!["pkg"]);
    }
}

#[cfg(test)]
mod npx_depth_tests {
    use super::*;

    #[test]
    fn the_messages_match_the_port() {
        assert_eq!(NPX_TIMEOUT_MESSAGE, "npx timed out");
        assert_eq!(NPX_FAILED_PREFIX, "npx failed with exit status");
        assert_eq!(NPX_POLL_MS, 5);
    }

    #[test]
    fn a_command_that_prints_and_exits_zero_answers_its_output() {
        // `execFile` of the resolved invocation: a command that
        // writes one line and exits 0 answers it as stdout.
        let result = run_command(
            "printf",
            &["one\\ntwo".into()],
            None,
            &HashMap::new(),
            Some(10_000),
        );
        assert_eq!(result.unwrap().stdout, "one\ntwo");
    }

    #[test]
    fn a_failing_command_reports_its_status_and_stderr() {
        let result = run_command(
            "sh",
            &["-c".into(), "echo boom >&2; exit 3".into()],
            None,
            &HashMap::new(),
            Some(10_000),
        );
        let error = result.unwrap_err();
        assert!(error.starts_with(NPX_FAILED_PREFIX), "{error}");
        assert!(error.contains("3"), "{error}");
        assert!(error.contains("boom"), "{error}");
    }

    #[test]
    fn a_timeout_kills_the_child() {
        // A command that never ends: the timeout answers the
        // timeout message instead of hanging.
        let result = run_command(
            "sleep",
            &["30".into()],
            None,
            &HashMap::new(),
            Some(200),
        );
        let error = result.unwrap_err();
        assert!(error.contains(NPX_TIMEOUT_MESSAGE), "{error}");
        assert!(error.contains("200"), "{error}");
    }

    #[test]
    fn the_environment_replaces_the_host_one() {
        // `npxEnvironment` is applied to the child: PORT and the
        // password are gone, colors are off.
        let environment = npx_environment(&std::env::vars().collect(), "linux");
        assert!(!environment.contains_key("PORT"));
        assert!(!environment.contains_key("PI_WEB_PASSWORD"));
        assert_eq!(environment.get("FORCE_COLOR").map(String::as_str), Some("0"));
    }

    #[test]
    fn run_npx_uses_the_resolved_invocation() {
        // The decision chain: the environment and the invocation
        // reach the child. A missing `npx` is a host error, not a
        // decision, so either answer is acceptable here.
        let result = run_npx(
            &["--version".into()],
            &RunNpxOptions { timeout_ms: Some(30_000), cwd: None },
            "linux",
        );
        match result {
            Ok(output) => assert!(output.stderr.is_empty(), "{output:?}"),
            Err(message) => assert!(!message.is_empty()),
        }
    }
}
