//! Translated from pi-web app/api/plugins/route.ts.
//!
//! GET /api/plugins lists the configured packages and standalone extensions,
//! their resources and counts. POST installs, removes, updates, enables,
//! disables, and switches standalone extensions, writing settings through the
//! SDK's SettingsManager. The SDK calls (`DefaultPackageManager::resolve`,
//! `SettingsManager`, package install/remove/update, settings locks) are
//! integration work; the entry shapes, decisions, normalization, and bulk
//! result rules are translated below.

use std::collections::BTreeMap;

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/plugins/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const PLUGINS_DYNAMIC: &str = "force-dynamic";

/// The POST actions, in the route's branch order.
pub const PLUGIN_ACTIONS: [&str; 7] = [
    "install",
    "remove",
    "update",
    "disable",
    "enable",
    "disable-extension",
    "enable-extension",
];

/// The error bodies, in source order.
pub const PLUGINS_UNTRUSTED: &str = "Untrusted API request";
pub const PLUGINS_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const PLUGINS_CWD_REQUIRED: &str = "cwd required";
pub const PLUGINS_ACTION_REQUIRED: &str = "action required";
pub const PLUGINS_ACCESS_DENIED: &str = "Access denied";
pub const PLUGINS_PACKAGES_ONLY: &str =
    "packages is only supported by enable and disable";
pub const PLUGINS_PACKAGES_INVALID: &str =
    "packages must be a list of { source, scope }";
pub const PLUGINS_PROJECT_TRUST: &str =
    "Project resources must be trusted before modifying project plugins";
pub const PLUGINS_SOURCE_REQUIRED: &str = "source required";
pub const PLUGINS_PROJECT_TRUST_UPDATE: &str =
    "Project resources must be trusted before updating project plugins";
pub const PLUGINS_PATH_REQUIRED: &str = "path required";
pub const PLUGINS_PACKAGE_NOT_CONFIGURED: &str = "Package is not configured";
pub const PLUGINS_FILTERED_PACKAGE_ERROR: &str =
    "Has resource filters, which disabling would remove; use the package's own switch";

/// The diagnostics' texts.
pub const PLUGINS_NOT_INSTALLED: &str =
    "Package is configured but not installed yet.";
pub const PLUGINS_PATH_MISSING: &str = "Configured package path was not found.";

/// The 500 catch branch.
pub const PLUGINS_ERROR_STATUS: u16 = 500;

/// `toPluginScope`: `"project"` stays `"project"`, anything else is global.
pub fn to_plugin_scope(scope: Option<&str>) -> &'static str {
    if scope == Some("project") {
        "project"
    } else {
        "global"
    }
}

/// `PluginResourceCounts`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PluginResourceCounts {
    pub extensions: u32,
    pub skills: u32,
    pub prompts: u32,
    pub themes: u32,
}

impl PluginResourceCounts {
    pub fn empty() -> Self {
        Self::default()
    }
    pub fn total(&self) -> u32 {
        self.extensions + self.skills + self.prompts + self.themes
    }
}

/// `emptyCounts()`.
pub fn empty_counts() -> PluginResourceCounts {
    PluginResourceCounts::empty()
}

/// `keyFor(source, scope)` — the scope and source joined by a NUL.
pub fn key_for(source: &str, scope: &str) -> String {
    format!("{scope}\0{source}")
}

/// One object-form `packages` entry. The route spreads unknown keys when it
/// re-enables an entry, so `extra` keeps them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageEntry {
    pub source: String,
    pub extensions: Option<Vec<String>>,
    pub skills: Option<Vec<String>>,
    pub prompts: Option<Vec<String>>,
    pub themes: Option<Vec<String>>,
    pub autoload: Option<bool>,
    pub extra: Vec<(String, String)>,
}

impl PackageEntry {
    pub fn source_only(source: &str) -> Self {
        Self {
            source: source.to_string(),
            extensions: None,
            skills: None,
            prompts: None,
            themes: None,
            autoload: None,
            extra: Vec::new(),
        }
    }
}

/// `PackageSource`: a bare string, or the object form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageSource {
    Name(String),
    Entry(PackageEntry),
}

impl PackageSource {
    /// `getPackageSource(entry)`.
    pub fn source(&self) -> &str {
        match self {
            PackageSource::Name(source) => source,
            PackageSource::Entry(entry) => &entry.source,
        }
    }
}

