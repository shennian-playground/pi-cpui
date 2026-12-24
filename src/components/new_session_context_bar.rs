//! Translated from pi-web components/NewSessionContextBar.tsx.
//!
//! The project and worktree a fresh composer starts its session in: a row of
//! its own in the empty new-session page's header, under the brand and right
//! above the composer. Every pick starts the composer over in the new folder
//! (the shell remounts it, carrying the draft and its model picks), so this bar
//! only reports what was chosen; the sidebar keeps the cwd.
//!
//! TODO(untranslated): NewSessionContextBar the React element and its
//! `ProjectWorktreePicker` (components/ProjectWorktreePicker.tsx, drawn
//! inline), the `/api/home` fetch, `focusIfLost` and the `useEffect`s. What is
//! translated: the home-directory cache and its one-shot load, the focus handoff
//! from the control that moved the composer, and the picker's props.

use crate::lib::lib_i18n_messages_en::message;

/// The bar's class.
pub const CONTEXT_CLASS: &str = "new-session-context";
/// `layout="inline"`: no visible label, the folder icon says it.
pub const PICKER_LAYOUT: &str = "inline";
/// The picker's accessible name and its new-worktree button's title.
pub const CONTEXT_LABEL_KEY: &str = "workspace.newSessionContext";
pub const NEW_WORKTREE_TITLE_KEY: &str = "sidebar.newWorktreeForSession";
/// The endpoint the home folder (shown as `~`) comes from.
pub const HOME_ENDPOINT: &str = "/api/home";

/// The bar's two controls. A move names the one it came from, which takes focus
/// in the bar that replaces this one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewSessionContextControl {
    Project,
    Worktree,
}

/// The picker handle's button names, as `picker.button(...)` takes them.
pub fn control_button(control: NewSessionContextControl) -> &'static str {
    match control {
        NewSessionContextControl::Project => "project",
        NewSessionContextControl::Worktree => "worktree",
    }
}

/// The home folder, asked for once per page: the bar mounts again with every
/// move of the fresh composer, so the answer is kept.
#[derive(Debug, Default)]
pub struct HomeDirCache {
    /// `homeDirFound`: `""` until found.
    pub found: String,
    /// `homeDirCheck`: the load in flight, or the last answer.
    pub check: Option<Result<String, ()>>,
}

impl HomeDirCache {
    /// `loadHomeDir()`: the cached answer, else the fetch. A failure clears the
    /// cache (so the next mount asks again) and answers `""`.
    pub fn load(&mut self, fetch: impl FnOnce() -> Result<String, ()>) -> String {
        if let Some(answer) = &self.check {
            return match answer {
                Ok(home) => home.clone(),
                Err(()) => String::new(),
            };
        }
        let answer = fetch();
        self.check = Some(answer.clone());
        match answer {
            Ok(home) => {
                self.found = home.clone();
                home
            }
            Err(()) => {
                self.check = None;
                String::new()
            }
        }
    }

    /// The mount effect: ask only when nothing has been found, and only set the
    /// bar's state when the answer is non-empty.
    pub fn mount_wants_load(&self) -> bool {
        self.found.is_empty()
    }

    /// `if (!cancelled && home) setHomeDir(home)`.
    pub fn mount_applies(&self, cancelled: bool, home: &str) -> Option<String> {
        if !cancelled && !home.is_empty() {
            Some(home.to_string())
        } else {
            None
        }
    }
}

/// `useState(() => homeDirFound)`: the bar starts from what the page already
/// found.
pub fn initial_home_dir(cache: &HomeDirCache) -> String {
    cache.found.clone()
}

/// The mount focus handoff: the control that moved the composer went away with
/// it, so its counterpart here takes focus — the worktree button when the move
/// came from the worktree control, else the project button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitialFocusPlan {
    /// `initialFocus`: nothing to do when null.
    pub from: Option<NewSessionContextControl>,
}

impl InitialFocusPlan {
    pub fn new(from: Option<NewSessionContextControl>) -> Self {
        InitialFocusPlan { from }
    }

    /// Whether the effect does anything.
    pub fn runs(&self) -> bool {
        self.from.is_some()
    }

    /// `onInitialFocusDone` is called once, before the focus is moved.
    pub fn calls_done_callback(&self) -> bool {
        self.runs()
    }

