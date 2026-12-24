//! Translated from pi-web lib/new-session-context.ts, function by function.
//!
//! Where a new session starts, and what the bar above a fresh composer offers to
//! change it: the project and, at the top of a git checkout, its worktrees. The
//! sidebar owns the cwd and the project identity; it reports a `NewSessionContext`
//! for its cwd, and every move goes back through it (`SessionSidebarControl`). Pure
//! and client-safe, so the rules are testable without a DOM.

use crate::lib::session_revision::json_escape;
use crate::lib::workspace_memory::workspace_key_of;

/// `projectNameOf()` (lib/session-tree.ts): the folder name of a project root, the
/// filesystem root itself when there is nothing left.
pub fn project_name_of(root: &str) -> String {
    let trimmed = root.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return root.chars().next().map(String::from).unwrap_or_default();
    }
    let separator = trimmed
        .rfind('/')
        .into_iter()
        .chain(trimmed.rfind('\\'))
        .max()
        .map(|index| index as isize)
        .unwrap_or(-1);
    if separator < 0 {
        return trimmed.to_string();
    }
    trimmed[(separator as usize + 1)..].to_string()
}

/// `WorktreeChoice`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorktreeChoice {
    pub path: String,
    pub branch: Option<String>,
    pub is_main: bool,
}

/// `ProjectChoice`: a project by its stable server key and its root (the
/// `RecentProject` shape).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectChoice {
    pub key: String,
    pub root: String,
    /// The display name the user gave it (a group menu's Rename…), shown in place of
    /// its path or folder name.
    pub alias: Option<String>,
}

impl ProjectChoice {
    fn new(key: &str, root: &str) -> Self {
        Self {
            key: key.to_string(),
            root: root.to_string(),
            alias: None,
        }
    }
}

/// `NewSessionTarget`: where a new session starts — the header "+", a group's "+",
/// the composer's bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewSessionTarget {
    pub cwd: String,
    /// The target's project identity, handed to the shell so it adopts that project.
    pub project_key: Option<String>,
    /// Server-resolved root of that identity: installed before the cwd changes.
    pub project_root: Option<String>,
    /// The composer's bar: the fresh composer's draft and model picks move along.
    pub carry_composer: bool,
}

/// `NewSessionOptions`: how the shell starts a new session (`onNewSession`'s last
/// argument).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewSessionOptions {
    /// Move the fresh composer's draft and model picks to the new one instead of
    /// parking the draft.
    pub carry_composer: bool,
}

/// `NewSessionContext`: what the sidebar reports for its cwd, for the bar above a
/// fresh composer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewSessionContext {
    pub cwd: String,
    pub project: ProjectChoice,
    /// The project's checkouts, only at the top of a git checkout (the files tab's
    /// switcher rule): a subdirectory keeps its own identity. Else null.
    pub worktrees: Option<Vec<WorktreeChoice>>,
    /// The checkout of `cwd`, server-resolved: one of `worktrees` verbatim.
    pub current_worktree_path: Option<String>,
    /// Every project the sidebar knows, in its group order.
    pub projects: Vec<ProjectChoice>,
}

/// `ProjectWorktreeContext`: a context without its cwd, or no project yet (a sidebar
/// with no cwd, whose files tab still offers every project).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectWorktreeContext {
    pub project: Option<ProjectChoice>,
    pub worktrees: Option<Vec<WorktreeChoice>>,
    pub current_worktree_path: Option<String>,
    pub projects: Vec<ProjectChoice>,
}

/// `NewSessionMove`: a move the shell made from the bar, kept until the sidebar
/// reports its cwd.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewSessionMove {
    pub cwd: String,
    pub project: ProjectChoice,
    /// The branch of a worktree the bar just created at `cwd`, which no report lists
    /// yet.
    pub branch: Option<String>,
}

/// `newSessionCwdOf()`: the folder the sidebar's cwd gives a new session — the cwd
/// itself, unless its worktree listing found it removed (a removed worktree whose
/// chat is still open), where the project's root takes its place. A session started
/// in a gone folder would show no problem until its first prompt (#1875); one in a
/// removed worktree's folder still on disk would run outside any checkout (#1925).
pub fn new_session_cwd_of(
    cwd: Option<&str>,
    removed_cwd: Option<&str>,
    project_root: Option<&str>,
) -> Option<String> {
    let cwd = cwd?;
    match project_root {
        Some(root) if !root.is_empty() && Some(cwd) == removed_cwd => Some(root.to_string()),
        _ => Some(cwd.to_string()),
    }
}

