//! Translated from pi-web `lib/mcp-command.ts`: who owns `/mcp`, decided the same way on
//! the server and in the browser.
//!
//! The SDK loads pi's built-in MCP extension under the extension path `builtin:mcp`, and
//! every command and tool it registers carries that path as its `sourceInfo.path`;
//! `get_commands` hands the same field to the browser. A third-party extension that
//! registers `/mcp` replaces the built-in one outright (the SDK drops a replaceable
//! built-in that shares a command name), so the two never appear side by side. When
//! several extensions register `/mcp`, pi names them `mcp:1`, `mcp:2`, … and none answers
//! `/mcp` any more: pi looks a command up by that exact name, so a bare `/mcp` then runs
//! no handler and reaches the model as text.

pub const MODULE: &str = "lib/mcp-command.ts";

/// The `sourceInfo.path` of everything pi's built-in MCP extension registers.
pub const MCP_EXTENSION_PATH: &str = "builtin:mcp";

pub const MCP_COMMAND_NAME: &str = "mcp";

/// The fields of a command entry (`pi.getCommands()`, `get_commands`) this module reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpCommandCandidate {
    pub name: String,
    pub source: Option<String>,
    pub source_info: Option<SourceInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceInfo {
    pub path: Option<String>,
}

impl McpCommandCandidate {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            source: None,
            source_info: None,
        }
    }

    pub fn with_source(mut self, source: &str) -> Self {
        self.source = Some(source.to_string());
        self
    }

    pub fn with_path(mut self, path: &str) -> Self {
        self.source_info = Some(SourceInfo {
            path: Some(path.to_string()),
        });
        self
    }

    pub fn source_path(&self) -> Option<&str> {
        self.source_info
            .as_ref()
            .and_then(|info| info.path.as_deref())
    }
}

/// Whether a command is the built-in MCP extension's `/mcp`.
pub fn is_builtin_mcp_command(command: &McpCommandCandidate) -> bool {
    command.name == MCP_COMMAND_NAME && command.source_path() == Some(MCP_EXTENSION_PATH)
}

/// `^mcp:\d+$`.
pub fn is_renamed_mcp_command(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("mcp:") else {
        return false;
    };
    !rest.is_empty() && rest.chars().all(|character| character.is_ascii_digit())
}

/// Whether an extension registered `/mcp`: the one command named `mcp`, or one of several
/// that pi renamed `mcp:<n>`. Any of them means the built-in MCP extension was dropped, so
/// the MCP host reports the first one's path as the owner. Prompt templates are not
/// extension commands, though `get_commands` and `pi.getCommands()` list them too
/// (`source: "prompt"`); skills are listed as `skill:<name>` and never match.
pub fn is_mcp_extension_command(command: &McpCommandCandidate) -> bool {
    if command.source.as_deref() == Some("prompt") {
        return false;
    }
    command.name == MCP_COMMAND_NAME || is_renamed_mcp_command(&command.name)
}

/// What the MCP host does before a prompt sent while no run is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptPreparation {
    /// Register, then wait for servers still connecting.
    Wait,
    /// Register, but do not wait: `/mcp login docs` as a session's first message.
    Register,
    /// Nothing: another extension's command needs no MCP server.
    None,
}

impl PromptPreparation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wait => "wait",
            Self::Register => "register",
            Self::None => "none",
        }
    }
}

/// What the MCP host does before a prompt sent while no run is going, given the session's
/// extension commands (`getRegisteredCommands()`, by invocation name). pi runs an extension
/// command at the very start of `prompt()` and starts no run for it, so another extension's
/// command needs no MCP server: `None`. The built-in `/mcp` acts on the servers the host
/// registered, which it registers only before prompts, so `/mcp login docs` as a session's
/// first message needs them registered, but not connected: `Register`. Anything else may
/// start a run: register, then wait for servers still connecting, `Wait`. The name is read
/// as pi reads it: everything after the leading `/` up to the first space. A prompt template
/// or a skill (`/skill:name`) is no extension command and starts a run.
pub fn mcp_prompt_preparation(
    message: &str,
    commands: &[McpCommandCandidate],
) -> PromptPreparation {
    let Some(rest) = message.strip_prefix('/') else {
        return PromptPreparation::Wait;
    };
    let name = match rest.find(' ') {
        Some(space) => &rest[..space],
        None => rest,
    };
    let Some(command) = commands.iter().find(|candidate| candidate.name == name) else {
        return PromptPreparation::Wait;
    };
    if is_builtin_mcp_command(command) {
        PromptPreparation::Register
    } else {
        PromptPreparation::None
    }
}

/// Whether a composer message is `/mcp` alone, with no subcommand.
pub fn is_bare_mcp_command(message: &str) -> bool {
    message.trim() == format!("/{MCP_COMMAND_NAME}")
}

