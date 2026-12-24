//! Translated from pi-web lib/npx.ts.
//!
//! Cross-platform `npx` invocation without a shell. The child process itself
//! is host work:
//!
//! TODO(untranslated): runNpx — `execFile` with timeout/cwd and captured
//! output. `npx_environment` and `npx_invocation` carry the decisions.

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

/// `npxEnvironment`: the sanitized host environment with colors off.
pub fn npx_environment(base: &HashMap<String, String>) -> HashMap<String, String> {
    let mut environment = sanitize_project_command_environment(base);
    environment.insert("FORCE_COLOR".to_string(), "0".to_string());
    environment
}

/// `nodeCliInvocation("npx", args)`.
pub fn npx_invocation(args: &[String], options: &NodeCliLookupOptions) -> NodeCliInvocation {
    node_cli_invocation(crate::lib::node_cli::NodeCliName::Npx, args, options)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
    }

    #[test]
    fn environment_drops_server_variables_and_disables_color() {
        let environment = npx_environment(&env(&[
            ("PORT", "3000"),
            ("PI_WEB_PASSWORD", "s"),
            ("PATH", "/bin"),
        ]));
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