/// `newSessionCwdIsGone()`: whether the folder `newSessionCwdOf()` gives is itself no
/// place to start — a removed folder whose repository could not be traced (a worktree
/// outside `<repo>-worktrees/`, a removed plain project folder) is its own project's
/// root. The sidebar asks for a folder instead of starting there.
pub fn new_session_cwd_is_gone(
    cwd: Option<&str>,
    removed_cwd: Option<&str>,
    project_root: Option<&str>,
) -> bool {
    if cwd.is_none() {
        return false;
    }
    new_session_cwd_of(cwd, removed_cwd, project_root).as_deref() == removed_cwd
}

/// The group's + and Open in new tab use the same directory and project identity.
pub fn new_session_target_for_project(
    key: &str,
    root: &str,
    current: bool,
    selected_cwd: Option<&str>,
) -> NewSessionTarget {
    let cwd = match selected_cwd {
        Some(selected) if current => selected.to_string(),
        _ => root.to_string(),
    };
    NewSessionTarget {
        cwd,
        project_key: Some(key.to_string()),
        project_root: Some(root.to_string()),
        carry_composer: false,
    }
}

/// `contextForCwd()`: the context for the composer's cwd. The sidebar reports after
/// the commit that moved it, so for one render the report can still be the previous
/// cwd's: a sibling worktree keeps the project and its list, any other folder gets a
/// known project of that root (or one of its own) and no worktree list until the
/// sidebar has fetched it. The bar's own `move` names the project at once: a checkout
/// of the reported project the list lacks (a worktree just created) joins that list,
/// so the bar is right from its first frame.
pub fn context_for_cwd(
    context: Option<&NewSessionContext>,
    cwd: &str,
    movement: Option<&NewSessionMove>,
) -> NewSessionContext {
    if let Some(context) = context {
        if context.cwd == cwd {
            return context.clone();
        }
        if context
            .worktrees
            .as_ref()
            .is_some_and(|worktrees| worktrees.iter().any(|worktree| worktree.path == cwd))
        {
            return NewSessionContext {
                cwd: cwd.to_string(),
                current_worktree_path: Some(cwd.to_string()),
                ..context.clone()
            };
        }
    }
    let moved = movement.filter(|movement| movement.cwd == cwd);
    if let (Some(moved), Some(context)) = (moved, context) {
        if context.worktrees.is_some() && context.project.key == moved.project.key {
            let mut worktrees = context.worktrees.clone().unwrap_or_default();
            worktrees.push(WorktreeChoice {
                path: cwd.to_string(),
                branch: moved.branch.clone(),
                is_main: false,
            });
            return NewSessionContext {
                cwd: cwd.to_string(),
                worktrees: Some(worktrees),
                current_worktree_path: Some(cwd.to_string()),
                ..context.clone()
            };
        }
    }
    let projects = context.map(|context| context.projects.clone()).unwrap_or_default();
    let project = moved
        .map(|moved| moved.project.clone())
        .or_else(|| {
            projects
                .iter()
                .find(|choice| choice.root == cwd)
                .cloned()
        })
        .unwrap_or_else(|| ProjectChoice::new(cwd, cwd));
    // A move names its project by key and root: its display name is the list's.
    let alias = project
        .alias
        .clone()
        .or_else(|| {
            projects
                .iter()
                .find(|choice| choice.key == project.key)
                .and_then(|choice| choice.alias.clone())
        });
    let project = match alias {
        Some(alias) => ProjectChoice {
            alias: Some(alias),
            ..project
        },
        None => project,
    };
    NewSessionContext {
        cwd: cwd.to_string(),
        project,
        worktrees: None,
        current_worktree_path: None,
        projects,
    }
}

/// `WorktreeListing`: the sidebar's listing of its cwd (`GET /api/worktrees?cwd=`), as
/// `projectForCwd()` reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorktreeListing {
    pub for_cwd: String,
    pub project_root: String,
    pub project_key: String,
    pub is_top_level: bool,
    pub worktrees: Vec<String>,
}

/// A session as `projectForCwd()` reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownSession {
    pub cwd: String,
    pub project_root: Option<String>,
    pub project_key: Option<String>,
}

/// A folder `/api/cwd/validate` resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedCwd {
    pub cwd: String,
    pub root: String,
    pub key: String,
}

