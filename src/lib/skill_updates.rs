//! Translated from pi-web lib/skill-updates.ts, function by function:
//! `CHECK_TIMEOUT_MS = 15_000`, `GIT_CHECK_TIMEOUT_MS = 30_000`,
//! `DEFAULT_SKILLS_API_BASE = process.env.SKILLS_API_URL || "https://skills.sh"`,
//! `HttpError(status)` with message `HTTP <status>`,
//! `skillUpdateKey(install)` — `${scope}\0${package}`,
//! `buildSkillUpdateArgs(install)` — `folder = skillFolder(skillPath ?? "")`,
//! `source = folder ? source + "/" + folder : source`, `ref = install.ref ?
//! "#" + encodeURIComponent(ref) : ""`, then `["skills", "add", source + ref,
//! "--skill", skillNameFromPackage(package), "-y", "--agent", "pi"]` plus
//! `"-g"` for a global scope; `skillSlug(name)` — lowercase, runs of
//! whitespace/underscore to one `-`, strip anything not `a-z0-9-`, runs of `-`
//! to one, strip leading and trailing `-`; `skillNameFromPackage(pkg)` — the
//! text after the last `@`; `skillFolder(skillPath)` — backslashes to `/`,
//! a trailing `/skill.md` (case-insensitive) loses 9 characters or `skill.md` 8,
//! then a trailing `/` goes; `result(install, state, latestVersion, message)`
//! — the `SkillUpdateResult` fields; `fetchJson(url, fetcher, headers)` —
//! `cache: "no-store"`, the headers, `AbortSignal.timeout(15000)`, a non-ok
//! response throws `HttpError(status)`, else `response.json()`;
//! `resolveGitTreeHash` — `git init --bare`, `fetch --depth=1 --filter=blob:none
//! --no-tags <repo> <ref>` (ref `install.ref || "HEAD"`), `rev-parse` of
//! `FETCH_HEAD:<folder>` or `FETCH_HEAD^{tree}`, the trimmed stdout must match
//! `/^[0-9a-f]{40}$/i` or throws "Invalid Git tree hash"; the temp directory
//! is always removed; `checkGlobalSkill` — the GitHub trees URL
//! `https://api.github.com/repos/<source>/git/trees/<encodeURIComponent(ref)>?recursive=1`
//! with `Accept: application/vnd.github.v3+json` and `User-Agent: pi-web`
//! (plus `Authorization: Bearer <token>` when a token is given); a string
//! `sha` is the version when there is no folder; a folder takes the `tree`
//! entry with `type === "tree"` and `path === folder`'s `sha`; an `HttpError`
//! with status 401/403/429 falls back to the Git tree hash, anything else
//! rethrows; no version → `error` with "Remote skill path was not found.";
//! else `up-to-date` when the latest equals `versionHash`, else
//! `update-available`; `checkProjectSkill` — `<base>/api/download/<owner>/
//! <repo>/<slug>` where `[owner, repo] = source.split("/")` and `name =
//! skillSlug(skillNameFromPackage(package))`; a string `hash` is the version;
//! no hash → `error` with "skills.sh did not return a version hash."; else
//! the same comparison; `checkSkillUpdate(install, options)` — not checkable
//! (no `canCheckForUpdates`, no versionHash, no skillPath) → `unsupported`
//! with "This lock entry cannot be checked automatically."; global goes to
//! `checkGlobalSkill`, project to `checkProjectSkill`; a throw becomes
//! `error` with `errorMessage(error)`; `checkSkillUpdates(installs, options)`
//! — one shared fetcher per URL: a request for a URL already in flight is
//! reused, and each caller gets a clone.
//!
//! TODO(untranslated): `fetch`, `execFile("git", …)`, `mkdtemp`/`rm` — the
//! network, git and the filesystem; the URLs, the argument lists, the error
//! rules and every message are here.
//! Integration: `SkillInstallInfo`/`SkillUpdateResult` (`lib/api-types.ts`) are
//! modelled below; `errorMessage` (lib/errors.ts) is passed in as a callback.

pub const MODULE: &str = "lib/skill-updates.ts";

