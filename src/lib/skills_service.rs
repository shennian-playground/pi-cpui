//! Translated from pi-web lib/skills-service.ts: `loadSkillsWithInstallInfo(cwd)`
//! — `agentDir` from `getAgentDir()`; a `DefaultResourceLoader` built with
//! `{ cwd, agentDir, noExtensions: true }` (the source's comment: extensions
//! add skills only through `resources_discover` at session_start, which a
//! listing never runs, so loading them here would only import every extension
//! for nothing, #1226); `await loader.reload(projectTrustReloadOptions(cwd,
//! agentDir))`; then `{ skills: annotateSkillsWithInstallInfo(skills, { cwd,
//! agentDir }), diagnostics, projectResourcesLoaded:
//! getProjectTrustStatus(cwd, agentDir).trusted }`.
//!
//! TODO(untranslated): `DefaultResourceLoader.reload`/`getSkills` and
//! `getAgentDir` from `@earendil-works/pi-coding-agent` — the SDK; the call
//! order, the `noExtensions: true` option and the response shape are below.
//! Integration: `annotateSkillsWithInstallInfo` (lib/skill-lock.ts) and
//! `getProjectTrustStatus`/`projectTrustReloadOptions` (lib/project-trust.ts)
//! are this same line's files, passed in as callbacks.

pub const MODULE: &str = "lib/skills-service.ts";

/// A skill as the listing carries it (the source's `SkillInfo` fields the
/// annotator and response keep).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillInfo {
    pub name: String,
}

/// A listing diagnostic, opaque to this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDiagnostic {
    pub message: String,
}

/// The `SkillsResponse` the route answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillsResponse {
    pub skills: Vec<SkillInfo>,
    pub diagnostics: Vec<SkillDiagnostic>,
    pub project_resources_loaded: bool,
}

/// The loader options the source builds: `{ cwd, agentDir, noExtensions: true }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillsLoaderOptions {
    pub cwd: String,
    pub agent_dir: String,
    /// Always true: a listing never runs extensions.
    pub no_extensions: bool,
}

impl SkillsLoaderOptions {
    pub fn for_listing(cwd: &str, agent_dir: &str) -> Self {
        SkillsLoaderOptions {
            cwd: cwd.to_string(),
            agent_dir: agent_dir.to_string(),
            // Extensions add skills only through `resources_discover` at
            // session_start, which a listing never runs.
            no_extensions: true,
        }
    }
}

/// `loadSkillsWithInstallInfo(cwd)` with the SDK parts passed in as
/// callbacks: `list_skills(reload_options)` awaits `reload` and returns
/// `(skills, diagnostics)`; `trusted` is `getProjectTrustStatus(...).trusted`;
/// `annotate` is `annotateSkillsWithInstallInfo`.
pub fn load_skills_with_install_info(
    cwd: &str,
    agent_dir: impl Fn() -> String,
    reload_options: impl Fn(&str, &str) -> Option<bool>,
    list_skills: impl Fn(&SkillsLoaderOptions, Option<bool>) -> (Vec<SkillInfo>, Vec<SkillDiagnostic>),
    annotate: impl Fn(Vec<SkillInfo>, &str, &str) -> Vec<SkillInfo>,
    trusted: impl Fn(&str, &str) -> bool,
) -> SkillsResponse {
    let agent_dir = agent_dir();
    let options = SkillsLoaderOptions::for_listing(cwd, &agent_dir);
    // A folder that needs trust and is untrusted gets no project resources
    // (`projectTrustReloadOptions` answers undefined), which the loader takes
    // as "no trust resolver".
    let trust_options = reload_options(cwd, &agent_dir);
    let (skills, diagnostics) = list_skills(&options, trust_options);
    let skills = annotate(skills, cwd, &agent_dir);
    let project_resources_loaded = trusted(cwd, &agent_dir);
    SkillsResponse {
        skills,
        diagnostics,
        project_resources_loaded,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loader_options_match_source() {
        let options = SkillsLoaderOptions::for_listing("/repo", "/home/me/.pi");
        assert_eq!(options.cwd, "/repo");
        assert_eq!(options.agent_dir, "/home/me/.pi");
        // Extensions are never loaded for a listing.
        assert!(options.no_extensions);
    }

    #[test]
    fn the_listing_annotates_skills_and_reports_trust() {
        let response = load_skills_with_install_info(
            "/repo",
            || "/home/me/.pi".to_string(),
            |_, _| Some(true),
            |options, reload| {
                assert!(options.no_extensions);
                assert_eq!(options.cwd, "/repo");
                assert_eq!(reload, Some(true));
                (
                    vec![SkillInfo {
                        name: "deploy".into(),
                    }],
                    vec![SkillDiagnostic {
                        message: "warn".into(),
                    }],
                )
            },
            |skills, cwd, agent_dir| {
                assert_eq!(cwd, "/repo");
                assert_eq!(agent_dir, "/home/me/.pi");
                // The annotator keeps the skills in order.
                skills
            },
            |cwd, agent_dir| cwd == "/repo" && agent_dir == "/home/me/.pi",
        );
        assert_eq!(response.skills.len(), 1);
        assert_eq!(response.skills[0].name, "deploy");
        assert_eq!(response.diagnostics.len(), 1);
        assert!(response.project_resources_loaded);
    }

    #[test]
    fn an_untrusted_folder_reports_no_project_resources() {
        let response = load_skills_with_install_info(
            "/repo",
            || "/home/me/.pi".to_string(),
            |_, _| None,
            |_, reload| {
                // The trust resolver is absent for an untrusted folder.
                assert_eq!(reload, None);
                (vec![], vec![])
            },
            |skills, _, _| skills,
            |_, _| false,
        );
        assert!(!response.project_resources_loaded);
        assert!(response.skills.is_empty());
    }
}

#[cfg(test)]
mod skills_service_depth_tests {
    use super::*;

    #[test]
    fn reload_options_receive_cwd_and_agent_dir() {
        let seen = std::cell::RefCell::new(Vec::<(String, String)>::new());
        let response = load_skills_with_install_info(
            "/repo",
            || "/agent".to_string(),
            |cwd, agent_dir| {
                seen.borrow_mut().push((cwd.to_string(), agent_dir.to_string()));
                None
            },
            |options, reload| {
                assert_eq!(options.cwd, "/repo");
                assert_eq!(options.agent_dir, "/agent");
                assert!(options.no_extensions);
                assert_eq!(reload, None);
                (vec![], vec![])
            },
            |skills, _, _| skills,
            |_, _| false,
        );
        assert_eq!(*seen.borrow(), vec![("/repo".to_string(), "/agent".to_string())]);
        assert!(!response.project_resources_loaded);
    }

    #[test]
    fn diagnostics_and_skill_order_are_preserved() {
        let input = vec![
            SkillInfo { name: "a".into() },
            SkillInfo { name: "b".into() },
        ];
        let response = load_skills_with_install_info(
            "/repo",
            || "/agent".to_string(),
            |_, _| Some(true),
            |_, _| (input.clone(), vec![SkillDiagnostic { message: "d1".into() }]),
            |skills, _, _| {
                skills
                    .into_iter()
                    .map(|mut skill| {
                        skill.name = format!("annotated-{}", skill.name);
                        skill
                    })
                    .collect()
            },
            |_, _| true,
        );
        let names: Vec<&str> = response.skills.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["annotated-a", "annotated-b"]);
        assert_eq!(response.diagnostics[0].message, "d1");
        assert!(response.project_resources_loaded);
    }
}