/// What the sidebar knows about a cwd.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnownCwd {
    pub validated: Option<ValidatedCwd>,
    pub listing: Option<WorktreeListing>,
    pub sessions: Vec<KnownSession>,
}

/// `projectForCwd()`: the project of a sidebar cwd, from what the sidebar knows — a
/// folder it just validated, its worktree listing, then the session list. The listing
/// can be the previous cwd's for a commit after a move; its checkouts belong to its
/// project only at the top of a checkout. A subdirectory's listing names the
/// repository's checkouts under the subdirectory's own identity, so taking them would
/// give a session of the repository root that subdirectory's key, and the shell would
/// close it as a project switch (#1289).
pub fn project_for_cwd(cwd: &str, known: &KnownCwd) -> ProjectChoice {
    // /api/cwd/validate resolves identity before a custom path becomes active,
    // preventing one render with a raw path key from looking like a switch.
    if let Some(validated) = known.validated.as_ref().filter(|v| v.cwd == cwd) {
        return ProjectChoice::new(&validated.key, &validated.root);
    }
    if let Some(listing) = known.listing.as_ref().filter(|l| l.for_cwd == cwd) {
        return ProjectChoice::new(&listing.project_key, &listing.project_root);
    }
    // Any path in a checkout's worktree list belongs to that project — covers
    // worktrees without sessions, so switching to them keeps the row mounted.
    if let Some(listing) = known
        .listing
        .as_ref()
        .filter(|l| l.is_top_level && l.worktrees.iter().any(|path| path == cwd))
    {
        return ProjectChoice::new(&listing.project_key, &listing.project_root);
    }
    match known.sessions.iter().find(|session| {
        session.cwd == cwd
            || session.project_root.as_deref().unwrap_or(&session.cwd) == cwd
    }) {
        Some(session) => ProjectChoice::new(
            &workspace_key_of(
                &session.cwd,
                session.project_root.as_deref(),
                session.project_key.as_deref(),
            ),
            session.project_root.as_deref().unwrap_or(&session.cwd),
        ),
        None => ProjectChoice::new(cwd, cwd),
    }
}

/// `projectChoices()`: a picker's project list — the current project first when the
/// list does not have it (a folder just opened).
pub fn project_choices(context: &ProjectWorktreeContext) -> Vec<ProjectChoice> {
    let Some(current) = context.project.as_ref() else {
        return context.projects.clone();
    };
    if context
        .projects
        .iter()
        .any(|project| project.key == current.key)
    {
        return context.projects.clone();
    }
    let mut choices = vec![current.clone()];
    choices.extend(context.projects.iter().cloned());
    choices
}

/// `withProjectAlias()`: `choice` as a picker takes it — its key and root, and the
/// display name `names` holds for its key.
pub fn with_project_alias(
    choice: &ProjectChoice,
    names: Option<&[(String, String)]>,
) -> ProjectChoice {
    let alias = names.and_then(|names| {
        names
            .iter()
            .find(|(key, _)| *key == choice.key)
            .map(|(_, name)| name.clone())
    });
    match alias {
        Some(alias) => ProjectChoice {
            alias: Some(alias),
            ..choice.clone()
        },
        None => ProjectChoice::new(&choice.key, &choice.root),
    }
}

/// `mergeProjectChoices()`: `first` in order, then whatever of `more` it does not list
/// yet (by key), each with its display name from `names`.
pub fn merge_project_choices(
    first: &[ProjectChoice],
    more: &[ProjectChoice],
    names: Option<&[(String, String)]>,
) -> Vec<ProjectChoice> {
    let mut seen: Vec<String> = Vec::new();
    let mut merged = Vec::new();
    for choice in first.iter().chain(more.iter()) {
        if seen.contains(&choice.key) {
            continue;
        }
        seen.push(choice.key.clone());
        merged.push(with_project_alias(choice, names));
    }
    merged
}

/// `parentFolderName()`: the name of a root's parent folder.
fn parent_folder_name(root: &str) -> Option<String> {
    let trimmed = root.trim_end_matches(['/', '\\']);
    let separator = trimmed
        .rfind('/')
        .into_iter()
        .chain(trimmed.rfind('\\'))
        .max()
        .map(|index| index as isize)
        .unwrap_or(-1);
    if separator > 0 {
        Some(project_name_of(&trimmed[..separator as usize]))
    } else {
        None
    }
}

