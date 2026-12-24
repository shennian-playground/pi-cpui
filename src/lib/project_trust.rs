//! Translated from pi-web lib/project-trust.ts, function by function:
//! `describeDecision(cwd, entry)` (no entry → `{ decision: null, inherited:
//! false }`; otherwise `decision`, `decisionPath: entry.path` and
//! `inherited: !samePath(entry.path, realPathOrResolved(cwd))`),
//! `getProjectTrustStatus(cwd, agentDir)` — `requiresTrust = Boolean(cwd) &&
//! hasTrustRequiringProjectResources(cwd)`; without it: an empty cwd answers
//! `{ requiresTrust: false, trusted: true, decision: null, inherited: false }`,
//! else the store's entry with `trusted: entry?.decision ?? true` (a folder
//! needing no trust is trusted unless a saved decision says otherwise — the
//! comment cites pi 1.5's resolution, earendil-works/pi#10947), and a store
//! throw answers `trusted: true` with `decisionError` ("callers that only need
//! `trusted` still must not [fail]"); with it: `trusted: entry?.decision ===
//! true` — `decision` and `decisionPath` tell exact trust from inherited trust
//! and both from an explicit `false`, which `trusted` alone cannot —
//! `TRUST_READ_WARNINGS_MAX = 200`, `mayReadProjectConfigNow(cwd, agentDir)`
//! (true only while the folder requires trust **and** a decision trusts it,
//! because a folder without `.pi/mcp.json` requires no trust and `true` would
//! let the caller read a file that landed between the check and its read),
//! `projectTrustReloadOptions` (undefined without a cwd or without
//! trust-requiring resources; else `{ resolveProjectTrust: async () =>
//! trustStore.get(cwd) === true }`),
//! `TRUST_REQUIRING_PROJECT_ENTRIES` (the SDK's
//! `TRUST_REQUIRING_PROJECT_CONFIG_RESOURCES`, 8 names),
//! `hasTrustRelevantEntries(cwd, home)` (the `.pi` entries, a `.pi` link to
//! nothing, and `.agents/skills` in the folder or an ancestor but not the home
//! folder's own, all by `lstat` so a dangling link counts),
//! `NESTED_PROJECT_SCAN_DEPTH = 4`, `NESTED_PROJECT_SCAN_MAX_FOLDERS = 2000`,
//! `NESTED_PROJECT_SCAN_SKIP = {node_modules, .git, .pi, .agents}`,
//! `freshFolderTrustBreadth(cwd, options)` — the refusal order: a filesystem
//! root (`root`), the home folder (`home`), a folder holding home
//! (`contains-home`), one holding the agent dir (`contains-agent-dir`), one
//! holding another known folder (`contains-folder`, the known folder
//! returned), else `findInheritingTrustProject` — and `trustFreshFolderAndWrite`'s
//! result union (`ok: true` with `status`; `trust-too-broad` with `breadth`;
//! `folder-not-fresh` with an optional `status`; `trust-unreadable`;
//! `write` throwing after trust with a possible `rollbackError`).
//!
//! TODO(untranslated): `lstatSync`/`readdirSync`/`realpathSync` and the SDK's
//! `ProjectTrustStore`/`hasTrustRequiringProjectResources` — the filesystem
//! and the pi SDK; the decision rules, the entry list, the scan limits and the
//! refusal order are below.
//! Integration: `ProjectTrustStore`, `ProjectTrustStoreEntry`,
//! `hasTrustRequiringProjectResources` (`@earendil-works/pi-coding-agent`),
//! `serializeByKey` (lib/key-serializer.ts), `isPathWithinRoots`
//! (lib/path-security.ts), `realPathOrResolved`/`samePath` (lib/paths.ts) and
//! `errorMessage` (lib/errors.ts) are other files (the paths and path-security
//! ones are this same line's files).

pub const MODULE: &str = "lib/project-trust.ts";

