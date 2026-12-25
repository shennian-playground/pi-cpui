//! Translated from pi-web lib/powershell-settings.ts, function by function:
//! `DEFAULT_TOOLS = ["read", "bash", "edit", "write"]` and `SHELL_TOOLS =
//! {"bash", "powershell"}`, `isPowerShellToolEnabled(defaultTools, platform =
//! process.platform)` (`platform === "win32" && defaultTools?.includes(
//! "powershell") === true && !defaultTools.includes("bash")`),
//! `replaceShellTool(toolNames, usePowerShell)` (every shell tool becomes
//! `powershell` or `bash`, duplicates dropped, other names kept),
//! `resolveShellTools`, `isToolModifier` (`+name` or `-name`),
//! `resolveDefaultToolEntries` (pi's 0.99 rule: plain names replace the
//! defaults, then each `+name` adds — the name non-empty and absent — and each
//! `-name` removes, in list order; a list of only modifiers keeps
//! `DEFAULT_TOOLS` as its base, and an empty list is a plain list of nothing),
//! `configuredTools` (`defaultToolEntries(settings)` resolved, undefined
//! staying undefined), `readPowerShellToolEnabled`, `writePowerShellToolEnabled`
//! (`platform !== "win32"` throws `PowerShell tool settings are only available
//! on Windows`; otherwise the current tools — `DEFAULT_TOOLS` when unset —
//! have their shell replaced, a list with no shell tool at all gets one
//! appended, and `settings.defaultTools` is set), `builtinToolsOf` (the
//! built-ins `SETTINGS_BUILTIN_TOOLS` filtered by the resolved tools; `bash`
//! counts when either shell is present on win32 and only `bash` elsewhere),
//! `withBuiltinTools` (the shell resolved from the current entries; the
//! managed set adds `powershell` on win32; the entries touching managed names
//! are dropped; the wanted built-ins are the selected ones with `bash`
//! replaced by the shell; beside another plain entry the built-ins are plain
//! names, else `-name` / `+name` against `DEFAULT_TOOLS`, and an empty result
//! is `undefined` so the key can be removed) and `readBuiltinTools` /
//! `writeBuiltinTools` (the latter deleting `defaultTools` when
//! `withBuiltinTools` answers undefined).
//!
//! TODO(untranslated): `readGlobalSettings`/`updateGlobalSettings` and the
//! settings file — the filesystem (`lib/global-settings-file.ts` is another
//! line); the in-memory settings shape they hand over is modelled here.
//! Integration: `defaultToolEntries`, `getGlobalSettingsPath`,
//! `readGlobalSettings`, `updateGlobalSettings` (lib/global-settings-file.ts)
//! and `SETTINGS_BUILTIN_TOOLS` (lib/tool-presets.ts) are other lines' files;
//! `SETTINGS_BUILTIN_TOOLS` is a parameter of the functions that filter it.

pub const MODULE: &str = "lib/powershell-settings.ts";

/// The tools a fresh list starts from.
pub const DEFAULT_TOOLS: [&str; 4] = ["read", "bash", "edit", "write"];
/// The two shell tools `replaceShellTool` swaps.
pub const SHELL_TOOLS: [&str; 2] = ["bash", "powershell"];
/// The two shell tool names.
pub const TOOL_BASH: &str = "bash";
pub const TOOL_POWERSHELL: &str = "powershell";
/// The platform whose switch governs PowerShell.
pub const WINDOWS_PLATFORM: &str = "win32";
/// The error `writePowerShellToolEnabled` throws off Windows.
pub const POWERSHELL_WINDOWS_ONLY_ERROR: &str =
    "PowerShell tool settings are only available on Windows";
/// The two modifier prefixes.
pub const TOOL_MODIFIER_ADD: char = '+';
pub const TOOL_MODIFIER_REMOVE: char = '-';
/// The settings key a tool list is stored under.
pub const DEFAULT_TOOLS_KEY: &str = "defaultTools";

/// `isPowerShellToolEnabled(defaultTools, platform)`.
pub fn is_power_shell_tool_enabled(default_tools: Option<&[String]>, platform: &str) -> bool {
    platform == WINDOWS_PLATFORM
        && default_tools
            .map(|tools| tools.iter().any(|name| name == TOOL_POWERSHELL))
            .unwrap_or(false)
        && !default_tools
            .map(|tools| tools.iter().any(|name| name == TOOL_BASH))
            .unwrap_or(false)
}

