//! Translated from pi-web hooks/useCustomProjectPath.ts, function by function:
//! `loadLastCustomCwd`/`saveLastCustomCwd` (the `"pi-web:last-custom-cwd"`
//! key, storage throws swallowed), the `open` state (`false | "files" |
//! "new-session"`), `value` (the picker's starting path, the last validated
//! folder), `error`, `validating`, `validatedProject` (`{cwd, root, key}`),
//! `commit` (trim `candidate ?? value`, return on empty or while validating,
//! POST `/api/cwd/validate` with `{cwd}`, fail when `!res.ok || data.error ||
//! !data.cwd || !data.projectRoot || !data.projectKey` with `data.error ??
//! `HTTP ${res.status}``, on success remember-or-not, close the picker, then
//! either hand `{cwd, projectKey, projectRoot}` to the composer's `pick`
//! (focus back to its opener when still connected) or set
//! `validatedProject` and call `onSelectCwd`; `finally` clears `validating`),
//! `openForFiles`, `openForNewSession` (stash the pick and the focus
//! return), `openCreatedDirectory` (`POST` the endpoint, then `commit(cwd,
//! { remember: false, purpose })` — a folder the user did not type is not
//! remembered), `openDefaultDirectory` (`/api/default-cwd`),
//! `openDefaultDirectoryForNewSession`, `openStarterProjectForNewSession`
//! (`/api/starter-project`), `cancel` (clears the pick and the focus return,
//! closes, clears the error, and returns focus to the opener only when the
//! picker was opened by the composer's bar) and `rememberProject`
//! (a pick that named its project: `projectKey && projectRoot`).
//!
//! TODO(untranslated): `fetch`, `AbortController`-less awaited responses and
//! `focusAfterCommit` DOM focus — no network or DOM in the Rust port; the
//! request shape, the response guards and the state machine are below.
//! TODO(untranslated): `useState`/`useCallback`/`useRef` — React; the state
//! transitions they carry are `CustomPathState`.

pub const MODULE: &str = "hooks/useCustomProjectPath.ts";

pub const LAST_CUSTOM_CWD_STORAGE_KEY: &str = "pi-web:last-custom-cwd";
/// `commit` POSTs here.
pub const CWD_VALIDATE_ENDPOINT: &str = "/api/cwd/validate";
/// `openCreatedDirectory`'s two endpoints.
pub const DEFAULT_CWD_ENDPOINT: &str = "/api/default-cwd";
pub const STARTER_PROJECT_ENDPOINT: &str = "/api/starter-project";

/// Who opened the folder picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomPathPurpose {
    Files,
    NewSession,
}

/// The `open` state: `false | CustomPathPurpose`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerOpen {
    Closed,
    For(CustomPathPurpose),
}

/// A folder whose project identity the sidebar was told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedProject {
    pub cwd: String,
    pub root: String,
    pub key: String,
}

/// The `cwd` path `commit` validates: `(candidate ?? value).trim()`; empty or
/// already validating means no request at all.
pub fn custom_path_commit_path(
    candidate: Option<&str>,
    value: &str,
    validating: bool,
) -> Option<String> {
    let path = candidate.unwrap_or(value).trim();
    if path.is_empty() || validating {
        None
    } else {
        Some(path.to_string())
    }
}

/// The `ValidatedProject` a successful response yields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomPathResponse {
    Ok,
    Error,
}

/// `if (!res.ok || data.error || !data.cwd || !data.projectRoot ||
/// !data.projectKey)` — any one of them fails the commit.
pub fn custom_path_response(
    ok: bool,
    error: Option<&str>,
    cwd: Option<&str>,
    project_root: Option<&str>,
    project_key: Option<&str>,
) -> CustomPathResponse {
    // `data.error` is checked for truthiness in JavaScript: an empty error
    // string does not fail; missing and empty cwd/root/key strings do.
    let has_error = error.map(|value| !value.is_empty()).unwrap_or(false);
    let has_value = |value: Option<&str>| value.map(|v| !v.is_empty()).unwrap_or(false);
    if !ok || has_error || !has_value(cwd) || !has_value(project_root) || !has_value(project_key) {
        CustomPathResponse::Error
    } else {
        CustomPathResponse::Ok
    }
}

/// The error `commit` shows when the response is refused: `data.error ??
/// `HTTP ${res.status}``. A response that parsed as JSON but failed a guard
/// without an `error` field shows the HTTP status; a network throw shows the
/// thrown message instead.
pub fn custom_path_error(data_error: Option<&str>, status: u16) -> String {
    match data_error {
        Some(error) => error.to_string(),
        None => format!("HTTP {status}"),
    }
}

/// `commit`'s body for a response that passed the guards.
pub fn custom_path_request_body(cwd: &str) -> String {
    // `JSON.stringify({ cwd: path })`.
    format!("{{\"cwd\":{}}}", json_string(cwd))
}

fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", other as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// `remember` defaults to true; `openCreatedDirectory` passes false so a
/// server-made folder never becomes the picker's starting path.
pub const DEFAULT_REMEMBER: bool = true;

/// Where a validated folder goes: the sidebar's cwd, or the composer's bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitOutcome {
    /// `purpose === "new-session"`: the composer decides; the sidebar's cwd
    /// moves only with it.
    HandedToComposer(ValidatedProject),
    /// Otherwise: `validatedProject` is set and `onSelectCwd` is called.
    Selected(ValidatedProject),
}

/// The hook's state across renders.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CustomPathState {
    pub open: PickerOpen,
    pub value: String,
    pub error: Option<String>,
    pub validating: bool,
    pub validated_project: Option<ValidatedProject>,
    /// `folderPickRef`: where a validated folder goes when the bar asked.
    pub pending_pick: bool,
    /// `folderReturnFocusRef`: whether an opener waits for focus back.
    pub opener_connected: bool,
}

impl Default for PickerOpen {
    fn default() -> Self {
        PickerOpen::Closed
    }
}

impl CustomPathState {
    /// `useState(loadLastCustomCwd)`.
    pub fn from_storage(stored: Option<&str>) -> Self {
        Self {
            value: stored.unwrap_or("").to_string(),
            ..Self::default()
        }
    }

    /// `openForFiles`: `setOpen("files"); setError(null)`.
    pub fn open_for_files(&mut self) {
        self.open = PickerOpen::For(CustomPathPurpose::Files);
        self.error = None;
    }

    /// `openForNewSession`: stash the pick and the focus return, clear the
    /// error, open for `"new-session"`.
    pub fn open_for_new_session(&mut self, has_return_focus: bool) {
        self.pending_pick = true;
        self.opener_connected = has_return_focus;
        self.error = None;
        self.open = PickerOpen::For(CustomPathPurpose::NewSession);
    }

    /// `cancel`: the opener is returned to focus only when the picker was
    /// opened by the composer's bar; the pick and the focus return are
    /// dropped either way and the error is cleared.
    pub fn cancel(&mut self) -> bool {
        let opener = if self.open == PickerOpen::For(CustomPathPurpose::NewSession) {
            self.opener_connected
        } else {
            false
        };
        self.pending_pick = false;
        self.opener_connected = false;
        self.open = PickerOpen::Closed;
        self.error = None;
        opener
    }

    /// `commit` with a refused response: the error is shown, `validating` is
    /// cleared, the picker stays open and the stored path is untouched.
    pub fn fail(&mut self, message: String) {
        self.error = Some(message);
        self.validating = false;
    }

    /// `commit` on a validated response: remember (and move the value) only
    /// when asked, close the picker, then route by purpose.
    pub fn succeed(
        &mut self,
        cwd: &str,
        project_root: &str,
        project_key: &str,
        remember: bool,
        purpose: CustomPathPurpose,
        validating: &mut bool,
    ) -> CommitOutcome {
        if remember {
            self.value = cwd.to_string();
        }
        self.open = PickerOpen::Closed;
        *validating = false;
        let project = ValidatedProject {
            cwd: cwd.to_string(),
            root: project_root.to_string(),
            key: project_key.to_string(),
        };
        match purpose {
            CustomPathPurpose::NewSession => {
                self.pending_pick = false;
                let connected = self.opener_connected;
                self.opener_connected = false;
                if !connected {
                    // Nothing to return focus to.
                }
                CommitOutcome::HandedToComposer(project)
            }
            CustomPathPurpose::Files => {
                self.validated_project = Some(project.clone());
                CommitOutcome::Selected(project)
            }
        }
    }

    /// `rememberProject`: only a pick that named both its key and its root.
    pub fn remember_project(&mut self, cwd: &str, project_key: Option<&str>, project_root: Option<&str>) {
        if let (Some(key), Some(root)) = (project_key, project_root) {
            self.validated_project = Some(ValidatedProject {
                cwd: cwd.to_string(),
                root: root.to_string(),
                key: key.to_string(),
            });
        }
    }

    /// The start of `commit`: `setValidating(true); setError(null)`.
    pub fn begin_commit(&mut self) {
        self.validating = true;
        self.error = None;
    }
}

/// The POST `/api/cwd/validate` request `commit` builds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomPathValidateRequest {
    pub method: &'static str,
    pub content_type: &'static str,
    pub body: String,
}

/// `commit`'s fetch options: `method: "POST"`, `Content-Type:
/// application/json`, body `JSON.stringify({ cwd: path })`.
pub fn custom_path_validate_request(path: &str) -> CustomPathValidateRequest {
    CustomPathValidateRequest {
        method: "POST",
        content_type: "application/json",
        body: custom_path_request_body(path),
    }
}

