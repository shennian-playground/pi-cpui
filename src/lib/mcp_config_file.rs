//! Translated from pi-web `lib/mcp-config-file.ts`: Pi Web's `mcp.json` writer (ADR 0006,
//! "Writes").
//!
//! The SDK's editors (`add`/`update`/`removeMcpServerConfig`) are the semantics this mirrors
//! byte for byte: the file is parsed, the edit applied to the parsed object, and the whole
//! document written back with the indentation of its first indented line (`"  "` when none)
//! and always a trailing newline; `enabled: true` and `exposure: "codemode"` delete their
//! key (except in a project override, which keeps them), and every key Pi Web does not know
//! is kept.
//!
//! What the SDK lacks and this adds: a lock (plus an in-process queue so Pi Web's own writes
//! never wait on each other's lock), an atomic write (a temporary file in the real directory,
//! renamed over the real path, so a symbolic link stays a link), the mode (0600 for the
//! global file, which may hold literal secrets; the project file, often committed, keeps its
//! mode, 0644 when new), and a typed refusal that leaves a file it cannot parse untouched.
//! The pi CLI writes without a lock, so the lock serializes Pi Web's writers only.
//!
//! TODO(untranslated): `proper-lockfile`, `writeFileExactModeAtomicSync()`, `mkdirSync()` and
//! the in-process queue — the lock, the atomic write, the folder creation and the ordering of
//! writes come in as the `EditIo` callbacks; the crate runs no async runtime.
//! TODO(untranslated): `JSON.stringify(document, null, indent)` — the crate has no JSON
//! serializer, so `serialize_mcp_config` takes the stringify.

use crate::lib::mcp_config_read::{
    locate_project_mcp_config, project_mcp_config_create_path, FileSystem, McpScope,
    ProjectMcpConfigLocation, PROJECT_MCP_CONFIG_MAX_BYTES,
};
use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_override::is_mcp_override_entry;

pub const MODULE: &str = "lib/mcp-config-file.ts";

/// The most symbolic links the global file's path is followed through by hand.
pub const MAX_LINK_HOPS: usize = 40;

/// The mode the global file is written with: it may hold literal secrets.
pub const GLOBAL_FILE_MODE: u32 = 0o600;
pub const GLOBAL_DIR_MODE: u32 = 0o700;
/// A new project file's mode: it is often committed.
pub const PROJECT_FILE_MODE: u32 = 0o644;

/// Which file to write: the global `mcp.json`, or a project's `.pi/mcp.json` under the link
/// rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum McpConfigFileTarget {
    Global {
        agent_dir: String,
    },
    Project {
        cwd: String,
        allowed_roots: Vec<String>,
    },
}

impl McpConfigFileTarget {
    pub fn scope(&self) -> McpScope {
        match self {
            Self::Global { .. } => McpScope::Global,
            Self::Project { .. } => McpScope::Project,
        }
    }
}

/// The SDK's server patch: `enabled: true` and `exposure: "codemode"` remove their key, except
/// in a project override.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct McpServerConfigPatch {
    pub enabled: Option<bool>,
    pub exposure: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpConfigWriteReason {
    /// The file is not JSON; it was left as it is.
    Unparsable,
    /// Not an object with an `mcpServers` object; left as it is.
    InvalidShape,
    /// The file does not define the server (anymore).
    ServerMissing,
    /// The file already defines a server of that name.
    NameTaken,
    /// A project file that is a symbolic link to nothing.
    LinkDangling,
    /// A project file whose real path is outside the folders Pi Web may read.
    LinkOutside,
    /// Not a regular file.
    NotAFile,
    /// A project file larger than 1 MiB.
    TooLarge,
    /// Another process held the lock for longer than the writer waits.
    Locked,
    Unreadable,
}

impl McpConfigWriteReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unparsable => "unparsable",
            Self::InvalidShape => "invalid-shape",
            Self::ServerMissing => "server-missing",
            Self::NameTaken => "name-taken",
            Self::LinkDangling => "link-dangling",
            Self::LinkOutside => "link-outside",
            Self::NotAFile => "not-a-file",
            Self::TooLarge => "too-large",
            Self::Locked => "locked",
            Self::Unreadable => "unreadable",
        }
    }
}

/// A refused write: nothing was written. `path` is the configured path, as the panel shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpConfigWriteError {
    pub reason: McpConfigWriteReason,
    pub path: String,
    pub message: String,
    pub server_name: Option<String>,
}

impl McpConfigWriteError {
    pub fn new(reason: McpConfigWriteReason, path: &str, message: &str) -> Self {
        Self {
            reason,
            path: path.to_string(),
            message: message.to_string(),
            server_name: None,
        }
    }

    pub fn with_server(mut self, server_name: &str) -> Self {
        self.server_name = Some(server_name.to_string());
        self
    }
}

// ---------------------------------------------------------------------------
// The SDK's edit semantics, on a parsed document
// ---------------------------------------------------------------------------

/// The entry a file defines under `name`: an own property only, so a server named
/// `__proto__` (or `constructor`) is never read off `Object.prototype` and a patch can never
/// write to it. `None` when the document has no `mcpServers`, or no entry of that name.
pub fn own_server_entry<'a>(document: &'a ConfigValue, name: &str) -> Option<&'a ConfigValue> {
    document
        .get("mcpServers")
        .filter(|servers| servers.as_object().is_some())
        .and_then(|servers| servers.get(name))
}

