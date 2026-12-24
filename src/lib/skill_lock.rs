//! Translated from pi-web lib/skill-lock.ts, function by function:
//! `getGlobalSkillsLockPath({homeDir, xdgStateHome})` — `xdgStateHome` when set
//! → `join(xdgStateHome, "skills", ".skill-lock.json")`, else
//! `join(homeDir, ".agents", ".skill-lock.json")`;
//! `readSkillLock(path)` — the parsed file's `skills` object when it is an
//! object, else `{}` (a read or parse error is `{}`);
//! `isWithin(path, root)` — `rel = relative(resolve(root), resolve(path))` and
//! `rel !== "" && rel !== ".." && !rel.startsWith(".." + sep) && !isAbsolute(rel)`
//! (a strict descendant); `findLockEntry(entries, skillName)` — the exact key,
//! else the first key equal ignoring case; `normalizeSource(source,
//! sourceType)` — non-github strips one trailing `/`; github strips
//! `git+`, `https?://github.com/`, `git@github.com:`, `.git` and a trailing
//! `/`, in that order; `buildSkillsShUrl(source, skillName)` — empty, a `://`
//! or a `git@` source → undefined; the source split on `/`, empty segments
//! dropped, each percent-encoded, joined with `/` (empty → undefined) →
//! `https://skills.sh/<sourcePath>/<encoded name>`;
//! `getInstallInfo(entries, skillName, scope)` — no entry or a non-string/blank
//! `source` → undefined; `sourceType` as a string or undefined; the normalized
//! source; `skillPath`/`ref` as strings or undefined; the version hash is
//! `skillFolderHash` for global and `computedHash` for project (a non-empty
//! string, else undefined); `isGitHubSource` is `sourceType === "github"` and
//! `/^[\w.-]+\/[\w.-]+$/`; `hasComparableVersion` is global or no `ref`;
//! `package` = `${source}@${skillName}`; `skillsShUrl` undefined for a `local`
//! sourceType; `canCheckForUpdates` when GitHub, skillPath, versionHash and a
//! comparable version all hold; `annotateSkillsWithInstallInfo(skills, {cwd,
//! agentDir, homeDir, globalLockPath, projectLockPath})` — global and project
//! locks; the roots (`join(agentDir,"skills")` and `join(homeDir,".agents",
//! "skills")`; `join(cwd,".pi","skills")` and `join(cwd,".agents","skills")`
//! — the skills CLI installs for pi into its own dirs up to 1.5.x and into the
//! Agent Skills dirs since 1.7, and pi loads both); a skill whose `filePath`
//! does not exist is unchanged; a global root takes the global entries, a
//! project root the project entries, else no install info; the annotator adds
//! `install` only when it is defined.
//!
//! TODO(untranslated): `existsSync`/`readFileSync` — the filesystem; the path
//! arithmetic (posix separators) and every lookup rule are here.
//! Integration: `SkillInfo`/`SkillInstallInfo`/`SkillInstallScope`
//! (`lib/api-types.ts`) are modelled as the structures below.

pub const MODULE: &str = "lib/skill-lock.ts";

/// The lock file's name under a skills directory.
pub const LOCK_FILE_NAME: &str = ".skill-lock.json";
/// The project lock file's name under a cwd.
pub const PROJECT_LOCK_FILE_NAME: &str = "skills-lock.json";
/// The skills marketplace URL prefix.
pub const SKILLS_SH_PREFIX: &str = "https://skills.sh/";

/// One lock entry's fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkillLockEntry {
    pub source: Option<String>,
    pub source_type: Option<String>,
    pub skill_path: Option<String>,
    pub reference: Option<String>,
    pub skill_folder_hash: Option<String>,
    pub computed_hash: Option<String>,
}

/// The install scope a skill was installed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillInstallScope {
    Global,
    Project,
}

impl SkillInstallScope {
    pub fn as_str(self) -> &'static str {
        match self {
            SkillInstallScope::Global => "global",
            SkillInstallScope::Project => "project",
        }
    }
}

/// `SkillInstallInfo`: the install details the listing shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillInstallInfo {
    pub package: String,
    pub scope: SkillInstallScope,
    pub source: String,
    pub source_type: Option<String>,
    pub skills_sh_url: Option<String>,
    pub skill_path: Option<String>,
    pub reference: Option<String>,
    pub version_hash: Option<String>,
    pub can_check_for_updates: bool,
}

