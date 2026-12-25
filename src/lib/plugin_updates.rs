//! Translated from pi-web `lib/plugin-updates.ts`: checking pi packages for a newer version, for the
//! Plugins panel's update button.

use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_links::ParseJsonc;
use crate::lib::node_cli::{
    node_cli_invocation, NodeCliInvocation, NodeCliLookupOptions, NodeCliName,
};
use crate::lib::npm_source::parse_npm_source;
use crate::lib::project_command_env::sanitize_project_command_environment;

pub const MODULE: &str = "lib/plugin-updates.ts";

/// `execFile`'s timeout for an update check's child.
pub const UPDATE_CHECK_TIMEOUT_MS: u64 = 10_000;

/// A pi package as the settings declare it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredPackage {
    pub source: String,
    /// `"user"` or `"project"`, as settings.json writes it.
    pub scope: String,
    /// Where pi installed it, when it did.
    pub installed_path: Option<String>,
}

/// `PluginScope`: `project` stays `project`; anything else is a global package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginScope {
    Project,
    Global,
}

impl PluginScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Global => "global",
        }
    }
}

/// `PluginUpdateResult["state"]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginUpdateState {
    UpToDate,
    UpdateAvailable,
    Unsupported,
    Error,
}

impl PluginUpdateState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UpToDate => "up-to-date",
            Self::UpdateAvailable => "update-available",
            Self::Unsupported => "unsupported",
            Self::Error => "error",
        }
    }
}

/// `PluginUpdateResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginUpdateResult {
    pub source: String,
    pub scope: PluginScope,
    pub display_name: String,
    /// `"npm"` or `"git"`.
    pub kind: String,
    pub state: PluginUpdateState,
    pub message: Option<String>,
}

/// `toPluginScope()`.
pub fn to_plugin_scope(scope: Option<&str>) -> PluginScope {
    match scope {
        Some("project") => PluginScope::Project,
        _ => PluginScope::Global,
    }
}

/// `value.slice(from)` of a source, `None` when it is too short.
fn slice_from(value: &str, from: usize) -> Option<String> {
    if from > value.len() || !value.is_char_boundary(from) {
        return None;
    }
    Some(value[from..].to_string())
}

/// `hasGitRef()`: whether the source names a branch, tag or commit (`git@host:repo.git@v1`).
pub fn has_git_ref(source: &str) -> bool {
    let value = match source.strip_prefix("git:") {
        Some(rest) => rest.trim().to_string(),
        None => source.trim().to_string(),
    };
    // `^git@[^:]+:(.+)$`: an scp-style git path.
    if let Some(rest) = value.strip_prefix("git@") {
        if let Some(index) = rest.find(':') {
            if index > 0 {
                if let Some(path) = slice_from(rest, index + 1) {
                    if !path.is_empty() {
                        return path.contains('@');
                    }
                }
            }
        }
    }
    if value.contains("://") {
        return match crate::lib::model_discovery::parse_url(&value) {
            // `new URL(value).pathname.replace(/^\/+/, "").includes("@")`.
            Some(url) => url.path.trim_start_matches('/').contains('@'),
            None => false,
        };
    }
    match value.find('/') {
        Some(slash) => slice_from(&value, slash + 1)
            .map(|rest| rest.contains('@'))
            .unwrap_or(false),
        None => false,
    }
}

/// Whether the source is one the check can follow: an npm tag or range, or a git URL without a ref.
pub fn is_plugin_source_checkable(source: &str) -> bool {
    if let Some(npm) = parse_npm_source(source) {
        // `valid(npm.version ?? "") === null`: a pinned version is not checked.
        return !semver::valid(npm.version.as_deref().unwrap_or(""));
    }
    if source.starts_with("git:") || starts_with_scheme(source) {
        return !has_git_ref(source);
    }
    false
}

/// `/^(https?|ssh|git):\/\//i`.
fn starts_with_scheme(source: &str) -> bool {
    let lower = source.to_ascii_lowercase();
    ["http://", "https://", "ssh://", "git://"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
}

/// `result()`.
pub fn result(
    pkg: &ConfiguredPackage,
    state: PluginUpdateState,
    message: Option<String>,
) -> PluginUpdateResult {
    let npm = parse_npm_source(&pkg.source);
    PluginUpdateResult {
        source: pkg.source.clone(),
        scope: to_plugin_scope(Some(&pkg.scope)),
        display_name: npm
            .as_ref()
            .map(|npm| npm.name.clone())
            .unwrap_or_else(|| pkg.source.clone()),
        kind: if npm.is_some() { "npm" } else { "git" }.to_string(),
        state,
        message,
    }
}

/// The environment of an update check's `npm view` / `git` child: the host's without `PORT`,
/// `NODE_ENV`, `NEXT_*` and `PI_WEB_PASSWORD` (ADR 0001). npm runs in the project folder and reads its
/// `.npmrc`, which expands `${VAR}` from this environment into the registry it names, auth tokens
/// included.
///
/// `sanitizeProjectCommandEnvironment()` is `lib/project-command-env.rs`'s, as the source imports it:
/// the host's variables without the ones that configure or guard this process. `windows` is
/// `process.platform === "win32"`, where the dropped names compare case-insensitively.
pub fn update_check_environment(
    overrides: Option<&[(String, String)]>,
    base: &[(String, String)],
    windows: bool,
) -> Vec<(String, String)> {
    let merged: Vec<(String, String)> = match overrides {
        Some(overrides) => {
            let mut merged = base.to_vec();
            for (name, value) in overrides {
                match merged.iter_mut().find(|(key, _)| key == name) {
                    Some(slot) => slot.1 = value.clone(),
                    None => merged.push((name.clone(), value.clone())),
                }
            }
            merged
        }
        None => base.to_vec(),
    };
    sanitize_project_command_environment(&merged, if windows { "win32" } else { "" })
}

/// `nodeCliInvocation("npm", args)`: the bundled `npm-cli.js` through `node` when it is there, else
/// the bare command. `lib/node-cli.rs` is the translation.
pub fn npm_cli_invocation(args: &[String]) -> NodeCliInvocation {
    node_cli_invocation(NodeCliName::Npm, args, &NodeCliLookupOptions::default())
}

/// `join(installedPath, "package.json")`.
fn package_json_path(installed_path: &str) -> String {
    let separator = if installed_path.ends_with('/') {
        ""
    } else {
        "/"
    };
    format!("{installed_path}{separator}package.json")
}

/// `readInstalledVersion()`: the version the installed package declares.
pub fn read_installed_version(package_json: &str, parse: ParseJsonc<'_>) -> Result<String, String> {
    let parsed = parse(package_json)?;
    match parsed.get("version") {
        Some(ConfigValue::String(version)) if semver::valid(version) => Ok(version.clone()),
        _ => Err("Installed package version is unavailable.".to_string()),
    }
}

/// `readLatestVersion()`: the version `npm view --json` answered with, the newest that satisfies
/// `range` when the source pinned one.
pub fn read_latest_version(
    stdout: &str,
    range: Option<&str>,
    parse: ParseJsonc<'_>,
) -> Result<String, String> {
    let parsed = parse(stdout.trim())?;
    if let ConfigValue::String(version) = &parsed {
        if semver::valid(version) {
            return Ok(version.clone());
        }
    }
    if let ConfigValue::Array(values) = &parsed {
        let versions: Vec<String> = values
            .iter()
            .filter_map(|value| match value {
                ConfigValue::String(version) if semver::valid(version) => Some(version.clone()),
                _ => None,
            })
            .collect();
        let latest = match range {
            Some(range) => semver::max_satisfying(&versions, range),
            None => {
                let mut versions = versions;
                versions.sort_by(|a, b| semver::rcompare(a, b));
                versions.first().cloned()
            }
        };
        if let Some(latest) = latest {
            return Ok(latest);
        }
    }
    Err("Unexpected response from npm view.".to_string())
}

/// The pieces of the host `checkPluginUpdates()` needs.
///
/// TODO(untranslated): `getAgentDir()`, `getProjectTrustStatus()`, `SettingsManager.create()` and
/// `DefaultPackageManager.listConfiguredPackages()` are pi's SDK and its trust store, and
/// `process.env` is the host's. A caller lists the packages, its npm command and its environment.
pub struct PluginUpdateContext<'a> {
    pub cwd: String,
    /// `listConfiguredPackages()`.
    pub packages: Vec<ConfiguredPackage>,
    /// `settingsManager.getNpmCommand()`.
    pub npm_command: Option<Vec<String>>,
    /// `isPiOffline()`.
    pub offline: bool,
    /// `process.platform === "win32"`.
    pub windows: bool,
    /// `process.env`.
    pub env: Vec<(String, String)>,
    /// `execFileAsync()`: the child's stdout, or the error it failed with.
    pub run_command:
        Box<dyn Fn(&str, &[String], &str, &[(String, String)]) -> Result<String, String> + 'a>,
    /// `nodeCliInvocation("npm", args)`: what a bare `npm` runs as. `npm_cli_invocation()` is the
    /// crate's, through `lib/node-cli.rs`; a test passes its own.
    pub npm_invocation: Box<dyn Fn(&[String]) -> NodeCliInvocation + 'a>,
    /// `existsSync()`.
    pub exists: Box<dyn Fn(&str) -> bool + 'a>,
    /// `readFileSync(path, "utf8")`.
    pub read_text: Box<dyn Fn(&str) -> Result<String, String> + 'a>,
    /// `JSON.parse()`.
    pub parse: ParseJsonc<'a>,
}