/// Whether a bare `/mcp` opens Settings › MCP instead of being sent, given the session's
/// command list: when its `/mcp` is the built-in one, or when nothing answers to `/mcp` at
/// all (MCP turned off, `-builtin:mcp`, a Chat-only session, or several extensions'
/// `mcp:1`, `mcp:2`, which pi never runs for a bare `/mcp`). Another extension's `/mcp`, and
/// a prompt template named `mcp` (pi expands it when no extension command has the name),
/// keep the message, which is sent as before.
pub fn bare_mcp_opens_settings(commands: &[McpCommandCandidate]) -> bool {
    if commands.iter().any(is_builtin_mcp_command) {
        return true;
    }
    !commands
        .iter()
        .any(|command| command.name == MCP_COMMAND_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_builtin_is_the_one_under_builtin_mcp() {
        assert_eq!(MCP_EXTENSION_PATH, "builtin:mcp");
        assert_eq!(MCP_COMMAND_NAME, "mcp");
        assert!(is_builtin_mcp_command(
            &McpCommandCandidate::new("mcp").with_path("builtin:mcp")
        ));
        assert!(!is_builtin_mcp_command(
            &McpCommandCandidate::new("mcp").with_path("/ext/mcp.js")
        ));
        assert!(!is_builtin_mcp_command(
            &McpCommandCandidate::new("mcp:1").with_path("builtin:mcp")
        ));
    }

    #[test]
    fn a_prompt_template_or_skill_is_no_extension_command() {
        assert!(is_mcp_extension_command(&McpCommandCandidate::new("mcp")));
        assert!(is_mcp_extension_command(&McpCommandCandidate::new("mcp:1")));
        assert!(is_mcp_extension_command(&McpCommandCandidate::new(
            "mcp:12"
        )));
        assert!(!is_mcp_extension_command(&McpCommandCandidate::new("mcp:")));
        assert!(!is_mcp_extension_command(&McpCommandCandidate::new(
            "mcp:x"
        )));
        assert!(!is_mcp_extension_command(
            &McpCommandCandidate::new("mcp").with_source("prompt")
        ));
        assert!(!is_mcp_extension_command(&McpCommandCandidate::new(
            "skill:mcp"
        )));
    }

    #[test]
    fn a_prompt_is_prepared_by_its_leading_command() {
        let commands = vec![
            McpCommandCandidate::new("mcp").with_path("builtin:mcp"),
            McpCommandCandidate::new("other").with_path("/ext/other.js"),
        ];
        assert_eq!(
            mcp_prompt_preparation("hello", &commands),
            PromptPreparation::Wait
        );
        assert_eq!(
            mcp_prompt_preparation("", &commands),
            PromptPreparation::Wait
        );
        assert_eq!(
            mcp_prompt_preparation("/mcp login docs", &commands),
            PromptPreparation::Register
        );
        assert_eq!(
            mcp_prompt_preparation("/mcp", &commands),
            PromptPreparation::Register
        );
        assert_eq!(
            mcp_prompt_preparation("/other", &commands),
            PromptPreparation::None
        );
        // A name read up to the first space; a template and a skill start a run.
        assert_eq!(
            mcp_prompt_preparation("/mcpx y", &commands),
            PromptPreparation::Wait
        );
        assert_eq!(
            mcp_prompt_preparation("/skill:mcp", &commands),
            PromptPreparation::Wait
        );
        assert_eq!(
            mcp_prompt_preparation(" /mcp", &commands),
            PromptPreparation::Wait,
            "only a leading slash names a command"
        );
    }

    #[test]
    fn a_bare_mcp_is_exactly_the_command() {
        assert!(is_bare_mcp_command("/mcp"));
        assert!(is_bare_mcp_command("  /mcp  "));
        assert!(!is_bare_mcp_command("/mcp login"));
        assert!(!is_bare_mcp_command("/mcp:1"));
        assert!(!is_bare_mcp_command("mcp"));
    }

    #[test]
    fn a_bare_mcp_opens_settings_for_the_builtin_or_for_nobody() {
        assert!(bare_mcp_opens_settings(&[
            McpCommandCandidate::new("mcp").with_path("builtin:mcp")
        ]));
        assert!(bare_mcp_opens_settings(&[]));
        // A prompt template named mcp keeps the message.
        assert!(!bare_mcp_opens_settings(&[
            McpCommandCandidate::new("mcp").with_source("prompt")
        ]));
        // Another extension's /mcp keeps the message.
        assert!(!bare_mcp_opens_settings(&[
            McpCommandCandidate::new("mcp").with_path("/ext/mcp.js")
        ]));
        // Several renamed ones: pi runs none for a bare /mcp, so Settings opens.
        assert!(bare_mcp_opens_settings(&[
            McpCommandCandidate::new("mcp:1").with_path("/ext/a.js"),
            McpCommandCandidate::new("mcp:2").with_path("/ext/b.js"),
        ]));
        assert_eq!(PromptPreparation::None.as_str(), "none");
    }
}
