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
pub const SETTINGS_BUILTIN_TOOLS: [&str; 7] = ["read", "grep", "find", "ls", "edit", "write", "bash"];

pub fn is_tool_preset(value: &str) -> bool {
    matches!(value, "configured" | "none" | "read-only" | "default" | "full")
}

pub fn get_preset_from_tool_names(tool_names: &[String]) -> ToolPreset {
    if tool_names.is_empty() {
        return ToolPreset::None;
    }
    let mut active: Vec<String> = tool_names
        .iter()
        .map(|name| if name == "powershell" { "bash".to_string() } else { name.clone() })
        .filter(|name| PRESET_FULL.contains(&name.as_str()))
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
    }
}