/// `checkNpmPackage()`: the installed version against the newest npm publishes.
fn check_npm_package(
    pkg: &ConfiguredPackage,
    context: &PluginUpdateContext<'_>,
) -> Result<PluginUpdateResult, String> {
    let installed_path = match &pkg.installed_path {
        Some(path) if (context.exists)(path) => path,
        _ => {
            return Ok(result(
                pkg,
                PluginUpdateState::Error,
                Some("Package is not installed.".to_string()),
            ))
        }
    };
    let Some(npm) = parse_npm_source(&pkg.source) else {
        return Ok(result(pkg, PluginUpdateState::Unsupported, None));
    };
    let npm_command = context.npm_command.clone().unwrap_or_default();
    // `const [command = "npm", ...commandArgs] = npmCommand ?? []`.
    let (command, command_args) = match npm_command.split_first() {
        Some((command, rest)) => (command.clone(), rest.to_vec()),
        None => ("npm".to_string(), Vec::new()),
    };
    if command.is_empty() {
        return Ok(result(
            pkg,
            PluginUpdateState::Error,
            Some("Invalid npmCommand.".to_string()),
        ));
    }
    let current = read_installed_version(
        &(context.read_text)(&package_json_path(installed_path))?,
        context.parse,
    )?;
    let mut args = command_args;
    args.push("view".to_string());
    args.push(npm.spec.clone());
    args.push("version".to_string());
    args.push("--json".to_string());
    let env = update_check_environment(None, &context.env, context.windows);
    // A bare `npm` resolves to `npm.cmd` on Windows, which `execFile` cannot spawn (CVE-2024-27980);
    // `nodeCliInvocation("npm", args)` runs the bundled `npm-cli.js` through `node` instead.
    let (command, args) = if command == "npm" {
        let invocation = (context.npm_invocation)(&args);
        (invocation.command, invocation.args)
    } else {
        (command, args)
    };
    let stdout = (context.run_command)(&command, &args, &context.cwd, &env)?;
    let range = match &npm.version {
        Some(version) if semver::valid_range(version) => Some(version.clone()),
        _ => None,
    };
    let latest = read_latest_version(&stdout, range.as_deref(), context.parse)?;
    let state = if semver::gt(&latest, &current) {
        PluginUpdateState::UpdateAvailable
    } else {
        PluginUpdateState::UpToDate
    };
    Ok(result(pkg, state, None))
}

/// `checkGitPackage()`: the installed commit against the remote's.
fn check_git_package(
    pkg: &ConfiguredPackage,
    context: &PluginUpdateContext<'_>,
) -> Result<PluginUpdateResult, String> {
    let installed_path = match &pkg.installed_path {
        Some(path) if (context.exists)(path) => path.clone(),
        _ => {
            return Ok(result(
                pkg,
                PluginUpdateState::Error,
                Some("Package is not installed.".to_string()),
            ))
        }
    };
    let mut git_env = context.env.clone();
    match git_env
        .iter_mut()
        .find(|(name, _)| name == "GIT_TERMINAL_PROMPT")
    {
        Some(slot) => slot.1 = "0".to_string(),
        None => git_env.push(("GIT_TERMINAL_PROMPT".to_string(), "0".to_string())),
    }
    let env = update_check_environment(None, &git_env, context.windows);
    let git = |args: Vec<&str>| -> Result<String, String> {
        let args: Vec<String> = args.into_iter().map(|arg| arg.to_string()).collect();
        (context.run_command)("git", &args, &installed_path, &env)
    };
    let local = git(vec!["rev-parse", "HEAD"])?.trim().to_string();
    // `.catch(() => "")`: a branch without an upstream is not an error.
    let upstream = git(vec!["rev-parse", "--abbrev-ref", "@{upstream}"])
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let reference = match upstream.strip_prefix("origin/") {
        Some(branch) => format!("refs/heads/{branch}"),
        None => "HEAD".to_string(),
    };
    let remote_output = git(vec!["ls-remote", "origin", &reference])?;
    let remote = first_remote_hash(&remote_output)
        .ok_or_else(|| format!("Failed to determine remote {reference}."))?;
    let state = if local == remote {
        PluginUpdateState::UpToDate
    } else {
        PluginUpdateState::UpdateAvailable
    };
    Ok(result(pkg, state, None))
}

/// `/^([0-9a-f]{40,64})\s+/m`: the first hash at the start of a line, lowercase.
fn first_remote_hash(output: &str) -> Option<String> {
    for line in output.split('\n') {
        let hash: String = line
            .chars()
            .take_while(|character| character.is_ascii_hexdigit())
            .collect();
        let length = hash.chars().count();
        if (40..=64).contains(&length) {
            let after = line.chars().nth(length);
            if after.is_none_or(|character| character.is_whitespace()) {
                return Some(hash.to_lowercase());
            }
        }
    }
    None
}

/// `checkPluginUpdates()`: one result per configured package, in the order they were listed.
///
/// A `filter` narrows the check to one source and scope, as the panel's per-package button does.
pub fn check_plugin_updates(
    context: &PluginUpdateContext<'_>,
    filter: Option<&PluginUpdateFilter>,
) -> Vec<PluginUpdateResult> {
    let mut results = Vec::new();
    for pkg in &context.packages {
        if let Some(filter) = filter {
            if let Some(source) = &filter.source {
                let matches = pkg.source == *source
                    && filter
                        .scope
                        .map(|scope| to_plugin_scope(Some(&pkg.scope)) == scope)
                        .unwrap_or(false);
                if !matches {
                    continue;
                }
            }
        }
        if !is_plugin_source_checkable(&pkg.source) {
            results.push(result(
                pkg,
                PluginUpdateState::Unsupported,
                Some("Pinned or local packages cannot be checked automatically.".to_string()),
            ));
            continue;
        }
        if context.offline {
            results.push(result(
                pkg,
                PluginUpdateState::Error,
                Some("Update checks are disabled while PI_OFFLINE is set.".to_string()),
            ));
            continue;
        }
        let outcome = if parse_npm_source(&pkg.source).is_some() {
            check_npm_package(pkg, context)
        } else {
            check_git_package(pkg, context)
        };
        results.push(match outcome {
            Ok(result) => result,
            Err(error) => result(pkg, PluginUpdateState::Error, Some(error)),
        });
    }
    results
}

/// The `filter` `checkPluginUpdates()` narrows to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginUpdateFilter {
    pub source: Option<String>,
    pub scope: Option<PluginScope>,
}

/// The parts of `semver` this file uses: `valid`, `validRange`, `gt`, `maxSatisfying` and `rcompare`.
///
/// `semver` is npm's dependency, not part of pi-web's source, and the crate has no semver crate: this
/// is a port of the strict parsing and of the range syntax npm sources use (`=`, `<`, `<=`, `>`, `>=`,
/// `^`, `~`, x-ranges, `||`). Pre-release ordering follows semver's rules; a pre-release is never
/// satisfied by a range without one, as `semver` decides.
pub mod semver {
    use std::cmp::Ordering;