/// `replaceShellTool(toolNames, usePowerShell)`: every shell tool becomes the
/// chosen one, duplicates dropped, other names kept in order.
pub fn replace_shell_tool(tool_names: &[String], use_power_shell: bool) -> Vec<String> {
    let shell = if use_power_shell {
        TOOL_POWERSHELL
    } else {
        TOOL_BASH
    };
    let mut result: Vec<String> = Vec::new();
    for name in tool_names {
        let next = if SHELL_TOOLS.contains(&name.as_str()) {
            shell.to_string()
        } else {
            name.clone()
        };
        if !result.contains(&next) {
            result.push(next);
        }
    }
    result
}

/// `resolveShellTools(toolNames, defaultTools, platform)`.
pub fn resolve_shell_tools(
    tool_names: &[String],
    default_tools: Option<&[String]>,
    platform: &str,
) -> Vec<String> {
    replace_shell_tool(
        tool_names,
        is_power_shell_tool_enabled(default_tools, platform),
    )
}

/// `isToolModifier(entry)`: a leading `+` or `-`.
pub fn is_tool_modifier(entry: &str) -> bool {
    entry.starts_with(TOOL_MODIFIER_ADD) || entry.starts_with(TOOL_MODIFIER_REMOVE)
}

/// `resolveDefaultToolEntries(entries)`: pi's rule — plain names replace the
/// defaults (an all-modifier list keeps `DEFAULT_TOOLS` as its base, an empty
/// list is empty), then each `+name` adds a non-empty absent name and each
/// `-name` removes one, in list order.
pub fn resolve_default_tool_entries(entries: &[String]) -> Vec<String> {
    let plain: Vec<String> = entries
        .iter()
        .filter(|entry| !is_tool_modifier(entry))
        .cloned()
        .collect();
    let mut tools: Vec<String> = if !plain.is_empty() || entries.is_empty() {
        // `plain` holds the original entries' order.
        entries
            .iter()
            .filter(|entry| !is_tool_modifier(entry))
            .cloned()
            .collect()
    } else {
        DEFAULT_TOOLS.iter().map(|name| name.to_string()).collect()
    };
    let _ = plain;
    for entry in entries {
        if !is_tool_modifier(entry) {
            continue;
        }
        let name: String = entry.chars().skip(1).collect();
        let index = tools.iter().position(|known| *known == name);
        if entry.starts_with(TOOL_MODIFIER_ADD) && index.is_none() && !name.is_empty() {
            tools.push(name);
        } else if entry.starts_with(TOOL_MODIFIER_REMOVE) && index.is_some() {
            let index = index.expect("checked above");
            tools.remove(index);
        }
    }
    tools
}

/// `configuredTools(settings)`: the entries resolved, or `None` when the key
/// is absent.
pub fn configured_tools(entries: Option<&[String]>) -> Option<Vec<String>> {
    entries.map(resolve_default_tool_entries)
}

/// `builtinToolsOf(entries, platform)`: which built-ins the resolved list
/// starts sessions with. `bash` counts when either shell is present on win32,
/// and only when `bash` itself is present elsewhere.
pub fn builtin_tools_of(
    entries: Option<&[String]>,
    platform: &str,
    settings_builtin_tools: &[&str],
) -> Vec<String> {
    let tools: Vec<String> = match entries {
        None => DEFAULT_TOOLS.iter().map(|name| name.to_string()).collect(),
        Some(entries) => resolve_default_tool_entries(entries),
    };
    let shells: Vec<&str> = if platform == WINDOWS_PLATFORM {
        SHELL_TOOLS.to_vec()
    } else {
        vec![TOOL_BASH]
    };
    settings_builtin_tools
        .iter()
        .filter(|name| {
            if **name == TOOL_BASH {
                shells
                    .iter()
                    .any(|shell| tools.iter().any(|tool| tool == shell))
            } else if **name == TOOL_POWERSHELL && platform != WINDOWS_PLATFORM {
                false
            } else {
                tools.iter().any(|tool| tool == *name)
            }
        })
        .map(|name| (*name).to_string())
        .collect()
}

