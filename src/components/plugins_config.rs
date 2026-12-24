//! Translated from pi-web components/PluginsConfig.tsx (plugins core).
//!
//! Settings › Plugins: installed plugin packages by scope, standalone
//! extensions, their group switches, update checks, and the source field's
//! normalisation.

/// The component's name.
pub const PLUGINS_CONFIG_COMPONENT: &str = "PluginsConfig";

/// A package's scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginScope {
    Project,
    Global,
}

impl PluginScope {
    pub fn as_str(self) -> &'static str {
        match self {
            PluginScope::Project => "project",
            PluginScope::Global => "global",
        }
    }
}

/// A package action.
pub const PLUGIN_ACTION_INSTALL: &str = "install";
pub const PLUGIN_ACTION_REMOVE: &str = "remove";
pub const PLUGIN_ACTION_UPDATE: &str = "update";
pub const PLUGIN_ACTION_DISABLE: &str = "disable";
pub const PLUGIN_ACTION_ENABLE: &str = "enable";

/// The source field's examples.
pub const PLUGIN_SOURCE_EXAMPLES: [&str; 3] = [
    "npm:@scope/pi-plugin",
    "git:https://github.com/user/repo",
    "/absolute/path/to/plugin",
];

/// `normalizePluginSourceInput`: a pasted `pi install <source>` keeps only its
/// source; anything else is left as typed (the trim happens where the source is
/// used).
pub fn normalize_plugin_source_input(value: &str) -> String {
    let trimmed = value.trim();
    let Some(rest) = trimmed.strip_prefix('$') else {
        return match strip_pi_install(trimmed) {
            Some(source) => source.to_string(),
            None => value.to_string(),
        };
    };
    match strip_pi_install(rest.trim_start()) {
        Some(source) => source.to_string(),
        None => value.to_string(),
    }
}

/// `^\$?\s*pi\s+install\s+(\S+)\s*$` without the leading `$` already
/// consumed: `pi` and `install` are separated by whitespace, and the source
/// holds none.
fn strip_pi_install(value: &str) -> Option<&str> {
    let rest = value.strip_prefix("pi")?;
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let rest = rest.trim_start_matches([' ', '\t']);
    let rest = rest.strip_prefix("install")?;
    let rest = rest.trim_start_matches([' ', '\t']);
    if rest.is_empty() || rest.contains(' ') || rest.contains('\t') {
        return None;
    }
    Some(rest)
}

/// `packageKey(pkg)`: `${scope}\0${source}`.
pub fn package_key(scope: PluginScope, source: &str) -> String {
    format!("{}\u{0}{}", scope.as_str(), source)
}

/// `extensionKey(extension)`: `extension\0${path}`.
pub fn extension_key(path: &str) -> String {
    format!("extension\u{0}{}", path)
}

/// A package, as far as the switch rules look at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageLike {
    pub scope: PluginScope,
    pub source: String,
    pub disabled: bool,
    /// `filtered` — its resource lists are narrowed by the user.
    pub filtered: bool,
    pub can_check_for_updates: bool,
}

/// The packages a scope's group switch would change: those not already in the
/// requested state. Standalone extensions switch one at a time in their own
/// detail, so they are never included. Switching a group off also leaves out a
/// filtered package: disabling empties its resource lists and nothing keeps the
/// filters, so that stays a decision for its own switch.
pub fn packages_to_switch(packages: &[PackageLike], enabled: bool) -> Vec<PackageLike> {
    packages
        .iter()
        .filter(|pkg| (!pkg.disabled) != enabled && (enabled || !pkg.filtered))
        .cloned()
        .collect()
}

/// Enabled filtered packages, which switching their group off leaves on.
pub fn filtered_packages_kept_on(packages: &[PackageLike]) -> Vec<PackageLike> {
    packages
        .iter()
        .filter(|pkg| !pkg.disabled && pkg.filtered)
        .cloned()
        .collect()
}

/// A package status as shown; English keeps the lower-case API value.
pub fn status_label_key(status: &str) -> String {
    format!("plugins.status.{}", status)
}

/// The status dot's colour.
pub fn status_color(status: &str) -> &'static str {
    match status {
        "loaded" => "var(--accent)",
        "installed" => "var(--warning)",
        "disabled" => "var(--text-dim)",
        _ => "var(--danger)",
    }
}