    /// One dot-separated part of a version.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Identifier {
        Number(u64),
        Text(String),
    }

    /// A parsed version: `major.minor.patch`, with its pre-release identifiers.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Version {
        pub major: u64,
        pub minor: u64,
        pub patch: u64,
        pub prerelease: Vec<Identifier>,
    }

    impl Version {
        pub fn new(major: u64, minor: u64, patch: u64) -> Self {
            Self {
                major,
                minor,
                patch,
                prerelease: Vec::new(),
            }
        }

        pub fn is_prerelease(&self) -> bool {
            !self.prerelease.is_empty()
        }
    }

    /// A numeric identifier without leading zeros, `0` itself excepted.
    fn parse_number(text: &str) -> Option<u64> {
        if text.is_empty() || !text.chars().all(|character| character.is_ascii_digit()) {
            return None;
        }
        if text.len() > 1 && text.starts_with('0') {
            return None;
        }
        text.parse::<u64>().ok()
    }

    /// The pre-release part, `-a.1.b`.
    fn parse_prerelease(text: &str) -> Option<Vec<Identifier>> {
        if text.is_empty() {
            return None;
        }
        let mut identifiers = Vec::new();
        for part in text.split('.') {
            if part.is_empty()
                || !part
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '-')
            {
                return None;
            }
            match parse_number(part) {
                Some(number) => identifiers.push(Identifier::Number(number)),
                None => identifiers.push(Identifier::Text(part.to_string())),
            }
        }
        Some(identifiers)
    }

    /// `valid()`: a strict `major.minor.patch[-prerelease][+build]` version.
    pub fn parse(text: &str) -> Option<Version> {
        let text = text.trim();
        if text.is_empty() || text.chars().any(|character| character.is_whitespace()) {
            return None;
        }
        // Build metadata is ignored, as semver's own `Version` does.
        let text = match text.find('+') {
            Some(index) => {
                let build = &text[index + 1..];
                if build.is_empty()
                    || !build.split('.').all(|part| {
                        !part.is_empty()
                            && part.chars().all(|character| {
                                character.is_ascii_alphanumeric() || character == '-'
                            })
                    })
                {
                    return None;
                }
                &text[..index]
            }
            None => text,
        };
        let (core, prerelease) = match text.find('-') {
            Some(index) => (&text[..index], Some(parse_prerelease(&text[index + 1..])?)),
            None => (text, None),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return None;
        }
        Some(Version {
            major: parse_number(parts[0])?,
            minor: parse_number(parts[1])?,
            patch: parse_number(parts[2])?,
            prerelease: prerelease.unwrap_or_default(),
        })
    }

    /// `valid(text) !== null`.
    pub fn valid(text: &str) -> bool {
        parse(text).is_some()
    }

    fn compare_identifiers(left: &Identifier, right: &Identifier) -> Ordering {
        match (left, right) {
            (Identifier::Number(a), Identifier::Number(b)) => a.cmp(b),
            (Identifier::Number(_), Identifier::Text(_)) => Ordering::Less,
            (Identifier::Text(_), Identifier::Number(_)) => Ordering::Greater,
            (Identifier::Text(a), Identifier::Text(b)) => a.cmp(b),
        }
    }

    /// `semver.compare()`: precedence, pre-release included.
    pub fn compare(left: &Version, right: &Version) -> Ordering {
        left.major
            .cmp(&right.major)
            .then_with(|| left.minor.cmp(&right.minor))
            .then_with(|| left.patch.cmp(&right.patch))
            .then_with(|| match (left.is_prerelease(), right.is_prerelease()) {
                (false, false) => Ordering::Equal,
                // A version with a pre-release has lower precedence.
                (false, true) => Ordering::Greater,
                (true, false) => Ordering::Less,
                (true, true) => {
                    for (a, b) in left.prerelease.iter().zip(right.prerelease.iter()) {
                        let order = compare_identifiers(a, b);
                        if order != Ordering::Equal {
                            return order;
                        }
                    }
                    left.prerelease.len().cmp(&right.prerelease.len())
                }
            })
    }

    /// `gt(latest, current)`.
    pub fn gt(left: &str, right: &str) -> bool {
        match (parse(left), parse(right)) {
            (Some(left), Some(right)) => compare(&left, &right) == Ordering::Greater,
            _ => false,
        }
    }

    /// `rcompare`: descending precedence.
    pub fn rcompare(left: &str, right: &str) -> Ordering {
        match (parse(left), parse(right)) {
            (Some(left), Some(right)) => compare(&right, &left),
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (None, None) => Ordering::Equal,
        }
    }

    /// A part of a range's version that may be an `x`-range.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Part {
        Number(u64),
        Wildcard,
    }

    /// One comparator of a range: an operator and the version it applies to.
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Comparator {
        Any,
        Exact(Version),
        Greater(Version),
        GreaterOrEqual(Version),
        Less(Version),
        LessOrEqual(Version),
        Caret(Vec<Part>),
        Tilde(Vec<Part>),
        XRange(Vec<Part>),
    }

    fn parse_part(text: &str) -> Option<Part> {
        match text {
            "x" | "X" | "*" => Some(Part::Wildcard),
            _ => parse_number(text).map(Part::Number),
        }
    }

    /// The core of a range's version: 1 to 3 parts, `v` allowed in front, plus its pre-release.
    fn parse_parts(text: &str) -> Option<(Vec<Part>, Vec<Identifier>)> {
        let text = match text.strip_prefix('v') {
            Some(rest) => rest,
            None => text,
        };
        let text = match text.find('+') {
            Some(index) => &text[..index],
            None => text,
        };
        let (text, prerelease) = match text.find('-') {
            Some(index) => (&text[..index], parse_prerelease(&text[index + 1..])?),
            None => (text, Vec::new()),
        };
        if text.is_empty() {
            return None;
        }
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() > 3 {
            return None;
        }
        let mut parsed = Vec::new();
        for part in parts {
            parsed.push(parse_part(part)?);
        }
        // Anything after a wildcard is a wildcard too.
        let mut seen_wildcard = false;
        for part in parsed.iter_mut() {
            if seen_wildcard {
                *part = Part::Wildcard;
            }
            if *part == Part::Wildcard {
                seen_wildcard = true;
            }
        }
        Some((parsed, prerelease))
    }

    fn version_of(parts: &[Part], prerelease: &[Identifier]) -> Version {
        let number = |index: usize| match parts.get(index) {
            Some(Part::Number(value)) => *value,
            _ => 0,
        };
        Version {
            major: number(0),
            minor: number(1),
            patch: number(2),
            prerelease: prerelease.to_vec(),
        }
    }

    /// The upper bound of `^` and `~`, exclusive.
    fn upper_of(parts: &[Part], caret: bool) -> Option<Version> {
        let major = match parts.first() {
            Some(Part::Number(value)) => *value,
            _ => return None,
        };
        let minor = match parts.get(1) {
            Some(Part::Number(value)) => Some(*value),
            _ => None,
        };
        let patch = match parts.get(2) {
            Some(Part::Number(value)) => Some(*value),
            _ => None,
        };
        if caret {
            // `^1.2.3` < 2.0.0, `^0.2.3` < 0.3.0, `^0.0.3` < 0.0.4, `^1.2` < 2.0.0.
            return Some(match (major, minor, patch) {
                (0, Some(0), Some(patch)) => Version::new(0, 0, patch + 1),
                (0, Some(minor), _) => Version::new(0, minor + 1, 0),
                _ => Version::new(major + 1, 0, 0),
            });
        }
        // `~1.2.3` < 1.3.0, `~1.2` < 1.3.0, `~1` < 2.0.0.
        Some(match minor {
            Some(minor) if patch.is_some() || parts.len() > 1 => Version::new(major, minor + 1, 0),
            _ => Version::new(major + 1, 0, 0),
        })
    }

    fn parse_comparator(text: &str) -> Option<Comparator> {
        let text = text.trim();
        if text.is_empty()
            || text == "*"
            || text == "x"
            || text == "X"
            || text.eq_ignore_ascii_case("latest")
        {
            return Some(Comparator::Any);
        }
        for (prefix, build) in [
            (">=", 0),
            ("<=", 1),
            ("^", 2),
            ("~>", 3),
            ("~", 3),
            (">", 4),
            ("<", 5),
            ("=", 6),
        ] {
            if let Some(rest) = text.strip_prefix(prefix) {
                let (parts, prerelease) = parse_parts(rest.trim())?;
                let wildcard = parts.contains(&Part::Wildcard);
                let version = version_of(&parts, &prerelease);
                return Some(match build {
                    0 => Comparator::GreaterOrEqual(version),
                    1 => Comparator::LessOrEqual(version),
                    2 => {
                        if wildcard {
                            Comparator::XRange(parts)
                        } else {
                            Comparator::Caret(parts)
                        }
                    }
                    3 => {
                        if wildcard {
                            Comparator::XRange(parts)
                        } else {
                            Comparator::Tilde(parts)
                        }
                    }
                    4 => Comparator::Greater(version),
                    5 => Comparator::Less(version),
                    _ => {
                        if wildcard {
                            Comparator::XRange(parts)
                        } else {
                            Comparator::Exact(version)
                        }
                    }
                });
            }
        }
        let (parts, prerelease) = parse_parts(text)?;
        if parts.contains(&Part::Wildcard) || parts.len() < 3 {
            return Some(Comparator::XRange(parts));
        }
        Some(Comparator::Exact(version_of(&parts, &prerelease)))
    }

    /// `validRange(text)`: whether the text is a range semver understands.
    pub fn valid_range(text: &str) -> bool {
        let text = text.trim();
        if text.is_empty() {
            return false;
        }
        text.split("||").all(|alternative| {
            let alternative = alternative.trim();
            if alternative.is_empty() {
                return false;
            }
            alternative
                .split_whitespace()
                .all(|comparator| parse_comparator(comparator).is_some())
        })
    }

    fn holds(comparator: &Comparator, version: &Version) -> bool {
        match comparator {
            Comparator::Any => true,
            Comparator::Exact(exact) => compare(version, exact) == Ordering::Equal,
            Comparator::Greater(bound) => compare(version, bound) == Ordering::Greater,
            Comparator::GreaterOrEqual(bound) => compare(version, bound) != Ordering::Less,
            Comparator::Less(bound) => compare(version, bound) == Ordering::Less,
            Comparator::LessOrEqual(bound) => compare(version, bound) != Ordering::Greater,
            Comparator::Caret(parts) => {
                let lower = version_of(parts, &[]);
                compare(version, &lower) != Ordering::Less
                    && upper_of(parts, true)
                        .map(|upper| compare(version, &upper) == Ordering::Less)
                        .unwrap_or(true)
            }
            Comparator::Tilde(parts) => {
                let lower = version_of(parts, &[]);
                compare(version, &lower) != Ordering::Less
                    && upper_of(parts, false)
                        .map(|upper| compare(version, &upper) == Ordering::Less)
                        .unwrap_or(true)
            }
            Comparator::XRange(parts) => {
                let lower = version_of(parts, &[]);
                let upper = upper_of(parts, false);
                compare(version, &lower) != Ordering::Less
                    && upper
                        .map(|upper| compare(version, &upper) == Ordering::Less)
                        .unwrap_or(true)
            }
        }
    }

    /// The version a comparator names, for the pre-release rule.
    fn reference(comparator: &Comparator) -> Option<&Version> {
        match comparator {
            Comparator::Any => None,
            Comparator::Exact(bound)
            | Comparator::Greater(bound)
            | Comparator::GreaterOrEqual(bound)
            | Comparator::Less(bound)
            | Comparator::LessOrEqual(bound) => Some(bound),
            _ => None,
        }
    }

    /// A pre-release version only satisfies a comparator set that itself names a pre-release of the same
    /// `major.minor.patch`, as `semver` decides.
    fn allows_prerelease(comparators: &[Comparator], version: &Version) -> bool {
        if !version.is_prerelease() {
            return true;
        }
        comparators.iter().any(|comparator| {
            reference(comparator).is_some_and(|bound| {
                bound.is_prerelease()
                    && bound.major == version.major
                    && bound.minor == version.minor
                    && bound.patch == version.patch
            })
        })
    }

    /// `satisfies(version, range)`.
    pub fn satisfies(version: &Version, range: &str) -> bool {
        if !valid_range(range) {
            return false;
        }
        range.split("||").any(|alternative| {
            let comparators: Vec<Comparator> = alternative
                .split_whitespace()
                .filter_map(parse_comparator)
                .collect();
            allows_prerelease(&comparators, version)
                && comparators
                    .iter()
                    .all(|comparator| holds(comparator, version))
        })
    }

    /// `maxSatisfying(versions, range)`: the highest version that satisfies it.
    pub fn max_satisfying(versions: &[String], range: &str) -> Option<String> {
        let mut best: Option<(String, Version)> = None;
        for version in versions {
            let Some(parsed) = parse(version) else {
                continue;
            };
            if !satisfies(&parsed, range) {
                continue;
            }
            let higher = match &best {
                Some((_, current)) => compare(&parsed, current) == Ordering::Greater,
                None => true,
            };
            if higher {
                best = Some((version.clone(), parsed));
            }
        }
        best.map(|(version, _)| version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// A `parseJsonc` stand-in for the small documents the tests write.
    fn parse(text: &str) -> Result<ConfigValue, String> {
        let mut chars = text.trim().chars().peekable();
        parse_value(&mut chars)
    }

    fn parse_value(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    ) -> Result<ConfigValue, String> {
        skip_space(chars);
        match chars.peek().copied() {
            Some('{') => {
                chars.next();
                let mut entries: Vec<(String, ConfigValue)> = Vec::new();
                loop {
                    skip_space(chars);
                    match chars.peek().copied() {
                        Some('}') => {
                            chars.next();
                            return Ok(ConfigValue::Object(entries));
                        }
                        Some(',') => {
                            chars.next();
                        }
                        Some('"') => {
                            let key = parse_string(chars)?;
                            skip_space(chars);
                            if chars.next() != Some(':') {
                                return Err("Unexpected token in JSON".to_string());
                            }
                            entries.push((key, parse_value(chars)?));
                        }
                        _ => return Err("Unexpected token in JSON".to_string()),
                    }
                }
            }
            Some('[') => {
                chars.next();
                let mut items = Vec::new();
                loop {
                    skip_space(chars);
                    match chars.peek().copied() {
                        Some(']') => {
                            chars.next();
                            return Ok(ConfigValue::Array(items));
                        }
                        Some(',') => {
                            chars.next();
                        }
                        _ => items.push(parse_value(chars)?),
                    }
                }
            }
            Some('"') => Ok(ConfigValue::String(parse_string(chars)?)),
            Some('n') => expect(chars, "null").map(|_| ConfigValue::Null),
            Some('t') => expect(chars, "true").map(|_| ConfigValue::Bool(true)),
            Some('f') => expect(chars, "false").map(|_| ConfigValue::Bool(false)),
            _ => {
                let mut number = String::new();
                while let Some(character) = chars.peek().copied() {
                    if character.is_ascii_digit() || "+-.eE".contains(character) {
                        number.push(character);
                        chars.next();
                    } else {
                        break;
                    }
                }
                number
                    .parse::<f64>()
                    .map(ConfigValue::Number)
                    .map_err(|_| "Unexpected token in JSON".to_string())
            }
        }
    }

    fn skip_space(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
        while chars
            .peek()
            .is_some_and(|character| character.is_whitespace())
        {
            chars.next();
        }
    }

    fn expect(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
        word: &str,
    ) -> Result<(), String> {
        for expected in word.chars() {
            if chars.next() != Some(expected) {
                return Err("Unexpected token in JSON".to_string());
            }
        }
        Ok(())
    }

    fn parse_string(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    ) -> Result<String, String> {
        if chars.next() != Some('"') {
            return Err("Unexpected token in JSON".to_string());
        }
        let mut text = String::new();
        loop {
            match chars.next() {
                Some('"') => return Ok(text),
                Some('\\') => match chars.next() {
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some(other) => text.push(other),
                    None => return Err("Unterminated string in JSON".to_string()),
                },
                Some(character) => text.push(character),
                None => return Err("Unterminated string in JSON".to_string()),
            }
        }
    }

    fn pkg(source: &str, scope: &str, installed: Option<&str>) -> ConfiguredPackage {
        ConfiguredPackage {
            source: source.to_string(),
            scope: scope.to_string(),
            installed_path: installed.map(|path| path.to_string()),
        }
    }

    /// The files the fake host has, keyed by path.
    type Files = RefCell<Vec<(String, String)>>;
    /// The commands the fake host was asked to run.
    type Calls = RefCell<Vec<(String, Vec<String>, String)>>;

    /// A host whose files, commands and answers the test sets up.
    struct FakeHost {
        files: Files,
        calls: Calls,
        answers: RefCell<Vec<Result<String, String>>>,
    }

    impl FakeHost {
        fn new(files: Vec<(&str, &str)>) -> Self {
            Self {
                files: RefCell::new(
                    files
                        .into_iter()
                        .map(|(path, text)| (path.to_string(), text.to_string()))
                        .collect(),
                ),
                calls: RefCell::new(Vec::new()),
                answers: RefCell::new(Vec::new()),
            }
        }

        fn answering(self, answers: Vec<Result<String, String>>) -> Self {
            *self.answers.borrow_mut() = answers;
            self
        }

        fn exists(&self, path: &str) -> bool {
            self.files.borrow().iter().any(|(key, _)| {
                key == path || (path.ends_with('/') || key.starts_with(&format!("{path}/")))
            })
        }

        fn read_text(&self, path: &str) -> Result<String, String> {
            match self.files.borrow().iter().find(|(key, _)| key == path) {
                Some((_, text)) => Ok(text.clone()),
                None => Err(format!("ENOENT: no such file, open '{path}'")),
            }
        }

        fn run(
            &self,
            command: &str,
            args: &[String],
            cwd: &str,
            _env: &[(String, String)],
        ) -> Result<String, String> {
            self.calls
                .borrow_mut()
                .push((command.to_string(), args.to_vec(), cwd.to_string()));
            let mut answers = self.answers.borrow_mut();
            if answers.is_empty() {
                return Err("no answer was set up".to_string());
            }
            answers.remove(0)
        }
    }

    fn ctx<'a>(host: &'a FakeHost, packages: Vec<ConfiguredPackage>) -> PluginUpdateContext<'a> {
        PluginUpdateContext {
            cwd: "/work".to_string(),
            packages,
            npm_command: None,
            offline: false,
            windows: false,
            env: vec![("PATH".to_string(), "/usr/bin".to_string())],
            run_command: Box::new(|command, args, cwd, env| host.run(command, args, cwd, env)),
            npm_invocation: Box::new(|args| NodeCliInvocation {
                command: "npm".to_string(),
                args: args.to_vec(),
            }),
            exists: Box::new(|path| host.exists(path)),
            read_text: Box::new(|path| host.read_text(path)),
            parse: &parse,
        }
    }

    #[test]
    fn a_scope_is_project_or_global() {
        assert_eq!(to_plugin_scope(Some("project")), PluginScope::Project);
        assert_eq!(to_plugin_scope(Some("user")), PluginScope::Global);
        assert_eq!(to_plugin_scope(None), PluginScope::Global);
        assert_eq!(PluginScope::Project.as_str(), "project");
        assert_eq!(PluginScope::Global.as_str(), "global");
    }

    #[test]
    fn a_source_with_a_ref_is_pinned() {
        for source in [
            "git:https://host/acme/repo.git@v1",
            "git:git@github.com:acme/repo.git@main",
            "git@github.com:acme/repo.git@main",
            "https://host/acme/repo.git@v2",
            "git:acme/repo@main",
        ] {
            assert!(has_git_ref(source), "{source}");
        }
        for source in [
            "git:https://host/acme/repo.git",
            "git:git@github.com:acme/repo.git",
            "https://host/acme/repo.git",
            "git:acme/repo",
            "acme",
        ] {
            assert!(!has_git_ref(source), "{source}");
        }
    }

    #[test]
    fn only_a_tag_range_or_plain_git_url_can_be_checked() {
        for source in [
            "npm:acme",
            "npm:@acme/pi-plugin",
            "npm:acme@^1.0.0",
            "npm:acme@~1.2",
            "npm:acme@latest",
            "npm:acme@=1.2.3",
            "git:https://host/acme/repo.git",
            "https://host/acme/repo.git",
            "ssh://git@host/acme/repo.git",
        ] {
            assert!(is_plugin_source_checkable(source), "{source}");
        }
        for source in [
            "npm:acme@1.2.3",
            "git:https://host/acme/repo.git@v1",
            "git:acme/repo@main",
            "file:../acme",
            "github:acme/repo",
        ] {
            assert!(!is_plugin_source_checkable(source), "{source}");
        }
    }

    #[test]
    fn a_result_names_the_package_the_way_the_panel_does() {
        let npm = result(
            &pkg("npm:@acme/pi-plugin@^1.0.0", "project", None),
            PluginUpdateState::UpToDate,
            None,
        );
        assert_eq!(npm.display_name, "@acme/pi-plugin");
        assert_eq!(npm.kind, "npm");
        assert_eq!(npm.scope, PluginScope::Project);
        assert_eq!(npm.state.as_str(), "up-to-date");
        assert_eq!(npm.message, None);
        let git = result(
            &pkg("git:https://host/acme/repo.git", "user", None),
            PluginUpdateState::Error,
            Some("boom".to_string()),
        );
        assert_eq!(git.display_name, "git:https://host/acme/repo.git");
        assert_eq!(git.kind, "git");
        assert_eq!(git.scope, PluginScope::Global);
        assert_eq!(git.state.as_str(), "error");
        assert_eq!(git.message.as_deref(), Some("boom"));
    }

    #[test]
    fn the_environment_of_a_check_drops_the_hosts_runtime_variables() {
        let base = vec![
            ("PATH".to_string(), "/usr/bin".to_string()),
            ("PORT".to_string(), "3000".to_string()),
            ("NODE_ENV".to_string(), "production".to_string()),
            (
                "NEXT_PUBLIC_API".to_string(),
                "http://localhost".to_string(),
            ),
            ("PI_WEB_PASSWORD".to_string(), "hunter2".to_string()),
            ("NPM_TOKEN".to_string(), "secret".to_string()),
        ];
        let env = update_check_environment(None, &base, false);
        assert_eq!(
            env,
            vec![
                ("PATH".to_string(), "/usr/bin".to_string()),
                ("NPM_TOKEN".to_string(), "secret".to_string()),
            ]
        );
        // An override replaces a value and adds one; it is sanitized with the rest.
        let env = update_check_environment(
            Some(&[
                ("PATH".to_string(), "/opt/bin".to_string()),
                ("GIT_TERMINAL_PROMPT".to_string(), "0".to_string()),
                ("PORT".to_string(), "4000".to_string()),
            ]),
            &base,
            false,
        );
        assert_eq!(
            env,
            vec![
                ("PATH".to_string(), "/opt/bin".to_string()),
                ("NPM_TOKEN".to_string(), "secret".to_string()),
                ("GIT_TERMINAL_PROMPT".to_string(), "0".to_string()),
            ]
        );
        // On Windows the names compare without case.
        let windows = vec![
            ("port".to_string(), "3000".to_string()),
            ("Path".to_string(), "C:\\".to_string()),
        ];
        assert_eq!(
            update_check_environment(None, &windows, true),
            vec![("Path".to_string(), "C:\\".to_string())]
        );
        assert_eq!(update_check_environment(None, &windows, false).len(), 2);
    }

    #[test]
    fn the_installed_version_comes_from_package_json() {
        assert_eq!(
            read_installed_version("{\"version\":\"1.2.3\"}", &parse).unwrap(),
            "1.2.3"
        );
        for text in ["{\"version\":\"^1.2.3\"}", "{}", "{\"version\":3}", "[]"] {
            assert_eq!(
                read_installed_version(text, &parse).unwrap_err(),
                "Installed package version is unavailable.",
                "{text}"
            );
        }
    }

    #[test]
    fn the_latest_version_comes_from_npm_view() {
        assert_eq!(
            read_latest_version("\"1.4.0\"", None, &parse).unwrap(),
            "1.4.0"
        );
        // A list: the highest, or the highest that satisfies the range.
        let list = "[\"1.0.0\",\"1.4.0\",\"2.0.0\",\"not a version\"]";
        assert_eq!(read_latest_version(list, None, &parse).unwrap(), "2.0.0");
        assert_eq!(
            read_latest_version(list, Some("^1.0.0"), &parse).unwrap(),
            "1.4.0"
        );
        assert_eq!(
            read_latest_version(list, Some("~1.0.0"), &parse).unwrap(),
            "1.0.0"
        );
        // Valid JSON that names no usable version.
        for stdout in ["\"latest\"", "[]", "[1, 2]", "{}"] {
            assert_eq!(
                read_latest_version(stdout, None, &parse).unwrap_err(),
                "Unexpected response from npm view.",
                "{stdout}"
            );
        }
        // Text that is not JSON fails at the parse, as `JSON.parse` does.
        assert!(read_latest_version("nope", None, &parse)
            .unwrap_err()
            .contains("Unexpected token"));
    }

    #[test]
    fn an_npm_package_is_compared_with_what_npm_publishes() {
        let host = FakeHost::new(vec![("/pi/acme/package.json", "{\"version\":\"1.0.0\"}")])
            .answering(vec![Ok("\"1.4.0\"".to_string())]);
        let context = ctx(&host, vec![pkg("npm:acme", "project", Some("/pi/acme"))]);
        let results = check_plugin_updates(&context, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].state, PluginUpdateState::UpdateAvailable);
        assert_eq!(results[0].message, None);
        assert_eq!(
            host.calls.borrow().as_slice(),
            &[(
                "npm".to_string(),
                vec!["view", "acme", "version", "--json"]
                    .into_iter()
                    .map(|arg| arg.to_string())
                    .collect::<Vec<String>>(),
                "/work".to_string()
            )]
        );

        // The same version: up to date.
        let host = FakeHost::new(vec![("/pi/acme/package.json", "{\"version\":\"1.4.0\"}")])
            .answering(vec![Ok("\"1.4.0\"".to_string())]);
        let context = ctx(&host, vec![pkg("npm:acme", "project", Some("/pi/acme"))]);
        assert_eq!(
            check_plugin_updates(&context, None)[0].state,
            PluginUpdateState::UpToDate
        );
    }

    #[test]
    fn a_configured_npm_command_is_used_and_a_range_picks_the_version() {
        let host = FakeHost::new(vec![("/pi/acme/package.json", "{\"version\":\"1.0.0\"}")])
            .answering(vec![Ok("[\"1.0.0\",\"1.4.0\",\"2.0.0\"]".to_string())]);
        let mut context = ctx(
            &host,
            vec![pkg("npm:acme@^1.0.0", "user", Some("/pi/acme"))],
        );
        context.npm_command = Some(vec![
            "/opt/npm".to_string(),
            "--no-update-notifier".to_string(),
        ]);
        let results = check_plugin_updates(&context, None);
        assert_eq!(results[0].state, PluginUpdateState::UpdateAvailable);
        let calls = host.calls.borrow();
        assert_eq!(calls[0].0, "/opt/npm");
        assert_eq!(
            calls[0].1,
            vec![
                "--no-update-notifier",
                "view",
                "acme@^1.0.0",
                "version",
                "--json"
            ]
            .into_iter()
            .map(|arg| arg.to_string())
            .collect::<Vec<String>>()
        );
    }

    #[test]
    fn a_package_that_is_not_installed_or_has_no_command_is_an_error() {
        let host = FakeHost::new(Vec::new());
        let context = ctx(&host, vec![pkg("npm:acme", "user", Some("/pi/acme"))]);
        let results = check_plugin_updates(&context, None);
        assert_eq!(results[0].state, PluginUpdateState::Error);
        assert_eq!(
            results[0].message.as_deref(),
            Some("Package is not installed.")
        );
        // No installed path at all.
        let context = ctx(&host, vec![pkg("npm:acme", "user", None)]);
        assert_eq!(
            check_plugin_updates(&context, None)[0].state,
            PluginUpdateState::Error
        );
        // An empty command.
        let host = FakeHost::new(vec![("/pi/acme/package.json", "{\"version\":\"1.0.0\"}")]);
        let mut context = ctx(&host, vec![pkg("npm:acme", "user", Some("/pi/acme"))]);
        context.npm_command = Some(vec![String::new()]);
        let results = check_plugin_updates(&context, None);
        assert_eq!(results[0].message.as_deref(), Some("Invalid npmCommand."));
        assert!(host.calls.borrow().is_empty());
    }

    #[test]
    fn a_pinned_package_and_an_offline_host_are_reported_without_a_check() {
        let host = FakeHost::new(vec![("/pi/acme/package.json", "{\"version\":\"1.0.0\"}")]);
        let context = ctx(&host, vec![pkg("npm:acme@1.0.0", "user", Some("/pi/acme"))]);
        let results = check_plugin_updates(&context, None);
        assert_eq!(results[0].state, PluginUpdateState::Unsupported);
        assert_eq!(
            results[0].message.as_deref(),
            Some("Pinned or local packages cannot be checked automatically.")
        );
        let mut context = ctx(&host, vec![pkg("npm:acme", "user", Some("/pi/acme"))]);
        context.offline = true;
        let results = check_plugin_updates(&context, None);
        assert_eq!(results[0].state, PluginUpdateState::Error);
        assert_eq!(
            results[0].message.as_deref(),
            Some("Update checks are disabled while PI_OFFLINE is set.")
        );
        assert!(host.calls.borrow().is_empty());
    }

    #[test]
    fn a_git_package_is_compared_with_the_remotes_head() {
        let head = "a".repeat(40);
        let other = "b".repeat(40);
        let host = FakeHost::new(vec![("/pi/repo/package.json", "{\"version\":\"1.0.0\"}")])
            .answering(vec![
                Ok(format!("{head}\n")),
                Ok("origin/main\n".to_string()),
                Ok(format!("{head}\trefs/heads/main\n")),
            ]);
        let context = ctx(
            &host,
            vec![pkg(
                "git:https://host/acme/repo.git",
                "user",
                Some("/pi/repo"),
            )],
        );
        let results = check_plugin_updates(&context, None);
        assert_eq!(results[0].state, PluginUpdateState::UpToDate);
        assert_eq!(results[0].kind, "git");
        let calls = host.calls.borrow();
        assert_eq!(
            calls
                .iter()
                .map(|(command, args, _)| (command.as_str(), args.join(" ")))
                .collect::<Vec<_>>(),
            vec![
                ("git", "rev-parse HEAD".to_string()),
                ("git", "rev-parse --abbrev-ref @{upstream}".to_string()),
                ("git", "ls-remote origin refs/heads/main".to_string()),
            ]
        );

        // A different remote head: an update is available.
        let host = FakeHost::new(vec![("/pi/repo/package.json", "{}")]).answering(vec![
            Ok(format!("{head}\n")),
            Ok("origin/main\n".to_string()),
            Ok(format!("{other}\trefs/heads/main\n")),
        ]);
        let context = ctx(
            &host,
            vec![pkg(
                "git:https://host/acme/repo.git",
                "user",
                Some("/pi/repo"),
            )],
        );
        assert_eq!(
            check_plugin_updates(&context, None)[0].state,
            PluginUpdateState::UpdateAvailable
        );

        // No upstream: the remote HEAD is asked for instead.
        let host = FakeHost::new(vec![("/pi/repo/package.json", "{}")]).answering(vec![
            Ok(format!("{head}\n")),
            Err("fatal: no upstream".to_string()),
            Ok(format!("{head}\tHEAD\n")),
        ]);
        let context = ctx(
            &host,
            vec![pkg(
                "git:https://host/acme/repo.git",
                "user",
                Some("/pi/repo"),
            )],
        );
        assert_eq!(
            check_plugin_updates(&context, None)[0].state,
            PluginUpdateState::UpToDate
        );
        assert_eq!(host.calls.borrow()[2].1.join(" "), "ls-remote origin HEAD");
    }

    #[test]
    fn a_git_package_without_a_readable_remote_is_an_error() {
        let host = FakeHost::new(vec![("/pi/repo/package.json", "{}")]).answering(vec![
            Ok("a".repeat(40) + "\n"),
            Ok("origin/main\n".to_string()),
            Ok("not a hash\n".to_string()),
        ]);
        let context = ctx(
            &host,
            vec![pkg(
                "git:https://host/acme/repo.git",
                "user",
                Some("/pi/repo"),
            )],
        );
        let results = check_plugin_updates(&context, None);
        assert_eq!(results[0].state, PluginUpdateState::Error);
        assert_eq!(
            results[0].message.as_deref(),
            Some("Failed to determine remote refs/heads/main.")
        );
        // A failed command is reported as the error's message.
        let host = FakeHost::new(vec![("/pi/repo/package.json", "{}")])
            .answering(vec![Err("git: command not found".to_string())]);
        let context = ctx(
            &host,
            vec![pkg(
                "git:https://host/acme/repo.git",
                "user",
                Some("/pi/repo"),
            )],
        );
        assert_eq!(
            check_plugin_updates(&context, None)[0].message.as_deref(),
            Some("git: command not found")
        );
    }

    #[test]
    fn a_filter_narrows_the_check_to_one_package() {
        let host = FakeHost::new(vec![
            ("/pi/a/package.json", "{\"version\":\"1.0.0\"}"),
            ("/pi/b/package.json", "{\"version\":\"1.0.0\"}"),
        ])
        .answering(vec![
            Ok("\"2.0.0\"".to_string()),
            Ok("\"2.0.0\"".to_string()),
        ]);
        let packages = vec![
            pkg("npm:a", "project", Some("/pi/a")),
            pkg("npm:b", "user", Some("/pi/b")),
        ];
        let context = ctx(&host, packages.clone());
        // Both, in the order they were listed.
        let results = check_plugin_updates(&context, None);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].display_name, "a");
        assert_eq!(results[1].display_name, "b");
        // One, by source and scope.
        let results = check_plugin_updates(
            &context,
            Some(&PluginUpdateFilter {
                source: Some("npm:b".to_string()),
                scope: Some(PluginScope::Global),
            }),
        );
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].display_name, "b");
        // A scope that does not match selects nothing.
        let results = check_plugin_updates(
            &context,
            Some(&PluginUpdateFilter {
                source: Some("npm:b".to_string()),
                scope: Some(PluginScope::Project),
            }),
        );
        assert!(results.is_empty());
        // A filter without a source selects everything.
        let results = check_plugin_updates(&context, Some(&PluginUpdateFilter::default()));
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn a_version_is_major_minor_patch_with_an_optional_prerelease() {
        assert!(semver::valid("1.2.3"));
        assert!(semver::valid(" 1.2.3 "));
        assert!(semver::valid("0.0.0"));
        assert!(semver::valid("1.2.3-alpha.1"));
        assert!(semver::valid("1.2.3+build.5"));
        assert!(semver::valid("1.2.3-rc.1+build.5"));
        for invalid in [
            "1.2", "1", "01.2.3", "1.2.3.4", "^1.2.3", "1.2.x", "", "v1.2.3", "1.2.3-",
        ] {
            assert!(!semver::valid(invalid), "{invalid}");
        }
    }

    #[test]
    fn versions_compare_by_precedence() {
        assert!(semver::gt("1.4.0", "1.0.0"));
        assert!(semver::gt("2.0.0", "1.99.99"));
        assert!(!semver::gt("1.0.0", "1.0.0"));
        assert!(!semver::gt("1.0.0", "1.4.0"));
        // A pre-release is lower than the release.
        assert!(semver::gt("1.0.0", "1.0.0-rc.1"));
        assert!(semver::gt("1.0.0-rc.2", "1.0.0-rc.1"));
        assert!(semver::gt("1.0.0-alpha.1", "1.0.0-alpha"));
        assert!(
            semver::gt("1.0.0-alpha.beta", "1.0.0-alpha.1"),
            "numbers sort first"
        );
        // An unparsable version is never greater.
        assert!(!semver::gt("latest", "1.0.0"));
        assert_eq!(
            semver::rcompare("1.0.0", "2.0.0"),
            std::cmp::Ordering::Greater
        );
    }

    #[test]
    fn the_range_syntax_npm_sources_use_is_understood() {
        for range in [
            "1.2.3",
            "^1.2.3",
            "~1.2.3",
            ">=1.2.3",
            ">1.2.3",
            "<=1.2.3",
            "<1.2.3",
            "=1.2.3",
            "1.x",
            "1.2.x",
            "*",
            "1",
            "1.2",
            "latest",
            "^1.0.0 || ^2.0.0",
        ] {
            assert!(semver::valid_range(range), "{range}");
        }
        for range in ["", "not a range", "^", ">=x.y"] {
            assert!(!semver::valid_range(range), "{range}");
        }
    }

    #[test]
    fn a_version_satisfies_the_range_it_falls_in() {
        let cases = [
            ("1.2.3", "1.2.3", true),
            ("1.2.4", "1.2.3", false),
            ("1.5.0", "^1.2.3", true),
            ("2.0.0", "^1.2.3", false),
            ("1.2.3", "^0.2.3", false),
            ("0.2.9", "^0.2.3", true),
            ("0.3.0", "^0.2.3", false),
            ("0.0.3", "^0.0.3", true),
            ("0.0.4", "^0.0.3", false),
            ("1.2.9", "~1.2.3", true),
            ("1.3.0", "~1.2.3", false),
            ("1.9.0", "~1", true),
            ("2.0.0", "~1", false),
            ("1.4.0", ">=1.0.0", true),
            ("1.0.0", ">=1.0.0", true),
            ("0.9.9", ">=1.0.0", false),
            ("1.0.0", "<2.0.0", true),
            ("2.0.0", "<2.0.0", false),
            ("1.9.9", "1.x", true),
            ("2.0.0", "1.x", false),
            ("1.2.9", "1.2.x", true),
            ("1.3.0", "1.2.x", false),
            ("9.9.9", "*", true),
            ("1.2.3", ">=1.0.0 <2.0.0", true),
            ("2.0.0", ">=1.0.0 <2.0.0", false),
            ("2.5.0", "^1.0.0 || ^2.0.0", true),
            ("3.0.0", "^1.0.0 || ^2.0.0", false),
        ];
        for (version, range, expected) in cases {
            let parsed = semver::parse(version).expect(version);
            assert_eq!(
                semver::satisfies(&parsed, range),
                expected,
                "{version} in {range}"
            );
        }
    }

    #[test]
    fn a_prerelease_needs_a_range_that_names_one() {
        let rc = semver::parse("1.5.0-rc.1").unwrap();
        assert!(!semver::satisfies(&rc, "^1.0.0"));
        assert!(semver::satisfies(&rc, ">=1.5.0-rc.1"));
        assert!(!semver::satisfies(&rc, ">=1.4.0"));
    }

    #[test]
    fn the_highest_satisfying_version_is_picked() {
        let versions: Vec<String> = ["1.0.0", "1.4.0", "1.4.1", "2.0.0", "2.1.0-rc.1"]
            .iter()
            .map(|version| version.to_string())
            .collect();
        assert_eq!(
            semver::max_satisfying(&versions, "^1.0.0").as_deref(),
            Some("1.4.1")
        );
        assert_eq!(
            semver::max_satisfying(&versions, "*").as_deref(),
            Some("2.0.0")
        );
        assert_eq!(semver::max_satisfying(&versions, "^3.0.0"), None);
        assert_eq!(UPDATE_CHECK_TIMEOUT_MS, 10_000);
    }
}