/// What under `<cwd>/.pi` makes a folder require trust.
pub const TRUST_REQUIRING_PROJECT_ENTRIES: [&str; 8] = [
    "settings.json",
    "mcp.json",
    "extensions",
    "skills",
    "prompts",
    "themes",
    "SYSTEM.md",
    "APPEND_SYSTEM.md",
];
/// How many levels below a fresh folder `findInheritingTrustProject` looks.
pub const NESTED_PROJECT_SCAN_DEPTH: u32 = 4;
/// How many folders it reads before it stops and refuses the step, since it
/// cannot tell.
pub const NESTED_PROJECT_SCAN_MAX_FOLDERS: usize = 2000;
/// Never descended into: dependencies and history hold no project, and `.pi` /
/// `.agents` are checked, not walked.
pub const NESTED_PROJECT_SCAN_SKIP: [&str; 4] = ["node_modules", ".git", ".pi", ".agents"];
/// One warning per distinct trust-read error per process.
pub const TRUST_READ_WARNINGS_MAX: usize = 200;
/// The global key the warnings map lives under.
pub const TRUST_READ_WARNINGS_KEY: &str = "pi-web:project-trust-read-warnings";
/// The project config the trust gate protects.
pub const PROJECT_CONFIG_DIR: &str = ".pi";
/// The user skills directory `hasTrustRelevantEntries` skips.
pub const USER_SKILLS_DIR: [&str; 2] = [".agents", "skills"];

/// A stored trust decision, as `describeDecision` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustEntry {
    pub decision: bool,
    /// The path the decision was stored under (may be an ancestor).
    pub path: String,
}

/// `describeDecision`'s three fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionDescription {
    pub decision: Option<bool>,
    pub decision_path: Option<String>,
    pub inherited: bool,
}

/// `describeDecision(cwd, entry)`: no entry → no decision and not inherited;
/// otherwise the decision, its path, and `inherited` when that path is not the
/// real path of `cwd`.
pub fn describe_decision(cwd_real: &str, entry: Option<&TrustEntry>, same_path: impl Fn(&str, &str) -> bool) -> DecisionDescription {
    match entry {
        None => DecisionDescription {
            decision: None,
            decision_path: None,
            inherited: false,
        },
        Some(entry) => DecisionDescription {
            decision: Some(entry.decision),
            decision_path: Some(entry.path.clone()),
            inherited: !same_path(&entry.path, cwd_real),
        },
    }
}

/// `ProjectTrustStatus`, the fields `getProjectTrustStatus` fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectTrustStatus {
    pub requires_trust: bool,
    pub trusted: bool,
    pub decision: Option<bool>,
    pub decision_path: Option<String>,
    pub inherited: bool,
    pub decision_error: Option<String>,
}

/// `getProjectTrustStatus`'s decision, given the store's answer and whether a
/// read threw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreRead {
    Entry(Option<TrustEntry>),
    /// The `trust.json` could not be read (unparsable, or still locked after
    /// the store's ~200 ms synchronous wait).
    Error(String),
}

/// `getProjectTrustStatus(cwd, agentDir)`'s rules with the store's answer
/// passed in.
pub fn project_trust_status(
    has_cwd: bool,
    requires_trust_resources: bool,
    cwd_real: &str,
    store: StoreRead,
    same_path: impl Fn(&str, &str) -> bool + Copy,
) -> ProjectTrustStatus {
    let requires_trust = has_cwd && requires_trust_resources;
    if !requires_trust {
        if !has_cwd {
            return ProjectTrustStatus {
                requires_trust: false,
                trusted: true,
                decision: None,
                decision_path: None,
                inherited: false,
                decision_error: None,
            };
        }
        return match store {
            StoreRead::Error(message) => ProjectTrustStatus {
                requires_trust: false,
                trusted: true,
                decision: None,
                decision_path: None,
                inherited: false,
                decision_error: Some(message),
            },
            StoreRead::Entry(entry) => {
                let described = describe_decision(cwd_real, entry.as_ref(), same_path);
                let trusted = entry.as_ref().map(|item| item.decision).unwrap_or(true);
                ProjectTrustStatus {
                    requires_trust: false,
                    trusted,
                    decision: described.decision,
                    decision_path: described.decision_path,
                    inherited: described.inherited,
                    decision_error: None,
                }
            }
        };
    }
    // The store is read outside the try: an unreadable trust.json makes the
    // caller's request fail, not a warning here.
    match store {
        StoreRead::Entry(entry) => {
            let described = describe_decision(cwd_real, entry.as_ref(), same_path);
            ProjectTrustStatus {
                requires_trust: true,
                trusted: entry.as_ref().map(|item| item.decision).unwrap_or(false),
                decision: described.decision,
                decision_path: described.decision_path,
                inherited: described.inherited,
                decision_error: None,
            }
        }
        StoreRead::Error(message) => ProjectTrustStatus {
            requires_trust: true,
            trusted: false,
            decision: None,
            decision_path: None,
            inherited: false,
            decision_error: Some(message),
        },
    }
}