/// A resource count's label key and its short name's key.
pub const RESOURCE_COUNT_KEY: &str = "i18n.resourceCount";
pub const RESOURCE_EXTENSION_SHORT_KEY: &str = "i18n.extensionShort";
pub const RESOURCE_SKILL_SHORT_KEY: &str = "i18n.skillShort";
pub const RESOURCE_PROMPT_SHORT_KEY: &str = "i18n.promptShort";
pub const RESOURCE_THEME_SHORT_KEY: &str = "i18n.themeShort";

/// The summaries' separator.
pub const SUMMARY_SEPARATOR: &str = " · ";

/// The other summary keys.
pub const KEY_NO_RESOURCES: &str = "i18n.noResources";
pub const KEY_INSTALLED_VERSION: &str = "i18n.installedVersion";
pub const KEY_CONFIGURED_VERSION: &str = "i18n.configuredVersion";
pub const KEY_UNKNOWN: &str = "i18n.unknown";

/// One resource count: its i18n key, the count, and the short label's key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceCount {
    pub label_key: &'static str,
    pub count: u64,
}

/// The footer's resource totals, in the order of a package's resource summary:
/// extensions, skills, prompts, themes.
pub fn totals_summary(totals: [u64; 4]) -> Vec<ResourceCount> {
    [
        RESOURCE_EXTENSION_SHORT_KEY,
        RESOURCE_SKILL_SHORT_KEY,
        RESOURCE_PROMPT_SHORT_KEY,
        RESOURCE_THEME_SHORT_KEY,
    ]
    .iter()
    .zip(totals)
    .map(|(label_key, count)| ResourceCount {
        label_key,
        count,
    })
    .collect()
}

/// `diagnosticText(diagnostic)`: `${type}: ${source ? `${source}: ` : ""}${message}`.
pub fn diagnostic_text(kind: &str, source: Option<&str>, message: &str) -> String {
    let source = source
        .map(|source| format!("{}: ", source))
        .unwrap_or_default();
    format!("{}: {}{}", kind, source, message)
}

/// `resourceSummary(pkg, t)`: a zero count is left out; with none left the
/// summary says so.
pub fn resource_summary(counts: [u64; 4]) -> Vec<ResourceCount> {
    totals_summary(counts)
        .into_iter()
        .filter(|count| count.count > 0)
        .collect()
}

/// `resourceSummary`'s empty case.
pub fn resource_summary_is_empty(summary: &[ResourceCount]) -> bool {
    summary.is_empty()
}