/// `withBuiltinTools(entries, selected, platform)`: the entries that start
/// sessions with exactly `selected` built-ins, every other entry kept. `None`
/// means "remove the key".
pub fn with_builtin_tools(
    entries: Option<&[String]>,
    selected: &[String],
    platform: &str,
    settings_builtin_tools: &[&str],
) -> Option<Vec<String>> {
    // `entries && resolveDefaultToolEntries(entries)`: the switch reads the
    // resolved list, and an absent list is not enabled.
    let resolved = entries.map(resolve_default_tool_entries);
    let shell = if is_power_shell_tool_enabled(resolved.as_deref(), platform) {
        TOOL_POWERSHELL
    } else {
        TOOL_BASH
    };
    let mut managed: Vec<String> = settings_builtin_tools
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    if platform == WINDOWS_PLATFORM {
        managed.push(TOOL_POWERSHELL.to_string());
    }
    let kept: Vec<String> = entries
        .unwrap_or(&[])
        .iter()
        .filter(|entry| {
            let bare: String = if is_tool_modifier(entry) {
                entry.chars().skip(1).collect()
            } else {
                (*entry).clone()
            };
            !managed.contains(&bare)
        })
        .cloned()
        .collect();
    let wanted: Vec<String> = settings_builtin_tools
        .iter()
        .filter(|name| selected.iter().any(|picked| picked == *name))
        .map(|name| {
            if *name == TOOL_BASH {
                shell.to_string()
            } else {
                (*name).to_string()
            }
        })
        .collect();
    // Beside another plain name the built-ins are plain names too.
    if kept.iter().any(|entry| !is_tool_modifier(entry)) {
        let mut next = wanted.clone();
        next.extend(kept);
        return Some(next);
    }
    let mut next: Vec<String> = kept;
    for name in DEFAULT_TOOLS {
        if !wanted.iter().any(|picked| picked == name) {
            next.push(format!("{TOOL_MODIFIER_REMOVE}{name}"));
        }
    }
    for name in &wanted {
        if !DEFAULT_TOOLS.iter().any(|default| default == name) {
            next.push(format!("{TOOL_MODIFIER_ADD}{name}"));
        }
    }
    if next.is_empty() {
        None
    } else {
        Some(next)
    }
}

/// `writePowerShellToolEnabled`'s update: the current tools (`DEFAULT_TOOLS`
/// when unset) with the shell replaced, one appended when the list has no
/// shell tool at all. Returns what `settings.defaultTools` becomes.
pub fn next_tools_for_power_shell(
    current: Option<&[String]>,
    enabled: bool,
) -> Vec<String> {
    // `configuredTools(settings) ?? DEFAULT_TOOLS`: the raw entries are
    // resolved with pi's modifier rule before the shell is replaced.
    let current_tools: Vec<String> = match current {
        Some(entries) => resolve_default_tool_entries(entries),
        None => DEFAULT_TOOLS.iter().map(|name| name.to_string()).collect(),
    };
    let mut next_tools = replace_shell_tool(&current_tools, enabled);
    if !current_tools
        .iter()
        .any(|name| SHELL_TOOLS.contains(&name.as_str()))
    {
        next_tools.push(if enabled { TOOL_POWERSHELL } else { TOOL_BASH }.to_string());
    }
    next_tools
}