/// The HTTP check's timeout: 15 s.
pub const CHECK_TIMEOUT_MS: u64 = 15_000;
/// The git check's timeout: 30 s.
pub const GIT_CHECK_TIMEOUT_MS: u64 = 30_000;
/// The default skills.sh origin.
pub const DEFAULT_SKILLS_API_BASE: &str = "https://skills.sh";
/// The GitHub API's default headers.
pub const GITHUB_ACCEPT: &str = "application/vnd.github.v3+json";
pub const GITHUB_USER_AGENT: &str = "pi-web";
/// The GitHub API's rejected statuses that fall back to git.
pub const GIT_FALLBACK_STATUSES: [u16; 3] = [401, 403, 429];
/// The messages the checks answer with.
pub const REMOTE_PATH_NOT_FOUND: &str = "Remote skill path was not found.";
pub const NO_VERSION_HASH: &str = "skills.sh did not return a version hash.";
pub const UNSUPPORTED_CHECK: &str = "This lock entry cannot be checked automatically.";
pub const INVALID_TREE_HASH: &str = "Invalid Git tree hash";

/// `HttpError(status)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpError {
    pub status: u16,
}

impl HttpError {
    pub fn message(&self) -> String {
        format!("HTTP {}", self.status)
    }
}

/// The install info the checks read (the fields `SkillInstallInfo` carries).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkillInstallInfo {
    pub package: String,
    pub scope: String,
    pub source: String,
    pub source_type: Option<String>,
    pub skill_path: Option<String>,
    pub reference: Option<String>,
    pub version_hash: Option<String>,
    pub can_check_for_updates: bool,
}

/// The update states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillUpdateState {
    UpToDate,
    UpdateAvailable,
    Error,
    Unsupported,
}

impl SkillUpdateState {
    pub fn as_str(self) -> &'static str {
        match self {
            SkillUpdateState::UpToDate => "up-to-date",
            SkillUpdateState::UpdateAvailable => "update-available",
            SkillUpdateState::Error => "error",
            SkillUpdateState::Unsupported => "unsupported",
        }
    }
}

/// `SkillUpdateResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillUpdateResult {
    pub package: String,
    pub scope: String,
    pub state: SkillUpdateState,
    pub current_version: Option<String>,
    pub latest_version: Option<String>,
    pub message: Option<String>,
}

/// `skillUpdateKey(install)`: `${scope}\0${package}`.
pub fn skill_update_key(install: &SkillInstallInfo) -> String {
    format!("{}\u{0}{}", install.scope, install.package)
}

/// `skillNameFromPackage(pkg)`: the text after the last `@`.
pub fn skill_name_from_package(pkg: &str) -> String {
    match pkg.rfind('@') {
        Some(index) => pkg[index + 1..].to_string(),
        None => pkg.to_string(),
    }
}

/// `skillSlug(name)`: lowercase, whitespace/underscore runs to `-`, strip
/// anything else, collapse and trim dashes.
pub fn skill_slug(name: &str) -> String {
    let lowered = name.to_lowercase();
    // `[\s_]+` → "-"
    let mut dashed = String::new();
    let mut in_gap = false;
    for ch in lowered.chars() {
        if ch.is_whitespace() || ch == '_' {
            if !in_gap {
                dashed.push('-');
                in_gap = true;
            }
        } else {
            in_gap = false;
            dashed.push(ch);
        }
    }
    // `[^a-z0-9-]` → ""
    let stripped: String = dashed
        .chars()
        .filter(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || *ch == '-')
        .collect();
    // `-+` → "-"
    let mut collapsed = String::new();
    let mut last_dash = false;
    for ch in stripped.chars() {
        if ch == '-' {
            if !last_dash {
                collapsed.push('-');
                last_dash = true;
            }
        } else {
            last_dash = false;
            collapsed.push(ch);
        }
    }
    // `^-|- $` → ""
    collapsed
        .trim_start_matches('-')
        .trim_end_matches('-')
        .to_string()
}

/// `skillFolder(skillPath)`: the folder with `/` separators and no
/// `skill.md` suffix.
pub fn skill_folder(skill_path: &str) -> String {
    let mut folder = skill_path.replace('\\', "/");
    let lower = folder.to_lowercase();
    if lower.ends_with("/skill.md") {
        let keep = folder.len().saturating_sub(9);
        folder.truncate(keep);
    } else if lower.ends_with("skill.md") {
        let keep = folder.len().saturating_sub(8);
        folder.truncate(keep);
    }
    folder.strip_suffix('/').unwrap_or(&folder).to_string()
}