/// `versionSummary(pkg, t)`: the installed version, then the configured one;
/// with neither it says unknown.
pub fn version_summary(version: Option<&str>, configured_version: Option<&str>) -> Vec<VersionPart> {
    let mut parts = Vec::new();
    if let Some(version) = version {
        if !version.is_empty() {
            parts.push(VersionPart {
                key: KEY_INSTALLED_VERSION,
                version: version.to_string(),
            });
        }
    }
    if let Some(configured) = configured_version {
        if !configured.is_empty() {
            parts.push(VersionPart {
                key: KEY_CONFIGURED_VERSION,
                version: configured.to_string(),
            });
        }
    }
    parts
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionPart {
    pub key: &'static str,
    pub version: String,
}

/// Where pi installs a package of this scope (`DefaultPackageManager`'s npm and
/// git roots).
pub fn install_location(scope: PluginScope, cwd: &str) -> String {
    match scope {
        PluginScope::Project => format!(
            "{}/.pi/{{npm,git}}",
            crate::lib::display_path::shorten_path(cwd)
        ),
        PluginScope::Global => "~/.pi/agent/{npm,git}".to_string(),
    }
}

/// `findInstalledPackage(packages, source, scope)`: the exact source, then the
/// one with `npm:` added, then any source ending with what was typed.
pub fn find_installed_package(
    packages: &[PackageLike],
    source: &str,
    scope: PluginScope,
) -> Option<PackageLike> {
    let trimmed = source.trim();
    let without_npm_prefix = trimmed.strip_prefix("npm:").unwrap_or(trimmed);
    let with_npm = format!("npm:{}", without_npm_prefix);
    packages
        .iter()
        .find(|pkg| pkg.scope == scope && pkg.source == trimmed)
        .or_else(|| {
            packages
                .iter()
                .find(|pkg| pkg.scope == scope && pkg.source == with_npm)
        })
        .or_else(|| {
            packages
                .iter()
                .find(|pkg| pkg.scope == scope && pkg.source.ends_with(trimmed))
        })
        .cloned()
}

/// The packages grouped by scope: project first, then global, and only the
/// scopes that have packages.
pub fn grouped_packages(packages: &[PackageLike]) -> Vec<(PluginScope, Vec<PackageLike>)> {
    [PluginScope::Project, PluginScope::Global]
        .iter()
        .map(|scope| {
            (
                *scope,
                packages
                    .iter()
                    .filter(|pkg| pkg.scope == *scope)
                    .cloned()
                    .collect::<Vec<PackageLike>>(),
            )
        })
        .filter(|(_, group)| !group.is_empty())
        .collect()
}

/// `setAddMode((current) => (packages.length === 0 && standaloneExtensions.length
/// === 0) || current)` — an empty list opens the add panel, and it stays open
/// once opened.
pub fn add_mode_after_load(package_count: usize, extension_count: usize, current: bool) -> bool {
    (package_count == 0 && extension_count == 0) || current
}

/// `setSelected`: the current key while it still names a package or an
/// extension, else the first package, else the first extension, else none.
pub fn plugins_selection(
    package_keys: &[String],
    extension_keys: &[String],
    current: Option<&str>,
) -> Option<String> {
    if let Some(current) = current {
        if package_keys.iter().any(|key| key == current)
            || extension_keys.iter().any(|key| key == current)
        {
            return Some(current.to_string());
        }
    }
    package_keys
        .first()
        .or_else(|| extension_keys.first())
        .cloned()
}

/// `data?.projectResourcesLoaded ?? true`.
pub fn project_resources_loaded(value: Option<bool>) -> bool {
    value.unwrap_or(true)
}

/// The endpoints the panel asks.
pub const PLUGINS_ENDPOINT: &str = "/api/plugins";
pub const PLUGINS_CHECK_ENDPOINT: &str = "/api/plugins/check";
pub const PLUGINS_JSON_CONTENT_TYPE: &str = "application/json";

/// `fetch(`/api/plugins?cwd=${encodeURIComponent(cwd)}`)`.
pub fn plugins_list_url(cwd: &str) -> String {
    format!("{}?cwd={}", PLUGINS_ENDPOINT, encode_uri_component(cwd))
}

/// The update check's body: `JSON.stringify({ cwd, source, scope })` — one
/// package names its source and scope; a check of all of them names neither.
pub fn plugin_check_body(cwd: &str, pkg: Option<&PackageLike>) -> String {
    format!(
        "{{\"cwd\":{},\"source\":{},\"scope\":{}}}",
        json_string(cwd),
        json_string_or_null(pkg.map(|pkg| pkg.source.as_str())),
        json_string_or_null(pkg.map(|pkg| pkg.scope.as_str()))
    )
}

/// An action's body: `JSON.stringify({ action, cwd, source, scope })`.
pub fn plugin_action_body(
    action: &str,
    cwd: &str,
    source: Option<&str>,
    scope: Option<PluginScope>,
) -> String {
    format!(
        "{{\"action\":{},\"cwd\":{},\"source\":{},\"scope\":{}}}",
        json_string(action),
        json_string(cwd),
        json_string_or_null(source),
        json_string_or_null(scope.map(|scope| scope.as_str()))
    )
}

/// `checkForUpdates(pkg?)`: one package's key, or every package that can check.
pub fn plugin_check_targets(pkg: Option<&PackageLike>, packages: &[PackageLike]) -> Vec<String> {
    match pkg {
        Some(pkg) => vec![package_key(pkg.scope, &pkg.source)],
        None => packages
            .iter()
            .filter(|pkg| pkg.can_check_for_updates)
            .map(|pkg| package_key(pkg.scope, &pkg.source))
            .collect(),
    }
}

/// `checkForUpdates` returns early with no keys.
pub fn plugin_check_allowed(keys: &[String]) -> bool {
    !keys.is_empty()
}

fn json_string_or_null(value: Option<&str>) -> String {
    match value {
        Some(value) => json_string(value),
        None => "null".to_string(),
    }
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
        {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

// TODO(untranslated): the JSX trees (`PluginsConfig`, `PackageDetail`,
// `AddPluginPanel`, `StandaloneExtensionDetail`, `ResourceList`), the action
// handlers, `SettingsUi`'s split view, `useI18n`, `readJsonOrThrow`
// (lib/fetch-json), `errorMessage` (lib/errors),
// `getLastSettingsSelection`/`setLastSettingsSelection`
// (lib/settings-navigation), `projectTrustReloadKey`/`scopeLabel`/`itemsToSwitch`
// (components/settings-ui-helpers) and `shortenPath` (lib/display-path) — React
// rendering and those lookups are not translated here.

#[cfg(test)]
mod tests {
    use super::*;

    fn pkg(scope: PluginScope, source: &str, disabled: bool, filtered: bool) -> PackageLike {
        PackageLike {
            scope,
            source: source.to_string(),
            disabled,
            filtered,
            can_check_for_updates: false,
        }
    }

    #[test]
    fn plugins_config_matches_source() {
        assert_eq!(PLUGINS_CONFIG_COMPONENT, "PluginsConfig");
        assert_eq!(PLUGINS_ENDPOINT, "/api/plugins");
        assert_eq!(PLUGIN_SOURCE_EXAMPLES.len(), 3);
    }
    #[test]
    fn source_input() {
        assert_eq!(
            normalize_plugin_source_input("  pi install npm:@a/b  "),
            "npm:@a/b"
        );
        assert_eq!(
            normalize_plugin_source_input("$ pi install git:https://x/y"),
            "git:https://x/y"
        );
        assert_eq!(
            normalize_plugin_source_input("$pi install /a/b"),
            "/a/b"
        );
        // Anything else is returned as typed.
        assert_eq!(normalize_plugin_source_input("npm:@a/b "), "npm:@a/b ");
        assert_eq!(normalize_plugin_source_input("pi install a b"), "pi install a b");
        assert_eq!(normalize_plugin_source_input("pi add a"), "pi add a");
        assert_eq!(normalize_plugin_source_input("piinstall a"), "piinstall a");
    }
    #[test]
    fn keys() {
        assert_eq!(
            package_key(PluginScope::Global, "npm:a"),
            "global\u{0}npm:a"
        );
        assert_eq!(extension_key("/x"), "extension\u{0}/x");
        assert_eq!(status_label_key("loaded"), "plugins.status.loaded");
    }
    #[test]
    fn group_switches() {
        let packages = vec![
            pkg(PluginScope::Global, "a", false, false),
            pkg(PluginScope::Global, "b", true, false),
            pkg(PluginScope::Global, "c", false, true),
        ];
        let to_enable = packages_to_switch(&packages, true);
        assert_eq!(
            to_enable.iter().map(|pkg| pkg.source.as_str()).collect::<Vec<_>>(),
            vec!["b"]
        );
        // Switching off leaves out a filtered package.
        let to_disable = packages_to_switch(&packages, false);
        assert_eq!(
            to_disable.iter().map(|pkg| pkg.source.as_str()).collect::<Vec<_>>(),
            vec!["a"]
        );
        assert_eq!(
            filtered_packages_kept_on(&packages)
                .iter()
                .map(|pkg| pkg.source.as_str())
                .collect::<Vec<_>>(),
            vec!["c"]
        );
    }
    #[test]
    fn statuses_and_summaries() {
        assert_eq!(status_color("loaded"), "var(--accent)");
        assert_eq!(status_color("installed"), "var(--warning)");
        assert_eq!(status_color("disabled"), "var(--text-dim)");
        assert_eq!(status_color("error"), "var(--danger)");
        let totals = totals_summary([1, 0, 2, 0]);
        assert_eq!(totals.len(), 4);
        assert_eq!(totals[0].label_key, "i18n.extensionShort");
        let summary = resource_summary([1, 0, 2, 0]);
        assert_eq!(summary.len(), 2);
        assert!(!resource_summary_is_empty(&summary));
        assert!(resource_summary_is_empty(&resource_summary([0, 0, 0, 0])));
        assert_eq!(
            diagnostic_text("warning", Some("a/b"), "bad"),
            "warning: a/b: bad"
        );
        assert_eq!(diagnostic_text("error", None, "bad"), "error: bad");
        assert_eq!(SUMMARY_SEPARATOR, " · ");
        let versions = version_summary(Some("1.0"), Some("2.0"));
        assert_eq!(versions.len(), 2);
        assert_eq!(versions[0].key, "i18n.installedVersion");
        assert!(version_summary(None, None).is_empty());
        assert!(version_summary(Some(""), None).is_empty());
    }
    #[test]
    fn locations_and_lookup() {
        assert_eq!(
            install_location(PluginScope::Global, "/p"),
            "~/.pi/agent/{npm,git}"
        );
        assert_eq!(
            install_location(PluginScope::Project, "/p"),
            "/p/.pi/{npm,git}"
        );
        assert_eq!(
            install_location(PluginScope::Project, "/home/u/p"),
            "~/p/.pi/{npm,git}"
        );
        let packages = vec![
            pkg(PluginScope::Global, "npm:a", false, false),
            pkg(PluginScope::Project, "npm:b", false, false),
        ];
        assert_eq!(
            find_installed_package(&packages, " npm:a ", PluginScope::Global)
                .unwrap()
                .source,
            "npm:a"
        );
        // The npm: prefix may be added.
        assert_eq!(
            find_installed_package(&packages, "a", PluginScope::Global)
                .unwrap()
                .source,
            "npm:a"
        );
        // Otherwise a source that ends with what was typed matches.
        assert_eq!(
            find_installed_package(&packages, "b", PluginScope::Project)
                .unwrap()
                .source,
            "npm:b"
        );
        assert!(find_installed_package(&packages, "npm:b", PluginScope::Global).is_none());
    }
    #[test]
    fn grouping_and_selection() {
        let packages = vec![
            pkg(PluginScope::Global, "g", false, false),
            pkg(PluginScope::Project, "p", false, false),
        ];
        let groups = grouped_packages(&packages);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, PluginScope::Project);
        assert_eq!(groups[1].0, PluginScope::Global);
        assert!(grouped_packages(&[]).is_empty());
        assert!(add_mode_after_load(0, 0, false));
        assert!(add_mode_after_load(1, 0, true));
        assert!(!add_mode_after_load(1, 0, false));
        let package_keys = vec!["global\u{0}g".to_string()];
        let extension_keys = vec!["extension\u{0}/x".to_string()];
        assert_eq!(
            plugins_selection(&package_keys, &extension_keys, Some("extension\u{0}/x")).as_deref(),
            Some("extension\u{0}/x")
        );
        assert_eq!(
            plugins_selection(&package_keys, &extension_keys, Some("gone")).as_deref(),
            Some("global\u{0}g")
        );
        assert_eq!(
            plugins_selection(&[], &extension_keys, None).as_deref(),
            Some("extension\u{0}/x")
        );
        assert_eq!(plugins_selection(&[], &[], None), None);
        assert!(project_resources_loaded(None));
        assert!(!project_resources_loaded(Some(false)));
    }
    #[test]
    fn requests() {
        assert_eq!(plugins_list_url("/p a"), "/api/plugins?cwd=%2Fp%20a");
        let pkg = PackageLike {
            can_check_for_updates: true,
            ..pkg(PluginScope::Global, "npm:a", false, false)
        };
        assert_eq!(
            plugin_check_body("/p", Some(&pkg)),
            "{\"cwd\":\"/p\",\"source\":\"npm:a\",\"scope\":\"global\"}"
        );
        assert_eq!(
            plugin_check_body("/p", None),
            "{\"cwd\":\"/p\",\"source\":null,\"scope\":null}"
        );
        assert_eq!(
            plugin_action_body("install", "/p", Some("npm:a"), Some(PluginScope::Project)),
            "{\"action\":\"install\",\"cwd\":\"/p\",\"source\":\"npm:a\",\"scope\":\"project\"}"
        );
        assert_eq!(
            plugin_check_targets(None, &[pkg.clone()]),
            vec!["global\u{0}npm:a".to_string()]
        );
        assert_eq!(
            plugin_check_targets(Some(&pkg), &[]),
            vec!["global\u{0}npm:a".to_string()]
        );
        assert!(plugin_check_allowed(&["k".to_string()]));
        assert!(!plugin_check_allowed(&[]));
    }
}