/// The platform guard `writePowerShellToolEnabled` applies before touching the
/// file: returning the error message when it must refuse.
pub fn power_shell_write_guard(platform: &str) -> Result<(), &'static str> {
    if platform == WINDOWS_PLATFORM {
        Ok(())
    } else {
        Err(POWERSHELL_WINDOWS_ONLY_ERROR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(DEFAULT_TOOLS, ["read", "bash", "edit", "write"]);
        assert_eq!(SHELL_TOOLS, ["bash", "powershell"]);
        assert_eq!(TOOL_BASH, "bash");
        assert_eq!(TOOL_POWERSHELL, "powershell");
        assert_eq!(
            POWERSHELL_WINDOWS_ONLY_ERROR,
            "PowerShell tool settings are only available on Windows"
        );
        assert_eq!(DEFAULT_TOOLS_KEY, "defaultTools");
    }

    #[test]
    fn the_powershell_switch_matches_source() {
        assert!(is_power_shell_tool_enabled(
            Some(&list(&["read", "powershell"])),
            "win32"
        ));
        // Only on Windows.
        assert!(!is_power_shell_tool_enabled(
            Some(&list(&["read", "powershell"])),
            "linux"
        ));
        // With bash present too, it is not enabled.
        assert!(!is_power_shell_tool_enabled(
            Some(&list(&["bash", "powershell"])),
            "win32"
        ));
        assert!(!is_power_shell_tool_enabled(None, "win32"));
    }

    #[test]
    fn the_shell_replacement_dedupes() {
        assert_eq!(
            replace_shell_tool(&list(&["bash", "powershell", "read"]), true),
            list(&["powershell", "read"])
        );
        assert_eq!(
            replace_shell_tool(&list(&["bash", "powershell", "read"]), false),
            list(&["bash", "read"])
        );
        // Other tools and duplicates are handled in order.
        assert_eq!(
            replace_shell_tool(&list(&["read", "read", "bash"]), true),
            list(&["read", "powershell"])
        );
        assert_eq!(
            resolve_shell_tools(
                &list(&["bash", "read"]),
                Some(&list(&["powershell"])),
                "win32"
            ),
            list(&["powershell", "read"])
        );
        assert_eq!(
            resolve_shell_tools(
                &list(&["bash", "read"]),
                Some(&list(&["powershell"])),
                "linux"
            ),
            list(&["bash", "read"])
        );
    }

    #[test]
    fn the_default_tool_entries_follow_pis_rule() {
        // Plain names replace the defaults.
        assert_eq!(
            resolve_default_tool_entries(&list(&["bash", "read"])),
            list(&["bash", "read"])
        );
        // Only modifiers: the base is pi's defaults.
        assert_eq!(
            resolve_default_tool_entries(&list(&["-bash", "+powershell"])),
            list(&["read", "edit", "write", "powershell"])
        );
        // An empty list is an empty plain list.
        assert!(resolve_default_tool_entries(&[]).is_empty());
        // Order matters: an add then a remove.
        assert_eq!(
            resolve_default_tool_entries(&list(&["+foo", "-foo"])),
            list(&["read", "bash", "edit", "write"])
        );
        // Removing a tool that is not there does nothing.
        assert_eq!(
            resolve_default_tool_entries(&list(&["-nope"])),
            list(&["read", "bash", "edit", "write"])
        );
        // An empty `+` name adds nothing.
        assert_eq!(
            resolve_default_tool_entries(&list(&["+"])),
            list(&["read", "bash", "edit", "write"])
        );
        // Plain names and modifiers together: the plain name is the base and
        // the modifiers still apply.
        assert_eq!(
            resolve_default_tool_entries(&list(&["grep", "+bash"])),
            list(&["grep", "bash"])
        );
        assert!(is_tool_modifier("+x"));
        assert!(is_tool_modifier("-x"));
        assert!(!is_tool_modifier("x"));
        assert!(configured_tools(None).is_none());
        assert_eq!(
            configured_tools(Some(&list(&["-bash"]))),
            Some(list(&["read", "edit", "write"]))
        );
    }

    #[test]
    fn the_builtin_tools_match_source() {
        let builtins = ["read", "bash", "edit", "write", "powershell"];
        // Unset entries: pi's defaults, so bash counts and powershell does not.
        assert_eq!(
            builtin_tools_of(None, "linux", &builtins),
            list(&["read", "bash", "edit", "write"])
        );
        // On win32 the bash row counts when either shell is present.
        assert_eq!(
            builtin_tools_of(Some(&list(&["powershell", "read"])), "win32", &builtins),
            list(&["read", "bash", "powershell"])
        );
        assert_eq!(
            builtin_tools_of(Some(&list(&["powershell", "read"])), "linux", &builtins),
            list(&["read"])
        );
    }

    #[test]
    fn the_with_builtin_tools_shapes_the_entries() {
        let builtins = ["read", "bash", "edit", "write"];
        // Removing every built-in emits a `-name` for each DEFAULT_TOOLS entry
        // in DEFAULT_TOOLS order.
        let removed = with_builtin_tools(
            Some(&list(&["-bash", "-read", "-edit", "-write"])),
            &[],
            "linux",
            &builtins,
        );
        assert_eq!(removed, Some(list(&["-read", "-bash", "-edit", "-write"])));

        // Selecting exactly pi's defaults leaves nothing: the key is removed.
        assert_eq!(
            with_builtin_tools(None, &list(&["read", "bash", "edit", "write"]), "linux", &builtins),
            None
        );

        // Selecting read and edit against pi's defaults: bash and write are removed.
        let next = with_builtin_tools(None, &list(&["read", "edit"]), "linux", &builtins).unwrap();
        assert_eq!(next, list(&["-bash", "-write"]));

        // Beside another plain entry the built-ins are plain names too.
        let next = with_builtin_tools(
            Some(&list(&["grep"])),
            &list(&["read"]),
            "linux",
            &builtins,
        )
        .unwrap();
        assert_eq!(next, list(&["read", "grep"]));

        // An unrelated plain entry survives the rewrite.
        let next = with_builtin_tools(
            Some(&list(&["grep", "-read"])),
            &list(&["read"]),
            "linux",
            &builtins,
        )
        .unwrap();
        assert_eq!(next, list(&["read", "grep"]));
    }

    #[test]
    fn the_powershell_write_rule_matches_source() {
        // Off Windows the write is refused.
        assert_eq!(
            power_shell_write_guard("linux"),
            Err("PowerShell tool settings are only available on Windows")
        );
        assert_eq!(power_shell_write_guard("win32"), Ok(()));

        // Unset tools start from pi's defaults.
        assert_eq!(
            next_tools_for_power_shell(None, true),
            list(&["read", "powershell", "edit", "write"])
        );
        assert_eq!(
            next_tools_for_power_shell(None, false),
            list(&["read", "bash", "edit", "write"])
        );
        // A list with no shell tool at all gets one appended.
        assert_eq!(
            next_tools_for_power_shell(Some(&list(&["read", "write"])), true),
            list(&["read", "write", "powershell"])
        );
        // A list that already has one is only replaced.
        assert_eq!(
            next_tools_for_power_shell(Some(&list(&["read", "powershell"])), false),
            list(&["read", "bash"])
        );
    }
}