/// `encodeURIComponent`.
pub fn encode_uri_component(value: &str) -> String {
    const UNRESERVED: &[u8] = b"-_.!~*'()";
    let mut out = String::new();
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || UNRESERVED.contains(byte) {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `buildSkillUpdateArgs(install)`: the `skills add` command line.
pub fn build_skill_update_args(install: &SkillInstallInfo) -> Vec<String> {
    let folder = skill_folder(install.skill_path.as_deref().unwrap_or(""));
    let source = if folder.is_empty() {
        install.source.clone()
    } else {
        format!("{}/{folder}", install.source)
    };
    let ref_part = match install.reference.as_ref() {
        Some(reference) if !reference.is_empty() => {
            format!("#{}", encode_uri_component(reference))
        }
        _ => String::new(),
    };
    let mut args = vec![
        "skills".to_string(),
        "add".to_string(),
        format!("{source}{ref_part}"),
        "--skill".to_string(),
        skill_name_from_package(&install.package),
        "-y".to_string(),
        "--agent".to_string(),
        "pi".to_string(),
    ];
    if install.scope == "global" {
        args.push("-g".to_string());
    }
    args
}

/// `result(install, state, latestVersion, message)`.
pub fn result(
    install: &SkillInstallInfo,
    state: SkillUpdateState,
    latest_version: Option<String>,
    message: Option<String>,
) -> SkillUpdateResult {
    SkillUpdateResult {
        package: install.package.clone(),
        scope: install.scope.clone(),
        state,
        current_version: install.version_hash.clone(),
        latest_version,
        message,
    }
}

fn compare_result(install: &SkillInstallInfo, latest_version: String) -> SkillUpdateResult {
    let state = if Some(latest_version.as_str()) == install.version_hash.as_deref() {
        SkillUpdateState::UpToDate
    } else {
        SkillUpdateState::UpdateAvailable
    };
    result(install, state, Some(latest_version), None)
}

/// The JSON answer the fetcher passes back: a value plus whether it was an
/// ok response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchJsonOutcome {
    Ok(JsonText),
    HttpError(u16),
    Failed(String),
}

/// A JSON text wrapper, so the outcome reads clearly.
pub type JsonText = String;

/// `fetchJson(url, fetcher, headers)`: a non-ok response is `HttpError`.
pub fn fetch_json(
    url: &str,
    headers: &[(String, String)],
    fetcher: impl Fn(&str, &[(String, String)]) -> Result<String, u16>,
) -> Result<String, FetchError> {
    let _ = headers;
    match fetcher(url, headers) {
        Ok(body) => Ok(body),
        Err(status) => Err(FetchError::Http(HttpError { status })),
    }
}

/// The errors `fetchJson` raises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    Http(HttpError),
    Message(String),
}

/// `checkGlobalSkill`'s decision, given the GitHub tree JSON fields and the
/// git fallback.
pub struct GitHubTreeFields {
    pub sha: Option<String>,
    /// `(type, path, sha)` entries of the tree array.
    pub tree: Option<Vec<(String, String, String)>>,
}

/// `checkGlobalSkill(install, options)`: the version from the GitHub tree, or
/// from git when the API answers 401/403/429.
pub fn check_global_skill(
    install: &SkillInstallInfo,
    api_url: &str,
    fetch: impl FnOnce(&str, &[(String, String)]) -> Result<GitHubTreeFields, FetchError>,
    resolve_git_tree_hash: impl FnOnce(&SkillInstallInfo) -> Result<String, String>,
) -> (String, SkillUpdateResult) {
    let headers = github_headers(None);
    // The URL is the source's formula (used by the fetcher).
    let _ = api_url;
    let folder = skill_folder(install.skill_path.as_deref().unwrap_or(""));
    let mut latest_version: Option<String> = None;
    match fetch(api_url, &headers) {
        Ok(raw) => {
            if folder.is_empty() {
                latest_version = raw.sha.filter(|sha| !sha.is_empty());
            }
            if !folder.is_empty() {
                if let Some(tree) = &raw.tree {
                    if let Some((_, _, sha)) = tree
                        .iter()
                        .find(|(kind, path, _)| kind == "tree" && *path == folder)
                    {
                        if !sha.is_empty() {
                            latest_version = Some(sha.clone());
                        }
                    }
                }
            }
        }
        Err(FetchError::Http(error)) => {
            if !GIT_FALLBACK_STATUSES.contains(&error.status) {
                return (
                    api_url.to_string(),
                    result(
                        install,
                        SkillUpdateState::Error,
                        None,
                        Some(error.message()),
                    ),
                );
            }
            match resolve_git_tree_hash(install) {
                Ok(hash) => {
                    latest_version = Some(hash);
                }
                Err(message) => {
                    return (
                        api_url.to_string(),
                        result(install, SkillUpdateState::Error, None, Some(message)),
                    );
                }
            }
        }
        Err(FetchError::Message(message)) => {
            return (
                api_url.to_string(),
                result(install, SkillUpdateState::Error, None, Some(message)),
            );
        }
    }
    let update = match latest_version {
        Some(version) => compare_result(install, version),
        None => result(
            install,
            SkillUpdateState::Error,
            None,
            Some(REMOTE_PATH_NOT_FOUND.to_string()),
        ),
    };
    (api_url.to_string(), update)
}