/// `mayReadProjectConfigNow`: true only while the folder requires trust and a
/// decision (exact or inherited) trusts it. A folder that requires no trust
/// answers `false` here although its status reads `trusted: true`.
pub fn may_read_project_config_now(requires_trust: bool, trusted_by_decision: bool) -> bool {
    requires_trust && trusted_by_decision
}

/// `projectTrustReloadOptions`: undefined without a cwd or without
/// trust-requiring resources; else the resolver answering `get(cwd) === true`.
pub fn project_trust_reload_options(
    has_cwd: bool,
    requires_trust_resources: bool,
) -> Option<bool> {
    if !has_cwd || !requires_trust_resources {
        None
    } else {
        Some(true)
    }
}

/// `hasTrustRelevantEntries`' finding: which of the three kinds matched, for
/// the caller's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustRelevant {
    /// A `lstat`-visible `TRUST_REQUIRING_PROJECT_ENTRIES` entry under `.pi`.
    OwnEntry(String),
    /// A `.pi` that is a symbolic link to nothing.
    DanglingConfigLink,
    /// A `.agents/skills` in the folder or an ancestor (not the home's own).
    UserSkills(String),
}

/// `hasOwnTrustEntries(folder)`: the entry names present under `.pi`, plus the
/// dangling `.pi` link flag. Both are what `lstat` sees, so a dangling link or
/// a FIFO counts though `existsSync` would say no. Stricter than the SDK's
/// `hasTrustRequiringProjectResources()`, whose `existsSync` skips a link to
/// nothing.
pub fn own_trust_entries(
    config_dir_is_dangling_link: bool,
    present_entries: &[String],
) -> Option<TrustRelevant> {
    if config_dir_is_dangling_link {
        return Some(TrustRelevant::DanglingConfigLink);
    }
    for entry in TRUST_REQUIRING_PROJECT_ENTRIES {
        if present_entries.iter().any(|name| name == entry) {
            return Some(TrustRelevant::OwnEntry(entry.to_string()));
        }
    }
    None
}

/// `hasTrustRelevantEntries`' ancestor walk: from `folder` up, the first
/// `.agents/skills` that exists and is not the user's own (by `samePath`)
/// answers; reaching the filesystem root ends it.
pub fn has_trust_relevant_entries(
    own: Option<TrustRelevant>,
    ancestors: &[String],
    user_skills: &str,
    exists: impl Fn(&str) -> bool,
    same_path: impl Fn(&str, &str) -> bool,
) -> Option<TrustRelevant> {
    if own.is_some() {
        return own;
    }
    for folder in ancestors {
        let skills = format!("{folder}/.agents/skills");
        if !same_path(&skills, user_skills) && exists(&skills) {
            return Some(TrustRelevant::UserSkills(skills));
        }
    }
    None
}

/// The breadth refusals `freshFolderTrustBreadth` answers, in the source's
/// order, each with the path the caller reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FreshFolderTrustBreadth {
    Root { path: String },
    Home { path: String },
    ContainsHome { path: String },
    ContainsAgentDir { path: String },
    ContainsFolder { path: String },
    InheritingProject { path: String },
}