/// One choice as the picker shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescribedProjectChoice {
    pub choice: ProjectChoice,
    pub name: String,
    pub note: Option<String>,
}

/// `describeProjectChoices()`: each choice's folder name, and its parent folder's name
/// as a note only where two choices share a name — a full path would be cut at its
/// tail, the part that tells them apart. A project the user named shows that name
/// alone: the path tooltip tells it apart.
pub fn describe_project_choices(choices: &[ProjectChoice]) -> Vec<DescribedProjectChoice> {
    let named: Vec<(&ProjectChoice, String)> = choices
        .iter()
        .map(|choice| {
            let name = choice
                .alias
                .clone()
                .unwrap_or_else(|| project_name_of(&choice.root));
            (choice, name)
        })
        .collect();
    named
        .iter()
        .map(|(choice, name)| {
            let count = named.iter().filter(|(_, other)| other == name).count();
            DescribedProjectChoice {
                choice: (*choice).clone(),
                name: name.clone(),
                note: if choice.alias.is_none() && count > 1 {
                    parent_folder_name(&choice.root)
                } else {
                    None
                },
            }
        })
        .collect()
}

/// `currentWorktreeOf()`: the checkout a picker shows — `currentWorktreePath`'s, else
/// the main one.
pub fn current_worktree_of(context: &ProjectWorktreeContext) -> Option<WorktreeChoice> {
    let worktrees = context.worktrees.as_deref().unwrap_or(&[]);
    worktrees
        .iter()
        .find(|worktree| Some(&worktree.path) == context.current_worktree_path.as_ref())
        .or_else(|| worktrees.iter().find(|worktree| worktree.is_main))
        .cloned()
}

fn json_string(value: &str) -> String {
    format!("\"{}\"", json_escape(value))
}

fn json_optional(value: Option<&str>) -> String {
    match value {
        Some(value) => json_string(value),
        None => "null".to_string(),
    }
}


fn json_boolean(value: bool) -> String {
    if value {
        "true".to_string()
    } else {
        "false".to_string()
    }
}

/// `newSessionContextKey()`: equal for contexts that show the same — the sidebar
/// rebuilds its context on every session-list refresh and running poll, and reports it
/// only when this changes.
pub fn new_session_context_key(context: Option<&NewSessionContext>) -> String {
    let Some(context) = context else {
        return String::new();
    };
    let worktrees = match &context.worktrees {
        Some(worktrees) => format!(
            "[{}]",
            worktrees
                .iter()
                .map(|worktree| format!(
                    "[{},{},{}]",
                    json_string(&worktree.path),
                    json_optional(worktree.branch.as_deref()),
                    json_boolean(worktree.is_main)
                ))
                .collect::<Vec<String>>()
                .join(",")
        ),
        None => "null".to_string(),
    };
    let projects = format!(
        "[{}]",
        context
            .projects
            .iter()
            .map(|project| format!(
                "[{},{},{}]",
                json_string(&project.key),
                json_string(&project.root),
                json_optional(project.alias.as_deref())
            ))
            .collect::<Vec<String>>()
            .join(",")
    );
    format!(
        "[{},{},{},{},{},{},{}]",
        json_string(&context.cwd),
        json_string(&context.project.key),
        json_string(&context.project.root),
        json_optional(context.project.alias.as_deref()),
        json_optional(context.current_worktree_path.as_deref()),
        worktrees,
        projects
    )
}