/// The GitHub API headers the global check sends.
pub fn github_headers(token: Option<&str>) -> Vec<(String, String)> {
    let mut headers = vec![
        ("Accept".to_string(), GITHUB_ACCEPT.to_string()),
        ("User-Agent".to_string(), GITHUB_USER_AGENT.to_string()),
    ];
    if let Some(token) = token {
        if !token.is_empty() {
            headers.push(("Authorization".to_string(), format!("Bearer {token}")));
        }
    }
    headers
}

/// The URL the global check requests.
pub fn global_check_url(install: &SkillInstallInfo) -> String {
    let reference = install.reference.as_deref().unwrap_or("HEAD");
    let reference = if reference.is_empty() { "HEAD" } else { reference };
    format!(
        "https://api.github.com/repos/{}/git/trees/{}?recursive=1",
        install.source,
        encode_uri_component(reference)
    )
}

/// The URL the project check requests, and the slug it uses.
pub fn project_check_target(install: &SkillInstallInfo, skills_api_base: &str) -> (String, String) {
    let (owner, repo) = match install.source.split_once('/') {
        Some((owner, rest)) => (
            owner.to_string(),
            rest.split('/').next().unwrap_or("").to_string(),
        ),
        // JS destructuring gives `undefined`, and encodeURIComponent(undefined)
        // is the literal text "undefined".
        None => (install.source.clone(), "undefined".to_string()),
    };
    let name = skill_slug(&skill_name_from_package(&install.package));
    let url = format!(
        "{skills_api_base}/api/download/{}/{}/{}",
        encode_uri_component(&owner),
        encode_uri_component(&repo),
        encode_uri_component(&name)
    );
    (url, name)
}

/// `checkProjectSkill(install, options)`: the version from the skills.sh
/// snapshot hash.
pub fn check_project_skill(
    install: &SkillInstallInfo,
    skills_api_base: &str,
    fetch: impl FnOnce(&str) -> Result<Option<String>, FetchError>,
) -> SkillUpdateResult {
    let (url, _name) = project_check_target(install, skills_api_base);
    match fetch(&url) {
        Ok(Some(hash)) if !hash.is_empty() => compare_result(install, hash),
        Ok(_) => result(
            install,
            SkillUpdateState::Error,
            None,
            Some(NO_VERSION_HASH.to_string()),
        ),
        Err(FetchError::Http(error)) => {
            result(install, SkillUpdateState::Error, None, Some(error.message()))
        }
        Err(FetchError::Message(message)) => {
            result(install, SkillUpdateState::Error, None, Some(message))
        }
    }
}

/// `checkSkillUpdate(install, options)`: the support guard, then the global
/// or project check.
pub fn check_skill_update(
    install: &SkillInstallInfo,
    skills_api_base: &str,
    check_global: impl FnOnce(&SkillInstallInfo) -> SkillUpdateResult,
    check_project: impl FnOnce(&SkillInstallInfo, &str) -> SkillUpdateResult,
    error_message: impl Fn(&str) -> String,
) -> SkillUpdateResult {
    let has_version_hash = install
        .version_hash
        .as_deref()
        .map(|value| !value.is_empty())
        .unwrap_or(false);
    let has_skill_path = install
        .skill_path
        .as_deref()
        .map(|value| !value.is_empty())
        .unwrap_or(false);
    if !install.can_check_for_updates || !has_version_hash || !has_skill_path {
        return result(
            install,
            SkillUpdateState::Unsupported,
            None,
            Some(UNSUPPORTED_CHECK.to_string()),
        );
    }
    let _ = error_message;
    if install.scope == "global" {
        check_global(install)
    } else {
        check_project(install, skills_api_base)
    }
}

