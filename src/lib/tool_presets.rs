//! Translated from pi-web lib/tool-presets.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolPreset {
    Configured,
    None,
    ReadOnly,
    Default,
    Full,
}

pub const PRESET_READ_ONLY: [&str; 4] = ["read", "grep", "find", "ls"];
pub const PRESET_DEFAULT: [&str; 4] = ["read", "bash", "edit", "write"];
pub const PRESET_FULL: [&str; 7] = ["bash", "read", "edit", "write", "grep", "find", "ls"];
pub const PRESET_NONE: [&str; 0] = [];
/// The built-in tools Settings › General switches in the global defaultTools;
/// `bash` is the active shell.
pub const SETTINGS_BUILTIN_TOOLS: [&str; 7] = ["read", "grep", "find", "ls", "edit", "write", "bash"];

/// Presets that pin an explicit tool list onto the session.
pub const CONCRETE_TOOL_PRESET_VALUES: [&str; 4] = ["none", "read-only", "default", "full"];

/// "configured" is not a tool list: it means "send no override", so pi resolves
/// the loadout from settings.json defaultTools exactly like the `pi` CLI does.
pub const CONFIGURED_TOOL_PRESET: &str = "configured";
pub const TOOL_PRESET_VALUES: [&str; 5] = ["configured", "none", "read-only", "default", "full"];

/// `BUILTIN_TOOL_NAMES`: the presets' tools plus the Windows shell.
pub const BUILTIN_TOOL_NAMES: [&str; 8] = ["bash", "read", "edit", "write", "grep", "find", "ls", "powershell"];

/// One tool as a session lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolEntry {
    pub name: String,
    pub description: String,
    pub active: bool,
    /// Active, but left out of requests: the model calls it only from codemode scripts.
    pub declaration_hidden: bool,
}

pub fn is_tool_preset(value: &str) -> bool {
    TOOL_PRESET_VALUES.contains(&value)
}

pub fn is_concrete_tool_preset(value: &str) -> bool {
    CONCRETE_TOOL_PRESET_VALUES.contains(&value)
}

/// `isToolPreset(value)` as a narrowing guard.
pub fn parse_tool_preset(value: &str) -> Option<ToolPreset> {
    match value {
        CONFIGURED_TOOL_PRESET => Some(ToolPreset::Configured),
        "none" => Some(ToolPreset::None),
        "read-only" => Some(ToolPreset::ReadOnly),
        "default" => Some(ToolPreset::Default),
        "full" => Some(ToolPreset::Full),
        _ => None,
    }
}

/// `getPresetFromTools(tools)`: the active tools' preset.
pub fn get_preset_from_tools(tools: &[ToolEntry]) -> ToolPreset {
    let names: Vec<String> = tools
        .iter()
        .filter(|tool| tool.active)
        .map(|tool| tool.name.clone())
        .collect();
    get_preset_from_tool_names(&names)
}

pub fn get_preset_from_tool_names(tool_names: &[String]) -> ToolPreset {
    if tool_names.is_empty() {
        return ToolPreset::None;
    }
    let mut active: Vec<String> = tool_names
        .iter()
        .map(|name| if name == "powershell" { "bash".to_string() } else { name.clone() })
        .filter(|name| BUILTIN_TOOL_NAMES.contains(&name.as_str()))
        .collect();
    active.sort();
    let joined = active.join(",");
    let sorted = |preset: &[&str]| {
        let mut values: Vec<&str> = preset.to_vec();
        values.sort();
        values.join(",")
    };
    if joined == sorted(&PRESET_READ_ONLY) {
        ToolPreset::ReadOnly
    } else if joined == sorted(&PRESET_DEFAULT) {
        ToolPreset::Default
    } else if joined == sorted(&PRESET_FULL) {
        ToolPreset::Full
    } else {
        ToolPreset::Default
    }
}

pub fn get_tool_names_for_preset(preset: ToolPreset) -> Option<Vec<String>> {
    match preset {
        ToolPreset::Configured => None,
        ToolPreset::None => Some(Vec::new()),
        ToolPreset::ReadOnly => Some(PRESET_READ_ONLY.iter().map(|s| s.to_string()).collect()),
        ToolPreset::Full => Some(PRESET_FULL.iter().map(|s| s.to_string()).collect()),
        ToolPreset::Default => Some(PRESET_DEFAULT.iter().map(|s| s.to_string()).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preset_matches_source() {
        assert_eq!(get_preset_from_tool_names(&[]), ToolPreset::None);
        assert_eq!(
            get_preset_from_tool_names(&["read".into(), "grep".into(), "find".into(), "ls".into()]),
            ToolPreset::ReadOnly
        );
        assert!(get_tool_names_for_preset(ToolPreset::Configured).is_none());
        // `configured` sends no override; `none` sends an empty list.
        assert_eq!(get_tool_names_for_preset(ToolPreset::None), Some(Vec::new()));
        assert_eq!(
            get_tool_names_for_preset(ToolPreset::Default),
            Some(PRESET_DEFAULT.iter().map(|s| s.to_string()).collect::<Vec<String>>())
        );
        assert_eq!(parse_tool_preset("configured"), Some(ToolPreset::Configured));
        assert_eq!(parse_tool_preset("nope"), None);
        assert!(is_concrete_tool_preset("full"));
        assert!(!is_concrete_tool_preset("configured"));
    }

    #[test]
    fn powershell_counts_as_bash() {
        assert_eq!(
            get_preset_from_tool_names(&["powershell".into()]),
            ToolPreset::Default
        );
        assert_eq!(
            get_preset_from_tool_names(&["powershell".into(), "read".into(), "edit".into(), "write".into()]),
            ToolPreset::Default
        );
        // Tools that are not built in do not count at all.
        assert_eq!(get_preset_from_tool_names(&["mcp_thing".into()]), ToolPreset::Default);
        assert_eq!(
            get_preset_from_tool_names(&["read".into(), "grep".into()]),
            ToolPreset::Default
        );
        // Every built-in tool, in any order, is `full`.
        assert_eq!(
            get_preset_from_tool_names(&PRESET_FULL.map(str::to_string)),
            ToolPreset::Full
        );
        // Only active entries count.
        let tools = [
            ToolEntry { name: "read".into(), description: String::new(), active: true, declaration_hidden: false },
            ToolEntry { name: "bash".into(), description: String::new(), active: false, declaration_hidden: false },
        ];
        assert_eq!(get_preset_from_tools(&tools), ToolPreset::Default);
    }
}