/// `isDisabledPackage`: only an object whose four resource lists are arrays
/// and all empty.
pub fn is_disabled_package(entry: &PackageSource) -> bool {
    match entry {
        PackageSource::Name(_) => false,
        PackageSource::Entry(entry) => {
            entry.extensions.as_ref().is_some_and(|list| list.is_empty())
                && entry.skills.as_ref().is_some_and(|list| list.is_empty())
                && entry.prompts.as_ref().is_some_and(|list| list.is_empty())
                && entry.themes.as_ref().is_some_and(|list| list.is_empty())
        }
    }
}

/// `hasEntrySettings`: an object that is not already disabled.
pub fn has_entry_settings(entry: &PackageSource) -> bool {
    matches!(entry, PackageSource::Entry(_)) && !is_disabled_package(entry)
}

/// `getDisabledPackages` over one scope's package list.
pub fn disabled_packages(global: &[PackageSource], project: &[PackageSource]) -> BTreeMap<String, bool> {
    let mut disabled = BTreeMap::new();
    for entry in global {
        disabled.insert(
            key_for(entry.source(), "global"),
            is_disabled_package(entry),
        );
    }
    for entry in project {
        disabled.insert(
            key_for(entry.source(), "project"),
            is_disabled_package(entry),
        );
    }
    disabled
}

/// `isDisabledPackage(entry) === disabled`.
pub fn already_in_state(entry: &PackageSource, disabled: bool) -> bool {
    is_disabled_package(entry) == disabled
}

/// The next entries plus the sources the scope did not configure and the
/// filtered entries left alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagesDisabled {
    pub next: Vec<PackageSource>,
    pub missing: Vec<String>,
    pub kept: Vec<String>,
    pub changed: bool,
}

fn emptied(entry: &PackageSource) -> PackageSource {
    match entry {
        PackageSource::Name(source) => PackageSource::Entry(PackageEntry {
            source: source.clone(),
            extensions: Some(Vec::new()),
            skills: Some(Vec::new()),
            prompts: Some(Vec::new()),
            themes: Some(Vec::new()),
            autoload: None,
            extra: Vec::new(),
        }),
        PackageSource::Entry(entry) => {
            let mut next = entry.clone();
            next.extensions = Some(Vec::new());
            next.skills = Some(Vec::new());
            next.prompts = Some(Vec::new());
            next.themes = Some(Vec::new());
            PackageSource::Entry(next)
        }
    }
}

fn restored(entry: &PackageSource) -> PackageSource {
    match entry {
        PackageSource::Name(_) => entry.clone(),
        PackageSource::Entry(entry) => {
            let mut rest = entry.clone();
            rest.extensions = None;
            rest.skills = None;
            rest.prompts = None;
            rest.themes = None;
            // `Object.keys(rest).length > 1`: source plus at least one key.
            let keys = 1 + rest.extra.len() + usize::from(rest.autoload.is_some());
            if keys > 1 {
                PackageSource::Entry(rest)
            } else {
                PackageSource::Name(entry.source.clone())
            }
        }
    }
}

/// `setPackagesDisabled` — disables or re-enables the given packages of one
/// scope with a single settings write. An entry already in the requested
/// state is left exactly as it is, and enabling keeps every key except the
/// emptied resource lists. With `keep_entry_settings`, disabling leaves a
/// filtered entry alone.
pub fn set_packages_disabled(
    current: &[PackageSource],
    sources: &[String],
    disabled: bool,
    keep_entry_settings: bool,
) -> PackagesDisabled {
    let mut missing = sources.to_vec();
    let mut kept = Vec::new();
    let mut changed = false;
    let mut next = Vec::with_capacity(current.len());
    for entry in current {
        let source = entry.source();
        if !sources.iter().any(|candidate| candidate == source) {
            next.push(entry.clone());
            continue;
        }
        missing.retain(|candidate| candidate != source);
        if already_in_state(entry, disabled) {
            next.push(entry.clone());
            continue;
        }
        if disabled && keep_entry_settings && has_entry_settings(entry) {
            kept.push(source.to_string());
            next.push(entry.clone());
            continue;
        }
        changed = true;
        next.push(if disabled {
            emptied(entry)
        } else {
            restored(entry)
        });
    }
    PackagesDisabled {
        next,
        missing,
        kept,
        changed,
    }
}

/// `isLocalPackageSource`: any source without a remote prefix.
pub fn is_local_package_source(source: &str) -> bool {
    let source = source.trim();
    ![
        "npm:",
        "git:",
        "github:",
        "http:",
        "https:",
        "ssh:",
        "builtin:",
    ]
    .iter()
    .any(|prefix| source.starts_with(prefix))
}