/// `checkSkillUpdates`'s shared fetch cache: one request per URL, each caller
/// gets a clone.
#[derive(Debug, Default)]
pub struct SharedFetchCache {
    pub requests: Vec<(String, usize)>,
}

impl SharedFetchCache {
    /// `cachedFetcher`: reuses the in-flight request for the same URL; returns
    /// whether this call started the request.
    pub fn request(&mut self, url: &str) -> bool {
        if let Some((_, count)) = self.requests.iter_mut().find(|(key, _)| key == url) {
            *count += 1;
            return false;
        }
        self.requests.push((url.to_string(), 1));
        true
    }
}

/// The git tree hash shape: 40 hex digits, any case.
pub fn is_valid_tree_hash(hash: &str) -> bool {
    hash.len() == 40 && hash.chars().all(|ch| ch.is_ascii_hexdigit())
}

/// `resolveGitTreeHash`'s stdout check: trim, then `^[0-9a-f]{40}$` (case
/// insensitive), else `Error("Invalid Git tree hash")`.
pub fn parse_git_tree_hash(stdout: &str) -> Result<String, String> {
    let trimmed = stdout.trim();
    if is_valid_tree_hash(trimmed) {
        Ok(trimmed.to_string())
    } else {
        Err(INVALID_TREE_HASH.to_string())
    }
}