// TODO(untranslated): nothing — every rule here is pure. The sidebar that reports the
// context, the bar's buttons and `components/ProjectWorktreePicker.tsx` are the page's.

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(key: &str, root: &str, alias: Option<&str>) -> ProjectChoice {
        ProjectChoice {
            key: key.to_string(),
            root: root.to_string(),
            alias: alias.map(str::to_string),
        }
    }

    fn context(cwd: &str, project: ProjectChoice, projects: Vec<ProjectChoice>) -> NewSessionContext {
        NewSessionContext {
            cwd: cwd.to_string(),
            project,
            worktrees: None,
            current_worktree_path: None,
            projects,
        }
    }

    #[test]
    fn a_project_name_is_its_last_folder() {
        assert_eq!(project_name_of("/home/me/work"), "work");
        assert_eq!(project_name_of("/home/me/work/"), "work");
        assert_eq!(project_name_of("/home/me/work//"), "work");
        assert_eq!(project_name_of("/"), "/");
        assert_eq!(project_name_of("relative"), "relative");
        assert_eq!(project_name_of("C:\\work\\project"), "project");
    }

    #[test]
    fn a_removed_worktree_falls_back_to_the_project_root() {
        assert_eq!(
            new_session_cwd_of(Some("/repo/wt"), Some("/repo/wt"), Some("/repo")).as_deref(),
            Some("/repo")
        );
        assert_eq!(
            new_session_cwd_of(Some("/repo"), Some("/repo/wt"), Some("/repo")).as_deref(),
            Some("/repo")
        );
        assert_eq!(new_session_cwd_of(None, Some("/repo/wt"), Some("/repo")), None);
        // No root to fall back to: the cwd stays, and it is gone.
        assert_eq!(
            new_session_cwd_of(Some("/repo/wt"), Some("/repo/wt"), None).as_deref(),
            Some("/repo/wt")
        );
        assert!(new_session_cwd_is_gone(Some("/repo/wt"), Some("/repo/wt"), None));
        assert!(!new_session_cwd_is_gone(Some("/repo/wt"), Some("/repo/wt"), Some("/repo")));
        assert!(!new_session_cwd_is_gone(None, Some("/repo/wt"), None));
    }

    #[test]
    fn a_groups_plus_uses_the_current_checkout() {
        let target = new_session_target_for_project("/repo", "/repo", true, Some("/repo/wt"));
        assert_eq!(target.cwd, "/repo/wt");
        assert_eq!(target.project_key.as_deref(), Some("/repo"));
        assert_eq!(target.project_root.as_deref(), Some("/repo"));
        let not_current = new_session_target_for_project("/repo", "/repo", false, Some("/repo/wt"));
        assert_eq!(not_current.cwd, "/repo");
        let no_selection = new_session_target_for_project("/repo", "/repo", true, None);
        assert_eq!(no_selection.cwd, "/repo");
    }

    #[test]
    fn the_context_of_a_reported_cwd_is_kept_as_it_is() {
        let project = choice("/repo", "/repo", None);
        let reported = context("/repo", project.clone(), vec![project.clone()]);
        assert_eq!(context_for_cwd(Some(&reported), "/repo", None), reported);

        // A sibling worktree keeps the project and its list.
        let mut with_worktrees = reported.clone();
        with_worktrees.worktrees = Some(vec![
            WorktreeChoice {
                path: "/repo".into(),
                branch: Some("main".into()),
                is_main: true,
            },
            WorktreeChoice {
                path: "/repo/wt".into(),
                branch: Some("feat".into()),
                is_main: false,
            },
        ]);
        with_worktrees.current_worktree_path = Some("/repo".into());
        let sibling = context_for_cwd(Some(&with_worktrees), "/repo/wt", None);
        assert_eq!(sibling.current_worktree_path.as_deref(), Some("/repo/wt"));
        assert_eq!(sibling.worktrees.as_ref().unwrap().len(), 2);
        assert_eq!(sibling.project, project);

        // Another folder gets a known project of that root, and no worktree list.
        let known = choice("/other", "/other", None);
        let elsewhere = context_for_cwd(Some(&reported), "/other", None);
        assert_eq!(elsewhere.project, known);
        assert!(elsewhere.worktrees.is_none());
        assert_eq!(elsewhere.projects.len(), 1);
        // An unknown folder is its own project.
        let unknown = context_for_cwd(Some(&reported), "/new", None);
        assert_eq!(unknown.project, choice("/new", "/new", None));
        // Without a context at all.
        assert_eq!(
            context_for_cwd(None, "/x", None),
            context("/x", choice("/x", "/x", None), Vec::new())
        );
    }

    #[test]
    fn a_move_adds_the_worktree_the_list_lacks_and_keeps_the_lists_alias() {
        let project = choice("/repo", "/repo", Some("Repo"));
        let mut reported = context("/repo", project.clone(), vec![project.clone()]);
        reported.worktrees = Some(vec![WorktreeChoice {
            path: "/repo".into(),
            branch: Some("main".into()),
            is_main: true,
        }]);
        let movement = NewSessionMove {
            cwd: "/repo/new".into(),
            project: choice("/repo", "/repo", None),
            branch: Some("fresh".into()),
        };
        let moved = context_for_cwd(Some(&reported), "/repo/new", Some(&movement));
        assert_eq!(moved.cwd, "/repo/new");
        let worktrees = moved.worktrees.unwrap();
        assert_eq!(worktrees.len(), 2);
        assert_eq!(worktrees[1].path, "/repo/new");
        assert_eq!(worktrees[1].branch.as_deref(), Some("fresh"));
        assert!(!worktrees[1].is_main);
        assert_eq!(moved.current_worktree_path.as_deref(), Some("/repo/new"));
        // The alias comes from the list.
        assert_eq!(moved.project.alias.as_deref(), Some("Repo"));

        // A move of another project gets no worktree list.
        let other = NewSessionMove {
            cwd: "/repo/new".into(),
            project: choice("/elsewhere", "/elsewhere", None),
            branch: None,
        };
        let switched = context_for_cwd(Some(&reported), "/repo/new", Some(&other));
        assert!(switched.worktrees.is_none());
        assert_eq!(switched.project.key, "/elsewhere");
    }

    #[test]
    fn the_project_of_a_cwd_is_validated_then_listed_then_known() {
        let known = KnownCwd {
            validated: Some(ValidatedCwd {
                cwd: "/repo".into(),
                root: "/repo".into(),
                key: "k-repo".into(),
            }),
            listing: Some(WorktreeListing {
                for_cwd: "/repo".into(),
                project_root: "/repo".into(),
                project_key: "k-listing".into(),
                is_top_level: true,
                worktrees: vec!["/repo".into(), "/repo/wt".into()],
            }),
            sessions: vec![KnownSession {
                cwd: "/repo/sub".into(),
                project_root: Some("/repo".into()),
                project_key: Some("k-session".into()),
            }],
        };
        assert_eq!(project_for_cwd("/repo", &known), choice("k-repo", "/repo", None));
        // The listing answers for its own cwd and for a checkout at the top level.
        assert_eq!(
            project_for_cwd("/repo/wt", &known),
            choice("k-listing", "/repo", None)
        );
        assert_eq!(
            project_for_cwd("/repo/sub", &known),
            choice("k-session", "/repo", None)
        );
        // An unknown folder is its own project.
        assert_eq!(project_for_cwd("/new", &known), choice("/new", "/new", None));

        // A subdirectory's listing does not lend its checkouts.
        let mut subdirectory = known.clone();
        subdirectory.validated = None;
        subdirectory.listing = Some(WorktreeListing {
            for_cwd: "/repo/sub".into(),
            project_root: "/repo".into(),
            project_key: "k-sub".into(),
            is_top_level: false,
            worktrees: vec!["/repo".into()],
        });
        // Its checkouts are not lent: the known session answers instead.
        assert_eq!(
            project_for_cwd("/repo", &subdirectory),
            choice("k-session", "/repo", None)
        );
        // The subdirectory's own listing answers for the subdirectory.
        assert_eq!(
            project_for_cwd("/repo/sub", &subdirectory),
            choice("k-sub", "/repo", None)
        );
        // With no listing left, the session's project key answers, over its root.
        subdirectory.listing = None;
        assert_eq!(
            project_for_cwd("/repo/sub", &subdirectory),
            choice("k-session", "/repo", None)
        );
    }

    #[test]
    fn a_picker_lists_the_current_project_first_when_the_list_lacks_it() {
        let a = choice("a", "/a", None);
        let b = choice("b", "/b", None);
        let context = ProjectWorktreeContext {
            project: Some(b.clone()),
            worktrees: None,
            current_worktree_path: None,
            projects: vec![a.clone(), b.clone()],
        };
        assert_eq!(project_choices(&context), vec![a.clone(), b.clone()]);
        let fresh = ProjectWorktreeContext {
            project: Some(b.clone()),
            worktrees: None,
            current_worktree_path: None,
            projects: vec![a.clone()],
        };
        assert_eq!(project_choices(&fresh), vec![b.clone(), a.clone()]);
        let none = ProjectWorktreeContext {
            project: None,
            worktrees: None,
            current_worktree_path: None,
            projects: vec![a.clone()],
        };
        assert_eq!(project_choices(&none), vec![a]);
    }

    #[test]
    fn choices_take_their_display_names_and_merge_by_key() {
        let names = vec![("a".to_string(), "Alpha".to_string())];
        assert_eq!(
            with_project_alias(&choice("a", "/a", None), Some(&names)),
            choice("a", "/a", Some("Alpha"))
        );
        assert_eq!(
            with_project_alias(&choice("b", "/b", None), Some(&names)),
            choice("b", "/b", None)
        );
        let merged = merge_project_choices(
            &[choice("a", "/a", None), choice("b", "/b", None)],
            &[choice("b", "/b2", None), choice("c", "/c", None)],
            Some(&names),
        );
        assert_eq!(
            merged,
            vec![
                choice("a", "/a", Some("Alpha")),
                choice("b", "/b", None),
                choice("c", "/c", None)
            ]
        );
    }

    #[test]
    fn a_shared_name_gets_its_parent_folder_as_a_note() {
        let described = describe_project_choices(&[
            choice("a", "/work/app", None),
            choice("b", "/home/app", None),
            choice("c", "/x/unique", None),
            choice("d", "/work/named", Some("N")),
        ]);
        assert_eq!(described[0].name, "app");
        assert_eq!(described[0].note.as_deref(), Some("work"));
        assert_eq!(described[1].name, "app");
        assert_eq!(described[1].note.as_deref(), Some("home"));
        assert_eq!(described[2].name, "unique");
        assert_eq!(described[2].note, None);
        // A named project shows its name alone.
        assert_eq!(described[3].name, "N");
        assert_eq!(described[3].note, None);
    }

    #[test]
    fn the_shown_checkout_is_the_current_one_else_the_main_one() {
        let worktrees = vec![
            WorktreeChoice {
                path: "/repo".into(),
                branch: Some("main".into()),
                is_main: true,
            },
            WorktreeChoice {
                path: "/repo/wt".into(),
                branch: Some("feat".into()),
                is_main: false,
            },
        ];
        let mut context = ProjectWorktreeContext {
            project: None,
            worktrees: Some(worktrees.clone()),
            current_worktree_path: Some("/repo/wt".into()),
            projects: Vec::new(),
        };
        assert_eq!(current_worktree_of(&context), Some(worktrees[1].clone()));
        context.current_worktree_path = None;
        assert_eq!(current_worktree_of(&context), Some(worktrees[0].clone()));
        context.worktrees = None;
        assert_eq!(current_worktree_of(&context), None);
    }

    #[test]
    fn the_context_key_is_the_json_the_source_builds() {
        assert_eq!(new_session_context_key(None), "");
        let project = choice("/repo", "/repo", None);
        let context = NewSessionContext {
            cwd: "/repo".into(),
            project: project.clone(),
            worktrees: Some(vec![WorktreeChoice {
                path: "/repo".into(),
                branch: Some("main".into()),
                is_main: true,
            }]),
            current_worktree_path: Some("/repo".into()),
            projects: vec![project],
        };
        assert_eq!(
            new_session_context_key(Some(&context)),
            "[\"/repo\",\"/repo\",\"/repo\",null,\"/repo\",[[\"/repo\",\"main\",true]],[[\"/repo\",\"/repo\",null]]]"
        );
        let mut no_worktrees = context.clone();
        no_worktrees.worktrees = None;
        assert_eq!(
            new_session_context_key(Some(&no_worktrees)),
            "[\"/repo\",\"/repo\",\"/repo\",null,\"/repo\",null,[[\"/repo\",\"/repo\",null]]]"
        );
    }
}

