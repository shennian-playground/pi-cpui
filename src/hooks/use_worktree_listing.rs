//! Translated from pi-web hooks/useWorktreeListing.ts, function by function:
//! the `WorktreeListing` record (`forCwd`, `projectRoot`, `projectKey`,
//! `isGit`, `isTopLevel`, `currentWorktreePath`, `worktrees`), the layout
//! effect on `[selectedCwd, reloadKey, refreshKey]` — a null cwd clears the
//! listing and the loading marker; otherwise mark `worktreeLoadingCwd`, `GET`
//! `/api/worktrees?cwd=…`, and on the answer: clear `loading`, set `removedCwd`
//! when `missingCwdFromBody(d) === selectedCwd || d.removedWorktree === true`,
//! bail to a null listing on `d.error || !d.projectRoot`, keep the non-git
//! memory set up to date (`delete` when `isGit`, `add` otherwise),
//! `rememberCwdGitStatus(selectedCwd, Boolean(d.isGit))`, and store the
//! listing with `projectKey ?? projectRoot`, `isGit ?? false`, `isTopLevel ??
//! false`, `currentWorktreePath ?? null`, `worktrees ?? []`; a throw clears
//! the marker and the listing; the cleanup marks the answer stale;
//! `reloadWorktrees` bumps the reload key; `addListedWorktree(projectKey,
//! worktree)` appends a just-created worktree when the project matches and the
//! path is not already listed; and `currentWorktree` prefers an exact UI
//! selection, then (only when the listing is for the selected cwd) the
//! server-resolved path, then the main worktree — "the server-resolved path
//! handles Windows case and separator differences without teaching the browser
//! OS path semantics".
//!
//! TODO(untranslated): `fetch`, `encodeURIComponent`, `localStorage`
//! (`loadNonGitCwds`/`rememberCwdGitStatus`) and `useLayoutEffect` — network/
//! DOM/React; the URL, the guards, the fallback order and the `/api/worktrees`
//! body's field handling are below.
//! TODO(untranslated): `useState`/`useRef`/`useCallback` — React; the state is
//! `WorktreeListingState`.
//! Integration: `missingCwdFromBody` (lib/missing-cwd.ts), `WorktreeChoice`
//! (lib/new-session-context.ts), `loadNonGitCwds`/`rememberCwdGitStatus`
//! (lib/sidebar-prefs.ts) are other lines' files; the `worktrees` entries are
//! reduced here to their `path`/`isMain` fields.

pub const MODULE: &str = "hooks/useWorktreeListing.ts";

/// The endpoint and its one parameter.
pub const WORKTREES_URL: &str = "/api/worktrees";
pub const WORKTREES_CWD_PARAM: &str = "cwd";

/// One worktree as far as this hook reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeChoice {
    pub path: String,
    pub is_main: bool,
}

/// The listing record the hook keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeListing {
    /// The cwd this data was fetched for — guards against stale responses.
    pub for_cwd: String,
    pub project_root: String,
    /// Stable server-computed identity; never derive OS path semantics here.
    pub project_key: String,
    pub is_git: bool,
    /// False when `forCwd` is a repo subdirectory — the switcher is hidden
    /// there because subdir sessions keep their own project identity.
    pub is_top_level: bool,
    /// Canonical path of the checkout containing `forCwd`, resolved
    /// server-side.
    pub current_worktree_path: Option<String>,
    pub worktrees: Vec<WorktreeChoice>,
}

/// The `/api/worktrees` body this hook reads.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct WorktreeListingBody {
    pub project_root: Option<String>,
    pub project_key: Option<String>,
    pub is_git: Option<bool>,
    pub is_top_level: Option<bool>,
    pub current_worktree_path: Option<String>,
    pub worktrees: Option<Vec<WorktreeChoice>>,
    pub removed_worktree: bool,
    pub error: Option<String>,
    /// What `missingCwdFromBody(body)` answered.
    pub missing_cwd: Option<String>,
}

/// The request URL: `/api/worktrees?cwd=…`.
pub fn worktrees_url(selected_cwd: &str) -> String {
    format!(
        "{WORKTREES_URL}?{WORKTREES_CWD_PARAM}={}",
        encode_uri_component(selected_cwd)
    )
}

fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~'
            | b'*' | b'\'' | b'(' | b')' => out.push(byte as char),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// `removedCwd`: the listing answered that the folder is gone, or that it is a
/// removed worktree whose folder still stands — no place for a new session.
pub fn removed_cwd_for(
    selected_cwd: &str,
    missing_cwd: Option<&str>,
    removed_worktree: bool,
) -> Option<String> {
    if missing_cwd == Some(selected_cwd) || removed_worktree {
        Some(selected_cwd.to_string())
    } else {
        None
    }
}

/// The listing a body yields, or `None` when it carries an error or no
/// `projectRoot` — the source's `if (d.error || !d.projectRoot) return;`.
pub fn listing_from_body(selected_cwd: &str, body: &WorktreeListingBody) -> Option<WorktreeListing> {
    if body.error.is_some() {
        return None;
    }
    let project_root = body.project_root.clone()?;
    Some(WorktreeListing {
        for_cwd: selected_cwd.to_string(),
        project_key: body.project_key.clone().unwrap_or_else(|| project_root.clone()),
        project_root,
        is_git: body.is_git.unwrap_or(false),
        is_top_level: body.is_top_level.unwrap_or(false),
        current_worktree_path: body.current_worktree_path.clone(),
        worktrees: body.worktrees.clone().unwrap_or_default(),
    })
}

/// `addListedWorktree(projectKey, worktree)`: append only when the project
/// matches and the path is not already listed.
pub fn add_listed_worktree(
    state: &mut Option<WorktreeListing>,
    project_key: &str,
    worktree: &WorktreeChoice,
) -> bool {
    let Some(listing) = state.as_mut() else {
        return false;
    };
    if listing.project_key != project_key
        || listing.worktrees.iter().any(|listed| listed.path == worktree.path)
    {
        return false;
    }
    listing.worktrees.push(worktree.clone());
    true
}

/// The three-step `currentWorktree` lookup: an exact UI selection, then the
/// server-resolved path (only when the listing is for the selected cwd), then
/// the main worktree.
pub fn current_worktree<'a>(
    listing: Option<&'a WorktreeListing>,
    selected_cwd: &str,
) -> Option<&'a WorktreeChoice> {
    let listing = listing?;
    if let Some(exact) = listing.worktrees.iter().find(|worktree| worktree.path == selected_cwd) {
        return Some(exact);
    }
    if selected_cwd == listing.for_cwd || selected_cwd.starts_with(&format!("{}/", listing.for_cwd.trim_end_matches('/'))) {
        if let Some(resolved) = &listing.current_worktree_path {
            if let Some(found) = listing.worktrees.iter().find(|worktree| &worktree.path == resolved) {
                return Some(found);
            }
        }
    }
    listing.worktrees.iter().find(|worktree| worktree.is_main)
}

/// The non-git memory update: a git cwd is removed from the set, a non-git one
/// added (`if (d.isGit) delete else add`).
pub fn remember_non_git(non_git: &mut Vec<String>, cwd: &str, is_git: bool) {
    if is_git {
        non_git.retain(|known| known != cwd);
    } else if !non_git.iter().any(|known| known == cwd) {
        non_git.push(cwd.to_string());
    }
}

/// The layout effect's state.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct WorktreeListingState {
    pub listing: Option<WorktreeListing>,
    pub loading_cwd: Option<String>,
    pub removed_cwd: Option<String>,
    /// `nonGitCwdsRef`, loaded from the browser's memory on the first client
    /// render.
    pub non_git_cwds: Vec<String>,
    pub reload_key: u64,
    /// Whether the last answer's effect was cancelled (a newer request or an
    /// unmount) and must not write.
    pub stale: bool,
}

impl WorktreeListingState {
    /// The effect's first branch: a null cwd clears the listing and the marker.
    pub fn select_cwd(&mut self, selected_cwd: Option<&str>) {
        self.stale = false;
        match selected_cwd {
            None => {
                self.listing = None;
                self.loading_cwd = None;
            }
            Some(cwd) => {
                self.loading_cwd = Some(cwd.to_string());
            }
        }
    }

