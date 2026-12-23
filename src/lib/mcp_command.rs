//! Translated from pi-web lib/mcp-command.ts.

pub const MCP_EXTENSION_PATH: &str = "builtin:mcp";
pub const MCP_COMMAND_NAME: &str = "mcp";

#[derive(Clone, Debug, PartialEq)]
pub struct McpCommandCandidate {
    pub name: String,
    pub source: Option<String>,
    pub source_path: Option<String>,
}

pub fn is_builtin_mcp_command(command: &McpCommandCandidate) -> bool {
    command.name == MCP_COMMAND_NAME && command.source_path.as_deref() == Some(MCP_EXTENSION_PATH)
}

pub fn is_mcp_extension_command(command: &McpCommandCandidate) -> bool {
    if command.source.as_deref() == Some("prompt") {
        return false;
    }
    if command.name == MCP_COMMAND_NAME {
        return true;
    }
    command.name.strip_prefix("mcp:").is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpPromptPreparation {
    Wait,
    Register,
    None,
}

pub fn mcp_prompt_preparation(message: &str, commands: &[McpCommandCandidate]) -> McpPromptPreparation {
    if !message.starts_with('/') {
        return McpPromptPreparation::Wait;
    }
    let name = message[1..].split(' ').next().unwrap_or("");
    let Some(command) = commands.iter().find(|candidate| candidate.name == name) else {
        return McpPromptPreparation::Wait;
    };
    if is_builtin_mcp_command(command) {
        McpPromptPreparation::Register
    } else {
        McpPromptPreparation::None
    }
}

pub fn is_bare_mcp_command(message: &str) -> bool {
    message.trim() == "/mcp"
}

pub fn bare_mcp_opens_settings(commands: &[McpCommandCandidate]) -> bool {
    if commands.iter().any(is_builtin_mcp_command) {
        return true;
    }
    !commands.iter().any(|command| command.name == MCP_COMMAND_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_matches_source() {
        let builtin = McpCommandCandidate {
            name: "mcp".into(),
            source: None,
            source_path: Some(MCP_EXTENSION_PATH.into()),
        };
        assert!(is_builtin_mcp_command(&builtin));
        assert_eq!(mcp_prompt_preparation("/mcp login", &[builtin.clone()]), McpPromptPreparation::Register);
        assert!(bare_mcp_opens_settings(&[builtin]));
        assert!(is_bare_mcp_command(" /mcp "));
    }
}