#[cfg(test)]
mod new_session_context_depth_tests {
    use super::*;

    fn choice(key: &str, root: &str) -> ProjectChoice {
        ProjectChoice {
            key: key.into(),
            root: root.into(),
            alias: None,
        }
    }

    fn context(cwd: &str, project: ProjectChoice) -> NewSessionContext {
        NewSessionContext {
            cwd: cwd.into(),
            project,
            worktrees: None,
            current_worktree_path: None,
            projects: Vec::new(),
        }
    }

    #[test]
    fn a_removed_cwd_falls_back_to_the_project_root_when_there_is_one() {
        // `cwd === removedCwd && projectRoot ? projectRoot : cwd`.
        assert_eq!(
            new_session_cwd_of(Some("/gone"), Some("/gone"), Some("/repo")),
            Some("/repo".into())
        );
        assert_eq!(
            new_session_cwd_of(Some("/gone"), Some("/gone"), None),
            Some("/gone".into())
        );
        assert_eq!(
            new_session_cwd_of(Some("/gone"), Some("/gone"), Some("")),
            Some("/gone".into())
        );
        assert_eq!(
            new_session_cwd_of(Some("/x"), Some("/gone"), Some("/repo")),
            Some("/x".into())
        );
        assert_eq!(new_session_cwd_of(None, Some("/gone"), Some("/repo")), None);
        // Gone means the fallback is itself the removed folder: only when the
        // project root is empty or equal to it.
        assert!(!new_session_cwd_is_gone(Some("/x"), Some("/gone"), Some("/repo")));
        assert!(new_session_cwd_is_gone(Some("/gone"), Some("/gone"), Some("")));
        assert!(new_session_cwd_is_gone(Some("/gone"), Some("/gone"), Some("/gone")));
    }

