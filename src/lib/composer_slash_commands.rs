//! Translated from pi-web lib/composer-slash-commands.ts.

#[derive(Clone, Debug)]
pub struct BuiltinSlashCommand {
    pub name: &'static str,
    pub description_key: &'static str,
    pub available_while_streaming: bool,
}

pub const BUILTIN_SLASH_COMMANDS: &[BuiltinSlashCommand] = &[
    BuiltinSlashCommand { name: "compact", description_key: "chat.commandCompact", available_while_streaming: false },
    BuiltinSlashCommand { name: "auto-compact", description_key: "chat.commandAutoCompact", available_while_streaming: false },
    BuiltinSlashCommand { name: "reload", description_key: "chat.commandReload", available_while_streaming: false },
    BuiltinSlashCommand { name: "name", description_key: "chat.commandName", available_while_streaming: false },
    BuiltinSlashCommand { name: "session", description_key: "chat.commandSession", available_while_streaming: true },
    BuiltinSlashCommand { name: "copy", description_key: "chat.commandCopy", available_while_streaming: true },
    BuiltinSlashCommand { name: "clone", description_key: "chat.commandClone", available_while_streaming: false },
    BuiltinSlashCommand { name: "side", description_key: "chat.commandSide", available_while_streaming: true },
];

pub fn get_builtin_slash_command(message: &str) -> Option<&'static BuiltinSlashCommand> {
    let trimmed = message.trim();
    let rest = trimmed.strip_prefix('/')?;
    let name = rest.split_whitespace().next()?;
    if rest.len() > name.len() && !rest[name.len()..].starts_with(char::is_whitespace) {
        return None;
    }
    BUILTIN_SLASH_COMMANDS.iter().find(|c| c.name == name)
}

pub fn can_run_builtin_while_streaming(message: &str) -> bool {
    get_builtin_slash_command(message).is_some_and(|c| c.available_while_streaming)
}

pub fn is_exact_slash_command(message: &str, name: &str) -> bool {
    message.trim() == format!("/{name}")
}

pub fn submits_slash_command_on_enter(message: &str, command: &BuiltinSlashCommand, is_streaming: bool) -> bool {
    is_exact_slash_command(message, command.name)
        && (!is_streaming || command.available_while_streaming)
}

pub const SLASH_SOURCES: [&str; 4] = ["builtin", "extension", "prompt", "skill"];

pub fn slash_source_order(source: &str) -> usize {
    SLASH_SOURCES.iter().position(|s| *s == source).unwrap_or(usize::MAX)
}

pub fn slash_match_rank(name: &str, source: &str, query: &str) -> i32 {
    let name = name.to_lowercase();
    let bare = if source == "skill" {
        name.strip_prefix("skill:").unwrap_or(&name).to_string()
    } else {
        name.clone()
    };
    if bare == query || name == query {
        0
    } else if bare.starts_with(query) || name.starts_with(query) {
        1
    } else if name.contains(query) {
        2
    } else {
        3
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slash_matches_source() {
        assert_eq!(get_builtin_slash_command("/copy").unwrap().name, "copy");
        assert!(can_run_builtin_while_streaming("/session"));
        assert!(!can_run_builtin_while_streaming("/compact"));
        assert_eq!(slash_match_rank("skill:copy-text", "skill", "copy"), 1);
        assert_eq!(slash_match_rank("copy", "builtin", "copy"), 0);
    }
}
