//! Translated from pi-web lib/node-cli.ts.
//!
//! Locate the `<name>-cli.js` shipped with the running Node.js installation,
//! so `npm`/`npx` run through node without a shell (no `spawn ENOENT` on
//! Windows, no quoting bugs).

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeCliName {
    Npm,
    Npx,
}

impl NodeCliName {
    pub fn id(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Npx => "npx",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeCliLookupOptions {
    pub node_dir: Option<String>,
    pub exec_path: Option<String>,
}

impl Default for NodeCliLookupOptions {
    fn default() -> Self {
        Self { node_dir: None, exec_path: None }
    }
}

fn join_path(parts: &[&str]) -> String {
    let mut path = PathBuf::new();
    for part in parts {
        path.push(part);
    }
    path.to_string_lossy().into_owned()
}

/// `findNodeCliScript`: Windows MSI layout, then the Unix layout; null when
/// neither exists.
pub fn find_node_cli_script(name: NodeCliName, options: &NodeCliLookupOptions) -> Option<String> {
    let exec_path = match (&options.exec_path, &options.node_dir) {
        (Some(exec_path), _) => exec_path.clone(),
        (None, None) => std::env::current_exe().map(|path| path.to_string_lossy().into_owned()).unwrap_or_default(),
        (None, Some(_)) => String::new(),
    };
    let node_dir = match &options.node_dir {
        Some(node_dir) => node_dir.clone(),
        None => Path::new(&exec_path).parent().map(|parent| parent.to_string_lossy().into_owned()).unwrap_or_default(),
    };
    let candidates = [
        join_path(&[&node_dir, "node_modules", "npm", "bin", &format!("{}-cli.js", name.id())]),
        join_path(&[&node_dir, "..", "lib", "node_modules", "npm", "bin", &format!("{}-cli.js", name.id())]),
    ];
    candidates.into_iter().find(|candidate| Path::new(candidate).exists()).map(|candidate| {
        std::fs::canonicalize(&candidate)
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or(candidate)
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeCliInvocation {
    pub command: String,
    pub args: Vec<String>,
}

/// `nodeCliInvocation`: node + script when bundled, else the bare command.
pub fn node_cli_invocation(name: NodeCliName, args: &[String], options: &NodeCliLookupOptions) -> NodeCliInvocation {
    match find_node_cli_script(name, options) {
        Some(script) => {
            let command = options
                .exec_path
                .clone()
                .or_else(|| std::env::current_exe().ok().map(|path| path.to_string_lossy().into_owned()))
                .unwrap_or_else(|| "node".to_string());
            let mut command_args = vec![script];
            command_args.extend(args.iter().cloned());
            NodeCliInvocation { command, args: command_args }
        }
        None => NodeCliInvocation { command: name.id().to_string(), args: args.to_vec() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pi-cpui-nodecli-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn missing_scripts_fall_back_to_the_command() {
        let dir = temp_dir("missing");
        let options = NodeCliLookupOptions {
            node_dir: Some(dir.to_string_lossy().into_owned()),
            exec_path: Some("/usr/bin/node".into()),
        };
        assert_eq!(find_node_cli_script(NodeCliName::Npm, &options), None);
        assert_eq!(
            node_cli_invocation(NodeCliName::Npx, &["x".into()], &options),
            NodeCliInvocation { command: "npx".into(), args: vec!["x".into()] }
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn windows_layout_is_preferred() {
        let dir = temp_dir("win");
        let bin = dir.join("node_modules").join("npm").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let script = bin.join("npm-cli.js");
        std::fs::write(&script, "").unwrap();
        let options = NodeCliLookupOptions {
            node_dir: Some(dir.to_string_lossy().into_owned()),
            exec_path: Some("/opt/node/node".into()),
        };
        assert_eq!(find_node_cli_script(NodeCliName::Npm, &options).as_deref(), Some(script.to_string_lossy().as_ref()));
        let invocation = node_cli_invocation(NodeCliName::Npm, &["install".into()], &options);
        assert_eq!(invocation.command, "/opt/node/node");
        assert_eq!(invocation.args, vec![script.to_string_lossy().into_owned(), "install".into()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unix_layout_is_found() {
        let dir = temp_dir("unix");
        let node_dir = dir.join("bin");
        std::fs::create_dir_all(&node_dir).unwrap();
        let bin = dir.join("lib").join("node_modules").join("npm").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let script = bin.join("npx-cli.js");
        std::fs::write(&script, "").unwrap();
        let options = NodeCliLookupOptions {
            node_dir: Some(node_dir.to_string_lossy().into_owned()),
            exec_path: Some(node_dir.join("node").to_string_lossy().into_owned()),
        };
        assert_eq!(find_node_cli_script(NodeCliName::Npx, &options).as_deref(), Some(script.to_string_lossy().as_ref()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