impl FreshFolderTrustBreadth {
    pub fn kind(&self) -> &'static str {
        match self {
            FreshFolderTrustBreadth::Root { .. } => "root",
            FreshFolderTrustBreadth::Home { .. } => "home",
            FreshFolderTrustBreadth::ContainsHome { .. } => "contains-home",
            FreshFolderTrustBreadth::ContainsAgentDir { .. } => "contains-agent-dir",
            FreshFolderTrustBreadth::ContainsFolder { .. } => "contains-folder",
            FreshFolderTrustBreadth::InheritingProject { .. } => "inherits-project",
        }
    }

    pub fn path(&self) -> &str {
        match self {
            FreshFolderTrustBreadth::Root { path }
            | FreshFolderTrustBreadth::Home { path }
            | FreshFolderTrustBreadth::ContainsHome { path }
            | FreshFolderTrustBreadth::ContainsAgentDir { path }
            | FreshFolderTrustBreadth::ContainsFolder { path }
            | FreshFolderTrustBreadth::InheritingProject { path } => path,
        }
    }
}

/// `freshFolderTrustBreadth`'s check order. `within(child, parent)` is
/// `isPathWithinRoots(child, [parent])`.
pub fn fresh_folder_trust_breadth(
    folder: &str,
    is_root: bool,
    home: &str,
    agent_dir: &str,
    known_folders: &[String],
    same_path: impl Fn(&str, &str) -> bool + Copy,
    within: impl Fn(&str, &str) -> bool,
) -> Option<FreshFolderTrustBreadth> {
    if is_root {
        return Some(FreshFolderTrustBreadth::Root {
            path: folder.to_string(),
        });
    }
    if same_path(folder, home) {
        return Some(FreshFolderTrustBreadth::Home {
            path: folder.to_string(),
        });
    }
    if within(home, folder) {
        return Some(FreshFolderTrustBreadth::ContainsHome {
            path: home.to_string(),
        });
    }
    if within(agent_dir, folder) {
        return Some(FreshFolderTrustBreadth::ContainsAgentDir {
            path: agent_dir.to_string(),
        });
    }
    for known in known_folders {
        if !same_path(known, folder) && within(known, folder) {
            return Some(FreshFolderTrustBreadth::ContainsFolder {
                path: known.clone(),
            });
        }
    }
    None
}

/// The scan's budget: at most `NESTED_PROJECT_SCAN_MAX_FOLDERS` folders read,
/// and `NESTED_PROJECT_SCAN_DEPTH` levels below the fresh folder. Returns
/// whether the walk may continue (over budget means "cannot tell" and the step
/// is refused).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NestedScanBudget {
    pub read: usize,
}

impl NestedScanBudget {
    /// Counts one folder read; false once the ceiling is reached.
    pub fn take(&mut self) -> bool {
        if self.read >= NESTED_PROJECT_SCAN_MAX_FOLDERS {
            return false;
        }
        self.read += 1;
        true
    }

    pub fn at_depth_limit(depth: u32) -> bool {
        depth >= NESTED_PROJECT_SCAN_DEPTH
    }

    pub fn skip_dir(name: &str) -> bool {
        NESTED_PROJECT_SCAN_SKIP.contains(&name)
    }
}

/// `trustFreshFolderAndWrite`'s result union.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FreshFolderTrustResult<T> {
    /// Trusted, then written; `status` is the folder's trust as written.
    Ok { value: T, status: ProjectTrustStatus },
    /// Trusting it would trust more than the folder; nothing was written.
    TrustTooBroad {
        breadth: FreshFolderTrustBreadth,
        error: String,
    },
    /// Not fresh anymore (resources that need trust, or a decision here or
    /// above); nothing was written.
    FolderNotFresh {
        status: Option<ProjectTrustStatus>,
        error: String,
    },
    /// `trust.json` could not be read or written; nothing was written.
    TrustUnreadable { error: String },
    /// `write` threw after the folder was trusted; the decision was taken back
    /// unless `rollback_error` says why it could not be.
    WriteFailed {
        error: String,
        rollback_error: Option<String>,
    },
}

