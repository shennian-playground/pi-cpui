//! Translated from pi-web `lib/mcp-override.ts`: project overrides of global MCP servers
//! (pi 1.0.1).
//!
//! A project `.pi/mcp.json` entry without `command`, `url` or `type` changes only `enabled`,
//! `exposure` and `toolExposure` of the global server of its name. The rules of the SDK's
//! `loadMcpConfig()` and `updateMcpServerConfig()`, for the listing, the writer and the MCP
//! host, which may not import the listing.

use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/mcp-override.ts";

/// What a project override may set (the SDK's module-private `OVERRIDE_KEYS`), in its order.
pub const MCP_OVERRIDE_KEYS: [&str; 3] = ["enabled", "exposure", "toolExposure"];

/// Whether an entry overrides the global server of its name instead of defining a server: the
/// SDK's `isOverride()`, an object without `command`, `url` or `type`. `loadMcpConfig()` reads
/// one so only in a project file.
pub fn is_mcp_override_entry(value: &ConfigValue) -> bool {
    value.as_object().is_some() && !value.has("command") && !value.has("url") && !value.has("type")
}

/// Why `loadMcpConfig()` skips a project override, in its words (less the file's path, as the
/// validator's): no global server of its name that loads, or a key it may not set. `None` when
/// the override applies, once the global entry with its keys passes the validator.
pub fn mcp_override_refusal(name: &str, value: &ConfigValue, has_base: bool) -> Option<String> {
    if !has_base {
        return Some(format!(
            "server \"{name}\" needs \"command\" or \"url\", or a global server to override"
        ));
    }
    let extra = value
        .entries()
        .iter()
        .any(|(key, _)| !MCP_OVERRIDE_KEYS.contains(&key.as_str()));
    if extra {
        return Some(format!(
            "server \"{name}\": an override can only set {}",
            MCP_OVERRIDE_KEYS.join(", ")
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn an_override_sets_no_transport() {
        assert!(is_mcp_override_entry(&ConfigValue::object(vec![(
            "enabled",
            ConfigValue::Bool(false)
        )])));
        assert!(is_mcp_override_entry(&ConfigValue::object(vec![])));
        assert!(!is_mcp_override_entry(&ConfigValue::object(vec![(
            "command",
            text("npx")
        )])));
        assert!(!is_mcp_override_entry(&ConfigValue::object(vec![(
            "url",
            text("https://x")
        )])));
        assert!(!is_mcp_override_entry(&ConfigValue::object(vec![(
            "type",
            text("stdio")
        )])));
        // `command: undefined` is a missing key, not a transport.
        assert!(is_mcp_override_entry(&ConfigValue::object(vec![(
            "command",
            ConfigValue::Undefined
        )])));
        assert!(!is_mcp_override_entry(&ConfigValue::Array(Vec::new())));
    }

    #[test]
    fn an_override_needs_a_global_entry_to_change() {
        assert_eq!(
            mcp_override_refusal("docs", &ConfigValue::object(vec![]), false),
            Some(
                "server \"docs\" needs \"command\" or \"url\", or a global server to override"
                    .to_string()
            )
        );
        assert_eq!(
            mcp_override_refusal("docs", &ConfigValue::object(vec![]), true),
            None
        );
    }

    #[test]
    fn an_override_may_set_only_the_three_keys() {
        assert_eq!(
            mcp_override_refusal(
                "docs",
                &ConfigValue::object(vec![
                    ("enabled", ConfigValue::Bool(false)),
                    ("exposure", text("direct")),
                    ("toolExposure", ConfigValue::object(vec![])),
                ]),
                true
            ),
            None
        );
        assert_eq!(
            mcp_override_refusal(
                "docs",
                &ConfigValue::object(vec![("description", text("mine"))]),
                true
            ),
            Some(
                "server \"docs\": an override can only set enabled, exposure, toolExposure"
                    .to_string()
            )
        );
        assert_eq!(MCP_OVERRIDE_KEYS, ["enabled", "exposure", "toolExposure"]);
    }
}