/// `SkillInfo` with the install info the annotator adds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillInfo {
    pub name: String,
    pub file_path: String,
    pub install: Option<SkillInstallInfo>,
}

/// `getGlobalSkillsLockPath({homeDir, xdgStateHome})`.
pub fn get_global_skills_lock_path(home_dir: &str, xdg_state_home: Option<&str>) -> String {
    match xdg_state_home {
        Some(state) if !state.is_empty() => join(state, "skills", LOCK_FILE_NAME),
        _ => join(home_dir, ".agents", LOCK_FILE_NAME),
    }
}

/// `path.join` for the posix parts this module joins.
pub fn join(parts: &str, first: &str, second: &str) -> String {
    let base = parts.trim_end_matches('/');
    format!("{base}/{first}/{second}")
}

/// `path.join(a, b)` for two parts.
pub fn join2(a: &str, b: &str) -> String {
    format!("{}/{}", a.trim_end_matches('/'), b)
}

/// `path.resolve` for the absolute paths this module compares (lexical, `.`
/// and `..` segments folded).
pub fn resolve_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    format!("/{}", parts.join("/"))
}

/// `path.relative(from, to)`'s shape for resolved absolute paths.
pub fn relative_path(from: &str, to: &str) -> String {
    let from_parts: Vec<&str> = from.trim_matches('/').split('/').filter(|s| !s.is_empty()).collect();
    let to_parts: Vec<&str> = to.trim_matches('/').split('/').filter(|s| !s.is_empty()).collect();
    let common = from_parts
        .iter()
        .zip(to_parts.iter())
        .take_while(|(a, b)| a == b)
        .count();
    let mut result: Vec<String> = Vec::new();
    for _ in common..from_parts.len() {
        result.push("..".to_string());
    }
    for part in &to_parts[common..] {
        result.push((*part).to_string());
    }
    result.join("/")
}

/// `isWithin(path, root)`: whether `path` is a strict descendant of `root`.
pub fn is_within(path: &str, root: &str) -> bool {
    let rel = relative_path(&resolve_path(root), &resolve_path(path));
    !rel.is_empty() && rel != ".." && !rel.starts_with("../") && !rel.starts_with('/')
}

/// `findLockEntry(entries, skillName)`: the exact key, else the first key
/// matching ignoring case.
pub fn find_lock_entry<'a>(
    entries: &'a [(String, SkillLockEntry)],
    skill_name: &str,
) -> Option<&'a SkillLockEntry> {
    if let Some((_, entry)) = entries.iter().find(|(name, _)| name == skill_name) {
        return Some(entry);
    }
    let normalized = skill_name.to_lowercase();
    entries
        .iter()
        .find(|(name, _)| name.to_lowercase() == normalized)
        .map(|(_, entry)| entry)
}

/// `normalizeSource(source, sourceType)`: GitHub forms normalize to
/// `owner/repo`; anything else loses one trailing slash.
pub fn normalize_source(source: &str, source_type: Option<&str>) -> String {
    if source_type != Some("github") {
        return source.strip_suffix('/').unwrap_or(source).to_string();
    }
    let mut value = source.to_string();
    if let Some(rest) = value.strip_prefix("git+") {
        value = rest.to_string();
    }
    for prefix in ["http://github.com/", "https://github.com/"] {
        if let Some(rest) = value.strip_prefix(prefix) {
            value = rest.to_string();
            break;
        }
    }
    if let Some(rest) = value.strip_prefix("git@github.com:") {
        value = rest.to_string();
    }
    if let Some(rest) = value.strip_suffix(".git") {
        value = rest.to_string();
    }
    if let Some(rest) = value.strip_suffix('/') {
        value = rest.to_string();
    }
    value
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

/// `buildSkillsShUrl(source, skillName)`: the skills.sh page for a skill.
pub fn build_skills_sh_url(source: &str, skill_name: &str) -> Option<String> {
    if source.is_empty() || source.contains("://") || source.starts_with("git@") {
        return None;
    }
    let parts: Vec<String> = source
        .split('/')
        .filter(|part| !part.is_empty())
        .map(encode_uri_component)
        .collect();
    if parts.is_empty() {
        return None;
    }
    Some(format!(
        "{SKILLS_SH_PREFIX}{}/{}",
        parts.join("/"),
        encode_uri_component(skill_name)
    ))
}

/// `/^[\w.-]+\/[\w.-]+$/`: a GitHub `owner/repo` shape.
pub fn is_github_repo_shape(source: &str) -> bool {
    let Some((owner, repo)) = source.split_once('/') else {
        return false;
    };
    if owner.is_empty() || repo.is_empty() || repo.contains('/') {
        return false;
    }
    let valid = |part: &str| {
        part.chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '-')
    };
    valid(owner) && valid(repo)
}