#[cfg(test)]
mod plugin_updates_depth_tests {
    //! `updateCheckEnvironment()`, `isPluginSourceCheckable()`, `readLatestVersion()` and the npm
    //! invocation, from `plugin-updates.ts`.
    use super::*;
    use std::cell::RefCell;

    fn s(value: &str) -> String {
        value.to_string()
    }

    fn env(entries: &[(&str, &str)]) -> Vec<(String, String)> {
        entries
            .iter()
            .map(|(name, value)| (s(name), s(value)))
            .collect()
    }

    fn parse(text: &str) -> Result<ConfigValue, String> {
        let mut chars = text.trim().chars().peekable();
        parse_value(&mut chars)
    }

    fn parse_value(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    ) -> Result<ConfigValue, String> {
        skip_space(chars);
        match chars.peek().copied() {
            Some('{') => {
                chars.next();
                let mut entries = Vec::new();
                loop {
                    skip_space(chars);
                    match chars.peek().copied() {
                        Some('}') => {
                            chars.next();
                            return Ok(ConfigValue::Object(entries));
                        }
                        Some(',') => {
                            chars.next();
                        }
                        Some('"') => {
                            let key = parse_string(chars)?;
                            skip_space(chars);
                            if chars.next() != Some(':') {
                                return Err("expected :".to_string());
                            }
                            entries.push((key, parse_value(chars)?));
                        }
                        _ => return Err("bad object".to_string()),
                    }
                }
            }
            Some('[') => {
                chars.next();
                let mut items = Vec::new();
                loop {
                    skip_space(chars);
                    match chars.peek().copied() {
                        Some(']') => {
                            chars.next();
                            return Ok(ConfigValue::Array(items));
                        }
                        Some(',') => {
                            chars.next();
                        }
                        _ => items.push(parse_value(chars)?),
                    }
                }
            }
            Some('"') => Ok(ConfigValue::String(parse_string(chars)?)),
            _ => {
                let mut number = String::new();
                while let Some(character) = chars.peek().copied() {
                    if character.is_ascii_digit() || "+-.eE".contains(character) {
                        number.push(character);
                        chars.next();
                    } else {
                        break;
                    }
                }
                number
                    .parse::<f64>()
                    .map(ConfigValue::Number)
                    .map_err(|_| "Unexpected token".to_string())
            }
        }
    }

