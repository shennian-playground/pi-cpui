//! Translated from pi-web app/api/tools/settings/route.ts (route core).
//!
//! The only writer of the global `defaultTools` key: the built-in tool
//! switches and the PowerShell switch (Windows) in Settings › General, and the
//! Code mode choice (ADR 0006, chosen in Settings › MCP) both edit it, under
//! the lock pi's SettingsManager takes on the same file. Settings › MCP saves
//! the global `codemode.mode` and `codemode.inlineBudget` here too, under the
//! same lock. Every refusal carries a `reason` code the panel translates,
//! beside the English `error` it shows only as the diagnostic of an `internal`
//! failure.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/tools/settings/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const TOOLS_SETTINGS_DYNAMIC: &str = "force-dynamic";

/// `const CHANGES`.
pub const TOOLS_SETTINGS_CHANGES: [&str; 5] = [
    "enabled",
    "builtinTools",
    "codemode",
    "codemodeMode",
    "codemodeInlineBudget",
];

/// `SETTINGS_BUILTIN_TOOLS` from lib/tool-presets.ts.
pub const SETTINGS_BUILTIN_TOOLS: [&str; 7] = ["read", "grep", "find", "ls", "edit", "write", "bash"];

/// `CODEMODE_INLINE_BUDGET_MAX` from lib/codemode-settings.ts.
pub const CODEMODE_INLINE_BUDGET_MAX: i64 = 1_000_000;

/// The Code mode modes.
pub const CODEMODE_MODES: [&str; 2] = ["on", "only"];

/// The Code mode preferences.
pub const CODEMODE_PREFERENCES: [&str; 2] = ["automatic", "always"];

/// The error bodies, in source order.
pub const TOOLS_SETTINGS_UNTRUSTED: &str = "Untrusted API request";
pub const TOOLS_SETTINGS_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const TOOLS_SETTINGS_INVALID_JSON: &str = "Invalid JSON body";
pub const TOOLS_SETTINGS_EXPECTED_OBJECT: &str = "Expected a JSON object";
pub const TOOLS_SETTINGS_ONE_CHANGE: &str =
    "Send one of enabled (PowerShell), builtinTools, codemode, codemodeMode or codemodeInlineBudget";
pub const TOOLS_SETTINGS_CODEMODE_MODE: &str = "codemodeMode must be \"on\" or \"only\"";
pub const TOOLS_SETTINGS_CODEMODE: &str = "codemode must be \"automatic\" or \"always\"";
pub const TOOLS_SETTINGS_POWERSHELL_WINDOWS: &str =
    "PowerShell tool settings are only available on Windows";
pub const TOOLS_SETTINGS_ENABLED: &str = "enabled must be a boolean";

/// `builtinTools must list names from ${SETTINGS_BUILTIN_TOOLS.join(", ")}`.
pub fn builtin_tools_error() -> String {
    format!("builtinTools must list names from {}", SETTINGS_BUILTIN_TOOLS.join(", "))
}

/// `codemodeInlineBudget must be a whole number from 0 to
/// ${CODEMODE_INLINE_BUDGET_MAX}, or null`.
pub fn inline_budget_error() -> String {
    format!(
        "codemodeInlineBudget must be a whole number from 0 to {}, or null",
        CODEMODE_INLINE_BUDGET_MAX
    )
}

/// `CHANGES.filter((key) => key in changes).length !== 1` — exactly one change
/// per request.
pub fn change_count(present: &[bool]) -> usize {
    present.iter().filter(|value| **value).count()
}

/// `!Array.isArray(tools) || !tools.every((name) =>
/// SETTINGS_BUILTIN_TOOLS.includes(name))`.
pub fn builtin_tools_valid(tools: &[String]) -> bool {
    tools
        .iter()
        .all(|name| SETTINGS_BUILTIN_TOOLS.contains(&name.as_str()))
}

/// `isCodemodeMode(value)`: `"on"` or `"only"`.
pub fn is_codemode_mode(value: &str) -> bool {
    CODEMODE_MODES.contains(&value)
}

/// `isCodemodePreference(value)`: `"automatic"` or `"always"`.
pub fn is_codemode_preference(value: &str) -> bool {
    CODEMODE_PREFERENCES.contains(&value)
}

/// `isCodemodeInlineBudget(value)`: a whole number from 0 to
/// `CODEMODE_INLINE_BUDGET_MAX`.
pub fn is_codemode_inline_budget(value: i64) -> bool {
    (0..=CODEMODE_INLINE_BUDGET_MAX).contains(&value)
}

