//! Translated from pi-web components/WorktreeCreateForm.tsx (form core).
//!
//! A worktree menu's "New worktree…" body (components/ProjectWorktreePicker.tsx,
//! in the files tab and the bar above a fresh composer): a branch name and
//! Create. On a phone the sheet brings its own Cancel and title; in the files
//! tab's classic menu it shows under the list, as on main.

/// The component's name.
pub const WORKTREE_CREATE_FORM_COMPONENT: &str = "WorktreeCreateForm";

/// The i18n keys the form renders.
pub const WORKTREE_KEY_BRANCH_NAME: &str = "sidebar.branchName";
pub const WORKTREE_KEY_CREATE: &str = "sidebar.create";
pub const WORKTREE_KEY_CREATING: &str = "sidebar.creating";
pub const WORKTREE_KEY_CANCEL: &str = "sidebar.cancel";

/// The classes the form renders.
pub const WORKTREE_FORM_CLASS: &str = "sidebar-worktree-form";
pub const WORKTREE_HEADER_CLASS: &str = "sidebar-menu-header";
pub const WORKTREE_INPUT_CLASS: &str = "sidebar-worktree-input";
pub const WORKTREE_BUTTONS_CLASS: &str = "sidebar-worktree-form-buttons";
pub const WORKTREE_CREATE_CLASS: &str = "sidebar-worktree-create";
pub const WORKTREE_CANCEL_CLASS: &str = "sidebar-worktree-cancel";
pub const WORKTREE_ERROR_CLASS: &str = "sidebar-worktree-error";

/// `data-sidebar-menu-autofocus=""`.
pub const WORKTREE_AUTOFOCUS_ATTRIBUTE: &str = "data-sidebar-menu-autofocus";

/// `const trimmed = branch.trim()`.
pub fn worktree_branch_trimmed(branch: &str) -> &str {
    branch.trim()
}

/// `if (trimmed && !busy) onCreate(trimmed)` — the submit gate.
pub fn worktree_can_submit(branch: &str, busy: bool) -> bool {
    !branch.trim().is_empty() && !busy
}

/// `disabled={busy || !trimmed}` on the Create button.
pub fn worktree_create_disabled(branch: &str, busy: bool) -> bool {
    busy || branch.trim().is_empty()
}

/// `readOnly={busy}` on the input.
pub fn worktree_input_read_only(busy: bool) -> bool {
    busy
}

/// The Create button's label: `busy ? creating : create`.
pub fn worktree_create_label(busy: bool) -> &'static str {
    if busy {
        WORKTREE_KEY_CREATING
    } else {
        WORKTREE_KEY_CREATE
    }
}

/// The keyboard rule: only Enter submits, and a key pressed mid-composition
/// (an IME, `isComposing`, or the legacy `keyCode === 229`) does not — the
/// event is prevented and the form submits otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeKeyAction {
    Submit,
    Ignore,
}

pub fn worktree_key_action(key: &str, is_composing: bool, key_code: u16) -> WorktreeKeyAction {
    if key != "Enter" || is_composing || key_code == 229 {
        WorktreeKeyAction::Ignore
    } else {
        WorktreeKeyAction::Submit
    }
}

/// `showCancel && <button …>Cancel</button>` — a phone sheet brings its own.
pub fn worktree_shows_cancel(show_cancel: bool) -> bool {
    show_cancel
}

// TODO(untranslated): the JSX tree, `useState`, `useI18n` — React rendering is
// not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worktree_create_form_matches_source() {
        assert_eq!(WORKTREE_CREATE_FORM_COMPONENT, "WorktreeCreateForm");
    }
    #[test]
    fn submit_rules() {
        assert!(worktree_can_submit(" feature ", false));
        assert!(!worktree_can_submit(" ", false));
        assert!(!worktree_can_submit("feature", true));
        assert_eq!(worktree_branch_trimmed("  feature  "), "feature");
        assert!(worktree_create_disabled("", false));
        assert!(worktree_create_disabled("feature", true));
        assert!(!worktree_create_disabled("feature", false));
        assert!(worktree_input_read_only(true));
        assert!(!worktree_input_read_only(false));
        assert_eq!(worktree_create_label(true), "sidebar.creating");
        assert_eq!(worktree_create_label(false), "sidebar.create");
        assert!(worktree_shows_cancel(true));
    }
    #[test]
    fn enter_rules() {
        assert_eq!(worktree_key_action("Enter", false, 13), WorktreeKeyAction::Submit);
        assert_eq!(worktree_key_action("Enter", true, 13), WorktreeKeyAction::Ignore);
        assert_eq!(worktree_key_action("Enter", false, 229), WorktreeKeyAction::Ignore);
        assert_eq!(worktree_key_action("a", false, 65), WorktreeKeyAction::Ignore);
    }
    #[test]
    fn texts_and_classes() {
        assert_eq!(WORKTREE_KEY_BRANCH_NAME, "sidebar.branchName");
        assert_eq!(WORKTREE_KEY_CANCEL, "sidebar.cancel");
        assert_eq!(WORKTREE_FORM_CLASS, "sidebar-worktree-form");
        assert_eq!(WORKTREE_INPUT_CLASS, "sidebar-worktree-input");
        assert_eq!(WORKTREE_CREATE_CLASS, "sidebar-worktree-create");
        assert_eq!(WORKTREE_CANCEL_CLASS, "sidebar-worktree-cancel");
        assert_eq!(WORKTREE_ERROR_CLASS, "sidebar-worktree-error");
        assert_eq!(WORKTREE_HEADER_CLASS, "sidebar-menu-header");
        assert_eq!(WORKTREE_AUTOFOCUS_ATTRIBUTE, "data-sidebar-menu-autofocus");
    }
}