    #[test]
    fn a_new_target_uses_the_selected_cwd_only_for_the_current_project() {
        let target = new_session_target_for_project("k", "/repo", true, Some("/repo/wt"));
        assert_eq!(target.cwd, "/repo/wt");
        assert_eq!(target.project_key.as_deref(), Some("k"));
        assert_eq!(target.project_root.as_deref(), Some("/repo"));
        assert_eq!(
            new_session_target_for_project("k", "/repo", false, Some("/repo/wt")).cwd,
            "/repo"
        );
        assert_eq!(
            new_session_target_for_project("k", "/repo", true, None).cwd,
            "/repo"
        );
    }

    #[test]
    fn the_current_project_goes_first_only_when_the_list_lacks_it() {
        let project = choice("a", "/a");
        let listed = ProjectWorktreeContext {
            project: Some(project.clone()),
            worktrees: None,
            current_worktree_path: None,
            projects: vec![project.clone(), choice("b", "/b")],
        };
        assert_eq!(project_choices(&listed), vec![project.clone(), choice("b", "/b")]);
        let unlisted = ProjectWorktreeContext {
            project: Some(project.clone()),
            projects: vec![choice("b", "/b")],
            worktrees: None,
            current_worktree_path: None,
        };
        assert_eq!(project_choices(&unlisted), vec![project, choice("b", "/b")]);
        let none = ProjectWorktreeContext {
            project: None,
            projects: vec![choice("b", "/b")],
            worktrees: None,
            current_worktree_path: None,
        };
        assert_eq!(project_choices(&none), vec![choice("b", "/b")]);
    }