/// The SDK's `updateMcpServerConfig()` patch on one entry, in place: `enabled: true` deletes
/// the key and `false` sets it, `exposure: "codemode"` deletes the key and any other sets it.
/// An override (`is_mcp_override_entry()`) keeps the defaults written, since they replace the
/// global server's values. Returns whether the entry changed; one that already says what the
/// patch says is left alone, so its file is not rewritten.
pub fn patch_mcp_server_entry(entry: &mut ConfigValue, patch: &McpServerConfigPatch) -> bool {
    let keep_defaults = is_mcp_override_entry(entry);
    let mut changed = false;
    if let Some(enabled) = patch.enabled {
        if enabled && !keep_defaults {
            if entry.has("enabled") {
                entry.remove_key("enabled");
                changed = true;
            }
        } else if entry.get("enabled").and_then(|value| value.as_bool()) != Some(enabled) {
            entry.set_key("enabled", ConfigValue::Bool(enabled));
            changed = true;
        }
    }
    if let Some(exposure) = &patch.exposure {
        if exposure == "codemode" && !keep_defaults {
            if entry.has("exposure") {
                entry.remove_key("exposure");
                changed = true;
            }
        } else if entry.get("exposure").and_then(|value| value.as_str()) != Some(exposure.as_str())
        {
            entry.set_key("exposure", ConfigValue::String(exposure.clone()));
            changed = true;
        }
    }
    changed
}

/// Puts `entry` under `name` in the document's `mcpServers`, creating that object when the
/// file has none, as the SDK's `addMcpServerConfig()` does (appended last), or at `index`
/// among the entries, where a removal took it from. The object is rebuilt in place, so its
/// position in the file stays.
pub fn insert_mcp_server_entry(
    document: &mut ConfigValue,
    name: &str,
    entry: ConfigValue,
    index: Option<usize>,
) {
    let has_servers = document
        .get("mcpServers")
        .is_some_and(|servers| servers.as_object().is_some());
    if !has_servers {
        document.set_key("mcpServers", ConfigValue::object(vec![(name, entry)]));
        return;
    }
    let Some(ConfigValue::Object(servers)) = document.get_mut("mcpServers") else {
        return;
    };
    match index {
        None => servers.push((name.to_string(), entry)),
        Some(index) if index >= servers.len() => servers.push((name.to_string(), entry)),
        Some(index) => servers.insert(index, (name.to_string(), entry)),
    }
}

/// The SDK's output for a document read from `original_text`: its first indentation, then a
/// newline. `stringify` is `JSON.stringify(document, null, indent)`.
pub fn serialize_mcp_config(
    document: &ConfigValue,
    original_text: Option<&str>,
    stringify: &dyn Fn(&ConfigValue, &str) -> String,
) -> String {
    let indent = original_text
        .and_then(first_indentation)
        .unwrap_or_else(|| "  ".to_string());
    format!("{}\n", stringify(document, &indent))
}

/// The first indented line's leading whitespace (`/^([ \t]+)\S/m`), as the SDK writes a file
/// back with the indentation it was written with.
fn first_indentation(text: &str) -> Option<String> {
    for line in text.split('\n') {
        let trimmed = line.trim_end_matches('\r');
        let indent: String = trimmed
            .chars()
            .take_while(|character| *character == ' ' || *character == '\t')
            .collect();
        if !indent.is_empty() && indent.len() < trimmed.len() {
            return Some(indent);
        }
    }
    None
}

/// The document the SDK's editors read: `{}` for a missing file, else the parsed text, which
/// must be an object whose `mcpServers` is an object when present. A syntax error never quotes
/// the file (`jsonErrorMessage()`), which may hold secrets: `parse` returns that message.
pub fn parse_mcp_config_document(
    text: Option<&str>,
    path: &str,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> Result<ConfigValue, McpConfigWriteError> {
    let parsed = match text {
        None => ConfigValue::Object(Vec::new()),
        Some(text) => match parse(text) {
            Ok(parsed) => parsed,
            Err(message) => {
                return Err(McpConfigWriteError::new(
                    McpConfigWriteReason::Unparsable,
                    path,
                    &format!("{path}: {message}"),
                ))
            }
        },
    };
    let servers_present_but_not_object = parsed
        .get("mcpServers")
        .is_some_and(|servers| servers.as_object().is_none() && *servers != ConfigValue::Undefined);
    if parsed.as_object().is_none() || servers_present_but_not_object {
        return Err(McpConfigWriteError::new(
            McpConfigWriteReason::InvalidShape,
            path,
            &format!("{path}: expected an object with an \"mcpServers\" object"),
        ));
    }
    Ok(parsed)
}

// ---------------------------------------------------------------------------
// Where a file is written
// ---------------------------------------------------------------------------

/// Where the bytes go, and with what mode.
#[derive(Clone, Debug)]
pub struct ResolvedTarget {
    /// The configured path: `<agent-dir>/mcp.json` or `<cwd>/.pi/mcp.json`.
    pub path: String,
    /// Where the bytes go: the configured path with every link resolved.
    pub real_path: String,
    /// The largest file read; the project file comes from a repository.
    pub max_bytes: Option<u64>,
    /// The file's mode after a write, given the mode it had (`None` when new).
    pub mode: fn(Option<u32>) -> u32,
    /// Mode for a folder the writer creates on the way.
    pub dir_mode: Option<u32>,
}

fn global_mode(_existing: Option<u32>) -> u32 {
    GLOBAL_FILE_MODE
}

fn project_mode(existing: Option<u32>) -> u32 {
    existing.unwrap_or(PROJECT_FILE_MODE)
}

/// The global file's file system view.
pub struct GlobalTargetFileSystem<'a> {
    /// `realpathSync(path)`.
    pub realpath: &'a dyn Fn(&str) -> Result<String, String>,
    /// `lstatSync(path).isSymbolicLink()`.
    pub is_symbolic_link: &'a dyn Fn(&str) -> bool,
    /// `readlinkSync(path)`.
    pub readlink: &'a dyn Fn(&str) -> Result<String, String>,
    /// `errorCode(error)`.
    pub error_code: &'a dyn Fn(&str) -> Option<String>,
    /// `errorMessage(error)`.
    pub error_message: &'a dyn Fn(&str) -> String,
    /// `resolve()` of one path against a folder (`path.resolve(from, to)`).
    pub resolve_path: &'a dyn Fn(&str, &str) -> String,
    /// `dirname()` and `basename()` of a POSIX path.
    pub dirname: &'a dyn Fn(&str) -> String,
    pub basename: &'a dyn Fn(&str) -> String,
    /// `join()`.
    pub join: &'a dyn Fn(&str, &str) -> String,
}