/// `removePackage`'s settings filter: `.filter(entry => source(entry).trim()
/// !== source)`, reporting whether anything matched.
pub fn remove_package_from_list(current: &[PackageSource], source: &str) -> Option<Vec<PackageSource>> {
    let next: Vec<PackageSource> = current
        .iter()
        .filter(|entry| entry.source().trim() != source)
        .cloned()
        .collect();
    if next.len() == current.len() {
        None
    } else {
        Some(next)
    }
}

/// `readPackageList`: a list of `{ source, scope }`, deduplicated by key, or
/// `None` when the value is not a list or an item has no non-empty source.
pub fn read_package_list(
    value: Option<&[(Option<&str>, Option<&str>)]>,
) -> Option<Vec<(String, String)>> {
    let value = value?;
    let mut packages: Vec<(String, String)> = Vec::new();
    for (source, scope) in value {
        let source = (*source)?.trim();
        if source.is_empty() {
            return None;
        }
        let scope = to_plugin_scope(*scope);
        let key = key_for(source, scope);
        if !packages
            .iter()
            .any(|(name, entry_scope)| key_for(name, entry_scope) == key)
        {
            packages.push((source.to_string(), scope.to_string()));
        }
    }
    Some(packages)
}

/// `getConfiguredVersion` — the version pinned in an npm or git source.
pub fn get_configured_version(source: &str) -> Option<String> {
    if let Some(npm_spec) = source.strip_prefix("npm:") {
        let last_at = npm_spec.rfind('@');
        let package_name_end = if npm_spec.starts_with('@') {
            npm_spec.find('/').unwrap_or(0)
        } else {
            0
        };
        return last_at
            .filter(|index| *index > package_name_end)
            .and_then(|index| npm_spec.get(index + 1..))
            .filter(|value| !value.is_empty())
            .map(|value| value.to_string());
    }
    let looks_like_url = source
        .split_once("://")
        .map(|(scheme, _)| {
            !scheme.is_empty() && scheme.chars().all(|ch| ch.is_ascii_lowercase())
        })
        .unwrap_or(false);
    if source.starts_with("git:") || looks_like_url {
        let last_at = source.rfind('@');
        let last_slash = source.rfind('/');
        let last_colon = source.rfind(':');
        let boundary = last_slash
            .into_iter()
            .chain(last_colon)
            .max();
        return last_at
            .filter(|index| boundary.map(|boundary| *index > boundary).unwrap_or(true))
            .and_then(|index| source.get(index + 1..))
            .filter(|value| !value.is_empty())
            .map(|value| value.to_string());
    }
    None
}

fn base_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn dir_name(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(index) if index > 0 => &path[..index],
        _ => "",
    }
}

/// `getResourceName(path, kind)`.
pub fn get_resource_name(path: &str, kind: &str) -> String {
    let file = base_name(path);
    let extension = file.rfind('.').map(|index| &file[index..]);
    if kind == "skill" && file.eq_ignore_ascii_case("skill.md") {
        return base_name(dir_name(path)).to_string();
    }
    if matches!(kind, "extension" | "theme" | "prompt") {
        if let Some(extension) = extension {
            if kind == "extension" && (file == "index.ts" || file == "index.js") {
                return base_name(dir_name(path)).to_string();
            }
            return file[..file.len() - extension.len()].to_string();
        }
    }
    file.to_string()
}

/// `getRelativePath` — forward slashes, and unchanged when the resource is
/// outside its base dir.
pub fn get_relative_path(base_dir: Option<&str>, path: &str) -> String {
    let Some(base_dir) = base_dir else {
        return path.to_string();
    };
    let normalized_path = path.replace('\\', "/");
    let normalized_base = base_dir.replace('\\', "/");
    let prefix = format!("{}/", normalized_base.trim_end_matches('/'));
    match normalized_path.strip_prefix(&prefix) {
        Some(relative) if !relative.is_empty() && !relative.starts_with("..") => {
            relative.to_string()
        }
        _ => path.to_string(),
    }
}

/// A resolved resource, as `collectResource` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedResource {
    pub path: String,
    pub enabled: bool,
    pub origin: String,
    pub source: String,
    pub scope: String,
    pub base_dir: Option<String>,
}

/// `PluginResourceInfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginResourceInfo {
    pub kind: String,
    pub name: String,
    pub path: String,
    pub relative_path: String,
}

/// `PluginStandaloneExtensionInfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginStandaloneExtensionInfo {
    pub kind: String,
    pub name: String,
    pub path: String,
    pub relative_path: String,
    pub scope: String,
    pub enabled: bool,
}

