//! Translated from pi-web lib/composer-slash-commands.ts.
//!
//! pi-web's built-in slash commands, when they run, and the palette's
//! filtering, grouping and ordering of every command it offers.

use crate::lib::mcp_command::{
    is_bare_mcp_command, is_builtin_mcp_command, McpCommandCandidate,
};
#[cfg(test)]
use crate::lib::mcp_command::MCP_EXTENSION_PATH;

/// `Intl.Collator(undefined, { numeric: true, sensitivity: "base" })`: case-
/// insensitive comparison that orders digit runs numerically.
pub struct TextCollator;

impl TextCollator {
    pub fn compare(left: &str, right: &str) -> std::cmp::Ordering {
        let left = left.to_lowercase();
        let right = right.to_lowercase();
        let mut left_chars = left.chars().peekable();
        let mut right_chars = right.chars().peekable();
        loop {
            match (left_chars.peek().copied(), right_chars.peek().copied()) {
                (None, None) => return std::cmp::Ordering::Equal,
                (None, Some(_)) => return std::cmp::Ordering::Less,
                (Some(_), None) => return std::cmp::Ordering::Greater,
                (Some(left_char), Some(right_char)) => {
                    if left_char.is_ascii_digit() && right_char.is_ascii_digit() {
                        let mut left_number = String::new();
                        while let Some(character) = left_chars.peek().copied() {
                            if !character.is_ascii_digit() {
                                break;
                            }
                            left_number.push(character);
                            left_chars.next();
                        }
                        let mut right_number = String::new();
                        while let Some(character) = right_chars.peek().copied() {
                            if !character.is_ascii_digit() {
                                break;
                            }
                            right_number.push(character);
                            right_chars.next();
                        }
                        let left_value = left_number.trim_start_matches('0');
                        let right_value = right_number.trim_start_matches('0');
                        let left_key = (left_value.len(), left_value);
                        let right_key = (right_value.len(), right_value);
                        match left_key.cmp(&right_key) {
                            std::cmp::Ordering::Equal => {}
                            ordering => return ordering,
                        }
                    } else {
                        match left_char.cmp(&right_char) {
                            std::cmp::Ordering::Equal => {
                                left_chars.next();
                                right_chars.next();
                            }
                            ordering => return ordering,
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SlashCommandSource {
    Builtin,
    Extension,
    Prompt,
    Skill,
}

impl SlashCommandSource {
    pub fn id(self) -> &'static str {
        match self {
            Self::Builtin => "builtin",
            Self::Extension => "extension",
            Self::Prompt => "prompt",
            Self::Skill => "skill",
        }
    }

    pub fn group_label_key(self) -> &'static str {
        match self {
            Self::Builtin => "chat.builtIn",
            Self::Extension => "chat.extensions",
            Self::Prompt => "chat.prompts",
            Self::Skill => "chat.skills",
        }
    }

    pub fn order(self) -> u8 {
        match self {
            Self::Builtin => 0,
            Self::Extension => 1,
            Self::Prompt => 2,
            Self::Skill => 3,
        }
    }
}

pub const SLASH_SOURCES: [SlashCommandSource; 4] = [
    SlashCommandSource::Builtin,
    SlashCommandSource::Extension,
    SlashCommandSource::Prompt,
    SlashCommandSource::Skill,
];

#[derive(Clone, Debug, PartialEq)]
pub struct SlashCommandPaletteItem {
    pub name: String,
    /// A message key for built-ins, plain text for extension commands.
    pub description: String,
    pub source: SlashCommandSource,
    pub available_while_streaming: bool,
    /// `sourceInfo.path`, used to recognise pi's built-in `/mcp`.
    pub source_info_path: Option<String>,
}

impl SlashCommandPaletteItem {
    pub fn builtin(name: &str, description: &str, available_while_streaming: bool) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            source: SlashCommandSource::Builtin,
            available_while_streaming,
            source_info_path: None,
        }
    }

    fn mcp_candidate(&self) -> McpCommandCandidate {
        let mut candidate = McpCommandCandidate::new(&self.name).with_source(self.source.id());
        if let Some(path) = &self.source_info_path {
            candidate = candidate.with_path(path);
        }
        candidate
    }

    pub fn description_or_empty(&self) -> &str {
        &self.description
    }
}

/// `BUILTIN_SLASH_COMMANDS`, in palette order.
pub fn builtin_slash_commands() -> Vec<SlashCommandPaletteItem> {
    vec![
        SlashCommandPaletteItem::builtin("compact", "chat.commandCompact", false),
        SlashCommandPaletteItem::builtin("auto-compact", "chat.commandAutoCompact", false),
        SlashCommandPaletteItem::builtin("reload", "chat.commandReload", false),
        SlashCommandPaletteItem::builtin("name", "chat.commandName", false),
        SlashCommandPaletteItem::builtin("session", "chat.commandSession", true),
        SlashCommandPaletteItem::builtin("copy", "chat.commandCopy", true),
        SlashCommandPaletteItem::builtin("clone", "chat.commandClone", false),
        // A side chat must be offered mid-stream (ADR 0007).
        SlashCommandPaletteItem::builtin("side", "chat.commandSide", true),
    ]
}

/// `getBuiltinSlashCommand`: `^\/([^\s]+)(?:\s|$)` over the trimmed message.
pub fn get_builtin_slash_command(message: &str) -> Option<SlashCommandPaletteItem> {
    let trimmed = message.trim();
    let rest = trimmed.strip_prefix('/')?;
    let name_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let name = &rest[..name_end];
    if name.is_empty() {
        return None;
    }
    builtin_slash_commands()
        .into_iter()
        .find(|command| command.name == name)
}

/// `canRunBuiltinSlashCommandWhileStreaming`.
pub fn can_run_builtin_slash_command_while_streaming(message: &str) -> bool {
    get_builtin_slash_command(message)
        .map(|command| command.available_while_streaming)
        .unwrap_or(false)
}


/// Compatibility name for `canRunBuiltinSlashCommandWhileStreaming`.
pub fn can_run_builtin_while_streaming(message: &str) -> bool {
    can_run_builtin_slash_command_while_streaming(message)
}

/// `offersBuiltinSlashCommandWhileStreaming`: a stream-capable built-in, or a
/// bare `/mcp`.
pub fn offers_builtin_slash_command_while_streaming(message: &str) -> bool {
    can_run_builtin_slash_command_while_streaming(message) || is_bare_mcp_command(message)
}

/// `isExactSlashCommand`: a built-in typed in full.
pub fn is_exact_slash_command(message: &str, command: &SlashCommandPaletteItem) -> bool {
    command.source == SlashCommandSource::Builtin
        && message.trim() == format!("/{}", command.name)
}

/// `submitsSlashCommandOnEnter`: a built-in typed in full (mid-stream only one
/// that may run then), or a bare `/mcp` on pi's built-in `/mcp`.
pub fn submits_slash_command_on_enter(
    message: &str,
    command: &SlashCommandPaletteItem,
    is_streaming: bool,
) -> bool {
    if command.source == SlashCommandSource::Builtin {
        let effective = get_builtin_slash_command(message).unwrap_or_else(|| command.clone());
        return is_exact_slash_command(message, &effective)
            && (!is_streaming || effective.available_while_streaming);
    }
    is_builtin_mcp_command(&command.mcp_candidate()) && is_bare_mcp_command(message)
}

/// `slashMatchRank`: exact name/bare skill name 0, prefix 1, contains 2, else 3.
pub fn slash_match_rank(command: &SlashCommandPaletteItem, query: &str) -> u8 {
    let name = command.name.to_lowercase();
    let bare_name = if command.source == SlashCommandSource::Skill && name.starts_with("skill:") {
        name["skill:".len()..].to_string()
    } else {
        name.clone()
    };
    if bare_name == query || name == query {
        return 0;
    }
    if bare_name.starts_with(query) || name.starts_with(query) {
        return 1;
    }
    if name.contains(query) {
        return 2;
    }
    3
}

/// `getSlashDescription(command, t)`.
pub fn get_slash_description(
    command: &SlashCommandPaletteItem,
    t: &dyn Fn(&str) -> String,
) -> String {
    if command.source == SlashCommandSource::Builtin {
        t(&command.description)
    } else {
        command.description.clone()
    }
}

/// `filterSlashCommands`: name matches win; descriptions are searched only when
/// no name matches.
pub fn filter_slash_commands(
    commands: &[SlashCommandPaletteItem],
    query: &str,
    t: &dyn Fn(&str) -> String,
) -> Vec<SlashCommandPaletteItem> {
    let ranked: Vec<(usize, u8)> = commands
        .iter()
        .enumerate()
        .map(|(index, command)| (index, slash_match_rank(command, query)))
        .collect();
    let by_name: Vec<(usize, u8)> = ranked.iter().filter(|(_, rank)| *rank < 3).cloned().collect();
    let matches: Vec<(usize, u8)> = if !by_name.is_empty() {
        let best = by_name.iter().map(|(_, rank)| *rank).min().unwrap_or(0);
        by_name.into_iter().filter(|(_, rank)| *rank == best).collect()
    } else {
        ranked
            .into_iter()
            .filter(|(index, _)| {
                get_slash_description(&commands[*index], t)
                    .to_lowercase()
                    .contains(query)
            })
            .collect()
    };
    let mut sorted = matches;
    sorted.sort_by(|(left_index, left_rank), (right_index, right_rank)| {
        left_rank
            .cmp(right_rank)
            .then_with(|| {
                commands[*left_index]
                    .source
                    .order()
                    .cmp(&commands[*right_index].source.order())
            })
            .then_with(|| TextCollator::compare(&commands[*left_index].name, &commands[*right_index].name))
    });
    sorted.into_iter().map(|(index, _)| commands[index].clone()).collect()
}

/// `isDormantSkillCommand`: `skill:<name>` whose skill is known dormant.
pub fn is_dormant_skill_command(
    command: &SlashCommandPaletteItem,
    dormancy: &std::collections::HashMap<String, bool>,
) -> bool {
    if command.source != SlashCommandSource::Skill || !command.name.starts_with("skill:") {
        return false;
    }
    dormancy
        .get(&command.name["skill:".len()..])
        .copied()
        .unwrap_or(false)
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlashCommandLayoutItem {
    pub command: SlashCommandPaletteItem,
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlashCommandLayoutGroup {
    pub source: SlashCommandSource,
    pub items: Vec<SlashCommandLayoutItem>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlashCommandLayout {
    pub commands: Vec<SlashCommandPaletteItem>,
    pub groups: Vec<SlashCommandLayoutGroup>,
}

/// `buildSlashCommandLayout`: groups in source order, dormant skills last when
/// no query narrows the list, with a flat command list carrying running indices.
pub fn build_slash_command_layout(
    commands: &[SlashCommandPaletteItem],
    dormancy: &std::collections::HashMap<String, bool>,
    query: &str,
) -> SlashCommandLayout {
    let mut index = 0usize;
    let mut groups = Vec::new();
    for source in SLASH_SOURCES {
        let source_commands: Vec<SlashCommandPaletteItem> = commands
            .iter()
            .filter(|command| command.source == source)
            .cloned()
            .collect();
        let ordered_commands: Vec<SlashCommandPaletteItem> = if source == SlashCommandSource::Skill && query.is_empty() {
            let mut ordered: Vec<SlashCommandPaletteItem> = source_commands
                .iter()
                .filter(|command| !is_dormant_skill_command(command, dormancy))
                .cloned()
                .collect();
            ordered.extend(
                source_commands
                    .iter()
                    .filter(|command| is_dormant_skill_command(command, dormancy))
                    .cloned(),
            );
            ordered
        } else {
            source_commands
        };
        let items: Vec<SlashCommandLayoutItem> = ordered_commands
            .into_iter()
            .map(|command| {
                let item = SlashCommandLayoutItem { command, index };
                index += 1;
                item
            })
            .collect();
        if !items.is_empty() {
            groups.push(SlashCommandLayoutGroup { source, items });
        }
    }
    let flat = groups
        .iter()
        .flat_map(|group| group.items.iter().map(|item| item.command.clone()))
        .collect();
    SlashCommandLayout { commands: flat, groups }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn command(name: &str, source: SlashCommandSource, description: &str) -> SlashCommandPaletteItem {
        SlashCommandPaletteItem {
            name: name.into(),
            description: description.into(),
            source,
            available_while_streaming: false,
            source_info_path: None,
        }
    }

    fn t(key: &str) -> String {
        format!("T:{key}")
    }

    #[test]
    fn builtin_catalogue_matches_source() {
        let commands = builtin_slash_commands();
        let names: Vec<&str> = commands.iter().map(|command| command.name.as_str()).collect();
        assert_eq!(names, vec!["compact", "auto-compact", "reload", "name", "session", "copy", "clone", "side"]);
        let streaming: Vec<&str> = commands
            .iter()
            .filter(|command| command.available_while_streaming)
            .map(|command| command.name.as_str())
            .collect();
        assert_eq!(streaming, vec!["session", "copy", "side"]);
    }

    #[test]
    fn builtin_lookup_requires_a_slash_word() {
        assert_eq!(get_builtin_slash_command("/copy").unwrap().name, "copy");
        assert_eq!(get_builtin_slash_command("  /copy  ").unwrap().name, "copy");
        assert_eq!(get_builtin_slash_command("/copy now").unwrap().name, "copy");
        assert!(get_builtin_slash_command("copy").is_none());
        assert!(get_builtin_slash_command("/").is_none());
        assert!(get_builtin_slash_command("/unknown").is_none());
    }

    #[test]
    fn streaming_capability_matches_the_command() {
        assert!(can_run_builtin_slash_command_while_streaming("/session"));
        assert!(can_run_builtin_slash_command_while_streaming("/session x"));
        assert!(!can_run_builtin_slash_command_while_streaming("/compact"));
        assert!(offers_builtin_slash_command_while_streaming("/mcp"));
        assert!(!offers_builtin_slash_command_while_streaming("/mcp login"));
    }

    #[test]
    fn exact_and_enter_submission() {
        let copy = get_builtin_slash_command("/copy").unwrap();
        assert!(is_exact_slash_command(" /copy ", &copy));
        assert!(!is_exact_slash_command("/copy x", &copy));
        assert!(submits_slash_command_on_enter("/session", &copy, true));
        let compact = get_builtin_slash_command("/compact").unwrap();
        assert!(submits_slash_command_on_enter("/compact", &compact, false));
        assert!(!submits_slash_command_on_enter("/compact", &compact, true));
    }

    #[test]
    fn bare_mcp_on_builtin_mcp_submits_immediately() {
        let mut mcp = command("mcp", SlashCommandSource::Extension, "MCP");
        mcp.source_info_path = Some(MCP_EXTENSION_PATH.into());
        assert!(submits_slash_command_on_enter("/mcp", &mcp, false));
        assert!(!submits_slash_command_on_enter("/mcp login", &mcp, false));
        let mut other = command("mcp", SlashCommandSource::Extension, "Other");
        other.source_info_path = Some("ext:other".into());
        assert!(!submits_slash_command_on_enter("/mcp", &other, false));
    }

    #[test]
    fn rank_matches_names_and_skill_bare_names() {
        let skill = command("skill:copy-text", SlashCommandSource::Skill, "Copies");
        assert_eq!(slash_match_rank(&skill, "copy-text"), 0);
        assert_eq!(slash_match_rank(&skill, "skill:copy-text"), 0);
        assert_eq!(slash_match_rank(&skill, "copy"), 1);
        assert_eq!(slash_match_rank(&skill, "text"), 2);
        assert_eq!(slash_match_rank(&skill, "zzz"), 3);
    }

    #[test]
    fn filtering_prefers_names_then_searches_descriptions() {
        let commands = vec![
            command("copy", SlashCommandSource::Builtin, "chat.commandCopy"),
            command("skill:copy-text", SlashCommandSource::Skill, "Copy things"),
        ];
        let filtered = filter_slash_commands(&commands, "copy", &t);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].name, "copy");
        let by_description = filter_slash_commands(&commands, "things", &t);
        assert_eq!(by_description.len(), 1);
        assert_eq!(by_description[0].name, "skill:copy-text");
    }

    #[test]
    fn filtering_orders_by_rank_source_and_name() {
        let commands = vec![
            command("zeta", SlashCommandSource::Skill, ""),
            command("alpha", SlashCommandSource::Prompt, ""),
            command("alpine", SlashCommandSource::Extension, ""),
            command("alpha2", SlashCommandSource::Extension, ""),
            command("alpha10", SlashCommandSource::Extension, ""),
        ];
        let filtered = filter_slash_commands(&commands, "al", &t);
        let names: Vec<&str> = filtered.iter().map(|command| command.name.as_str()).collect();
        assert_eq!(names, vec!["alpha2", "alpha10", "alpine", "alpha"]);
    }

    #[test]
    fn dormant_skills_are_recognised_by_bare_name() {
        let skill = command("skill:old", SlashCommandSource::Skill, "");
        let mut dormancy = HashMap::new();
        dormancy.insert("old".to_string(), true);
        assert!(is_dormant_skill_command(&skill, &dormancy));
        assert!(!is_dormant_skill_command(&command("old", SlashCommandSource::Skill, ""), &dormancy));
    }

    #[test]
    fn layout_groups_in_source_order_and_puts_dormant_skills_last_without_query() {
        let commands = vec![
            command("skill:live", SlashCommandSource::Skill, ""),
            command("skill:dead", SlashCommandSource::Skill, ""),
            command("ext", SlashCommandSource::Extension, ""),
            command("build", SlashCommandSource::Builtin, ""),
        ];
        let mut dormancy = HashMap::new();
        dormancy.insert("dead".to_string(), true);
        let layout = build_slash_command_layout(&commands, &dormancy, "");
        let sources: Vec<SlashCommandSource> = layout.groups.iter().map(|group| group.source).collect();
        assert_eq!(sources, vec![SlashCommandSource::Builtin, SlashCommandSource::Extension, SlashCommandSource::Skill]);
        let flat: Vec<&str> = layout.commands.iter().map(|command| command.name.as_str()).collect();
        assert_eq!(flat, vec!["build", "ext", "skill:live", "skill:dead"]);
        let indices: Vec<usize> = layout.groups.iter().flat_map(|group| group.items.iter().map(|item| item.index)).collect();
        assert_eq!(indices, vec![0, 1, 2, 3]);

        let queried = build_slash_command_layout(&commands, &dormancy, "s");
        let queried_flat: Vec<&str> = queried.commands.iter().map(|command| command.name.as_str()).collect();
        assert_eq!(queried_flat, vec!["build", "ext", "skill:live", "skill:dead"]);
    }

    #[test]
    fn collator_orders_numbers_numerically() {
        use std::cmp::Ordering;
        assert_eq!(TextCollator::compare("alpha2", "alpha10"), Ordering::Less);
        assert_eq!(TextCollator::compare("Alpha", "alpha"), Ordering::Equal);
        assert_eq!(TextCollator::compare("a", "b"), Ordering::Less);
    }

    #[test]
    fn description_uses_translate_only_for_builtins() {
        let builtin = command("x", SlashCommandSource::Builtin, "key.x");
        let extension = command("y", SlashCommandSource::Extension, "plain");
        assert_eq!(get_slash_description(&builtin, &t), "T:key.x");
        assert_eq!(get_slash_description(&extension, &t), "plain");
    }
}