/// The global file is the user's own: a link is followed wherever it leads, and so is a
/// dangling one, by hand, to the file it names, which the write then creates. A missing file
/// is created in the agent directory.
pub fn resolve_global_target(
    agent_dir: &str,
    fs: &GlobalTargetFileSystem<'_>,
) -> Result<ResolvedTarget, McpConfigWriteError> {
    let path = crate::lib::mcp_config_read::global_mcp_config_path(agent_dir);
    let target = |real_path: String| ResolvedTarget {
        path: path.clone(),
        real_path,
        max_bytes: None,
        mode: global_mode,
        dir_mode: Some(GLOBAL_DIR_MODE),
    };
    match (fs.realpath)(&path) {
        Ok(real_path) => return Ok(target(real_path)),
        Err(error) => {
            if (fs.error_code)(&error).as_deref() != Some("ENOENT") {
                return Err(McpConfigWriteError::new(
                    McpConfigWriteReason::Unreadable,
                    &path,
                    &format!("{path}: {}", (fs.error_message)(&error)),
                ));
            }
        }
    }
    let mut current = (fs.resolve_path)("/", &path);
    let mut hop = 0usize;
    loop {
        // `lstatSync(current).isSymbolicLink()`; a missing path is not a link.
        if !(fs.is_symbolic_link)(&current) {
            break;
        }
        if hop >= MAX_LINK_HOPS {
            return Err(McpConfigWriteError::new(
                McpConfigWriteReason::Unreadable,
                &path,
                &format!("{path}: too many symbolic links"),
            ));
        }
        let parent = (fs.dirname)(&current);
        let link_target = (fs.readlink)(&current).map_err(|error| {
            McpConfigWriteError::new(
                McpConfigWriteReason::Unreadable,
                &path,
                &format!("{path}: {}", (fs.error_message)(&error)),
            )
        })?;
        current = (fs.resolve_path)(&parent, &link_target);
        hop += 1;
    }
    // `current` names a file that does not exist; its folder may hold links of its own.
    let real_dir =
        (fs.realpath)(&(fs.dirname)(&current)).unwrap_or_else(|_| (fs.dirname)(&current));
    Ok(target((fs.join)(&real_dir, &(fs.basename)(&current))))
}

/// The project file follows the link rule of `lib/mcp-config-read.ts`, the one the panel listed
/// it under: its real path must stay inside the allowed roots, and a dangling link is refused.
/// A missing file is created inside the real `.pi/` folder, which must resolve inside the roots
/// too.
pub fn resolve_project_target(
    cwd: &str,
    allowed_roots: &[String],
    fs: &FileSystem<'_>,
) -> Result<ResolvedTarget, McpConfigWriteError> {
    let location = locate_project_mcp_config(cwd, allowed_roots, fs);
    let path = match &location {
        ProjectMcpConfigLocation::Found { path, .. } => path.clone(),
        ProjectMcpConfigLocation::Missing { path } => path.clone(),
        ProjectMcpConfigLocation::Refused { path, .. } => path.clone(),
    };
    let target = |real_path: String| ResolvedTarget {
        path: path.clone(),
        real_path,
        max_bytes: Some(PROJECT_MCP_CONFIG_MAX_BYTES),
        mode: project_mode,
        dir_mode: None,
    };
    match location {
        ProjectMcpConfigLocation::Refused {
            path,
            reason,
            error,
            ..
        } => Err(McpConfigWriteError::new(
            match reason {
                crate::lib::mcp_config_read::FileProblemReason::LinkDangling => {
                    McpConfigWriteReason::LinkDangling
                }
                crate::lib::mcp_config_read::FileProblemReason::LinkOutside => {
                    McpConfigWriteReason::LinkOutside
                }
                crate::lib::mcp_config_read::FileProblemReason::TooLarge => {
                    McpConfigWriteReason::TooLarge
                }
                _ => McpConfigWriteReason::Unreadable,
            },
            &path,
            &format!("{path}: {error}"),
        )),
        ProjectMcpConfigLocation::Found { real_path, .. } => Ok(target(real_path)),
        ProjectMcpConfigLocation::Missing { .. } => {
            match project_mcp_config_create_path(cwd, allowed_roots, fs) {
                Ok(real_path) => Ok(target(real_path)),
                Err((reason, error)) => Err(McpConfigWriteError::new(
                    match reason {
                        crate::lib::mcp_config_read::FileProblemReason::LinkDangling => {
                            McpConfigWriteReason::LinkDangling
                        }
                        crate::lib::mcp_config_read::FileProblemReason::LinkOutside => {
                            McpConfigWriteReason::LinkOutside
                        }
                        _ => McpConfigWriteReason::Unreadable,
                    },
                    &path,
                    &format!("{path}: {error}"),
                )),
            }
        }
    }
}

/// Where a target's bytes go: the global file's links are followed by hand, a project's under
/// the read rule.
pub fn resolve_target(
    target: &McpConfigFileTarget,
    global_fs: &GlobalTargetFileSystem<'_>,
    project_fs: &FileSystem<'_>,
) -> Result<ResolvedTarget, McpConfigWriteError> {
    match target {
        McpConfigFileTarget::Global { agent_dir } => resolve_global_target(agent_dir, global_fs),
        McpConfigFileTarget::Project { cwd, allowed_roots } => {
            resolve_project_target(cwd, allowed_roots, project_fs)
        }
    }
}

// ---------------------------------------------------------------------------
// Locked, atomic edits
// ---------------------------------------------------------------------------

/// What an edit sees: the parsed file (`{}` when missing) and its `mcpServers`.
#[derive(Clone, Debug, PartialEq)]
pub struct McpConfigDocument {
    pub document: ConfigValue,
    pub exists: bool,
    /// The configured path, for an edit's own refusal.
    pub path: String,
}

impl McpConfigDocument {
    /// Undefined when the file has no `mcpServers` (or does not exist).
    pub fn servers(&self) -> Option<&[(String, ConfigValue)]> {
        self.document
            .get("mcpServers")
            .and_then(|servers| servers.as_object())
    }