/// `getInstallInfo(entries, skillName, scope)`.
pub fn get_install_info(
    entries: &[(String, SkillLockEntry)],
    skill_name: &str,
    scope: SkillInstallScope,
) -> Option<SkillInstallInfo> {
    let entry = find_lock_entry(entries, skill_name)?;
    let raw_source = entry.source.as_deref()?;
    let trimmed = raw_source.trim();
    if trimmed.is_empty() {
        return None;
    }
    let source_type = entry.source_type.clone();
    let source = normalize_source(trimmed, source_type.as_deref());
    if source.is_empty() {
        return None;
    }
    // `typeof entry.skillPath === "string" ? entry.skillPath : undefined` then
    // `...(skillPath && { skillPath })`: an empty string is omitted too.
    let skill_path = entry
        .skill_path
        .clone()
        .filter(|value| !value.is_empty());
    let reference = entry
        .reference
        .clone()
        .filter(|value| !value.is_empty());
    let raw_version_hash = match scope {
        SkillInstallScope::Global => entry.skill_folder_hash.clone(),
        SkillInstallScope::Project => entry.computed_hash.clone(),
    };
    let version_hash = raw_version_hash.filter(|hash| !hash.is_empty());
    let is_github_source =
        source_type.as_deref() == Some("github") && is_github_repo_shape(&source);
    let has_comparable_version = scope == SkillInstallScope::Global || reference.is_none();
    let skills_sh_url = if source_type.as_deref() == Some("local") {
        None
    } else {
        build_skills_sh_url(&source, skill_name)
    };
    let can_check_for_updates = is_github_source
        && skill_path.is_some()
        && version_hash.is_some()
        && has_comparable_version;
    Some(SkillInstallInfo {
        package: format!("{source}@{skill_name}"),
        scope,
        source,
        source_type,
        skills_sh_url,
        skill_path,
        reference,
        version_hash,
        can_check_for_updates,
    })
}

/// The options `annotateSkillsWithInstallInfo` takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnotateOptions {
    pub cwd: String,
    pub agent_dir: String,
    pub home_dir: String,
    pub global_lock_path: String,
    pub project_lock_path: String,
}

impl AnnotateOptions {
    pub fn new(cwd: &str, agent_dir: &str, home_dir: &str) -> Self {
        AnnotateOptions {
            cwd: cwd.to_string(),
            agent_dir: agent_dir.to_string(),
            home_dir: home_dir.to_string(),
            global_lock_path: get_global_skills_lock_path(home_dir, None),
            project_lock_path: join2(cwd, PROJECT_LOCK_FILE_NAME),
        }
    }
}