    #[test]
    fn merge_keeps_the_first_by_key_and_applies_display_names() {
        let names = vec![("a".to_string(), "Alpha".to_string())];
        let merged = merge_project_choices(
            &[choice("a", "/a"), choice("b", "/b")],
            &[choice("a", "/a2"), choice("c", "/c")],
            Some(&names),
        );
        assert_eq!(merged.len(), 3);
        assert_eq!(merged[0].root, "/a");
        assert_eq!(merged[0].alias.as_deref(), Some("Alpha"));
        assert_eq!(merged[1].alias, None);
        assert_eq!(merged[2].key, "c");
        // `withProjectAlias` drops an alias the names map does not hold.
        let mut aliased = choice("b", "/b");
        aliased.alias = Some("Old".into());
        assert_eq!(with_project_alias(&aliased, None), choice("b", "/b"));
    }

    #[test]
    fn a_shared_folder_name_gets_its_parent_as_a_note() {
        let described = describe_project_choices(&[
            choice("1", "/one/src"),
            choice("2", "/two/src"),
            choice("3", "/two/other"),
            choice("4", "/two/src2"),
        ]);
        assert_eq!(described[0].name, "src");
        assert_eq!(described[0].note.as_deref(), Some("one"));
        assert_eq!(described[1].name, "src");
        assert_eq!(described[1].note.as_deref(), Some("two"));
        assert_eq!(described[2].name, "other");
        assert_eq!(described[2].note, None);
        // A user-given name never needs the parent note.
        let mut named = choice("5", "/three/src");
        named.alias = Some("Mine".into());
        let described = describe_project_choices(&[choice("1", "/one/src"), named]);
        assert_eq!(described[1].name, "Mine");
        assert_eq!(described[1].note, None);
    }

    #[test]
    fn the_context_key_is_a_json_array_in_the_sources_order() {
        assert_eq!(new_session_context_key(None), "");
        let mut ctx = context("/repo", choice("k", "/repo"));
        ctx.current_worktree_path = Some("/repo".into());
        assert_eq!(
            new_session_context_key(Some(&ctx)),
            "[\"/repo\",\"k\",\"/repo\",null,\"/repo\",null,[]]"
        );
        ctx.worktrees = Some(vec![WorktreeChoice {
            path: "/repo/wt".into(),
            branch: None,
            is_main: false,
        }]);
        assert!(new_session_context_key(Some(&ctx))
            .contains("[[\"/repo/wt\",null,false]]"));
    }
}