/// `toResourceInfo`.
pub fn to_resource_info(resource: &ResolvedResource, kind: &str) -> PluginResourceInfo {
    PluginResourceInfo {
        kind: kind.to_string(),
        name: get_resource_name(&resource.path, kind),
        path: resource.path.clone(),
        relative_path: get_relative_path(resource.base_dir.as_deref(), &resource.path),
    }
}

fn singular_kind(kind: &str) -> &'static str {
    match kind {
        "extensions" => "extension",
        "skills" => "skill",
        "prompts" => "prompt",
        _ => "theme",
    }
}

/// `collectResource`: only enabled resources of package origin count.
pub fn collect_resource(
    resource: &ResolvedResource,
    kind: &str,
    counts_by_package: &mut BTreeMap<String, PluginResourceCounts>,
    resources_by_package: &mut BTreeMap<String, Vec<PluginResourceInfo>>,
    totals: &mut PluginResourceCounts,
) {
    if !resource.enabled || resource.origin != "package" {
        return;
    }
    let key = key_for(&resource.source, &to_plugin_scope(Some(&resource.scope)));
    let counts = counts_by_package.entry(key.clone()).or_default();
    match kind {
        "extensions" => counts.extensions += 1,
        "skills" => counts.skills += 1,
        "prompts" => counts.prompts += 1,
        _ => counts.themes += 1,
    }
    match kind {
        "extensions" => totals.extensions += 1,
        "skills" => totals.skills += 1,
        "prompts" => totals.prompts += 1,
        _ => totals.themes += 1,
    }
    let resource_kind = singular_kind(kind);
    resources_by_package
        .entry(key)
        .or_default()
        .push(to_resource_info(resource, resource_kind));
}

/// `collectResources`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectedResources {
    pub counts_by_package: BTreeMap<String, PluginResourceCounts>,
    pub resources_by_package: BTreeMap<String, Vec<PluginResourceInfo>>,
    pub standalone_extensions: Vec<PluginStandaloneExtensionInfo>,
    pub totals: PluginResourceCounts,
}

pub fn collect_resources(
    extensions: &[ResolvedResource],
    skills: &[ResolvedResource],
    prompts: &[ResolvedResource],
    themes: &[ResolvedResource],
) -> CollectedResources {
    let mut counts_by_package = BTreeMap::new();
    let mut resources_by_package = BTreeMap::new();
    let mut totals = empty_counts();
    for resource in extensions {
        collect_resource(
            resource,
            "extensions",
            &mut counts_by_package,
            &mut resources_by_package,
            &mut totals,
        );
    }
    for resource in skills {
        collect_resource(
            resource,
            "skills",
            &mut counts_by_package,
            &mut resources_by_package,
            &mut totals,
        );
    }
    for resource in prompts {
        collect_resource(
            resource,
            "prompts",
            &mut counts_by_package,
            &mut resources_by_package,
            &mut totals,
        );
    }
    for resource in themes {
        collect_resource(
            resource,
            "themes",
            &mut counts_by_package,
            &mut resources_by_package,
            &mut totals,
        );
    }
    let standalone_extensions: Vec<PluginStandaloneExtensionInfo> = extensions
        .iter()
        .filter(|resource| resource.origin == "top-level")
        .map(|resource| {
            let info = to_resource_info(resource, "extension");
            PluginStandaloneExtensionInfo {
                kind: info.kind,
                name: info.name,
                path: info.path,
                relative_path: info.relative_path,
                scope: to_plugin_scope(Some(&resource.scope)).to_string(),
                enabled: resource.enabled,
            }
        })
        .collect();
    totals.extensions += standalone_extensions
        .iter()
        .filter(|extension| extension.enabled)
        .count() as u32;
    CollectedResources {
        counts_by_package,
        resources_by_package,
        standalone_extensions,
        totals,
    }
}

/// `PluginPackageInfo.status`.
pub fn package_status(disabled: bool, resource_count: u32, installed_path: Option<&str>) -> &'static str {
    if disabled {
        "disabled"
    } else if resource_count > 0 {
        "loaded"
    } else if installed_path.is_some() {
        "installed"
    } else {
        "missing"
    }
}

/// `isPluginSourceCheckable`'s local half: pinned npm versions, git refs, and
/// local sources are not checkable automatically. The npm/git parsing itself
/// lives in lib/plugin-updates.ts.
pub fn is_plugin_source_checkable(source: &str) -> bool {
    if is_local_package_source(source) {
        return false;
    }
    if let Some(npm_spec) = source.strip_prefix("npm:") {
        let name = if npm_spec.starts_with('@') {
            npm_spec
                .find('/')
                .and_then(|slash| npm_spec[slash + 1..].find('@').map(|at| slash + 1 + at))
        } else {
            npm_spec.find('@')
        };
        return name.is_none();
    }
    if source.starts_with("git:") || source.starts_with("http://") || source.starts_with("https://") || source.starts_with("ssh://") {
        // A ref is the `@` after the path or scp-style path's colon.
        let value = source.strip_prefix("git:").unwrap_or(source).trim();
        let after_scheme = value.split_once("://").map(|(_, rest)| rest).unwrap_or(value);
        return !after_scheme.contains('@');
    }
    false
}