    fn skip_space(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
        while chars
            .peek()
            .is_some_and(|character| character.is_whitespace())
        {
            chars.next();
        }
    }

    fn parse_string(
        chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    ) -> Result<String, String> {
        if chars.next() != Some('"') {
            return Err("expected string".to_string());
        }
        let mut text = String::new();
        loop {
            match chars.next() {
                Some('"') => return Ok(text),
                Some(character) => text.push(character),
                None => return Err("unterminated".to_string()),
            }
        }
    }

    #[test]
    fn the_update_check_environment_drops_the_hosts_own_variables() {
        // `sanitizeProjectCommandEnvironment({ ...base, ...overrides })`.
        let base = env(&[
            ("PATH", "/usr/bin"),
            ("PORT", "3000"),
            ("NEXT_PUBLIC_X", "1"),
            ("PI_WEB_PASSWORD", "secret"),
        ]);
        let environment = update_check_environment(None, &base, false);
        assert_eq!(
            environment,
            env(&[("PATH", "/usr/bin")]),
            "the base is sanitized"
        );
        let overrides = env(&[("HOME", "/home/me"), ("PORT", "4000")]);
        let environment = update_check_environment(Some(&overrides), &base, false);
        assert_eq!(
            environment,
            env(&[("PATH", "/usr/bin"), ("HOME", "/home/me")]),
            "an override replaces the base's value, and is sanitized too"
        );
        // On win32 the dropped names compare case-insensitively.
        let base = env(&[("port", "3000"), ("Path", "/usr/bin")]);
        assert!(update_check_environment(None, &base, false)
            .iter()
            .any(|(name, _)| name == "port"));
        assert!(update_check_environment(None, &base, true)
            .iter()
            .all(|(name, _)| name != "port"));
    }