    /// The answer: cleared or applied. Returns the listing's `isGit` when
    /// there was one, so the caller can mirror it into `rememberCwdGitStatus`.
    pub fn answer(&mut self, selected_cwd: &str, body: &WorktreeListingBody) -> Option<bool> {
        if self.stale {
            return None;
        }
        self.loading_cwd = None;
        self.removed_cwd = removed_cwd_for(selected_cwd, body.missing_cwd.as_deref(), body.removed_worktree);
        let listing = listing_from_body(selected_cwd, body);
        match &listing {
            None => {
                self.listing = None;
                None
            }
            Some(listing) => {
                remember_non_git(&mut self.non_git_cwds, selected_cwd, listing.is_git);
                let is_git = listing.is_git;
                self.listing = Some(listing.clone());
                Some(is_git)
            }
        }
    }

    /// A thrown fetch: the marker and the listing both clear.
    pub fn fail(&mut self) {
        if self.stale {
            return;
        }
        self.loading_cwd = None;
        self.listing = None;
    }

    /// `reloadWorktrees`: bump the reload key.
    pub fn reload(&mut self) {
        self.reload_key += 1;
    }

    /// The rendered `currentWorktreePath`.
    pub fn current_worktree_path(&self, selected_cwd: &str) -> Option<String> {
        current_worktree(self.listing.as_ref(), selected_cwd).map(|worktree| worktree.path.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_url_matches_source() {
        assert_eq!(WORKTREES_URL, "/api/worktrees");
        assert_eq!(WORKTREES_CWD_PARAM, "cwd");
        assert_eq!(
            worktrees_url("/repo/my project"),
            "/api/worktrees?cwd=%2Frepo%2Fmy%20project"
        );
    }
}

#[cfg(test)]
mod use_worktree_listing_extra_tests {
    use super::*;

    fn body() -> WorktreeListingBody {
        WorktreeListingBody {
            project_root: Some("/repo".into()),
            project_key: Some("key-1".into()),
            is_git: Some(true),
            is_top_level: Some(true),
            current_worktree_path: Some("/repo/wt2".into()),
            worktrees: Some(vec![
                WorktreeChoice {
                    path: "/repo".into(),
                    is_main: true,
                },
                WorktreeChoice {
                    path: "/repo/wt2".into(),
                    is_main: false,
                },
            ]),
            removed_worktree: false,
            error: None,
            missing_cwd: None,
        }
    }

    #[test]
    fn a_missing_folder_or_a_removed_worktree_is_no_place_for_a_new_session() {
        assert_eq!(
            removed_cwd_for("/repo", Some("/repo"), false),
            Some("/repo".to_string())
        );
        assert_eq!(
            removed_cwd_for("/repo", None, true),
            Some("/repo".to_string())
        );
        assert_eq!(removed_cwd_for("/repo", Some("/other"), false), None);
        assert_eq!(removed_cwd_for("/repo", None, false), None);
    }

    #[test]
    fn the_listing_takes_the_bodys_defaults() {
        let listing = listing_from_body("/repo", &body()).unwrap();
        assert_eq!(listing.for_cwd, "/repo");
        assert_eq!(listing.project_key, "key-1");
        assert!(listing.is_git);
        assert!(listing.is_top_level);
        assert_eq!(listing.current_worktree_path.as_deref(), Some("/repo/wt2"));
        assert_eq!(listing.worktrees.len(), 2);

        // Missing optional fields default.
        let minimal = WorktreeListingBody {
            project_root: Some("/repo".into()),
            ..Default::default()
        };
        let listing = listing_from_body("/repo", &minimal).unwrap();
        assert_eq!(listing.project_key, "/repo");
        assert!(!listing.is_git);
        assert!(!listing.is_top_level);
        assert_eq!(listing.current_worktree_path, None);
        assert!(listing.worktrees.is_empty());
    }

    #[test]
    fn an_error_or_a_missing_root_yields_no_listing() {
        let mut bad = body();
        bad.error = Some("nope".into());
        assert!(listing_from_body("/repo", &bad).is_none());
        let mut no_root = body();
        no_root.project_root = None;
        assert!(listing_from_body("/repo", &no_root).is_none());
    }

    #[test]
    fn a_new_worktree_is_appended_once() {
        let listing = listing_from_body("/repo", &body()).unwrap();
        let mut state = Some(listing);
        let fresh = WorktreeChoice {
            path: "/repo/wt3".into(),
            is_main: false,
        };
        assert!(add_listed_worktree(&mut state, "key-1", &fresh));
        assert_eq!(state.as_ref().unwrap().worktrees.len(), 3);
        // The same path again is ignored.
        assert!(!add_listed_worktree(&mut state, "key-1", &fresh));
        // Another project's key is ignored.
        let other = WorktreeChoice {
            path: "/repo/wt4".into(),
            is_main: false,
        };
        assert!(!add_listed_worktree(&mut state, "key-2", &other));
        // No listing at all.
        let mut none: Option<WorktreeListing> = None;
        assert!(!add_listed_worktree(&mut none, "key-1", &fresh));
    }

    #[test]
    fn the_current_worktree_falls_back_in_order() {
        let listing = listing_from_body("/repo", &body()).unwrap();
        // An exact UI selection wins.
        let picked = current_worktree(Some(&listing), "/repo").unwrap();
        assert_eq!(picked.path, "/repo");
        // A selection the listing does not know by exact path falls to the
        // server-resolved one, when the listing is for it.
        let resolved = current_worktree(Some(&listing), "/repo/other-case").unwrap();
        assert_eq!(resolved.path, "/repo/wt2");

        // Different cwd and different case: the server-resolved path is not
        // trusted for another cwd, so the main worktree answers.
        let main = current_worktree(Some(&listing), "/elsewhere").unwrap();
        assert_eq!(main.path, "/repo");

        // No listing: nothing.
        assert!(current_worktree(None, "/repo").is_none());
    }

    #[test]
    fn the_non_git_memory_follows_the_answer() {
        let mut non_git = vec!["/old".to_string()];
        remember_non_git(&mut non_git, "/repo", false);
        assert!(non_git.contains(&"/repo".to_string()));
        remember_non_git(&mut non_git, "/repo", false);
        assert_eq!(non_git.len(), 2);
        remember_non_git(&mut non_git, "/repo", true);
        assert!(!non_git.contains(&"/repo".to_string()));
    }

    #[test]
    fn answering_updates_the_state_and_the_removed_marker() {
        let mut state = WorktreeListingState::default();
        state.select_cwd(Some("/repo"));
        assert_eq!(state.loading_cwd.as_deref(), Some("/repo"));

        let mut answer = body();
        answer.missing_cwd = Some("/repo".into());
        let is_git = state.answer("/repo", &answer);
        assert_eq!(is_git, Some(true));
        assert_eq!(state.loading_cwd, None);
        assert_eq!(state.removed_cwd.as_deref(), Some("/repo"));
        assert!(state.listing.is_some());
        assert!(!state.non_git_cwds.contains(&"/repo".to_string()));
        // The resolved path is reported too.
        assert_eq!(
            state.current_worktree_path("/repo/wt2").as_deref(),
            Some("/repo/wt2")
        );
    }

    #[test]
    fn a_stale_answer_writes_nothing() {
        let mut state = WorktreeListingState::default();
        state.select_cwd(Some("/repo"));
        state.stale = true;
        assert_eq!(state.answer("/repo", &body()), None);
        assert!(state.listing.is_none());
        assert_eq!(state.loading_cwd.as_deref(), Some("/repo"));
        state.fail();
        assert_eq!(state.loading_cwd.as_deref(), Some("/repo"));
        // A fresh select clears the stale flag.
        state.select_cwd(Some("/repo"));
        state.fail();
        assert_eq!(state.loading_cwd, None);
        assert!(state.listing.is_none());
    }

    #[test]
    fn a_null_cwd_clears_and_a_reload_bumps_the_key() {
        let mut state = WorktreeListingState::default();
        state.select_cwd(Some("/repo"));
        state.answer("/repo", &body());
        state.select_cwd(None);
        assert!(state.listing.is_none());
        assert_eq!(state.loading_cwd, None);
        state.reload();
        assert_eq!(state.reload_key, 1);
    }
}