    pub fn servers_mut(&mut self) -> Option<&mut Vec<(String, ConfigValue)>> {
        match self.document.get_mut("mcpServers") {
            Some(ConfigValue::Object(servers)) => Some(servers),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct McpConfigEditOutcome<T> {
    pub value: T,
    /// Whether the file was written; an edit that changed nothing leaves it as it was.
    pub written: bool,
    pub path: String,
    pub real_path: String,
}

/// What a write needs of the outside world: the lock, the read, the atomic write, and the
/// folder creation on the way.
pub struct EditIo<'a> {
    /// `readResolvedConfigFile()`: `Ok((text, mode))`, or `Err((code, reason, error))`; a
    /// missing file is `Err(("ENOENT", …))` and is not an error.
    pub read:
        &'a dyn Fn(&str, Option<u64>) -> Result<(String, u32), (Option<String>, String, String)>,
    /// `proper-lockfile.lock()`: `Err(true)` when another process holds the lock.
    pub lock: &'a dyn Fn(&str) -> Result<Box<dyn FnOnce()>, bool>,
    /// `writeFileExactModeAtomicSync()`.
    pub write: &'a dyn Fn(&str, &str, u32) -> Result<(), String>,
    /// `mkdirSync(dirname, { recursive: true, mode })`.
    pub make_dir: &'a dyn Fn(&str, Option<u32>) -> Result<(), String>,
    pub dirname: &'a dyn Fn(&str) -> String,
    pub parse: &'a dyn Fn(&str) -> Result<ConfigValue, String>,
    pub stringify: &'a dyn Fn(&ConfigValue, &str) -> String,
}

/// Reads the file under the lock, lets `edit` change the parsed document, and writes it back
/// atomically when `edit` reports a change. A file that cannot be read or parsed is refused and
/// left untouched, as is one that `edit` refuses by returning an error.
pub fn edit_mcp_config_file<T>(
    resolved: &ResolvedTarget,
    io: &EditIo<'_>,
    edit: &dyn Fn(&mut McpConfigDocument) -> Result<(bool, T), McpConfigWriteError>,
) -> Result<McpConfigEditOutcome<T>, McpConfigWriteError> {
    let dir = (io.dirname)(&resolved.real_path);
    (io.make_dir)(&dir, resolved.dir_mode).map_err(|error| {
        McpConfigWriteError::new(McpConfigWriteReason::Unreadable, &resolved.path, &error)
    })?;
    let release = (io.lock)(&resolved.real_path).map_err(|locked| {
        if locked {
            McpConfigWriteError::new(
                McpConfigWriteReason::Locked,
                &resolved.path,
                &format!("{}: another process holds its lock", resolved.path),
            )
        } else {
            McpConfigWriteError::new(
                McpConfigWriteReason::Unreadable,
                &resolved.path,
                &format!("{}: cannot lock the file", resolved.path),
            )
        }
    })?;
    let result = (|| {
        let mut text: Option<String> = None;
        let mut existing_mode: Option<u32> = None;
        match (io.read)(&resolved.real_path, resolved.max_bytes) {
            Ok((read_text, mode)) => {
                // A leading byte-order mark is dropped, as the SDK's `editMcpServers()` drops
                // it: neither parsed nor written back.
                text = Some(read_text.trim_start_matches('\u{feff}').to_string());
                existing_mode = Some(mode);
            }
            Err((code, reason, error)) => {
                if code.as_deref() != Some("ENOENT") {
                    return Err(McpConfigWriteError::new(
                        match reason.as_str() {
                            "not-a-file" => McpConfigWriteReason::NotAFile,
                            "too-large" => McpConfigWriteReason::TooLarge,
                            _ => McpConfigWriteReason::Unreadable,
                        },
                        &resolved.path,
                        &format!("{}: {error}", resolved.path),
                    ));
                }
            }
        }
        let document = parse_mcp_config_document(text.as_deref(), &resolved.path, io.parse)?;
        let mut file = McpConfigDocument {
            document,
            exists: text.is_some(),
            path: resolved.path.clone(),
        };
        let (changed, value) = edit(&mut file)?;
        if changed {
            let serialized = serialize_mcp_config(&file.document, text.as_deref(), io.stringify);
            (io.write)(
                &resolved.real_path,
                &serialized,
                (resolved.mode)(existing_mode),
            )
            .map_err(|error| {
                McpConfigWriteError::new(
                    McpConfigWriteReason::Unreadable,
                    &resolved.path,
                    &format!("{}: {error}", resolved.path),
                )
            })?;
        }
        Ok(McpConfigEditOutcome {
            value,
            written: changed,
            path: resolved.path.clone(),
            real_path: resolved.real_path.clone(),
        })
    })();
    release();
    result
}

// ---------------------------------------------------------------------------
// What Settings › MCP does with a file
// ---------------------------------------------------------------------------

/// One name's outcome of a switch: changed, already as asked, missing, not an object, or
/// refused with a reason the caller names.
#[derive(Clone, Debug, PartialEq)]
pub struct McpEnabledOutcome<R> {
    pub name: String,
    pub outcome: &'static str,
    /// `refuse` said why it may not change.
    pub reason: Option<R>,
}

/// Turns the named servers on or off with one write, as the SDK's
/// `updateMcpServerConfig({ enabled })` turns one. Each name gets its own outcome, so a server
/// removed meanwhile, or one `refuse` names a reason for, keeps the rest from failing. Nothing
/// is written when nothing changes. `refuse` is `None` where the route refuses nothing.
pub fn set_mcp_servers_enabled<R: Clone>(
    document: &mut McpConfigDocument,
    names: &[String],
    enabled: bool,
    refuse: Option<&dyn Fn(&str, &ConfigValue) -> Option<R>>,
) -> Result<(bool, Vec<McpEnabledOutcome<R>>), McpConfigWriteError> {
    let mut changed = false;
    let mut seen: Vec<String> = Vec::new();
    let mut outcomes = Vec::new();
    for name in names {
        if seen.contains(name) {
            continue;
        }
        seen.push(name.clone());
        let entry = own_server_entry(&document.document, name);
        let Some(entry) = entry else {
            outcomes.push(McpEnabledOutcome {
                name: name.clone(),
                outcome: "missing",
                reason: None,
            });
            continue;
        };
        if entry.as_object().is_none() {
            outcomes.push(McpEnabledOutcome {
                name: name.clone(),
                outcome: "not-an-object",
                reason: None,
            });
            continue;
        }
        let entry = entry.clone();
        if let Some(reason) = refuse.and_then(|refuse| refuse(name, &entry)) {
            outcomes.push(McpEnabledOutcome {
                name: name.clone(),
                outcome: "refused",
                reason: Some(reason),
            });
            continue;
        }
        let patch = McpServerConfigPatch {
            enabled: Some(enabled),
            exposure: None,
        };
        let mut updated = entry;
        let entry_changed = patch_mcp_server_entry(&mut updated, &patch);
        if entry_changed {
            document.document.set_key("mcpServers", {
                let mut servers = document
                    .servers()
                    .map(|servers| servers.to_vec())
                    .unwrap_or_default();
                if let Some((_, current)) = servers.iter_mut().find(|(key, _)| key == name) {
                    *current = updated;
                }
                ConfigValue::Object(servers)
            });
        }
        changed |= entry_changed;
        outcomes.push(McpEnabledOutcome {
            name: name.clone(),
            outcome: if entry_changed {
                "changed"
            } else {
                "unchanged"
            },
            reason: None,
        });
    }
    Ok((changed, outcomes))
}

/// Sets one server's `exposure`, as the SDK's `updateMcpServerConfig({ exposure })` sets it:
/// `codemode`, the default, removes the key, any other value is written. `toolExposure` and
/// every other key are left alone. An entry that already says it is left alone, and so is its
/// file.
pub fn set_mcp_server_exposure(
    document: &mut McpConfigDocument,
    name: &str,
    exposure: &str,
) -> (bool, McpEnabledOutcome<()>) {
    let Some(entry) = own_server_entry(&document.document, name) else {
        return (
            false,
            McpEnabledOutcome {
                name: name.to_string(),
                outcome: "missing",
                reason: None,
            },
        );
    };
    if entry.as_object().is_none() {
        return (
            false,
            McpEnabledOutcome {
                name: name.to_string(),
                outcome: "not-an-object",
                reason: None,
            },
        );
    }
    let mut entry = entry.clone();
    let changed = patch_mcp_server_entry(
        &mut entry,
        &McpServerConfigPatch {
            enabled: None,
            exposure: Some(exposure.to_string()),
        },
    );
    if changed {
        let mut servers = document
            .servers()
            .map(|servers| servers.to_vec())
            .unwrap_or_default();
        if let Some((_, current)) = servers.iter_mut().find(|(key, _)| key == name) {
            *current = entry;
        }
        document
            .document
            .set_key("mcpServers", ConfigValue::Object(servers));
    }
    (
        changed,
        McpEnabledOutcome {
            name: name.to_string(),
            outcome: if changed { "changed" } else { "unchanged" },
            reason: None,
        },
    )
}

/// Turns a global server on or off in one project's file, as `/mcp`'s "Enable / Disable in this
/// project" does with the SDK's `updateMcpServerConfig(path, name, { enabled }, { override:
/// true })`: a file that does not define the server gets an override entry (appended, `enabled`
/// written either way), and an override already there is patched. A full entry of that name is
/// the project's own server, which a switch of its own changes: `name-taken`.
pub fn set_mcp_server_enabled_in_project(
    document: &mut McpConfigDocument,
    name: &str,
    enabled: bool,
) -> Result<(bool, McpEnabledOutcome<()>), McpConfigWriteError> {
    let existing = own_server_entry(&document.document, name).cloned();
    let Some(existing) = existing else {
        let mut entry = ConfigValue::Object(Vec::new());
        patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: Some(enabled),
                exposure: None,
            },
        );
        insert_mcp_server_entry(&mut document.document, name, entry, None);
        return Ok((
            true,
            McpEnabledOutcome {
                name: name.to_string(),
                outcome: "changed",
                reason: None,
            },
        ));
    };
    if existing.as_object().is_none() {
        return Ok((
            false,
            McpEnabledOutcome {
                name: name.to_string(),
                outcome: "not-an-object",
                reason: None,
            },
        ));
    }
    if !is_mcp_override_entry(&existing) {
        return Err(McpConfigWriteError::new(
            McpConfigWriteReason::NameTaken,
            &document.path,
            &format!("{} already defines MCP server \"{name}\"", document.path),
        )
        .with_server(name));
    }
    let mut entry = existing;
    let changed = patch_mcp_server_entry(
        &mut entry,
        &McpServerConfigPatch {
            enabled: Some(enabled),
            exposure: None,
        },
    );
    if changed {
        let mut servers = document
            .servers()
            .map(|servers| servers.to_vec())
            .unwrap_or_default();
        if let Some((_, current)) = servers.iter_mut().find(|(key, _)| key == name) {
            *current = entry;
        }
        document
            .document
            .set_key("mcpServers", ConfigValue::Object(servers));
    }
    Ok((
        changed,
        McpEnabledOutcome {
            name: name.to_string(),
            outcome: if changed { "changed" } else { "unchanged" },
            reason: None,
        },
    ))
}