/// `budget !== null && !isCodemodeInlineBudget(budget)` — null removes the key,
/// which gives sessions pi's default.
pub fn inline_budget_refused(present: bool, is_null: bool, value: i64) -> bool {
    present && !is_null && !is_codemode_inline_budget(value)
}

/// `writeCodemodeInlineBudget(budget ?? undefined)` — null writes nothing.
pub fn inline_budget_value(present: bool, is_null: bool, value: i64) -> Option<i64> {
    if !present || is_null {
        None
    } else {
        Some(value)
    }
}

/// `isWindows: process.platform === "win32"`.
pub fn is_windows(platform: &str) -> bool {
    platform == "win32"
}

/// The GET answer's keys, in source order.
pub const TOOLS_SETTINGS_RESPONSE_KEYS: [&str; 6] = [
    "isWindows",
    "powerShellEnabled",
    "builtinTools",
    "codemode",
    "codemodeMode",
    "codemodeInlineBudget",
];

/// The PUT flow, in source order: the shared guards, then one change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolsSettingsBranch {
    Untrusted,
    ContentType,
    InvalidJson,
    NotObject,
    ChangeCount,
    BuiltinTools,
    CodemodeMode,
    CodemodeInlineBudget,
    Codemode,
    /// The PowerShell switch (Windows only).
    PowerShell,
    Refused,
}

pub fn tools_settings_branch(
    allowed: bool,
    json_content_type: bool,
    json_valid: bool,
    is_object: bool,
    change_count: usize,
    builtin_tools_present: bool,
    builtin_tools_valid: bool,
    codemode_mode_present: bool,
    codemode_mode_valid: bool,
    inline_budget_present: bool,
    inline_budget_valid: bool,
    codemode_present: bool,
    codemode_valid: bool,
    windows: bool,
    enabled_present: bool,
    enabled_is_bool: bool,
) -> ToolsSettingsBranch {
    if !allowed {
        return ToolsSettingsBranch::Untrusted;
    }
    if !json_content_type {
        return ToolsSettingsBranch::ContentType;
    }
    if !json_valid {
        return ToolsSettingsBranch::InvalidJson;
    }
    if !is_object {
        return ToolsSettingsBranch::NotObject;
    }
    if change_count != 1 {
        return ToolsSettingsBranch::ChangeCount;
    }
    if builtin_tools_present {
        return if builtin_tools_valid {
            ToolsSettingsBranch::BuiltinTools
        } else {
            ToolsSettingsBranch::Refused
        };
    }
    if codemode_mode_present {
        return if codemode_mode_valid {
            ToolsSettingsBranch::CodemodeMode
        } else {
            ToolsSettingsBranch::Refused
        };
    }
    if inline_budget_present {
        return if inline_budget_valid {
            ToolsSettingsBranch::CodemodeInlineBudget
        } else {
            ToolsSettingsBranch::Refused
        };
    }
    if codemode_present {
        return if codemode_valid {
            ToolsSettingsBranch::Codemode
        } else {
            ToolsSettingsBranch::Refused
        };
    }
    if !windows || !enabled_present || !enabled_is_bool {
        return ToolsSettingsBranch::Refused;
    }
    ToolsSettingsBranch::PowerShell
}