/// `parsePluginAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginAction {
    Install,
    Remove,
    Update,
    Disable,
    Enable,
    DisableExtension,
    EnableExtension,
}

pub fn parse_plugin_action(action: Option<&str>) -> Option<PluginAction> {
    match action {
        Some("install") => Some(PluginAction::Install),
        Some("remove") => Some(PluginAction::Remove),
        Some("update") => Some(PluginAction::Update),
        Some("disable") => Some(PluginAction::Disable),
        Some("enable") => Some(PluginAction::Enable),
        Some("disable-extension") => Some(PluginAction::DisableExtension),
        Some("enable-extension") => Some(PluginAction::EnableExtension),
        _ => None,
    }
}

/// The POST guards, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginPostGuard {
    Untrusted,
    ContentType,
    CwdRequired,
    ActionRequired,
    AccessDenied,
    Ok,
}

pub fn plugin_post_guard(
    allowed: bool,
    json_content_type: bool,
    has_cwd: bool,
    has_action: bool,
    cwd_allowed: bool,
) -> PluginPostGuard {
    if !allowed {
        return PluginPostGuard::Untrusted;
    }
    if !json_content_type {
        return PluginPostGuard::ContentType;
    }
    if !has_cwd {
        return PluginPostGuard::CwdRequired;
    }
    if !has_action {
        return PluginPostGuard::ActionRequired;
    }
    if !cwd_allowed {
        return PluginPostGuard::AccessDenied;
    }
    PluginPostGuard::Ok
}

/// The bulk branch's checks: `packages` is only for enable/disable and must
/// parse.
pub fn plugin_bulk_decision(
    action: Option<PluginAction>,
    packages_present: bool,
    packages_valid: bool,
) -> Result<Option<Vec<(String, String)>>, &'static str> {
    if !packages_present {
        return Ok(None);
    }
    if !matches!(action, Some(PluginAction::Enable | PluginAction::Disable)) {
        return Err(PLUGINS_PACKAGES_ONLY);
    }
    if !packages_valid {
        return Err(PLUGINS_PACKAGES_INVALID);
    }
    Ok(Some(Vec::new()))
}

/// One bulk toggle result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginToggleResult {
    pub source: String,
    pub scope: String,
    pub error: Option<String>,
}

/// Error message for a project package of an untrusted project.
pub fn project_untrusted_error() -> &'static str {
    PLUGINS_PROJECT_TRUST
}

/// The sources of one scope among a package list.
pub fn sources_of_scope(packages: &[(String, String)], scope: &str) -> Vec<String> {
    packages
        .iter()
        .filter(|(_, package_scope)| package_scope == scope)
        .map(|(source, _)| source.clone())
        .collect()
}

/// `setPackageListDisabled`: each package gets its own result, so one refusal
/// does not stop the rest. The settings write and `drainErrors()` are
/// integration work; `settings_errors` carries the per-scope error read back.
pub fn set_package_list_disabled(
    global: &[PackageSource],
    project: &[PackageSource],
    packages: &[(String, String)],
    disabled: bool,
    project_trusted: bool,
    settings_errors: &BTreeMap<String, String>,
) -> Vec<PluginToggleResult> {
    let mut errors: BTreeMap<String, String> = BTreeMap::new();
    let mut global_next: Option<Vec<PackageSource>> = None;
    let mut project_next: Option<Vec<PackageSource>> = None;
    for scope in ["global", "project"] {
        let sources = sources_of_scope(packages, scope);
        if sources.is_empty() {
            continue;
        }
        if scope == "project" && !project_trusted {
            for source in sources {
                errors.insert(
                    key_for(&source, scope),
                    PLUGINS_PROJECT_TRUST.to_string(),
                );
            }
            continue;
        }
        let current = if scope == "project" {
            project
        } else {
            global
        };
        let outcome = set_packages_disabled(current, &sources, disabled, true);
        for source in outcome.missing {
            errors.insert(
                key_for(&source, scope),
                PLUGINS_PACKAGE_NOT_CONFIGURED.to_string(),
            );
        }
        for source in outcome.kept {
            errors.insert(
                key_for(&source, scope),
                PLUGINS_FILTERED_PACKAGE_ERROR.to_string(),
            );
        }
        if outcome.changed {
            if scope == "project" {
                project_next = Some(outcome.next);
            } else {
                global_next = Some(outcome.next);
            }
        }
    }
    let _ = (global_next, project_next);
    packages
        .iter()
        .map(|(source, scope)| {
            let error = settings_errors
                .get(scope)
                .cloned()
                .or_else(|| errors.get(&key_for(source, scope)).cloned());
            PluginToggleResult {
                source: source.clone(),
                scope: scope.clone(),
                error,
            }
        })
        .collect()
}