/// An entry a removal took out of a file, with where it stood, for undo.
#[derive(Clone, Debug, PartialEq)]
pub struct McpRemovedServer {
    /// The raw entry, literal secrets and all: it stays on the server.
    pub entry: ConfigValue,
    /// Its position among the file's entries.
    pub index: usize,
}

/// Removes a server, as the SDK's `removeMcpServerConfig()` does; one the file does not define
/// is refused.
pub fn remove_mcp_server(
    document: &mut McpConfigDocument,
    name: &str,
) -> Result<(bool, McpRemovedServer), McpConfigWriteError> {
    let Some(servers) = document.servers().map(|servers| servers.to_vec()) else {
        return Err(McpConfigWriteError::new(
            McpConfigWriteReason::ServerMissing,
            &document.path,
            &format!("{} does not define MCP server \"{name}\"", document.path),
        )
        .with_server(name));
    };
    let Some(index) = servers.iter().position(|(key, _)| key == name) else {
        return Err(McpConfigWriteError::new(
            McpConfigWriteReason::ServerMissing,
            &document.path,
            &format!("{} does not define MCP server \"{name}\"", document.path),
        )
        .with_server(name));
    };
    let entry = servers[index].1.clone();
    let mut rest = servers;
    rest.remove(index);
    document
        .document
        .set_key("mcpServers", ConfigValue::Object(rest));
    Ok((true, McpRemovedServer { entry, index }))
}