#[cfg(test)]
mod powershell_settings_depth_tests {
    use super::*;

    fn list(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn write_shell_replacement_resolves_modifiers_first() {
        // Entries with only modifiers resolve against DEFAULT_TOOLS, then the
        // shell is replaced and no shell is appended because bash is present.
        assert_eq!(
            next_tools_for_power_shell(Some(&list(&["-bash"])), true),
            list(&["read", "edit", "write", "powershell"])
        );
        assert_eq!(
            next_tools_for_power_shell(Some(&list(&["+powershell"])), true),
            list(&["read", "powershell", "edit", "write"])
        );
        // On win32 with bash replaced and powershell present, the enable rule holds.
        assert!(is_power_shell_tool_enabled(
            Some(&next_tools_for_power_shell(Some(&list(&["+powershell"])), true)),
            "win32"
        ));
    }

    #[test]
    fn with_builtin_tools_keeps_other_entries_and_windows_shell() {
        let builtins = ["read", "bash", "edit", "write"];
        // On Windows the shell stays powershell while the switch is on.
        let selected = list(&["read", "bash"]);
        let next = with_builtin_tools(
            Some(&list(&["+powershell"])),
            &selected,
            "win32",
            &builtins,
        )
        .unwrap();
        assert_eq!(next, list(&["-edit", "-write"]));
        // `wanted` order follows SETTINGS_BUILTIN_TOOLS, not selected order.
        let next = with_builtin_tools(
            Some(&list(&["grep"])),
            &list(&["write", "read"]),
            "linux",
            &builtins,
        )
        .unwrap();
        assert_eq!(next, list(&["read", "write", "grep"]));
        // An empty plain list makes all defaults remove modifiers.
        let next = with_builtin_tools(Some(&[]), &[], "linux", &builtins).unwrap();
        assert_eq!(next, list(&["-read", "-bash", "-edit", "-write"]));
    }

    #[test]
    fn builtin_tools_dedupes_and_follows_platform_shell() {
        let builtins = ["read", "bash", "edit", "write", "powershell"];
        assert_eq!(
            builtin_tools_of(Some(&list(&["read", "powershell"])), "win32", &builtins),
            list(&["read", "bash", "powershell"])
        );
        assert_eq!(
            builtin_tools_of(Some(&list(&["read", "powershell"])), "linux", &builtins),
            list(&["read"])
        );
        // An empty list has no tools at all.
        assert!(builtin_tools_of(Some(&[]), "win32", &builtins).is_empty());
        // Duplicate shell names collapse via resolve.
        assert_eq!(
            resolve_shell_tools(&list(&["bash", "bash"]), None, "linux"),
            list(&["bash"])
        );
    }

    #[test]
    fn shell_switch_requires_powershell_and_no_bash_on_windows() {
        assert!(is_power_shell_tool_enabled(
            Some(&list(&["read", "powershell"])),
            "win32"
        ));
        assert!(!is_power_shell_tool_enabled(
            Some(&list(&["powershell", "bash"])),
            "win32"
        ));
        assert!(!is_power_shell_tool_enabled(
            Some(&list(&["read"])),
            "win32"
        ));
        assert_eq!(power_shell_write_guard("win32"), Ok(()));
        assert!(power_shell_write_guard("darwin").is_err());
    }
}