    #[test]
    fn a_pinned_or_local_source_is_not_checkable() {
        // An npm source without a version, or with a range, is checkable; a pinned one is not.
        assert!(is_plugin_source_checkable("npm:acme"));
        assert!(is_plugin_source_checkable("npm:@scope/acme@^1.2.0"));
        assert!(is_plugin_source_checkable("npm:acme@latest"));
        assert!(!is_plugin_source_checkable("npm:acme@1.2.3"));
        // A git source without a ref is checkable; a ref pins it.
        assert!(is_plugin_source_checkable("git:https://github.com/o/r.git"));
        assert!(is_plugin_source_checkable("https://github.com/o/r.git"));
        assert!(is_plugin_source_checkable("ssh://git@github.com/o/r.git"));
        assert!(!is_plugin_source_checkable(
            "git:https://github.com/o/r.git@v1"
        ));
        assert!(is_plugin_source_checkable("git:git@github.com:o/r.git"));
        assert!(!is_plugin_source_checkable(
            "git:git@github.com:o/r.git@main"
        ));
        // Anything else is local.
        assert!(!is_plugin_source_checkable("./packages/acme"));
        assert!(!is_plugin_source_checkable("file:/tmp/acme"));
    }

    #[test]
    fn the_latest_version_is_the_string_or_the_newest_satisfying_the_range() {
        // A plain string answer.
        assert_eq!(
            read_latest_version("\"2.0.0\"", None, &parse).unwrap(),
            "2.0.0"
        );
        // An array: the newest by semver order.
        assert_eq!(
            read_latest_version("[\"1.0.0\",\"1.10.0\",\"1.9.0\"]", None, &parse).unwrap(),
            "1.10.0"
        );
        // With a range: the newest that satisfies it.
        assert_eq!(
            read_latest_version("[\"1.0.0\",\"1.9.0\",\"2.0.0\"]", Some("^1.0.0"), &parse).unwrap(),
            "1.9.0"
        );
        // Nothing usable is the source's error.
        assert_eq!(
            read_latest_version("\"nope\"", None, &parse).unwrap_err(),
            "Unexpected response from npm view."
        );
        assert_eq!(
            read_latest_version("[\"1.0.0\"]", Some("^2.0.0"), &parse).unwrap_err(),
            "Unexpected response from npm view."
        );
    }