/// `openDefaultDirectory(purpose = "files")`'s default purpose.
pub const DEFAULT_DIRECTORY_PURPOSE: CustomPathPurpose = CustomPathPurpose::Files;

/// The two routes `openCreatedDirectory` can POST, each with method `"POST"`.
pub fn created_directory_endpoint(is_starter_project: bool) -> &'static str {
    if is_starter_project {
        STARTER_PROJECT_ENDPOINT
    } else {
        DEFAULT_CWD_ENDPOINT
    }
}

/// `openCreatedDirectory`: `POST` the endpoint, and when the answer carries a
/// `cwd`, commit it with `remember: false` and the given purpose. A throw or
/// a missing `cwd` is ignored without an error.
pub fn open_created_directory_response(
    cwd: Option<&str>,
    purpose: CustomPathPurpose,
) -> Option<(String, bool, CustomPathPurpose)> {
    cwd.map(|cwd| (cwd.to_string(), !DEFAULT_REMEMBER, purpose))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_path_matches_source() {
        assert!(LAST_CUSTOM_CWD_STORAGE_KEY.contains("custom"));
        assert_eq!(CWD_VALIDATE_ENDPOINT, "/api/cwd/validate");
        assert_eq!(DEFAULT_CWD_ENDPOINT, "/api/default-cwd");
        assert_eq!(STARTER_PROJECT_ENDPOINT, "/api/starter-project");
    }

    #[test]
    fn request_body_matches_source() {
        assert_eq!(custom_path_request_body("/repo"), "{\"cwd\":\"/repo\"}");
        assert_eq!(
            custom_path_request_body("/a \"b\""),
            "{\"cwd\":\"/a \\\"b\\\"\"}"
        );
        assert_eq!(custom_path_error(Some("nope"), 400), "nope");
        assert_eq!(custom_path_error(None, 502), "HTTP 502");
    }
}

#[cfg(test)]
mod use_custom_project_path_extra_tests {
    use super::*;

    #[test]
    fn commit_rules_match_source() {
        assert_eq!(
            custom_path_commit_path(Some(" /repo "), "", false),
            Some("/repo".into())
        );
        assert_eq!(custom_path_commit_path(None, "  ", false), None);
        assert_eq!(custom_path_commit_path(None, "/repo", true), None);
        assert_eq!(
            custom_path_response(true, None, Some("/repo"), Some("/repo"), Some("key")),
            CustomPathResponse::Ok
        );
        assert_eq!(
            custom_path_response(true, None, Some("/repo"), None, Some("key")),
            CustomPathResponse::Error
        );
        assert_eq!(
            custom_path_response(false, None, Some("/repo"), Some("/repo"), Some("key")),
            CustomPathResponse::Error
        );
        assert_eq!(
            custom_path_response(true, Some("bad"), Some("/repo"), Some("/repo"), Some("key")),
            CustomPathResponse::Error
        );
    }

    #[test]
    fn files_purpose_moves_the_sidebar() {
        let mut state = CustomPathState::from_storage(Some("/old"));
        assert_eq!(state.value, "/old");
        state.open_for_files();
        assert_eq!(state.open, PickerOpen::For(CustomPathPurpose::Files));
        let mut validating = true;
        let outcome = state.succeed(
            "/new",
            "/new",
            "key-new",
            true,
            CustomPathPurpose::Files,
            &mut validating,
        );
        assert!(matches!(outcome, CommitOutcome::Selected(_)));
        assert_eq!(state.value, "/new");
        assert_eq!(state.open, PickerOpen::Closed);
        assert!(state.validated_project.is_some());
        assert!(!validating);
    }

    #[test]
    fn new_session_purpose_hands_off() {
        let mut state = CustomPathState::from_storage(None);
        state.open_for_new_session(true);
        let mut validating = true;
        let outcome = state.succeed(
            "/new",
            "/new",
            "key-new",
            false,
            CustomPathPurpose::NewSession,
            &mut validating,
        );
        assert!(matches!(outcome, CommitOutcome::HandedToComposer(_)));
        // Not remembered: the value stays empty.
        assert_eq!(state.value, "");
        assert!(state.validated_project.is_none());
    }

    #[test]
    fn cancel_returns_focus_only_from_the_bar() {
        let mut state = CustomPathState::from_storage(None);
        state.open_for_files();
        assert!(!state.cancel());
        assert_eq!(state.open, PickerOpen::Closed);

        state.open_for_new_session(true);
        assert!(state.cancel());
        assert!(!state.pending_pick);
        assert!(!state.opener_connected);
    }