/// `setStandaloneExtensionEnabled`'s pattern: builtin resources keep their
/// path, others are made relative to their base dir.
pub fn extension_toggle_pattern(
    scope: &str,
    cwd: &str,
    agent_dir: &str,
    resource: &ResolvedResource,
) -> String {
    if resource.origin != "top-level" {
        return resource.path.clone();
    }
    if resource.source == "builtin" {
        return resource.path.clone();
    }
    let base_dir = resource
        .base_dir
        .clone()
        .unwrap_or_else(|| {
            if scope == "project" {
                format!("{cwd}/.pi")
            } else {
                agent_dir.to_string()
            }
        });
    get_relative_path(Some(&base_dir), &resource.path)
}

/// The new `extensions` list after one standalone extension is switched:
/// override entries for the same pattern go, and one `+pattern` or `-pattern`
/// is appended. A plain entry stays, since dropping it would drop the
/// extension itself.
pub fn toggle_extension_entries(
    entries: &[String],
    pattern: &str,
    enabled: bool,
) -> Vec<String> {
    let mut next: Vec<String> = entries
        .iter()
        .filter(|entry| {
            let is_override =
                entry.starts_with('!') || entry.starts_with('+') || entry.starts_with('-');
            !is_override || entry.get(1..) != Some(pattern)
        })
        .cloned()
        .collect();
    next.push(format!("{}{}", if enabled { "+" } else { "-" }, pattern));
    next
}

/// `setStandaloneExtensionEnabled`'s lookup: a top-level resource of the
/// requested scope and path.
pub fn find_standalone_extension<'a>(
    resources: &'a [ResolvedResource],
    scope: &str,
    path: &str,
) -> Option<&'a ResolvedResource> {
    resources.iter().find(|resource| {
        resource.origin == "top-level"
            && to_plugin_scope(Some(&resource.scope)) == scope
            && resource.path == path
    })
}

/// The single-action checks before the SDK work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginSingleDecision {
    ProjectTrustRequired,
    SourceRequired,
    PathRequired,
    NoMatchingPackage(String),
    NoMatchingExtension(String),
    UnsupportedAction(String),
    Ready(PluginAction),
}

pub fn plugin_single_decision(
    action: Option<&str>,
    scope: &str,
    project_trusted: bool,
    source: Option<&str>,
    path: Option<&str>,
    package_found: bool,
    extension_found: bool,
) -> PluginSingleDecision {
    if scope == "project" && !project_trusted {
        return PluginSingleDecision::ProjectTrustRequired;
    }
    let Some(action) = action else {
        return PluginSingleDecision::UnsupportedAction(String::new());
    };
    let Some(parsed) = parse_plugin_action(Some(action)) else {
        return PluginSingleDecision::UnsupportedAction(action.to_string());
    };
    match parsed {
        PluginAction::Install | PluginAction::Remove | PluginAction::Update | PluginAction::Disable | PluginAction::Enable => {
            let Some(source) = source else {
                return PluginSingleDecision::SourceRequired;
            };
            if parsed == PluginAction::Remove && !package_found {
                return PluginSingleDecision::NoMatchingPackage(source.to_string());
            }
        }
        PluginAction::DisableExtension | PluginAction::EnableExtension => {
            let Some(path) = path else {
                return PluginSingleDecision::PathRequired;
            };
            if !extension_found {
                return PluginSingleDecision::NoMatchingExtension(path.to_string());
            }
        }
    }
    PluginSingleDecision::Ready(parsed)
}

/// The exact refusal bodies that embed the request.
pub fn no_matching_package(source: &str) -> String {
    format!("No matching package found for {source}")
}

pub fn no_matching_extension(path: &str) -> String {
    format!("No matching extension found for {path}")
}

pub fn unsupported_action(action: &str) -> String {
    format!("Unsupported action: {action}")
}