    #[test]
    fn the_installed_version_must_be_a_strict_semver() {
        assert_eq!(
            read_installed_version("{\"version\":\"1.2.3\"}", &parse).unwrap(),
            "1.2.3"
        );
        assert_eq!(
            read_installed_version("{\"version\":\"1.2\"}", &parse).unwrap_err(),
            "Installed package version is unavailable."
        );
        assert_eq!(
            read_installed_version("{\"name\":\"acme\"}", &parse).unwrap_err(),
            "Installed package version is unavailable."
        );
    }

    /// The commands the fake host was asked to run.
    struct Host {
        calls: RefCell<Vec<(String, Vec<String>)>>,
    }

    /// `execFileAsync()`'s recorder: every command, answering `1.5.0`.
    fn run(
        host: &Host,
    ) -> impl Fn(&str, &[String], &str, &[(String, String)]) -> Result<String, String> + '_ {
        move |command, args, _cwd, _env| {
            host.calls.borrow_mut().push((s(command), args.to_vec()));
            Ok("\"1.5.0\"".to_string())
        }
    }

    #[test]
    fn a_bare_npm_runs_through_node_and_a_named_command_does_not() {
        let files = RefCell::new(vec![(
            s("/installed/package.json"),
            s("{\"version\":\"1.0.0\"}"),
        )]);
        let npm_invocation = |args: &[String]| NodeCliInvocation {
            command: "node".to_string(),
            args: std::iter::once("/node/npm-cli.js".to_string())
                .chain(args.iter().cloned())
                .collect(),
        };
        let host = Host {
            calls: RefCell::new(Vec::new()),
        };
        let context = PluginUpdateContext {
            cwd: "/work".to_string(),
            packages: vec![ConfiguredPackage {
                source: "npm:acme@^1.0.0".to_string(),
                scope: "user".to_string(),
                installed_path: Some("/installed".to_string()),
            }],
            npm_command: None,
            offline: false,
            windows: false,
            env: env(&[("PATH", "/usr/bin")]),
            run_command: Box::new(run(&host)),
            npm_invocation: Box::new(npm_invocation),
            exists: Box::new(|path| files.borrow().iter().any(|(key, _)| key == path || key.starts_with(&format!("{path}/")))),
            read_text: Box::new(|path| {
                files
                    .borrow()
                    .iter()
                    .find(|(key, _)| key == path)
                    .map(|(_, text)| text.clone())
                    .ok_or_else(|| "ENOENT".to_string())
            }),
            parse: &parse,
        };
        let results = check_plugin_updates(&context, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].state, PluginUpdateState::UpdateAvailable);
        // The bundled script ran through node, with `view acme@^1.0.0 version --json` after it.
        assert_eq!(
            host.calls.borrow().as_slice(),
            &[(
                "node".to_string(),
                vec![
                    "/node/npm-cli.js".to_string(),
                    "view".to_string(),
                    "acme@^1.0.0".to_string(),
                    "version".to_string(),
                    "--json".to_string(),
                ]
            )]
        );

        // A command that is not a bare `npm` is run as it is, with the settings' arguments.
        let host = Host {
            calls: RefCell::new(Vec::new()),
        };
        let context = PluginUpdateContext {
            packages: vec![ConfiguredPackage {
                source: "npm:acme".to_string(),
                scope: "user".to_string(),
                installed_path: Some("/installed".to_string()),
            }],
            npm_command: Some(vec!["/opt/bin/npm".to_string(), "--silent".to_string()]),
            run_command: Box::new(run(&host)),
            ..context
        };
        let results = check_plugin_updates(&context, None);
        assert_eq!(results[0].state, PluginUpdateState::UpdateAvailable);
        assert_eq!(
            host.calls.borrow()[0],
            (
                "/opt/bin/npm".to_string(),
                vec![
                    "--silent".to_string(),
                    "view".to_string(),
                    "acme".to_string(),
                    "version".to_string(),
                    "--json".to_string(),
                ]
            )
        );
    }

    #[test]
    fn an_uninstalled_package_is_an_error_and_an_offline_check_never_runs() {
        let files = RefCell::new(Vec::<(String, String)>::new());
        let context = PluginUpdateContext {
            cwd: "/work".to_string(),
            packages: vec![ConfiguredPackage {
                source: "npm:acme".to_string(),
                scope: "user".to_string(),
                installed_path: None,
            }],
            npm_command: None,
            offline: true,
            windows: false,
            env: Vec::new(),
            run_command: Box::new(|_, _, _, _| panic!("nothing runs")),
            npm_invocation: Box::new(|args| NodeCliInvocation {
                command: "npm".to_string(),
                args: args.to_vec(),
            }),
            exists: Box::new(|_| false),
            read_text: Box::new(|_| Ok(String::new())),
            parse: &parse,
        };
        let results = check_plugin_updates(&context, None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].state, PluginUpdateState::Error);
        assert_eq!(
            results[0].message.as_deref(),
            Some("Update checks are disabled while PI_OFFLINE is set.")
        );
        // Installed, but not on disk: the source's message.
        let context = PluginUpdateContext {
            offline: false,
            packages: vec![ConfiguredPackage {
                source: "npm:acme".to_string(),
                scope: "project".to_string(),
                installed_path: Some("/gone".to_string()),
            }],
            ..context
        };
        let results = check_plugin_updates(&context, None);
        assert_eq!(results[0].state, PluginUpdateState::Error);
        assert_eq!(
            results[0].message.as_deref(),
            Some("Package is not installed.")
        );
        assert_eq!(results[0].scope, PluginScope::Project);
    }
}