/// Adds a server, refusing a name the file already defines (the SDK's `addMcpServerConfig()`
/// would replace it). With `index`, the entry goes back where it stood; without, it is appended
/// as the SDK appends it. Creates the file when missing.
pub fn insert_mcp_server(
    document: &mut McpConfigDocument,
    name: &str,
    entry: ConfigValue,
    index: Option<usize>,
) -> Result<(bool, ()), McpConfigWriteError> {
    if own_server_entry(&document.document, name).is_some() {
        return Err(McpConfigWriteError::new(
            McpConfigWriteReason::NameTaken,
            &document.path,
            &format!("{} already defines MCP server \"{name}\"", document.path),
        )
        .with_server(name));
    }
    insert_mcp_server_entry(&mut document.document, name, entry, index);
    Ok((true, ()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::mcp_config_values::ConfigValue;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn document_with(servers: Vec<(&str, ConfigValue)>) -> McpConfigDocument {
        McpConfigDocument {
            document: object(vec![("mcpServers", object(servers))]),
            exists: true,
            path: "/agent/mcp.json".to_string(),
        }
    }

    #[test]
    fn reasons_and_modes_match_the_source() {
        assert_eq!(McpConfigWriteReason::Unparsable.as_str(), "unparsable");
        assert_eq!(McpConfigWriteReason::InvalidShape.as_str(), "invalid-shape");
        assert_eq!(
            McpConfigWriteReason::ServerMissing.as_str(),
            "server-missing"
        );
        assert_eq!(McpConfigWriteReason::NameTaken.as_str(), "name-taken");
        assert_eq!(McpConfigWriteReason::LinkDangling.as_str(), "link-dangling");
        assert_eq!(McpConfigWriteReason::LinkOutside.as_str(), "link-outside");
        assert_eq!(McpConfigWriteReason::NotAFile.as_str(), "not-a-file");
        assert_eq!(McpConfigWriteReason::TooLarge.as_str(), "too-large");
        assert_eq!(McpConfigWriteReason::Locked.as_str(), "locked");
        assert_eq!(McpConfigWriteReason::Unreadable.as_str(), "unreadable");
        assert_eq!(global_mode(Some(0o644)), 0o600);
        assert_eq!(project_mode(None), 0o644);
        assert_eq!(project_mode(Some(0o640)), 0o640);
        assert_eq!(GLOBAL_DIR_MODE, 0o700);
        assert_eq!(MAX_LINK_HOPS, 40);
    }

    #[test]
    fn a_patch_removes_the_defaults_unless_it_is_an_override() {
        let mut entry = object(vec![
            ("command", text("npx")),
            ("enabled", ConfigValue::Bool(false)),
        ]);
        assert!(patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: Some(true),
                exposure: None
            }
        ));
        assert_eq!(entry.get("enabled"), None, "enabled: true deletes the key");

        let mut entry = object(vec![("command", text("npx"))]);
        assert!(!patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: Some(true),
                exposure: None
            }
        ));
        assert!(!patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: None,
                exposure: Some("codemode".to_string())
            }
        ));
        assert_eq!(entry.get("enabled"), None);

        let mut entry = object(vec![("command", text("npx"))]);
        assert!(patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: None,
                exposure: Some("direct".to_string())
            }
        ));
        assert_eq!(
            entry.get("exposure").and_then(|value| value.as_str()),
            Some("direct")
        );

        // An override keeps the defaults written: they replace the global server's values.
        let mut entry = object(vec![]);
        assert!(patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: Some(true),
                exposure: None
            }
        ));
        assert_eq!(entry.get("enabled"), Some(&ConfigValue::Bool(true)));
        assert!(patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: None,
                exposure: Some("codemode".to_string())
            }
        ));
        assert_eq!(
            entry.get("exposure").and_then(|value| value.as_str()),
            Some("codemode")
        );
    }

    #[test]
    fn an_entry_is_inserted_last_or_where_a_removal_took_it_from() {
        let mut document = object(vec![(
            "mcpServers",
            object(vec![("a", object(vec![("command", text("one"))]))]),
        )]);
        insert_mcp_server_entry(
            &mut document,
            "b",
            object(vec![("command", text("two"))]),
            None,
        );
        let names: Vec<String> = document
            .get("mcpServers")
            .unwrap()
            .entries()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(names, vec!["a".to_string(), "b".to_string()]);

        insert_mcp_server_entry(
            &mut document,
            "c",
            object(vec![("command", text("three"))]),
            Some(0),
        );
        let names: Vec<String> = document
            .get("mcpServers")
            .unwrap()
            .entries()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(
            names,
            vec!["c".to_string(), "a".to_string(), "b".to_string()]
        );

        insert_mcp_server_entry(&mut document, "d", object(vec![]), Some(99));
        assert_eq!(document.get("mcpServers").unwrap().entries().len(), 4);

        // A document without `mcpServers` gets the object.
        let mut empty = object(vec![]);
        insert_mcp_server_entry(&mut empty, "a", object(vec![]), None);
        assert_eq!(empty.get("mcpServers").unwrap().entries().len(), 1);
    }

    #[test]
    fn a_document_is_written_back_with_its_own_indentation() {
        let stringify = |document: &ConfigValue, indent: &str| {
            format!("{indent}{{{}}}", document.entries().len())
        };
        assert_eq!(
            serialize_mcp_config(&object(vec![]), Some("{\n\t\"a\": 1\n}"), &stringify),
            "\t{0}\n"
        );
        assert_eq!(
            serialize_mcp_config(&object(vec![]), Some("{\n    \"a\": 1\n}"), &stringify),
            "    {0}\n"
        );
        assert_eq!(
            serialize_mcp_config(&object(vec![]), None, &stringify),
            "  {0}\n",
            "a file without indentation is written with two spaces"
        );
        assert_eq!(
            serialize_mcp_config(&object(vec![]), Some("{}"), &stringify),
            "  {0}\n"
        );
    }

    #[test]
    fn a_document_must_be_an_object_with_an_mcp_servers_object() {
        let parse = |text: &str| -> Result<ConfigValue, String> {
            match text {
                "{}" => Ok(object(vec![])),
                "{\"mcpServers\":{}}" => Ok(object(vec![("mcpServers", object(vec![]))])),
                "{\"mcpServers\":[]}" => {
                    Ok(object(vec![("mcpServers", ConfigValue::Array(vec![]))]))
                }
                "[]" => Ok(ConfigValue::Array(vec![])),
                _ => Err("Unexpected token in JSON".to_string()),
            }
        };
        assert_eq!(
            parse_mcp_config_document(None, "/agent/mcp.json", &parse),
            Ok(object(vec![])),
            "a missing file is an empty document"
        );
        assert!(parse_mcp_config_document(Some("{}"), "/agent/mcp.json", &parse).is_ok());
        let error = parse_mcp_config_document(Some("nope"), "/agent/mcp.json", &parse).unwrap_err();
        assert_eq!(error.reason, McpConfigWriteReason::Unparsable);
        assert_eq!(error.message, "/agent/mcp.json: Unexpected token in JSON");
        assert_eq!(error.path, "/agent/mcp.json");
        assert_eq!(
            parse_mcp_config_document(Some("[]"), "/agent/mcp.json", &parse)
                .unwrap_err()
                .reason,
            McpConfigWriteReason::InvalidShape
        );
        assert_eq!(
            parse_mcp_config_document(Some("{\"mcpServers\":[]}"), "/agent/mcp.json", &parse)
                .unwrap_err()
                .message,
            "/agent/mcp.json: expected an object with an \"mcpServers\" object"
        );
    }

    #[test]
    fn the_global_target_follows_a_dangling_link_by_hand() {
        let fs = GlobalTargetFileSystem {
            realpath: &|path: &str| {
                if path == "/agent/mcp.json" {
                    Err("ENOENT".to_string())
                } else {
                    Ok(path.to_string())
                }
            },
            is_symbolic_link: &|path: &str| path == "/agent/mcp.json",
            readlink: &|_| Ok("/shared/mcp.json".to_string()),
            error_code: &|error: &str| {
                if error == "ENOENT" {
                    Some("ENOENT".to_string())
                } else {
                    None
                }
            },
            error_message: &|error: &str| error.to_string(),
            resolve_path: &|from: &str, to: &str| {
                if to.starts_with('/') {
                    to.to_string()
                } else {
                    format!("{}/{}", from.trim_end_matches('/'), to)
                }
            },
            dirname: &|path: &str| {
                path.rsplit_once('/')
                    .map(|(dir, _)| dir.to_string())
                    .unwrap_or_else(|| "/".to_string())
            },
            basename: &|path: &str| {
                path.rsplit_once('/')
                    .map(|(_, name)| name.to_string())
                    .unwrap_or_else(|| path.to_string())
            },
            join: &|dir: &str, name: &str| format!("{}/{}", dir.trim_end_matches('/'), name),
        };
        let resolved = resolve_global_target("/agent", &fs).unwrap();
        assert_eq!(resolved.path, "/agent/mcp.json");
        assert_eq!(resolved.real_path, "/shared/mcp.json");
        assert_eq!(resolved.max_bytes, None);
        assert_eq!((resolved.mode)(None), 0o600);
        assert_eq!(resolved.dir_mode, Some(0o700));
    }

    #[test]
    fn a_switch_writes_each_names_own_outcome() {
        let mut document = document_with(vec![
            ("docs", object(vec![("command", text("npx"))])),
            (
                "chrome",
                object(vec![("enabled", ConfigValue::Bool(false))]),
            ),
            ("text", text("npx")),
        ]);
        let refuse = |name: &str, _entry: &ConfigValue| -> Option<&'static str> {
            if name == "chrome" {
                Some("read-only")
            } else {
                None
            }
        };
        let (changed, outcomes) = set_mcp_servers_enabled(
            &mut document,
            &[
                "docs".to_string(),
                "chrome".to_string(),
                "text".to_string(),
                "gone".to_string(),
                "docs".to_string(),
            ],
            true,
            Some(&refuse),
        )
        .unwrap();
        assert!(
            !changed,
            "enabled: true deletes a key that is not there: nothing changed"
        );
        assert_eq!(outcomes.len(), 4, "a name is handled once");
        assert_eq!(outcomes[0].outcome, "unchanged");
        assert_eq!(outcomes[1].outcome, "refused");
        assert_eq!(outcomes[1].reason, Some("read-only"));
        assert_eq!(outcomes[2].outcome, "not-an-object");
        assert_eq!(outcomes[3].outcome, "missing");
        assert_eq!(outcomes[3].name, "gone");
        let docs = own_server_entry(&document.document, "docs").unwrap();
        assert_eq!(docs.get("enabled"), None, "enabled: true deletes the key");
        let chrome = own_server_entry(&document.document, "chrome").unwrap();
        assert_eq!(chrome.get("enabled"), Some(&ConfigValue::Bool(false)));
    }

    #[test]
    fn exposure_is_set_and_codemode_removes_it() {
        let mut document = document_with(vec![("docs", object(vec![("command", text("npx"))]))]);
        let (changed, outcome) = set_mcp_server_exposure(&mut document, "docs", "direct");
        assert!(changed);
        assert_eq!(outcome.outcome, "changed");
        assert_eq!(
            own_server_entry(&document.document, "docs")
                .unwrap()
                .get("exposure")
                .and_then(|value| value.as_str()),
            Some("direct")
        );
        let (changed, outcome) = set_mcp_server_exposure(&mut document, "docs", "codemode");
        assert!(changed);
        assert_eq!(outcome.outcome, "changed");
        assert_eq!(
            own_server_entry(&document.document, "docs")
                .unwrap()
                .get("exposure"),
            None
        );
        let (changed, outcome) = set_mcp_server_exposure(&mut document, "gone", "direct");
        assert!(!changed);
        assert_eq!(outcome.outcome, "missing");
    }

    #[test]
    fn a_project_switch_creates_an_override_or_refuses_a_full_entry() {
        let mut document = McpConfigDocument {
            document: object(vec![("mcpServers", object(vec![]))]),
            exists: true,
            path: "/repo/.pi/mcp.json".to_string(),
        };
        let (changed, outcome) =
            set_mcp_server_enabled_in_project(&mut document, "docs", false).unwrap();
        assert!(changed);
        assert_eq!(outcome.outcome, "changed");
        let entry = own_server_entry(&document.document, "docs").unwrap();
        assert_eq!(entry.get("enabled"), Some(&ConfigValue::Bool(false)));

        let mut document = document_with(vec![("docs", object(vec![("command", text("npx"))]))]);
        document.path = "/repo/.pi/mcp.json".to_string();
        let error = set_mcp_server_enabled_in_project(&mut document, "docs", false).unwrap_err();
        assert_eq!(error.reason, McpConfigWriteReason::NameTaken);
        assert_eq!(error.server_name.as_deref(), Some("docs"));
        assert_eq!(
            error.message,
            "/repo/.pi/mcp.json already defines MCP server \"docs\""
        );
    }

    #[test]
    fn a_removal_keeps_where_the_entry_stood() {
        let mut document = document_with(vec![
            ("a", object(vec![])),
            ("b", object(vec![("command", text("npx"))])),
        ]);
        let (changed, removed) = remove_mcp_server(&mut document, "b").unwrap();
        assert!(changed);
        assert_eq!(removed.index, 1);
        assert_eq!(removed.entry, object(vec![("command", text("npx"))]));
        assert_eq!(document.servers().unwrap().len(), 1);
        let error = remove_mcp_server(&mut document, "b").unwrap_err();
        assert_eq!(error.reason, McpConfigWriteReason::ServerMissing);
        assert_eq!(
            error.message,
            "/agent/mcp.json does not define MCP server \"b\""
        );
    }

    #[test]
    fn an_insert_refuses_a_taken_name_and_puts_a_removed_entry_back() {
        let mut document = document_with(vec![("a", object(vec![])), ("b", object(vec![]))]);
        let error = insert_mcp_server(&mut document, "a", object(vec![]), None).unwrap_err();
        assert_eq!(error.reason, McpConfigWriteReason::NameTaken);
        let (changed, _) = insert_mcp_server(&mut document, "c", object(vec![]), Some(1)).unwrap();
        assert!(changed);
        let names: Vec<String> = document
            .servers()
            .unwrap()
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        assert_eq!(
            names,
            vec!["a".to_string(), "c".to_string(), "b".to_string()]
        );
    }
}