    #[test]
    fn fail_shows_the_error_and_stays_open() {
        let mut state = CustomPathState::from_storage(Some("/old"));
        state.open_for_files();
        state.validating = true;
        state.fail(custom_path_error(None, 500));
        assert_eq!(state.error.as_deref(), Some("HTTP 500"));
        assert!(!state.validating);
        assert_eq!(state.open, PickerOpen::For(CustomPathPurpose::Files));
        assert_eq!(state.value, "/old");
    }

    #[test]
    fn remember_project_needs_both_fields() {
        let mut state = CustomPathState::default();
        state.remember_project("/a", Some("k"), None);
        assert!(state.validated_project.is_none());
        state.remember_project("/a", Some("k"), Some("/a"));
        assert_eq!(
            state.validated_project,
            Some(ValidatedProject {
                cwd: "/a".into(),
                root: "/a".into(),
                key: "k".into()
            })
        );
    }

    #[test]
    fn created_directories_are_never_remembered() {
        assert_eq!(
            open_created_directory_response(Some("/home/a1/pi-cwd"), CustomPathPurpose::Files),
            Some((
                "/home/a1/pi-cwd".to_string(),
                false,
                CustomPathPurpose::Files
            ))
        );
        assert_eq!(open_created_directory_response(None, CustomPathPurpose::Files), None);
    }
}

#[cfg(test)]
mod use_custom_project_path_depth_tests {
    use super::*;

    #[test]
    fn truthy_guards_match_javascript() {
        // Empty strings are falsy in JS: every required field fails.
        assert_eq!(
            custom_path_response(true, None, Some(""), Some("/repo"), Some("k")),
            CustomPathResponse::Error
        );
        assert_eq!(
            custom_path_response(true, None, Some("/repo"), Some(""), Some("k")),
            CustomPathResponse::Error
        );
        assert_eq!(
            custom_path_response(true, None, Some("/repo"), Some("/repo"), Some("")),
            CustomPathResponse::Error
        );
        // An empty `data.error` does not fail the guard.
        assert_eq!(
            custom_path_response(true, Some(""), Some("/repo"), Some("/repo"), Some("k")),
            CustomPathResponse::Ok
        );
        assert_eq!(
            custom_path_response(true, Some("bad"), Some("/repo"), Some("/repo"), Some("k")),
            CustomPathResponse::Error
        );
        assert_eq!(
            custom_path_response(false, None, Some("/repo"), Some("/repo"), Some("k")),
            CustomPathResponse::Error
        );
    }

    #[test]
    fn validate_request_shape_matches_source() {
        let request = custom_path_validate_request("/a/b");
        assert_eq!(request.method, "POST");
        assert_eq!(request.content_type, "application/json");
        assert_eq!(request.body, "{\"cwd\":\"/a/b\"}");
        // JSON.stringify escapes control characters as \b, \f and \u00XX.
        assert_eq!(
            custom_path_request_body("a\u{0008}\u{000c}\u{0001}"),
            "{\"cwd\":\"a\\b\\f\\u0001\"}"
        );
    }

    #[test]
    fn begin_commit_sets_validating_and_clears_error() {
        let mut state = CustomPathState::from_storage(Some("/old"));
        state.open_for_files();
        state.error = Some("old error".into());
        state.begin_commit();
        assert!(state.validating);
        assert_eq!(state.error, None);
        state.fail("nope".into());
        assert!(!state.validating);
        assert_eq!(state.error.as_deref(), Some("nope"));
        // A later begin clears it again.
        state.begin_commit();
        assert_eq!(state.error, None);
        assert_eq!(state.value, "/old");
    }

    #[test]
    fn endpoints_and_cancel_focus_rules() {
        assert_eq!(created_directory_endpoint(false), "/api/default-cwd");
        assert_eq!(created_directory_endpoint(true), "/api/starter-project");
        assert_eq!(DEFAULT_DIRECTORY_PURPOSE, CustomPathPurpose::Files);
        // A files-opened picker never returns focus even if an opener was set.
        let mut state = CustomPathState::from_storage(None);
        state.open = PickerOpen::For(CustomPathPurpose::Files);
        state.opener_connected = true;
        assert!(!state.cancel());
        assert!(!state.opener_connected);
        // New-session with no connected opener returns false and clears refs.
        state.open_for_new_session(false);
        assert!(!state.cancel());
        assert!(!state.pending_pick);
    }

    #[test]
    fn success_without_remember_keeps_the_last_value() {
        let mut state = CustomPathState::from_storage(Some("/old"));
        state.open_for_files();
        let mut validating = true;
        let outcome = state.succeed(
            "/created",
            "/created",
            "key",
            false,
            CustomPathPurpose::Files,
            &mut validating,
        );
        assert_eq!(
            outcome,
            CommitOutcome::Selected(ValidatedProject {
                cwd: "/created".into(),
                root: "/created".into(),
                key: "key".into()
            })
        );
        assert_eq!(state.value, "/old");
        assert!(!validating);
    }
}