    /// The button to focus: the worktree one when it exists, else the project
    /// one, else nothing.
    pub fn target_button(&self, worktree_button_present: bool, project_button_present: bool) -> Option<&'static str> {
        let worktree = self
            .from
            .filter(|control| *control == NewSessionContextControl::Worktree)
            .and_then(|_| worktree_button_present.then_some("worktree"));
        worktree.or(project_button_present.then_some("project"))
    }
}

/// What the bar hands the picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickerProps {
    pub layout: &'static str,
    pub label: String,
    pub new_worktree_title: String,
    pub home_dir: String,
}

pub fn picker_props(home_dir: &str) -> PickerProps {
    PickerProps {
        layout: PICKER_LAYOUT,
        label: message(CONTEXT_LABEL_KEY).unwrap_or(CONTEXT_LABEL_KEY).to_string(),
        new_worktree_title: message(NEW_WORKTREE_TITLE_KEY).unwrap_or(NEW_WORKTREE_TITLE_KEY).to_string(),
        home_dir: home_dir.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_session_context_bar_matches_source() {
        assert_eq!(CONTEXT_CLASS, "new-session-context");
        assert_eq!(PICKER_LAYOUT, "inline");
        assert_eq!(message(CONTEXT_LABEL_KEY), Some("New session location"));
        assert_eq!(message(NEW_WORKTREE_TITLE_KEY), Some("New worktree for a new session"));
        assert_eq!(HOME_ENDPOINT, "/api/home");
        assert_eq!(control_button(NewSessionContextControl::Project), "project");
        assert_eq!(control_button(NewSessionContextControl::Worktree), "worktree");
    }

    #[test]
    fn home_dir_is_asked_for_once() {
        let mut cache = HomeDirCache::default();
        assert!(cache.mount_wants_load());
        assert_eq!(cache.load(|| Ok("/home/ada".to_string())), "/home/ada");
        assert_eq!(cache.found, "/home/ada");
        // A second ask is answered from the cache, without fetching.
        assert_eq!(cache.load(|| panic!("must not fetch again")), "/home/ada");
        assert!(!cache.mount_wants_load());
        assert_eq!(initial_home_dir(&cache), "/home/ada");
        // The effect only sets a non-empty answer, and not after unmount.
        assert_eq!(cache.mount_applies(false, ""), None);
        assert_eq!(cache.mount_applies(true, "/home/ada"), None);
        assert_eq!(cache.mount_applies(false, "/home/ada"), Some("/home/ada".to_string()));
    }

    #[test]
    fn a_failed_home_fetch_is_forgotten() {
        let mut cache = HomeDirCache::default();
        assert_eq!(cache.load(|| Err(())), "");
        assert!(cache.check.is_none());
        assert!(cache.mount_wants_load());
        // The next ask tries again.
        assert_eq!(cache.load(|| Ok("/root".to_string())), "/root");
        assert_eq!(cache.found, "/root");
    }

    #[test]
    fn focus_follows_the_control_that_moved_the_composer() {
        assert!(!InitialFocusPlan::new(None).runs());
        assert!(!InitialFocusPlan::new(None).calls_done_callback());
        assert_eq!(InitialFocusPlan::new(None).target_button(true, true), Some("project"));

        let from_worktree = InitialFocusPlan::new(Some(NewSessionContextControl::Worktree));
        assert!(from_worktree.runs());
        assert!(from_worktree.calls_done_callback());
        assert_eq!(from_worktree.target_button(true, true), Some("worktree"));
        // Without a worktree control (no checkouts) it falls back to project.
        assert_eq!(from_worktree.target_button(false, true), Some("project"));
        assert_eq!(from_worktree.target_button(false, false), None);

        let from_project = InitialFocusPlan::new(Some(NewSessionContextControl::Project));
        assert_eq!(from_project.target_button(true, true), Some("project"));
    }

    #[test]
    fn picker_props_fields() {
        let props = picker_props("/home/ada");
        assert_eq!(props.layout, "inline");
        assert_eq!(props.label, "New session location");
        assert_eq!(props.new_worktree_title, "New worktree for a new session");
        assert_eq!(props.home_dir, "/home/ada");
    }
}