/// `annotateSkillsWithInstallInfo(skills, options)`: each existing skill gets
/// its install info from the global or project lock, by the roots its path
/// falls under.
pub fn annotate_skills_with_install_info(
    skills: Vec<SkillInfo>,
    options: &AnnotateOptions,
    global_entries: &[(String, SkillLockEntry)],
    project_entries: &[(String, SkillLockEntry)],
    exists: impl Fn(&str) -> bool,
) -> Vec<SkillInfo> {
    // The skills CLI installs for pi into its own dirs up to 1.5.x and into
    // the Agent Skills dirs (.agents/skills) since 1.7; pi loads both.
    let global_roots = [
        join2(&options.agent_dir, "skills"),
        join(&options.home_dir, ".agents", "skills"),
    ];
    let project_roots = [
        join(&options.cwd, ".pi", "skills"),
        join(&options.cwd, ".agents", "skills"),
    ];
    let is_within_any = |path: &str, roots: &[String]| roots.iter().any(|root| is_within(path, root));
    skills
        .into_iter()
        .map(|skill| {
            if !exists(&skill.file_path) {
                return skill;
            }
            let install = if is_within_any(&skill.file_path, &global_roots) {
                get_install_info(global_entries, &skill.name, SkillInstallScope::Global)
            } else if is_within_any(&skill.file_path, &project_roots) {
                get_install_info(project_entries, &skill.name, SkillInstallScope::Project)
            } else {
                None
            };
            match install {
                Some(install) => SkillInfo {
                    install: Some(install),
                    ..skill
                },
                None => skill,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(pairs: &[(&str, SkillLockEntry)]) -> Vec<(String, SkillLockEntry)> {
        pairs
            .iter()
            .map(|(name, entry)| ((*name).to_string(), entry.clone()))
            .collect()
    }

    fn skill(name: &str, path: &str) -> SkillInfo {
        SkillInfo {
            name: name.to_string(),
            file_path: path.to_string(),
            install: None,
        }
    }

    #[test]
    fn the_global_lock_path_matches_source() {
        assert_eq!(
            get_global_skills_lock_path("/home/me", None),
            "/home/me/.agents/.skill-lock.json"
        );
        assert_eq!(
            get_global_skills_lock_path("/home/me", Some("/state")),
            "/state/skills/.skill-lock.json"
        );
        // An empty XDG_STATE_HOME is falsy in the source.
        assert_eq!(
            get_global_skills_lock_path("/home/me", Some("")),
            "/home/me/.agents/.skill-lock.json"
        );
    }

    #[test]
    fn the_within_check_requires_a_strict_descendant() {
        assert!(is_within("/repo/.pi/skills/a", "/repo/.pi/skills"));
        // The root itself is not within.
        assert!(!is_within("/repo/.pi/skills", "/repo/.pi/skills"));
        // A sibling with the same prefix is not within.
        assert!(!is_within("/repo/.pi/skills-other/a", "/repo/.pi/skills"));
        // Dot-dot segments are folded.
        assert!(!is_within("/repo/.pi/skills/../other/a", "/repo/.pi/skills"));
    }

    #[test]
    fn the_lock_entry_lookup_matches_source() {
        let entry = SkillLockEntry {
            source: Some("x".into()),
            ..Default::default()
        };
        let list = entries(&[("Deploy", entry.clone())]);
        // The exact name wins.
        assert_eq!(find_lock_entry(&list, "Deploy"), Some(&entry));
        // A different case still finds it.
        assert_eq!(find_lock_entry(&list, "deploy"), Some(&entry));
        assert_eq!(find_lock_entry(&list, "nope"), None);
    }

    #[test]
    fn the_source_normalization_matches_source() {
        // Non-github: one trailing slash goes.
        assert_eq!(normalize_source("local/path/", None), "local/path");
        assert_eq!(normalize_source("https://example.com/x/", None), "https://example.com/x");
        // GitHub forms.
        assert_eq!(
            normalize_source("git+https://github.com/agegr/pi-web.git", Some("github")),
            "agegr/pi-web"
        );
        assert_eq!(
            normalize_source("git@github.com:agegr/pi-web.git", Some("github")),
            "agegr/pi-web"
        );
        assert_eq!(
            normalize_source("agegr/pi-web/", Some("github")),
            "agegr/pi-web"
        );
    }

    #[test]
    fn the_skills_sh_url_matches_source() {
        assert_eq!(
            build_skills_sh_url("agegr/pi-web", "deploy").as_deref(),
            Some("https://skills.sh/agegr/pi-web/deploy")
        );
        // Empty segments are dropped and each segment encoded.
        assert_eq!(
            build_skills_sh_url("/to do//x", "my skill").as_deref(),
            Some("https://skills.sh/to%20do/x/my%20skill")
        );
        // A URL or an ssh source has no page.
        assert_eq!(build_skills_sh_url("https://example.com/a", "x"), None);
        assert_eq!(build_skills_sh_url("git@github.com:a/b", "x"), None);
        assert_eq!(build_skills_sh_url("", "x"), None);
        assert_eq!(build_skills_sh_url("///", "x"), None);
    }

    #[test]
    fn the_install_info_matches_source() {
        let entry = SkillLockEntry {
            source: Some(" git+https://github.com/agegr/pi-web.git ".into()),
            source_type: Some("github".into()),
            skill_path: Some("skills/deploy".into()),
            reference: None,
            skill_folder_hash: Some("abc".into()),
            computed_hash: None,
        };
        let list = entries(&[("deploy", entry)]);
        let info = get_install_info(&list, "deploy", SkillInstallScope::Global).unwrap();
        assert_eq!(info.package, "agegr/pi-web@deploy");
        assert_eq!(info.scope, SkillInstallScope::Global);
        assert_eq!(info.source, "agegr/pi-web");
        assert_eq!(
            info.skills_sh_url.as_deref(),
            Some("https://skills.sh/agegr/pi-web/deploy")
        );
        assert_eq!(info.version_hash.as_deref(), Some("abc"));
        // GitHub + skillPath + versionHash + comparable version: update checks
        // are possible.
        assert!(info.can_check_for_updates);

        // Project scope reads `computedHash` and needs no ref for comparability.
        let entry = SkillLockEntry {
            source: Some("agegr/pi-web".into()),
            source_type: Some("github".into()),
            skill_path: Some("s".into()),
            reference: Some("main".into()),
            skill_folder_hash: None,
            computed_hash: Some("hash".into()),
        };
        let list = entries(&[("deploy", entry)]);
        let info = get_install_info(&list, "deploy", SkillInstallScope::Project).unwrap();
        assert_eq!(info.version_hash.as_deref(), Some("hash"));
        // A ref on a project scope makes versions not comparable.
        assert!(!info.can_check_for_updates);
    }

    #[test]
    fn a_blank_source_or_a_local_source_matches_source() {
        // A blank source: no install info.
        let list = entries(&[(
            "x",
            SkillLockEntry {
                source: Some("   ".into()),
                ..Default::default()
            },
        )]);
        assert_eq!(get_install_info(&list, "x", SkillInstallScope::Global), None);
        // No entry at all.
        assert_eq!(get_install_info(&list, "missing", SkillInstallScope::Global), None);
        // A local source has no skills.sh page.
        let list = entries(&[(
            "x",
            SkillLockEntry {
                source: Some("/local/skill".into()),
                source_type: Some("local".into()),
                ..Default::default()
            },
        )]);
        let info = get_install_info(&list, "x", SkillInstallScope::Global).unwrap();
        assert_eq!(info.skills_sh_url, None);
        assert!(!info.can_check_for_updates);
    }

    #[test]
    fn the_annotator_picks_the_lock_by_root() {
        let options = AnnotateOptions::new("/repo", "/home/me/.pi", "/home/me");
        let global_entries = entries(&[(
            "global-skill",
            SkillLockEntry {
                source: Some("agegr/pi-web".into()),
                source_type: Some("github".into()),
                skill_folder_hash: Some("g".into()),
                ..Default::default()
            },
        )]);
        let project_entries = entries(&[(
            "project-skill",
            SkillLockEntry {
                source: Some("agegr/other".into()),
                source_type: Some("github".into()),
                computed_hash: Some("p".into()),
                ..Default::default()
            },
        )]);
        let skills = vec![
            skill("global-skill", "/home/me/.agents/skills/g/SKILL.md"),
            skill("project-skill", "/repo/.pi/skills/p/SKILL.md"),
            // A skill elsewhere gets no install info.
            skill("other", "/somewhere/else/SKILL.md"),
            // A missing file is left untouched.
            skill("project-skill", "/repo/.agents/skills/missing/SKILL.md"),
        ];
        let annotated = annotate_skills_with_install_info(
            skills,
            &options,
            &global_entries,
            &project_entries,
            |path| !path.contains("missing"),
        );
        assert_eq!(
            annotated[0].install.as_ref().unwrap().scope,
            SkillInstallScope::Global
        );
        assert_eq!(annotated[0].install.as_ref().unwrap().source, "agegr/pi-web");
        assert_eq!(
            annotated[1].install.as_ref().unwrap().scope,
            SkillInstallScope::Project
        );
        assert_eq!(annotated[1].install.as_ref().unwrap().source, "agegr/other");
        assert_eq!(annotated[2].install, None);
        // The missing file kept its skill without install info.
        assert_eq!(annotated[3].install, None);
    }

    #[test]
    fn the_github_repo_shape_matches_source() {
        assert!(is_github_repo_shape("agegr/pi-web"));
        assert!(is_github_repo_shape("a.b_c/d-e"));
        assert!(!is_github_repo_shape("a/b/c"));
        assert!(!is_github_repo_shape("noslash"));
        assert!(!is_github_repo_shape("/repo"));
        assert!(!is_github_repo_shape("a b/c"));
    }
}

#[cfg(test)]
mod skill_lock_depth_tests {
    use super::*;

    fn entries(pairs: &[(&str, SkillLockEntry)]) -> Vec<(String, SkillLockEntry)> {
        pairs
            .iter()
            .map(|(name, entry)| ((*name).to_string(), entry.clone()))
            .collect()
    }

    #[test]
    fn empty_skill_path_and_ref_are_omitted_and_block_updates() {
        let list = entries(&[(
            "deploy",
            SkillLockEntry {
                source: Some("agegr/pi-web".into()),
                source_type: Some("github".into()),
                skill_path: Some(String::new()),
                reference: Some(String::new()),
                skill_folder_hash: Some("abc".into()),
                computed_hash: None,
            },
        )]);
        let info = get_install_info(&list, "deploy", SkillInstallScope::Global).unwrap();
        assert_eq!(info.skill_path, None);
        assert_eq!(info.reference, None);
        assert!(!info.can_check_for_updates);
        // Project scope needs a ref to compare; empty ref was omitted.
        let info = get_install_info(&list, "deploy", SkillInstallScope::Project).unwrap();
        assert_eq!(info.version_hash, None);
        assert!(!info.can_check_for_updates);
    }

    #[test]
    fn path_resolution_and_within_match_posix_rules() {
        assert_eq!(resolve_path("/a/b/../c"), "/a/c");
        assert_eq!(resolve_path("a/b"), "/a/b");
        assert_eq!(relative_path("/a", "/a/b/c"), "b/c");
        assert_eq!(relative_path("/a/b", "/a/c"), "../c");
        assert_eq!(relative_path("/", "/a"), "a");
        assert!(is_within("/a/b", "/a"));
        assert!(!is_within("/a", "/a"));
        assert!(!is_within("/ab", "/a"));
        assert!(!is_within("/a/../../b", "/a"));
    }

    #[test]
    fn annotate_ignores_skill_outside_roots_and_picks_nested_roots() {
        let options = AnnotateOptions::new("/repo", "/agent", "/home/me");
        let global = entries(&[(
            "deploy",
            SkillLockEntry {
                source: Some("agegr/pi-web".into()),
                source_type: Some("github".into()),
                skill_path: Some("skills/deploy".into()),
                skill_folder_hash: Some("g".into()),
                ..Default::default()
            },
        )]);
        let project = entries(&[(
            "deploy",
            SkillLockEntry {
                source: Some("agegr/other".into()),
                source_type: Some("github".into()),
                skill_path: Some("skills/deploy".into()),
                computed_hash: Some("p".into()),
                ..Default::default()
            },
        )]);
        let skills = vec![
            SkillInfo { name: "deploy".into(), file_path: "/agent/skills/d/SKILL.md".into(), install: None },
            SkillInfo { name: "deploy".into(), file_path: "/home/me/.agents/skills/d/SKILL.md".into(), install: None },
            SkillInfo { name: "deploy".into(), file_path: "/repo/.pi/skills/d/SKILL.md".into(), install: None },
            SkillInfo { name: "deploy".into(), file_path: "/repo/.agents/skills/d/SKILL.md".into(), install: None },
        ];
        let out = annotate_skills_with_install_info(skills, &options, &global, &project, |_| true);
        assert_eq!(out[0].install.as_ref().unwrap().scope, SkillInstallScope::Global);
        assert_eq!(out[1].install.as_ref().unwrap().scope, SkillInstallScope::Global);
        assert_eq!(out[2].install.as_ref().unwrap().scope, SkillInstallScope::Project);
        assert_eq!(out[3].install.as_ref().unwrap().scope, SkillInstallScope::Project);
    }

    #[test]
    fn source_normalization_strips_only_one_trailing_slash_and_github_prefix_order() {
        assert_eq!(normalize_source("x//", None), "x/");
        assert_eq!(normalize_source("http://github.com/a/b.git", Some("github")), "a/b");
        assert_eq!(normalize_source("git+git@github.com:a/b.git/", Some("github")), "a/b.git");
        assert_eq!(normalize_source("x/", Some("github")), "x");
        assert!(is_github_repo_shape("a-b_c.d/e-f_g.h"));
        assert!(!is_github_repo_shape("a/"));
        assert!(!is_github_repo_shape("/b"));
    }
}