// TODO(untranslated): readPowerShellToolEnabled/readBuiltinTools/
// writeBuiltinTools/writePowerShellToolEnabled (lib/powershell-settings.ts),
// readCodemodePreference/readCodemodeSettings/writeCodemodeMode/
// writeCodemodeInlineBudget/writeCodemodePreference
// (lib/codemode-settings.ts), mcpRefusalResponse
// (lib/mcp-entry-request.ts), hasJsonContentType/isApiRequestAllowed
// (lib/request-security.ts), errorMessage (lib/errors.ts), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn change_count_rule() {
        assert_eq!(change_count(&[true, false, false, false, false]), 1);
        assert_eq!(change_count(&[true, true, false, false, false]), 2);
        assert_eq!(change_count(&[false, false, false, false, false]), 0);
    }
    #[test]
    fn value_checks() {
        assert!(builtin_tools_valid(&["read".to_string(), "bash".to_string()]));
        assert!(builtin_tools_valid(&[]));
        assert!(!builtin_tools_valid(&["powershell".to_string()]));
        assert!(is_codemode_mode("on"));
        assert!(is_codemode_mode("only"));
        assert!(!is_codemode_mode("automatic"));
        assert!(is_codemode_preference("automatic"));
        assert!(!is_codemode_preference("on"));
        assert!(is_codemode_inline_budget(0));
        assert!(is_codemode_inline_budget(CODEMODE_INLINE_BUDGET_MAX));
        assert!(!is_codemode_inline_budget(-1));
        assert!(!is_codemode_inline_budget(CODEMODE_INLINE_BUDGET_MAX + 1));
    }
    #[test]
    fn inline_budget_rules() {
        assert!(inline_budget_refused(true, false, -1));
        assert!(!inline_budget_refused(true, true, -1));
        assert!(!inline_budget_refused(false, false, -1));
        assert_eq!(inline_budget_value(true, false, 500), Some(500));
        assert_eq!(inline_budget_value(true, true, 500), None);
        assert_eq!(inline_budget_value(false, false, 500), None);
    }
    #[test]
    fn branch_order() {
        let b = tools_settings_branch;
        assert_eq!(b(false, true, true, true, 1, false, true, false, true, false, true, false, true, true, true, true), ToolsSettingsBranch::Untrusted);
        assert_eq!(b(true, false, true, true, 1, false, true, false, true, false, true, false, true, true, true, true), ToolsSettingsBranch::ContentType);
        assert_eq!(b(true, true, false, true, 1, false, true, false, true, false, true, false, true, true, true, true), ToolsSettingsBranch::InvalidJson);
        assert_eq!(b(true, true, true, false, 1, false, true, false, true, false, true, false, true, true, true, true), ToolsSettingsBranch::NotObject);
        assert_eq!(b(true, true, true, true, 2, false, true, false, true, false, true, false, true, true, true, true), ToolsSettingsBranch::ChangeCount);
        assert_eq!(b(true, true, true, true, 1, true, true, false, true, false, true, false, true, true, true, true), ToolsSettingsBranch::BuiltinTools);
        assert_eq!(b(true, true, true, true, 1, true, false, false, true, false, true, false, true, true, true, true), ToolsSettingsBranch::Refused);
        assert_eq!(b(true, true, true, true, 1, false, true, true, true, false, true, false, true, true, true, true), ToolsSettingsBranch::CodemodeMode);
        assert_eq!(b(true, true, true, true, 1, false, true, false, true, true, true, false, true, true, true, true), ToolsSettingsBranch::CodemodeInlineBudget);
        assert_eq!(b(true, true, true, true, 1, false, true, false, true, false, true, true, true, true, true, true), ToolsSettingsBranch::Codemode);
        // On Windows the PowerShell switch writes; elsewhere it is refused.
        assert_eq!(b(true, true, true, true, 1, false, true, false, true, false, true, false, true, true, true, true), ToolsSettingsBranch::PowerShell);
        assert_eq!(b(true, true, true, true, 1, false, true, false, true, false, true, false, true, false, true, true), ToolsSettingsBranch::Refused);
        assert_eq!(b(true, true, true, true, 1, false, true, false, true, false, true, false, true, true, true, false), ToolsSettingsBranch::Refused);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(
            builtin_tools_error(),
            "builtinTools must list names from read, grep, find, ls, edit, write, bash"
        );
        assert_eq!(
            inline_budget_error(),
            "codemodeInlineBudget must be a whole number from 0 to 1000000, or null"
        );
        assert_eq!(TOOLS_SETTINGS_CHANGES, ["enabled", "builtinTools", "codemode", "codemodeMode", "codemodeInlineBudget"]);
        assert_eq!(CODEMODE_MODES, ["on", "only"]);
        assert_eq!(CODEMODE_PREFERENCES, ["automatic", "always"]);
        assert_eq!(TOOLS_SETTINGS_ONE_CHANGE, "Send one of enabled (PowerShell), builtinTools, codemode, codemodeMode or codemodeInlineBudget");
        assert_eq!(TOOLS_SETTINGS_POWERSHELL_WINDOWS, "PowerShell tool settings are only available on Windows");
        assert_eq!(TOOLS_SETTINGS_ENABLED, "enabled must be a boolean");
        assert!(is_windows("win32"));
        assert!(!is_windows("linux"));
        assert_eq!(TOOLS_SETTINGS_DYNAMIC, "force-dynamic");
        assert_eq!(TOOLS_SETTINGS_RESPONSE_KEYS.len(), 6);
    }
}