#[cfg(test)]
mod mcp_config_file_depth_tests {
    use super::*;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
    }

    #[test]
    fn a_patch_removes_only_defaults_from_full_entries() {
        let mut entry = object(vec![
            ("command", text("npx")),
            ("enabled", ConfigValue::Bool(false)),
            ("exposure", text("direct")),
        ]);
        assert!(patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: Some(true),
                exposure: Some("codemode".to_string()),
            }
        ));
        assert!(entry.get("enabled").is_none());
        assert!(entry.get("exposure").is_none());
        assert!(!patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: Some(true),
                exposure: Some("codemode".to_string()),
            }
        ));
    }

    #[test]
    fn an_override_keeps_explicit_defaults() {
        let mut entry = object(vec![("enabled", ConfigValue::Bool(false))]);
        assert!(patch_mcp_server_entry(
            &mut entry,
            &McpServerConfigPatch {
                enabled: Some(true),
                exposure: Some("codemode".to_string()),
            }
        ));
        assert_eq!(entry.get("enabled"), Some(&ConfigValue::Bool(true)));
        assert_eq!(entry.get("exposure"), Some(&text("codemode")));
    }

    #[test]
    fn inserting_at_an_old_index_restores_the_order() {
        let mut document = object(vec![
            (
                "mcpServers",
                object(vec![("a", object(vec![])), ("b", object(vec![]))]),
            ),
        ]);
        insert_mcp_server_entry(&mut document, "c", object(vec![]), Some(1));
        let names: Vec<&str> = document
            .get("mcpServers")
            .unwrap()
            .as_object()
            .unwrap()
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        assert_eq!(names, vec!["a", "c", "b"]);
    }

    #[test]
    fn serialization_keeps_the_first_indentation_and_trailing_newline() {
        let document = object(vec![("mcpServers", object(vec![]))]);
        let rendered = serialize_mcp_config(&document, Some("{\n    \"a\": 1\n}\n"), &|_, indent| {
            format!("indent={indent}")
        });
        assert_eq!(rendered, "indent=    \n");
        let default_render = serialize_mcp_config(&document, None, &|_, indent| indent.to_string());
        assert_eq!(default_render, "  \n");
    }

    #[test]
    fn an_unparsable_document_reports_the_parser_error_without_quoting_the_file() {
        let error = parse_mcp_config_document(
            Some("secret json"),
            "/agent/mcp.json",
            &|_| Err("invalid token".to_string()),
        )
        .unwrap_err();
        assert_eq!(error.reason, McpConfigWriteReason::Unparsable);
        assert_eq!(error.message, "/agent/mcp.json: invalid token");
        let error = parse_mcp_config_document(
            Some("{}"),
            "/agent/mcp.json",
            &|_| Ok(object(vec![("mcpServers", ConfigValue::Bool(true))])),
        )
        .unwrap_err();
        assert_eq!(error.reason, McpConfigWriteReason::InvalidShape);
    }
}

/// `isMcpConfigWriteError`: the write-error brand check. In Rust the brand
/// is the type; this is the predicate over a possibly-branded error.
pub fn is_mcp_config_write_error(error: Option<&McpConfigWriteError>) -> bool {
    error.is_some()
}