/// `update` may run without a source only when no project package needs trust.
pub fn update_needs_source_or_trust(
    source: Option<&str>,
    project_trusted: bool,
    has_project_package: bool,
) -> Result<bool, &'static str> {
    if source.is_none() && !project_trusted && has_project_package {
        return Err(PLUGINS_PROJECT_TRUST_UPDATE);
    }
    // Only non-local sources are handed to the package manager.
    Ok(source.map(|source| !is_local_package_source(source)).unwrap_or(true))
}

// TODO(untranslated): DefaultPackageManager.resolve/listConfiguredPackages/
// installAndPersist/remove/update, SettingsManager create/flush/drainErrors
// and the settings package/extension setters, getAgentDir, getProjectTrustStatus,
// trustProject, readPackageMetadata's fs.stat/readFileSync/JSON.parse,
// invalidateModelRuntimeWithExtensions, Request.json(), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(source: &str) -> PackageSource {
        PackageSource::Name(source.to_string())
    }

    fn filtered(source: &str) -> PackageSource {
        PackageSource::Entry(PackageEntry {
            source: source.to_string(),
            extensions: Some(vec!["extensions/index.ts".into()]),
            skills: None,
            prompts: None,
            themes: None,
            autoload: None,
            extra: Vec::new(),
        })
    }

    #[test]
    fn route_matches_source() {
        assert!(ROUTE.starts_with("app/"));
    }

    #[test]
    fn disabled_shape_matches_source() {
        assert!(!is_disabled_package(&entry("npm:x")));
        let off = set_packages_disabled(&[entry("npm:x")], &["npm:x".into()], true, false);
        assert!(is_disabled_package(&off.next[0]));
        assert!(off.changed);
        assert!(off.missing.is_empty());
        let back = set_packages_disabled(&off.next, &["npm:x".into()], false, false);
        assert_eq!(back.next, vec![entry("npm:x")]);
        assert!(!is_disabled_package(&back.next[0]));
    }

    #[test]
    fn filtered_entries_are_kept_on_bulk_disable() {
        let current = vec![entry("alpha"), filtered("beta")];
        let outcome = set_packages_disabled(
            &current,
            &["alpha".into(), "beta".into()],
            true,
            true,
        );
        assert_eq!(outcome.kept, vec!["beta".to_string()]);
        assert!(is_disabled_package(&outcome.next[0]));
        assert!(!is_disabled_package(&outcome.next[1]));
        assert_eq!(outcome.next[1], filtered("beta"));
    }

    #[test]
    fn enabling_keeps_autoload_but_drops_empty_lists() {
        let current = vec![PackageSource::Entry(PackageEntry {
            source: "alpha".into(),
            extensions: Some(Vec::new()),
            skills: Some(Vec::new()),
            prompts: Some(Vec::new()),
            themes: Some(Vec::new()),
            autoload: Some(false),
            extra: Vec::new(),
        })];
        let outcome = set_packages_disabled(&current, &["alpha".into()], false, false);
        match &outcome.next[0] {
            PackageSource::Entry(entry) => {
                assert_eq!(entry.autoload, Some(false));
                assert!(entry.extensions.is_none());
            }
            _ => panic!("autoload keeps the object form"),
        }
    }

    #[test]
    fn package_lists_dedupe_and_validate() {
        let items = [
            (Some("npm:x"), Some("global")),
            (Some("npm:x"), Some("project")),
            (Some("npm:x"), Some("project")),
        ];
        let list = read_package_list(Some(&items)).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0], ("npm:x".into(), "global".into()));
        assert_eq!(list[1], ("npm:x".into(), "project".into()));
        assert!(read_package_list(None).is_none());
        assert!(read_package_list(Some(&[(Some(" "), Some("global"))])).is_none());
        assert_eq!(to_plugin_scope(Some("project")), "project");
        assert_eq!(to_plugin_scope(Some("other")), "global");
    }

    #[test]
    fn versions_and_resource_names() {
        assert_eq!(get_configured_version("npm:pkg@1.2.3"), Some("1.2.3".into()));
        assert_eq!(get_configured_version("npm:@scope/pkg@2.0.0"), Some("2.0.0".into()));
        assert_eq!(get_configured_version("npm:@scope/pkg"), None);
        assert_eq!(get_configured_version("github:user/repo@abc"), None);
        assert_eq!(
            get_configured_version("https://github.com/user/repo@abc"),
            Some("abc".into())
        );
        assert_eq!(get_configured_version("./local"), None);

        assert_eq!(get_resource_name("/x/skills/foo/SKILL.md", "skill"), "foo");
        assert_eq!(get_resource_name("/x/ext/index.ts", "extension"), "ext");
        assert_eq!(get_resource_name("/x/prompts/review.md", "prompt"), "review");
        assert_eq!(get_resource_name("/x/themes/dark.json", "theme"), "dark");
        assert_eq!(get_relative_path(Some("/x/ext"), "/x/ext/a/b.ts"), "a/b.ts");
        assert_eq!(get_relative_path(Some("/x/ext"), "/y/b.ts"), "/y/b.ts");
    }

    #[test]
    fn resources_and_totals() {
        let resource = ResolvedResource {
            path: "/agent/extensions/rtk.ts".into(),
            enabled: true,
            origin: "top-level".into(),
            source: String::new(),
            scope: "global".into(),
            base_dir: Some("/agent".into()),
        };
        let collected = collect_resources(&[resource], &[], &[], &[]);
        assert_eq!(collected.totals.extensions, 1);
        assert_eq!(collected.standalone_extensions.len(), 1);
        assert_eq!(collected.standalone_extensions[0].relative_path, "extensions/rtk.ts");
        assert_eq!(collected.standalone_extensions[0].name, "rtk");
        assert_eq!(package_status(true, 0, None), "disabled");
        assert_eq!(package_status(false, 1, None), "loaded");
        assert_eq!(package_status(false, 0, Some("/p")), "installed");
        assert_eq!(package_status(false, 0, None), "missing");
    }

    #[test]
    fn bulk_results_charge_errors_per_package() {
        let global = vec![entry("alpha"), filtered("beta")];
        let results = set_package_list_disabled(
            &global,
            &[],
            &[
                ("alpha".into(), "global".into()),
                ("beta".into(), "global".into()),
                ("missing".into(), "global".into()),
            ],
            true,
            true,
            &BTreeMap::new(),
        );
        assert_eq!(results[0].error, None);
        assert_eq!(results[1].error.as_deref(), Some(PLUGINS_FILTERED_PACKAGE_ERROR));
        assert_eq!(results[2].error.as_deref(), Some(PLUGINS_PACKAGE_NOT_CONFIGURED));
        let _ = global;
    }

    #[test]
    fn extension_toggle_rewrites_overrides_only() {
        let next = toggle_extension_entries(
            &["plain.ts".into(), "+ext/a.ts".into(), "-ext/a.ts".into(), "!ext/a.ts".into()],
            "ext/a.ts",
            true,
        );
        assert_eq!(next, vec!["plain.ts".to_string(), "+ext/a.ts".to_string()]);
        let next = toggle_extension_entries(&next, "ext/a.ts", false);
        assert_eq!(next, vec!["plain.ts".to_string(), "-ext/a.ts".to_string()]);
    }

    #[test]
    fn decisions_and_messages() {
        assert_eq!(
            plugin_post_guard(false, true, true, true, true),
            PluginPostGuard::Untrusted
        );
        assert_eq!(
            plugin_post_guard(true, false, true, true, true),
            PluginPostGuard::ContentType
        );
        assert_eq!(
            plugin_post_guard(true, true, false, true, true),
            PluginPostGuard::CwdRequired
        );
        assert_eq!(
            plugin_post_guard(true, true, true, false, true),
            PluginPostGuard::ActionRequired
        );
        assert_eq!(
            plugin_post_guard(true, true, true, true, false),
            PluginPostGuard::AccessDenied
        );
        assert_eq!(
            plugin_post_guard(true, true, true, true, true),
            PluginPostGuard::Ok
        );
        assert_eq!(
            plugin_single_decision(Some("remove"), "global", true, Some("npm:x"), None, false, false),
            PluginSingleDecision::NoMatchingPackage("npm:x".into())
        );
        assert_eq!(no_matching_package("npm:x"), "No matching package found for npm:x");
        assert_eq!(no_matching_extension("/x"), "No matching extension found for /x");
        assert_eq!(unsupported_action("fly"), "Unsupported action: fly");
        assert_eq!(
            update_needs_source_or_trust(None, false, true),
            Err(PLUGINS_PROJECT_TRUST_UPDATE)
        );
        assert_eq!(
            update_needs_source_or_trust(Some("npm:x"), true, true),
            Ok(true)
        );
        assert_eq!(
            update_needs_source_or_trust(Some("./local"), true, true),
            Ok(false)
        );
        assert_eq!(PLUGIN_ACTIONS[0], "install");
        assert_eq!(PLUGINS_DYNAMIC, "force-dynamic");
        assert_eq!(PLUGINS_ERROR_STATUS, 500);
        assert_eq!(
            is_plugin_source_checkable("npm:pkg@1.0.0"),
            false
        );
        assert_eq!(is_plugin_source_checkable("./local"), false);
        assert_eq!(is_plugin_source_checkable("npm:pkg"), true);
    }
}