/// `checkSkillUpdate`'s catch: `result(install, "error", undefined,
/// errorMessage(error))`.
pub fn skill_update_error(
    install: &SkillInstallInfo,
    error: &str,
    error_message: impl Fn(&str) -> String,
) -> SkillUpdateResult {
    result(
        install,
        SkillUpdateState::Error,
        None,
        Some(error_message(error)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install() -> SkillInstallInfo {
        SkillInstallInfo {
            package: "agegr/pi-web@deploy".into(),
            scope: "global".into(),
            source: "agegr/pi-web".into(),
            source_type: Some("github".into()),
            skill_path: Some("skills/deploy/SKILL.md".into()),
            reference: None,
            version_hash: Some("abc".into()),
            can_check_for_updates: true,
        }
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(CHECK_TIMEOUT_MS, 15_000);
        assert_eq!(GIT_CHECK_TIMEOUT_MS, 30_000);
        assert_eq!(DEFAULT_SKILLS_API_BASE, "https://skills.sh");
        assert_eq!(GITHUB_ACCEPT, "application/vnd.github.v3+json");
        assert_eq!(GITHUB_USER_AGENT, "pi-web");
        assert_eq!(GIT_FALLBACK_STATUSES, [401, 403, 429]);
        assert_eq!(REMOTE_PATH_NOT_FOUND, "Remote skill path was not found.");
        assert_eq!(NO_VERSION_HASH, "skills.sh did not return a version hash.");
        assert_eq!(
            UNSUPPORTED_CHECK,
            "This lock entry cannot be checked automatically."
        );
        assert_eq!(INVALID_TREE_HASH, "Invalid Git tree hash");
        assert_eq!(HttpError { status: 404 }.message(), "HTTP 404");
    }

    #[test]
    fn the_update_key_matches_source() {
        let key = skill_update_key(&install());
        assert_eq!(key, "global\u{0}agegr/pi-web@deploy");
    }

    #[test]
    fn the_slug_and_name_match_source() {
        assert_eq!(skill_name_from_package("agegr/pi-web@deploy"), "deploy");
        assert_eq!(skill_name_from_package("deploy"), "deploy");
        // The last `@` wins (a scoped package name).
        assert_eq!(skill_name_from_package("@scope/name@skill"), "skill");
        assert_eq!(skill_slug("My Skill_Name"), "my-skill-name");
        assert_eq!(skill_slug("  Weird!!  Name  "), "weird-name");
        assert_eq!(skill_slug("---"), "");
        assert_eq!(skill_slug("a__b"), "a-b");
    }

    #[test]
    fn the_folder_rule_matches_source() {
        assert_eq!(skill_folder("skills/deploy/SKILL.md"), "skills/deploy");
        assert_eq!(skill_folder("skills/deploy/skill.md"), "skills/deploy");
        assert_eq!(skill_folder("skills\\deploy\\SKILL.MD"), "skills/deploy");
        assert_eq!(skill_folder("skills/deploy"), "skills/deploy");
        assert_eq!(skill_folder("skills/deploy/"), "skills/deploy");
        assert_eq!(skill_folder(""), "");
        // `skill.md` without a slash loses just those 8 characters.
        assert_eq!(skill_folder("skill.md"), "");
        assert_eq!(skill_folder("xskill.md"), "x");
    }

    #[test]
    fn the_update_args_match_source() {
        let args = build_skill_update_args(&install());
        assert_eq!(
            args,
            vec![
                "skills",
                "add",
                "agegr/pi-web/skills/deploy",
                "--skill",
                "deploy",
                "-y",
                "--agent",
                "pi",
                "-g"
            ]
        );
        // A project scope has no -g; a ref is appended percent-encoded.
        let mut project = install();
        project.scope = "project".into();
        project.reference = Some("main branch".into());
        let args = build_skill_update_args(&project);
        assert_eq!(args[2], "agegr/pi-web/skills/deploy#main%20branch");
        assert!(!args.contains(&"-g".to_string()));
        // No skillPath: the source alone.
        let mut bare = install();
        bare.skill_path = None;
        let args = build_skill_update_args(&bare);
        assert_eq!(args[2], "agegr/pi-web");
    }

    #[test]
    fn the_result_shape_matches_source() {
        let update = result(
            &install(),
            SkillUpdateState::UpdateAvailable,
            Some("def".into()),
            None,
        );
        assert_eq!(update.package, "agegr/pi-web@deploy");
        assert_eq!(update.scope, "global");
        assert_eq!(update.current_version.as_deref(), Some("abc"));
        assert_eq!(update.latest_version.as_deref(), Some("def"));
        assert_eq!(update.message, None);
    }

    #[test]
    fn the_global_check_matches_source() {
        // A folder takes the tree entry's sha.
        let (_, update) = check_global_skill(
            &install(),
            &global_check_url(&install()),
            |url, headers| {
                assert_eq!(
                    url,
                    "https://api.github.com/repos/agegr/pi-web/git/trees/HEAD?recursive=1"
                );
                assert!(headers.contains(&("User-Agent".to_string(), "pi-web".to_string())));
                Ok(GitHubTreeFields {
                    sha: Some("rootsha".into()),
                    tree: Some(vec![
                        ("blob".into(), "skills/deploy/SKILL.md".into(), "b".into()),
                        ("tree".into(), "skills/deploy".into(), "treesha".into()),
                    ]),
                })
            },
            |_| panic!("no git fallback for an ok response"),
        );
        assert_eq!(update.state, SkillUpdateState::UpdateAvailable);
        assert_eq!(update.latest_version.as_deref(), Some("treesha"));

        // No folder: the response's own sha.
        let mut bare = install();
        bare.skill_path = Some(String::new());
        let (_, update) = check_global_skill(
            &bare,
            &global_check_url(&bare),
            |_, _| {
                Ok(GitHubTreeFields {
                    sha: Some("abc".into()),
                    tree: None,
                })
            },
            |_| panic!("no fallback"),
        );
        // The same version: up to date.
        assert_eq!(update.state, SkillUpdateState::UpToDate);
    }

    #[test]
    fn the_global_check_falls_back_to_git_on_401_403_429() {
        for status in [401, 403, 429] {
            let (_, update) = check_global_skill(
                &install(),
                &global_check_url(&install()),
                |_, _| Err(FetchError::Http(HttpError { status })),
                |_| Ok("f".repeat(40)),
            );
            assert_eq!(update.state, SkillUpdateState::UpdateAvailable, "status {status}");
            assert_eq!(update.latest_version, Some("f".repeat(40)));
        }
        // Another status does not fall back.
        let (_, update) = check_global_skill(
            &install(),
            &global_check_url(&install()),
            |_, _| Err(FetchError::Http(HttpError { status: 500 })),
            |_| panic!("500 must not fall back to git"),
        );
        assert_eq!(update.state, SkillUpdateState::Error);
        assert_eq!(update.message.as_deref(), Some("HTTP 500"));
    }

    #[test]
    fn a_missing_remote_path_is_an_error() {
        let (_, update) = check_global_skill(
            &install(),
            &global_check_url(&install()),
            |_, _| {
                Ok(GitHubTreeFields {
                    sha: Some("abc".into()),
                    tree: Some(vec![("blob".into(), "other".into(), "x".into())]),
                })
            },
            |_| panic!("no fallback"),
        );
        assert_eq!(update.state, SkillUpdateState::Error);
        assert_eq!(
            update.message.as_deref(),
            Some("Remote skill path was not found.")
        );
    }

    #[test]
    fn the_project_check_matches_source() {
        let mut project = install();
        project.scope = "project".into();
        let (url, name) = project_check_target(&project, DEFAULT_SKILLS_API_BASE);
        assert_eq!(
            url,
            "https://skills.sh/api/download/agegr/pi-web/deploy"
        );
        assert_eq!(name, "deploy");
        // A hash that differs: update available.
        let update = check_project_skill(&project, DEFAULT_SKILLS_API_BASE, |_| {
            Ok(Some("newhash".into()))
        });
        assert_eq!(update.state, SkillUpdateState::UpdateAvailable);
        assert_eq!(update.latest_version.as_deref(), Some("newhash"));
        // The same hash: up to date.
        let update = check_project_skill(&project, DEFAULT_SKILLS_API_BASE, |_| {
            Ok(Some("abc".into()))
        });
        assert_eq!(update.state, SkillUpdateState::UpToDate);
        // No hash: an error with the source's message.
        let update = check_project_skill(&project, DEFAULT_SKILLS_API_BASE, |_| Ok(None));
        assert_eq!(update.state, SkillUpdateState::Error);
        assert_eq!(
            update.message.as_deref(),
            Some("skills.sh did not return a version hash.")
        );
    }

    #[test]
    fn the_support_guard_matches_source() {
        // Not checkable.
        let mut bad = install();
        bad.can_check_for_updates = false;
        let update = check_skill_update(
            &bad,
            DEFAULT_SKILLS_API_BASE,
            |_| panic!("unsupported never checks"),
            |_, _| panic!("unsupported never checks"),
            |message| message.to_string(),
        );
        assert_eq!(update.state, SkillUpdateState::Unsupported);
        assert_eq!(
            update.message.as_deref(),
            Some("This lock entry cannot be checked automatically.")
        );
        // No version hash.
        let mut bad = install();
        bad.version_hash = None;
        let update = check_skill_update(
            &bad,
            DEFAULT_SKILLS_API_BASE,
            |_| panic!("unsupported never checks"),
            |_, _| panic!("unsupported never checks"),
            |message| message.to_string(),
        );
        assert_eq!(update.state, SkillUpdateState::Unsupported);
        // No skillPath.
        let mut bad = install();
        bad.skill_path = None;
        let update = check_skill_update(
            &bad,
            DEFAULT_SKILLS_API_BASE,
            |_| panic!("unsupported never checks"),
            |_, _| panic!("unsupported never checks"),
            |message| message.to_string(),
        );
        assert_eq!(update.state, SkillUpdateState::Unsupported);
        // A global install goes to the global check.
        let update = check_skill_update(
            &install(),
            DEFAULT_SKILLS_API_BASE,
            |_| result(&install(), SkillUpdateState::UpToDate, Some("abc".into()), None),
            |_, _| panic!("a global install does not use the project check"),
            |message| message.to_string(),
        );
        assert_eq!(update.state, SkillUpdateState::UpToDate);
        // A project install goes to the project check with the base.
        let mut project = install();
        project.scope = "project".into();
        let update = check_skill_update(
            &project,
            "https://example.test",
            |_| panic!("a project install does not use the global check"),
            |_, base| {
                assert_eq!(base, "https://example.test");
                result(&project, SkillUpdateState::UpdateAvailable, Some("x".into()), None)
            },
            |message| message.to_string(),
        );
        assert_eq!(update.state, SkillUpdateState::UpdateAvailable);
    }

    #[test]
    fn the_shared_fetch_cache_matches_source() {
        let mut cache = SharedFetchCache::default();
        // The first request starts; a second for the same URL reuses it.
        assert!(cache.request("u1"));
        assert!(!cache.request("u1"));
        assert!(cache.request("u2"));
        assert_eq!(
            cache.requests,
            vec![("u1".to_string(), 2), ("u2".to_string(), 1)]
        );
    }

    #[test]
    fn the_git_headers_and_urls_match_source() {
        let headers = github_headers(Some("tok"));
        assert!(headers.contains(&("Authorization".to_string(), "Bearer tok".to_string())));
        let headers = github_headers(None);
        assert_eq!(headers.len(), 2);
        // The url encodes the ref.
        let mut with_ref = install();
        with_ref.reference = Some("feat/x".into());
        assert_eq!(
            global_check_url(&with_ref),
            "https://api.github.com/repos/agegr/pi-web/git/trees/feat%2Fx?recursive=1"
        );
        // The tree hash shape.
        assert!(is_valid_tree_hash(&"a".repeat(40)));
        assert!(is_valid_tree_hash(&"ABCDEF0123".repeat(4)));
        assert!(!is_valid_tree_hash(&"a".repeat(39)));
        assert!(!is_valid_tree_hash(&"g".repeat(40)));
    }
}

#[cfg(test)]
mod skill_updates_depth_tests {
    use super::*;

    fn install() -> SkillInstallInfo {
        SkillInstallInfo {
            package: "agegr/pi-web@deploy".into(),
            scope: "global".into(),
            source: "agegr/pi-web".into(),
            source_type: Some("github".into()),
            skill_path: Some("skills/deploy/SKILL.md".into()),
            reference: None,
            version_hash: Some("abc".into()),
            can_check_for_updates: true,
        }
    }

    #[test]
    fn empty_version_hash_or_skill_path_is_unsupported() {
        let mut bad = install();
        bad.version_hash = Some(String::new());
        let update = check_skill_update(
            &bad,
            DEFAULT_SKILLS_API_BASE,
            |_| panic!("unsupported"),
            |_, _| panic!("unsupported"),
            |m| m.to_string(),
        );
        assert_eq!(update.state, SkillUpdateState::Unsupported);
        let mut bad = install();
        bad.skill_path = Some(String::new());
        let update = check_skill_update(
            &bad,
            DEFAULT_SKILLS_API_BASE,
            |_| panic!("unsupported"),
            |_, _| panic!("unsupported"),
            |m| m.to_string(),
        );
        assert_eq!(update.state, SkillUpdateState::Unsupported);
    }

    #[test]
    fn git_tree_hash_parsing_trims_and_validates() {
        assert_eq!(parse_git_tree_hash("  abcdef0123abcdef0123abcdef0123abcdef0123\n").unwrap(), "abcdef0123abcdef0123abcdef0123abcdef0123");
        assert_eq!(parse_git_tree_hash(&"A".repeat(40)).unwrap(), "A".repeat(40));
        assert_eq!(parse_git_tree_hash(&"g".repeat(40)), Err(INVALID_TREE_HASH.to_string()));
        assert_eq!(parse_git_tree_hash(&"a".repeat(39)), Err(INVALID_TREE_HASH.to_string()));
    }

    #[test]
    fn error_helper_wraps_with_error_message() {
        let update = skill_update_error(&install(), "boom", |m| format!("wrapped: {m}"));
        assert_eq!(update.state, SkillUpdateState::Error);
        assert_eq!(update.message.as_deref(), Some("wrapped: boom"));
        assert_eq!(update.latest_version, None);
        assert_eq!(update.current_version.as_deref(), Some("abc"));
    }

    #[test]
    fn update_args_skip_empty_reference_and_folder_edge_cases() {
        let mut item = install();
        item.reference = Some(String::new());
        let args = build_skill_update_args(&item);
        assert_eq!(args[2], "agegr/pi-web/skills/deploy");
        // skillFolder removes only one trailing slash after the suffix.
        assert_eq!(skill_folder("skills/deploy/skill.md/"), "skills/deploy/skill.md");
        assert_eq!(skill_folder("skills/deploy//"), "skills/deploy/");
        // A package without '@' is the name itself.
        assert_eq!(skill_name_from_package("plain"), "plain");
        // Slug collapses unicode away and trims dashes.
        assert_eq!(skill_slug("Über  Cool__Skill!!"), "ber-cool-skill");
    }

    #[test]
    fn project_target_single_token_source_uses_undefined_repo() {
        let mut item = install();
        item.source = "onlyowner".into();
        let (url, name) = project_check_target(&item, "https://x.test");
        assert_eq!(url, "https://x.test/api/download/onlyowner/undefined/deploy");
        assert_eq!(name, "deploy");
        // Extra path segments use only the second segment as repo.
        item.source = "owner/repo/extra".into();
        let (url, _) = project_check_target(&item, "https://x.test");
        assert_eq!(url, "https://x.test/api/download/owner/repo/deploy");
    }
}