impl<T> FreshFolderTrustResult<T> {
    pub fn reason(&self) -> Option<&'static str> {
        match self {
            FreshFolderTrustResult::Ok { .. } => None,
            FreshFolderTrustResult::TrustTooBroad { .. } => Some("trust-too-broad"),
            FreshFolderTrustResult::FolderNotFresh { .. } => Some("folder-not-fresh"),
            FreshFolderTrustResult::TrustUnreadable { .. } => Some("trust-unreadable"),
            FreshFolderTrustResult::WriteFailed { .. } => Some("write-failed"),
        }
    }
}

/// Whether a folder is "fresh": no decision here or above, and no resource
/// that needs trust. The step trusts and writes only when it is.
pub fn folder_is_fresh(has_own_decision: bool, has_trust_requiring_resources: bool) -> bool {
    !has_own_decision && !has_trust_requiring_resources
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) -> bool {
        a == b
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(
            TRUST_REQUIRING_PROJECT_ENTRIES,
            [
                "settings.json",
                "mcp.json",
                "extensions",
                "skills",
                "prompts",
                "themes",
                "SYSTEM.md",
                "APPEND_SYSTEM.md"
            ]
        );
        assert_eq!(NESTED_PROJECT_SCAN_DEPTH, 4);
        assert_eq!(NESTED_PROJECT_SCAN_MAX_FOLDERS, 2000);
        assert_eq!(
            NESTED_PROJECT_SCAN_SKIP,
            ["node_modules", ".git", ".pi", ".agents"]
        );
        assert_eq!(TRUST_READ_WARNINGS_MAX, 200);
        assert_eq!(PROJECT_CONFIG_DIR, ".pi");
        assert_eq!(USER_SKILLS_DIR, [".agents", "skills"]);
    }

    #[test]
    fn the_decision_description_matches_source() {
        assert_eq!(
            describe_decision("/repo", None, same),
            DecisionDescription {
                decision: None,
                decision_path: None,
                inherited: false
            }
        );
        // An exact decision is not inherited.
        let entry = TrustEntry {
            decision: true,
            path: "/repo".into(),
        };
        assert_eq!(
            describe_decision("/repo", Some(&entry), same),
            DecisionDescription {
                decision: Some(true),
                decision_path: Some("/repo".into()),
                inherited: false
            }
        );
        // An ancestor's decision is inherited.
        let entry = TrustEntry {
            decision: true,
            path: "/".into(),
        };
        let described = describe_decision("/repo", Some(&entry), same);
        assert!(described.inherited);
        assert_eq!(described.decision, Some(true));
        assert_eq!(described.decision_path.as_deref(), Some("/"));
    }

    #[test]
    fn a_folder_needing_no_trust_reads_as_trusted() {
        // No cwd at all.
        let status = project_trust_status(false, true, "/repo", StoreRead::Entry(None), same);
        assert!(!status.requires_trust);
        assert!(status.trusted);
        assert_eq!(status.decision, None);

        // No resources: trusted unless a saved decision says otherwise.
        let status = project_trust_status(false, false, "/repo", StoreRead::Entry(None), same);
        assert!(status.trusted);
        let status = project_trust_status(
            true,
            false,
            "/repo",
            StoreRead::Entry(Some(TrustEntry {
                decision: false,
                path: "/repo".into(),
            })),
            same,
        );
        assert!(!status.requires_trust);
        assert!(!status.trusted);
        assert_eq!(status.decision, Some(false));
    }

    #[test]
    fn an_unreadable_store_warns_instead_of_failing_without_resources() {
        let status = project_trust_status(
            true,
            false,
            "/repo",
            StoreRead::Error("EACCES".into()),
            same,
        );
        assert!(!status.requires_trust);
        // `trusted: true` with the failure in `decisionError`.
        assert!(status.trusted);
        assert_eq!(status.decision_error.as_deref(), Some("EACCES"));
    }

    #[test]
    fn a_folder_needing_trust_needs_an_explicit_true() {
        // No decision: untrusted.
        let status = project_trust_status(true, true, "/repo", StoreRead::Entry(None), same);
        assert!(status.requires_trust);
        assert!(!status.trusted);
        // An explicit false: untrusted.
        let status = project_trust_status(
            true,
            true,
            "/repo",
            StoreRead::Entry(Some(TrustEntry {
                decision: false,
                path: "/repo".into(),
            })),
            same,
        );
        assert!(!status.trusted);
        assert_eq!(status.decision, Some(false));
        // Inherited true: trusted and inherited.
        let status = project_trust_status(
            true,
            true,
            "/repo",
            StoreRead::Entry(Some(TrustEntry {
                decision: true,
                path: "/".into(),
            })),
            same,
        );
        assert!(status.trusted);
        assert!(status.inherited);
        assert_eq!(status.decision_path.as_deref(), Some("/"));
    }

    #[test]
    fn reading_the_config_needs_trust_and_a_yes() {
        assert!(may_read_project_config_now(true, true));
        // A folder that needs no trust answers false here although it reads
        // `trusted: true`.
        assert!(!may_read_project_config_now(false, true));
        assert!(!may_read_project_config_now(true, false));
        assert!(!may_read_project_config_now(false, false));

        // The reload options are absent without a cwd or resources.
        assert_eq!(project_trust_reload_options(false, true), None);
        assert_eq!(project_trust_reload_options(true, false), None);
        assert_eq!(project_trust_reload_options(true, true), Some(true));
    }

    #[test]
    fn the_own_trust_entries_match_source() {
        // Nothing at all.
        assert_eq!(own_trust_entries(false, &[]), None);
        // A listed entry present.
        assert_eq!(
            own_trust_entries(false, &["mcp.json".to_string()]),
            Some(TrustRelevant::OwnEntry("mcp.json".to_string()))
        );
        // An unrelated file does not count.
        assert_eq!(own_trust_entries(false, &["other.json".to_string()]), None);
        // A `.pi` that is a link to nothing counts at once.
        assert_eq!(
            own_trust_entries(true, &[]),
            Some(TrustRelevant::DanglingConfigLink)
        );
    }

    #[test]
    fn the_ancestor_skills_walk_matches_source() {
        // Own entries win over anything on the way up.
        assert_eq!(
            has_trust_relevant_entries(
                Some(TrustRelevant::DanglingConfigLink),
                &["/a".to_string()],
                "/home/me/.agents/skills",
                |_| true,
                same
            ),
            Some(TrustRelevant::DanglingConfigLink)
        );
        // A skills dir in an ancestor counts…
        assert_eq!(
            has_trust_relevant_entries(
                None,
                &["/repo/sub".to_string(), "/repo".to_string()],
                "/home/me/.agents/skills",
                |path| path == "/repo/.agents/skills",
                same
            ),
            Some(TrustRelevant::UserSkills("/repo/.agents/skills".to_string()))
        );
        // …but the home folder's own does not.
        assert_eq!(
            has_trust_relevant_entries(
                None,
                &["/home/me".to_string()],
                "/home/me/.agents/skills",
                |_| true,
                same
            ),
            None
        );
        // Reaching the root with nothing: none.
        assert_eq!(
            has_trust_relevant_entries(None, &[], "/home/me/.agents/skills", |_| true, same),
            None
        );
    }

    #[test]
    fn the_breadth_refusals_follow_the_sources_order() {
        let within = |child: &str, parent: &str| child.starts_with(parent.trim_end_matches('/')) && child != parent;
        // A root comes first.
        let breadth = fresh_folder_trust_breadth(
            "/",
            true,
            "/home/me",
            "/home/me/.pi",
            &[],
            same,
            within,
        )
        .unwrap();
        assert_eq!(breadth.kind(), "root");
        assert_eq!(breadth.path(), "/");

        // The home folder itself.
        let breadth = fresh_folder_trust_breadth(
            "/home/me",
            false,
            "/home/me",
            "/home/me/.pi",
            &[],
            same,
            within,
        )
        .unwrap();
        assert_eq!(breadth.kind(), "home");

        // A folder holding home.
        let breadth = fresh_folder_trust_breadth(
            "/home",
            false,
            "/home/me",
            "/home/me/.pi",
            &[],
            same,
            within,
        )
        .unwrap();
        assert_eq!(breadth.kind(), "contains-home");
        assert_eq!(breadth.path(), "/home/me");

        // A folder holding the agent dir.
        let breadth = fresh_folder_trust_breadth(
            "/home/me",
            false,
            "/home/other",
            "/home/me/.pi",
            &[],
            same,
            within,
        )
        .unwrap();
        assert_eq!(breadth.kind(), "home"); // home matched first

        // Known folder containment.
        let breadth = fresh_folder_trust_breadth(
            "/work",
            false,
            "/home/me",
            "/home/me/.pi",
            &["/work/repo".to_string()],
            same,
            within,
        )
        .unwrap();
        assert_eq!(breadth.kind(), "contains-folder");
        assert_eq!(breadth.path(), "/work/repo");

        // A known folder that is the folder itself does not count.
        assert_eq!(
            fresh_folder_trust_breadth(
                "/work",
                false,
                "/home/me",
                "/home/me/.pi",
                &["/work".to_string()],
                same,
                within
            ),
            None
        );
    }

    #[test]
    fn the_scan_budget_matches_source() {
        let mut budget = NestedScanBudget::default();
        assert!(budget.take());
        assert_eq!(budget.read, 1);
        budget.read = NESTED_PROJECT_SCAN_MAX_FOLDERS;
        assert!(!budget.take());
        assert!(NestedScanBudget::at_depth_limit(NESTED_PROJECT_SCAN_DEPTH));
        assert!(!NestedScanBudget::at_depth_limit(NESTED_PROJECT_SCAN_DEPTH - 1));
        assert!(NestedScanBudget::skip_dir("node_modules"));
        assert!(NestedScanBudget::skip_dir(".git"));
        assert!(NestedScanBudget::skip_dir(".pi"));
        assert!(NestedScanBudget::skip_dir(".agents"));
        assert!(!NestedScanBudget::skip_dir("src"));
    }

    #[test]
    fn the_result_union_matches_source() {
        let status = ProjectTrustStatus {
            requires_trust: true,
            trusted: true,
            decision: Some(true),
            decision_path: Some("/repo".into()),
            inherited: false,
            decision_error: None,
        };
        let ok: FreshFolderTrustResult<u32> = FreshFolderTrustResult::Ok {
            value: 7,
            status: status.clone(),
        };
        assert_eq!(ok.reason(), None);
        assert_eq!(
            FreshFolderTrustResult::<u32>::TrustTooBroad {
                breadth: FreshFolderTrustBreadth::Root {
                    path: "/".into()
                },
                error: "too broad".into()
            }
            .reason(),
            Some("trust-too-broad")
        );
        assert_eq!(
            FreshFolderTrustResult::<u32>::FolderNotFresh {
                status: None,
                error: "not fresh".into()
            }
            .reason(),
            Some("folder-not-fresh")
        );
        assert_eq!(
            FreshFolderTrustResult::<u32>::TrustUnreadable {
                error: "locked".into()
            }
            .reason(),
            Some("trust-unreadable")
        );
        assert_eq!(
            FreshFolderTrustResult::<u32>::WriteFailed {
                error: "boom".into(),
                rollback_error: Some("rollback failed".into())
            }
            .reason(),
            Some("write-failed")
        );
        assert!(folder_is_fresh(false, false));
        assert!(!folder_is_fresh(true, false));
        assert!(!folder_is_fresh(false, true));
    }
}
