//! Translated from pi-web components/DirectoryPicker.tsx, function by function:
//! `loadDirectories`, `createDirectory`, `isWindowsDriveRoot`, the listing
//! state machine (`navigateTo` with its two counters and what each answer
//! applies), the submit/select/create decisions (`typedPath`,
//! `hasUncommittedPath`, `canSelect`, `canCreate`, `canNavigateUp`,
//! `handleSelect`), the Escape/backdrop rules, and every style object the
//! panel renders.
//!
//! TODO(untranslated): the React tree (`useState`/`useEffect`/`useRef`,
//! `createPortal(document.body)`, the two `<svg>` icons, the focus calls
//! `pathInputRef.current?.focus()` and `useBackToClose`) — a browser API and
//! elements; the state machine and the decisions are below. `fetch` is a
//! browser API: the request URLs and bodies are translated, the send is not.

use crate::lib::fetch_json::read_json_or_throw_error;

pub const MODULE: &str = "components/DirectoryPicker.tsx";

pub const PANEL_WIDTH: f32 = 520.0;
pub const PANEL_HEIGHT: f32 = 620.0;
pub const PANEL_RADIUS: f32 = 10.0;
pub const PANEL_BORDER: &str = "1px solid var(--border)";
pub const PANEL_BACKGROUND: &str = "var(--bg)";
pub const PANEL_SHADOW: &str = "0 8px 32px rgba(0,0,0,0.18)";
pub const BACKDROP_BACKGROUND: &str = "rgba(0,0,0,0.35)";
pub const BACKDROP_Z_INDEX: i32 = 1000;

pub const TITLE_FONT_SIZE: f32 = 15.0;
pub const TITLE_FONT_WEIGHT: u32 = 700;
pub const HEADER_PADDING: (f32, f32) = (12.0, 18.0);
pub const CLOSE_FONT_SIZE: f32 = 20.0;
pub const CLOSE_PADDING: (f32, f32) = (2.0, 6.0);
pub const CLOSE_OPACITY_BUSY: f32 = 0.5;

pub const FORM_PADDING: (f32, f32) = (10.0, 14.0);
pub const FORM_GAP: f32 = 8.0;
pub const INPUT_HEIGHT: f32 = 36.0;
pub const INPUT_PADDING: (f32, f32) = (0.0, 10.0);
pub const INPUT_BORDER: &str = "1px solid var(--border)";
pub const INPUT_RADIUS: f32 = 6.0;
pub const INPUT_BACKGROUND: &str = "var(--bg-panel)";
pub const INPUT_COLOR: &str = "var(--text)";
pub const INPUT_FONT_FAMILY: &str = "var(--font-mono)";
pub const INPUT_FONT_SIZE: f32 = 12.0;
pub const BACK_BUTTON_SIZE: (f32, f32) = (36.0, 36.0);
pub const BACK_BUTTON_RADIUS: f32 = 6.0;
pub const BACK_BUTTON_BACKGROUND: &str = "var(--bg-hover)";
pub const BACK_BUTTON_COLOR: &str = "var(--text-muted)";
pub const BACK_BUTTON_OPACITY_DISABLED: f32 = 0.45;
pub const BACK_ICON_SIZE: (f32, f32) = (16.0, 16.0);
pub const BACK_ICON_VIEW_BOX: [f32; 4] = [0.0, 0.0, 24.0, 24.0];
pub const BACK_ICON_STROKE: f32 = 1.8;
pub const BACK_ICON_PATH: &str = "m18 15-6-6-6 6";
pub const GO_BUTTON_MIN_WIDTH: f32 = 58.0;
pub const GO_BUTTON_HEIGHT: f32 = 36.0;
pub const GO_BUTTON_PADDING: (f32, f32) = (0.0, 12.0);
pub const GO_OPACITY_DISABLED: f32 = 0.6;

pub const LIST_PADDING: (f32, f32) = (8.0, 10.0);
pub const LIST_MESSAGE_PADDING: f32 = 8.0;
pub const LIST_MESSAGE_COLOR: &str = "var(--text-dim)";
pub const LIST_MESSAGE_FONT_SIZE: f32 = 11.0;
pub const ERROR_COLOR: &str = "var(--danger)";
pub const ENTRY_GAP: f32 = 7.0;
pub const ENTRY_PADDING: (f32, f32) = (5.0, 8.0);
pub const ENTRY_RADIUS: f32 = 5.0;
pub const ENTRY_MIN_HEIGHT: f32 = 30.0;
pub const ENTRY_COLOR: &str = "var(--text-muted)";
pub const ENTRY_FONT_FAMILY: &str = "var(--font-mono)";
pub const ENTRY_FONT_SIZE: f32 = 11.0;
/// A drive's row is taller than a folder's.
pub const DRIVE_ENTRY_MIN_HEIGHT: f32 = 34.0;
pub const DRIVE_ENTRY_PADDING: (f32, f32) = (6.0, 8.0);
pub const ICON_SIZE: (f32, f32) = (14.0, 14.0);
pub const ICON_VIEW_BOX: [f32; 4] = [0.0, 0.0, 16.0, 16.0];
pub const ICON_STROKE: f32 = 1.3;
pub const FOLDER_ICON_PATH: &str = "M1.5 3h4l1.5 2h7.5v7.5h-13z";
pub const DRIVE_ICON_RECT: (f32, f32, f32, f32, f32) = (2.0, 3.0, 12.0, 10.0, 1.5);
pub const DRIVE_ICON_PATH: &str = "M2 9h12";
pub const DRIVE_ICON_CIRCLE: (f32, f32, f32) = (11.5, 11.0, 0.6);

pub const FOOTER_PADDING: (f32, f32) = (10.0, 18.0);
pub const FOOTER_GAP: f32 = 10.0;
pub const ACTION_PADDING: (f32, f32) = (6.0, 16.0);
pub const ACTION_RADIUS: f32 = 6.0;
pub const ACTION_FONT_SIZE: f32 = 13.0;
pub const PRIMARY_BACKGROUND: &str = "var(--accent)";
pub const PRIMARY_COLOR: &str = "var(--accent-contrast)";
pub const PRIMARY_FONT_WEIGHT: u32 = 600;
pub const SECONDARY_BORDER: &str = "1px solid var(--border)";
pub const SECONDARY_COLOR: &str = "var(--text-muted)";
pub const ACTION_OPACITY_DISABLED: f32 = 0.6;

pub const CREATE_PANEL_WIDTH: f32 = 400.0;
pub const CREATE_PADDING: (f32, f32) = (12.0, 18.0);
pub const CREATE_LABEL_GAP: f32 = 6.0;
pub const CREATE_LABEL_COLOR: &str = "var(--text-muted)";
pub const CREATE_LABEL_FONT_SIZE: f32 = 11.0;
pub const CREATE_ERROR_MARGIN_TOP: f32 = 7.0;
pub const CREATE_ERROR_LINE_HEIGHT: f32 = 1.35;
pub const CREATE_BUTTONS_MARGIN_TOP: f32 = 10.0;
pub const CREATE_BUTTONS_GAP: f32 = 6.0;
pub const CREATE_OPACITY_BUSY: f32 = 0.65;

/// `DirectoryEntry`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryEntry {
    pub name: String,
    pub path: String,
}

/// `BrowseResponse`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrowseResponse {
    pub path: Option<String>,
    pub parent_path: Option<String>,
    pub directories: Option<Vec<DirectoryEntry>>,
    pub drives: Option<Vec<DirectoryEntry>>,
    pub error: Option<String>,
}

/// `CreateDirectoryResponse`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateDirectoryResponse {
    pub success: Option<bool>,
    pub path: Option<String>,
    pub error: Option<String>,
}

/// `isWindowsDriveRoot`: `C:`, `C:\`, `C:/`.
pub fn is_windows_drive_root(directory: &str) -> bool {
    let bytes = directory.as_bytes();
    if bytes.is_empty() || !bytes[0].is_ascii_alphabetic() {
        return false;
    }
    if bytes.len() < 2 || bytes[1] != b':' {
        return false;
    }
    bytes.len() == 2 || (bytes.len() == 3 && (bytes[2] == b'\\' || bytes[2] == b'/'))
}

/// `loadDirectories`' URL: `?path=` with the directory encoded, or no query.
pub fn browse_url(directory: Option<&str>) -> String {
    match directory {
        Some(directory) => format!("/api/cwd/browse?path={}", encode_uri_component(directory)),
        None => "/api/cwd/browse".to_string(),
    }
}

/// `encodeURIComponent`.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        let keep = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if keep {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `createDirectory`'s request body: `JSON.stringify({ path, name })`.
pub fn create_body(parent_path: &str, name: &str) -> String {
    format!(
        "{{\"path\":{},\"name\":{}}}",
        json_string(parent_path),
        json_string(name)
    )
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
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

/// `createDirectory`'s answer: the created path, else the route's error, else
/// `HTTP <status>`. The route's error string wins over the status
/// (`readJsonOrThrow`).
pub fn created_path(
    response: &CreateDirectoryResponse,
    ok: bool,
    status: u16,
) -> Result<String, String> {
    let error = read_json_or_throw_error(ok, status, response.error.as_deref());
    match (response.path.as_deref(), error) {
        (Some(path), None) => Ok(path.to_string()),
        (_, Some(error)) => Err(error),
        (None, None) => Err(format!("HTTP {status}")),
    }
}

/// The listing's counters: `browseRef` numbers each listing and `editRef`
/// counts edits of the path field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrowseCounters {
    pub browse: u64,
    pub edit: u64,
}

/// `navigateTo`'s opening: a new listing number, the edit count it must match,
/// and the loading flags the source sets before awaiting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowseStart {
    pub browse: u64,
    pub edit: u64,
}

pub fn begin_browse(counters: &mut BrowseCounters) -> BrowseStart {
    counters.browse += 1;
    BrowseStart {
        browse: counters.browse,
        edit: counters.edit,
    }
}

/// What an answered listing changes on screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowseApplied {
    pub path: String,
    pub parent_path: Option<String>,
    pub directories: Vec<DirectoryEntry>,
    pub drives: Option<Vec<DirectoryEntry>>,
    /// Whether the path field is rewritten: only when no edit came after the
    /// listing started.
    pub update_path_input: bool,
}

/// `navigateTo`'s answer handling for a successful read: `null` when a newer
/// listing took its place.
pub fn apply_browse(
    counters: &BrowseCounters,
    start: &BrowseStart,
    data: BrowseResponse,
    requested: Option<&str>,
) -> Option<BrowseApplied> {
    if start.browse != counters.browse {
        return None;
    }
    // `data.path ?? directory ?? "/"`.
    let path = data
        .path
        .clone()
        .or_else(|| requested.map(|directory| directory.to_string()))
        .unwrap_or_else(|| "/".to_string());
    Some(BrowseApplied {
        path,
        parent_path: data.parent_path.clone(),
        directories: data.directories.clone().unwrap_or_default(),
        drives: data.drives.clone(),
        update_path_input: start.edit == counters.edit,
    })
}

/// `navigateTo`'s failure handling: the error is set only while the listing is
/// still the newest, and the answer is always `null`.
pub fn browse_failure(
    counters: &BrowseCounters,
    start: &BrowseStart,
    message: String,
) -> (bool, Option<String>) {
    if start.browse == counters.browse {
        (true, Some(message))
    } else {
        (false, None)
    }
}

/// The listing state the panel renders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerState {
    pub current_path: String,
    pub parent_directory: Option<String>,
    pub path_input: String,
    pub directories: Vec<DirectoryEntry>,
    pub drives: Option<Vec<DirectoryEntry>>,
    pub load_error: Option<String>,
    pub loading: bool,
    pub create_open: bool,
    pub directory_name: String,
    pub create_error: Option<String>,
    pub creating: bool,
}

impl PickerState {
    /// `initialPath ?? ""`.
    pub fn new(initial_path: Option<&str>) -> Self {
        Self {
            current_path: String::new(),
            parent_directory: None,
            path_input: initial_path.unwrap_or("").to_string(),
            directories: Vec::new(),
            drives: None,
            load_error: None,
            loading: true,
            create_open: false,
            directory_name: String::new(),
            create_error: None,
            creating: false,
        }
    }

    /// `typedPath`: the field's text, trimmed.
    pub fn typed_path(&self) -> String {
        self.path_input.trim().to_string()
    }

    /// `hasUncommittedPath`.
    pub fn has_uncommitted_path(&self) -> bool {
        self.typed_path() != self.current_path
    }

    /// `canSelect`: a typed path, not busy, not loading.
    pub fn can_select(&self, busy: bool) -> bool {
        !self.typed_path().is_empty() && !busy && !self.loading
    }

    /// `canCreate`: a listed folder, nothing uncommitted, not busy, not loading.
    pub fn can_create(&self, busy: bool) -> bool {
        !self.current_path.is_empty() && !self.has_uncommitted_path() && !busy && !self.loading
    }

    /// `canNavigateUp`: a parent, or a Windows drive root.
    pub fn can_navigate_up(&self) -> bool {
        self.parent_directory.is_some() || is_windows_drive_root(&self.current_path)
    }

    /// The listing's message: the error, else loading, else the drives, else
    /// the folders, else no subdirectories.
    pub fn list_view(&self) -> ListView {
        if self.loading {
            return ListView::Loading;
        }
        if let Some(drives) = &self.drives {
            return if drives.is_empty() {
                ListView::NoDrives
            } else {
                ListView::Drives(drives.clone())
            };
        }
        if !self.directories.is_empty() {
            return ListView::Directories(self.directories.clone());
        }
        ListView::NoSubdirectories
    }

    /// The error line: the listing's own error first, then the caller's.
    pub fn error_line(&self, error: Option<&str>) -> Option<String> {
        self.load_error
            .clone()
            .or_else(|| error.map(|error| error.to_string()))
    }

    /// Whether focus returns to the path field: on either error.
    pub fn refocuses_path_input(&self, error: Option<&str>) -> bool {
        self.load_error.is_some() || error.is_some()
    }

    /// `handleSelect`'s path: the typed one when it is uncommitted (browsed
    /// first), else the listed one; nothing when the browse failed or the
    /// panel went away.
    pub fn selected_path(&self, browsed: Option<&str>, mounted: bool) -> Option<String> {
        let path = if self.has_uncommitted_path() {
            browsed.map(|path| path.to_string())
        } else {
            Some(self.current_path.clone()).filter(|path| !path.is_empty())
        };
        match path {
            Some(path) if mounted && !path.is_empty() => Some(path),
            _ => None,
        }
    }

    /// The Select button's word: the checking word while busy, else the
    /// select word.
    pub fn select_label(&self, busy: bool, t: &dyn Fn(&str) -> String) -> String {
        if busy {
            t("i18n.checking")
        } else {
            t("directoryPicker.selectThisFolder")
        }
    }

    /// The Select button's `title`.
    pub fn select_title(
        &self,
        t: &dyn Fn(&str) -> String,
        t_params: &dyn Fn(&str, &[(&str, &str)]) -> String,
    ) -> String {
        let typed = self.typed_path();
        if self.has_uncommitted_path() && !typed.is_empty() {
            t_params("directoryPicker.selectTypedPath", &[("path", &typed)])
        } else {
            t("directoryPicker.selectCurrentDirectory")
        }
    }

    /// The Go button's disabled state: loading, or an empty field.
    pub fn go_disabled(&self) -> bool {
        self.loading || self.typed_path().is_empty()
    }

    /// `handlePathSubmit`: browses only a non-empty trimmed path.
    pub fn submitted_path(&self) -> Option<String> {
        let candidate = self.typed_path();
        if candidate.is_empty() {
            None
        } else {
            Some(candidate)
        }
    }

    /// `handleCreateDirectory`'s guard.
    pub fn create_allowed(&self) -> bool {
        !self.current_path.is_empty() && !self.directory_name.trim().is_empty() && !self.creating
    }

    /// `closeCreateDialog`: ignored while creating.
    pub fn close_create_allowed(&self) -> bool {
        !self.creating
    }
}

/// The list's body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListView {
    Loading,
    Drives(Vec<DirectoryEntry>),
    NoDrives,
    Directories(Vec<DirectoryEntry>),
    NoSubdirectories,
}

/// A list message's key.
pub fn list_message_key(view: &ListView) -> Option<&'static str> {
    match view {
        ListView::Loading => Some("directoryPicker.loadingDirectories"),
        ListView::NoDrives => Some("directoryPicker.noDrives"),
        ListView::NoSubdirectories => Some("directoryPicker.noSubdirectories"),
        _ => None,
    }
}

/// The backdrop's Escape rule: not while a composition is in progress.
pub fn backdrop_escape(is_composing: bool, key_code: u32) -> bool {
    !(is_composing || key_code == 229)
}

/// The backdrop's click rule: only a press that began on the backdrop
/// dismisses the picker, and never while busy.
pub fn backdrop_click_dismisses(
    pressed_backdrop: bool,
    target_is_backdrop: bool,
    busy: bool,
) -> bool {
    pressed_backdrop && target_is_backdrop && !busy
}

/// The new-directory backdrop's click rule: no busy guard.
pub fn create_backdrop_click_closes(pressed_backdrop: bool, target_is_backdrop: bool) -> bool {
    pressed_backdrop && target_is_backdrop
}

/// The Escape key inside the create dialog stops propagating first.
pub fn create_dialog_stops_propagation() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(key: &str) -> String {
        crate::lib::lib_i18n_messages_en::message(key)
            .map(|text| text.to_string())
            .unwrap_or_else(|| key.to_string())
    }

    fn en_params(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

    #[test]
    fn module_and_geometry_match_source() {
        assert_eq!(MODULE, "components/DirectoryPicker.tsx");
        assert_eq!(PANEL_WIDTH, 520.0);
        assert_eq!(PANEL_HEIGHT, 620.0);
        assert_eq!(PANEL_RADIUS, 10.0);
        assert_eq!(BACKDROP_Z_INDEX, 1000);
        assert_eq!(TITLE_FONT_SIZE, 15.0);
        assert_eq!(TITLE_FONT_WEIGHT, 700);
        assert_eq!(INPUT_HEIGHT, 36.0);
        assert_eq!(INPUT_FONT_SIZE, 12.0);
        assert_eq!(BACK_BUTTON_SIZE, (36.0, 36.0));
        assert_eq!(GO_BUTTON_MIN_WIDTH, 58.0);
        assert_eq!(ENTRY_MIN_HEIGHT, 30.0);
        assert_eq!(DRIVE_ENTRY_MIN_HEIGHT, 34.0);
        assert_eq!(ACTION_FONT_SIZE, 13.0);
        assert_eq!(CREATE_PANEL_WIDTH, 400.0);
        assert_eq!(CREATE_OPACITY_BUSY, 0.65);
        assert_eq!(CLOSE_OPACITY_BUSY, 0.5);
    }

    #[test]
    fn drive_roots_match_source() {
        assert!(is_windows_drive_root("C:"));
        assert!(is_windows_drive_root("c:\\"));
        assert!(is_windows_drive_root("D:/"));
        assert!(!is_windows_drive_root("C:\\Users"));
        assert!(!is_windows_drive_root("CC:"));
        assert!(!is_windows_drive_root("/home"));
        assert!(!is_windows_drive_root(""));
    }

    #[test]
    fn the_browse_url_encodes_the_path() {
        assert_eq!(browse_url(None), "/api/cwd/browse");
        assert_eq!(
            browse_url(Some("/home/a b")),
            "/api/cwd/browse?path=%2Fhome%2Fa%20b"
        );
        assert_eq!(
            browse_url(Some("C:\\Users")),
            "/api/cwd/browse?path=C%3A%5CUsers"
        );
        // The unreserved set and the sub-delims `encodeURIComponent` keeps.
        assert_eq!(
            encode_uri_component("a-b_c.d!e~f*g'h(i)"),
            "a-b_c.d!e~f*g'h(i)"
        );
        assert_eq!(encode_uri_component("中"), "%E4%B8%AD");
    }

    #[test]
    fn the_create_body_is_json() {
        assert_eq!(
            create_body("/home/a", "new dir"),
            "{\"path\":\"/home/a\",\"name\":\"new dir\"}"
        );
        assert_eq!(
            create_body("C:\\a", "b\"c"),
            "{\"path\":\"C:\\\\a\",\"name\":\"b\\\"c\"}"
        );
    }

    #[test]
    fn the_created_path_or_the_error_comes_back() {
        let response = CreateDirectoryResponse {
            path: Some("/home/a/new".into()),
            ..Default::default()
        };
        assert_eq!(created_path(&response, true, 200), Ok("/home/a/new".into()));
        // The route's error wins over the status.
        let response = CreateDirectoryResponse {
            error: Some("exists".into()),
            ..Default::default()
        };
        assert_eq!(created_path(&response, false, 409), Err("exists".into()));
        // No path and no error: the status.
        assert_eq!(
            created_path(&CreateDirectoryResponse::default(), false, 500),
            Err("HTTP 500".into())
        );
    }

    #[test]
    fn the_newest_listing_wins() {
        let mut counters = BrowseCounters::default();
        let first = begin_browse(&mut counters);
        let second = begin_browse(&mut counters);
        assert_eq!(first.browse, 1);
        assert_eq!(second.browse, 2);
        // The first answer arrives late: it applies nothing.
        let data = BrowseResponse {
            path: Some("/old".into()),
            ..Default::default()
        };
        assert_eq!(apply_browse(&counters, &first, data, None), None);
        let data = BrowseResponse {
            path: Some("/new".into()),
            parent_path: Some("/".into()),
            directories: Some(vec![DirectoryEntry {
                name: "src".into(),
                path: "/new/src".into(),
            }]),
            drives: None,
            error: None,
        };
        let applied = apply_browse(&counters, &second, data, None).unwrap();
        assert_eq!(applied.path, "/new");
        assert_eq!(applied.parent_path.as_deref(), Some("/"));
        assert_eq!(applied.directories.len(), 1);
        assert!(applied.update_path_input);
    }

    #[test]
    fn the_path_falls_back_to_the_requested_one_then_root() {
        let mut counters = BrowseCounters::default();
        let start = begin_browse(&mut counters);
        let applied =
            apply_browse(&counters, &start, BrowseResponse::default(), Some("/typed")).unwrap();
        assert_eq!(applied.path, "/typed");
        let start = begin_browse(&mut counters);
        let applied = apply_browse(&counters, &start, BrowseResponse::default(), None).unwrap();
        assert_eq!(applied.path, "/");
    }

    #[test]
    fn a_late_answer_keeps_the_typed_text() {
        let mut counters = BrowseCounters::default();
        let start = begin_browse(&mut counters);
        // The person types while the listing runs.
        counters.edit += 1;
        let applied = apply_browse(&counters, &start, BrowseResponse::default(), None).unwrap();
        assert!(!applied.update_path_input);
    }

    #[test]
    fn a_failed_listing_sets_its_error_only_while_newest() {
        let mut counters = BrowseCounters::default();
        let first = begin_browse(&mut counters);
        let _second = begin_browse(&mut counters);
        assert_eq!(
            browse_failure(&counters, &first, "boom".into()),
            (false, None)
        );
        let third = begin_browse(&mut counters);
        assert_eq!(
            browse_failure(&counters, &third, "boom".into()),
            (true, Some("boom".into()))
        );
    }

    #[test]
    fn the_buttons_follow_the_typed_path() {
        let mut state = PickerState::new(Some("/home/a"));
        assert!(state.loading);
        assert!(!state.can_select(false));
        state.loading = false;
        assert_eq!(state.path_input, "/home/a");
        // The field still holds the initial path, while `currentPath` is only
        // set once a listing answered: that is an uncommitted path.
        assert!(state.has_uncommitted_path());
        assert!(!state.can_create(false));
        // Once the listing answered, the two agree.
        state.current_path = "/home/a".into();
        assert!(!state.has_uncommitted_path());
        assert!(state.can_select(false));
        assert!(state.can_create(false));
        // Busy blocks both.
        assert!(!state.can_select(true));
        assert!(!state.can_create(true));
        // A typed path is selectable but not creatable.
        state.path_input = "  /home/b  ".into();
        assert_eq!(state.typed_path(), "/home/b");
        assert!(state.has_uncommitted_path());
        assert!(state.can_select(false));
        assert!(!state.can_create(false));
        // An empty field: neither.
        state.path_input = "   ".into();
        assert!(!state.can_select(false));
        // Create needs a listed folder.
        state.path_input = String::new();
        state.current_path = String::new();
        assert!(!state.can_create(false));
    }

    #[test]
    fn navigating_up_needs_a_parent_or_a_drive_root() {
        let mut state = PickerState::new(None);
        state.loading = false;
        assert!(!state.can_navigate_up());
        state.parent_directory = Some("/".into());
        assert!(state.can_navigate_up());
        let mut state = PickerState::new(None);
        state.current_path = "C:\\".into();
        assert!(state.can_navigate_up());
    }

    #[test]
    fn the_list_shows_one_of_five_bodies() {
        let mut state = PickerState::new(None);
        assert_eq!(state.list_view(), ListView::Loading);
        assert_eq!(
            list_message_key(&state.list_view()),
            Some("directoryPicker.loadingDirectories")
        );
        state.loading = false;
        assert_eq!(state.list_view(), ListView::NoSubdirectories);
        assert_eq!(
            list_message_key(&state.list_view()),
            Some("directoryPicker.noSubdirectories")
        );
        // An empty drive list reads as no drives.
        state.drives = Some(Vec::new());
        assert_eq!(state.list_view(), ListView::NoDrives);
        assert_eq!(
            list_message_key(&state.list_view()),
            Some("directoryPicker.noDrives")
        );
        // Drives win over folders.
        state.drives = Some(vec![DirectoryEntry {
            name: "C:".into(),
            path: "C:\\".into(),
        }]);
        state.directories = vec![DirectoryEntry {
            name: "src".into(),
            path: "/src".into(),
        }];
        assert!(matches!(state.list_view(), ListView::Drives(drives) if drives.len() == 1));
        state.drives = None;
        assert!(
            matches!(state.list_view(), ListView::Directories(directories) if directories.len() == 1)
        );
        // Every message has a word.
        for view in [
            ListView::Loading,
            ListView::NoDrives,
            ListView::NoSubdirectories,
        ] {
            let key = list_message_key(&view).unwrap();
            assert!(
                crate::lib::lib_i18n_messages_en::message(key).is_some(),
                "missing {key}"
            );
        }
    }

    #[test]
    fn the_error_line_prefers_the_listings_error() {
        let mut state = PickerState::new(None);
        assert_eq!(state.error_line(None), None);
        assert_eq!(state.error_line(Some("caller")), Some("caller".into()));
        state.load_error = Some("listing".into());
        assert_eq!(state.error_line(Some("caller")), Some("listing".into()));
        assert!(state.refocuses_path_input(None));
        let state = PickerState::new(None);
        assert!(!state.refocuses_path_input(None));
        assert!(state.refocuses_path_input(Some("caller")));
    }

    #[test]
    fn selecting_browses_an_uncommitted_path_first() {
        let mut state = PickerState::new(None);
        state.loading = false;
        state.current_path = "/home/a".into();
        state.path_input = "/home/a".into();
        // The listed folder: no browse needed.
        assert_eq!(state.selected_path(None, true), Some("/home/a".into()));
        // A typed path: the browse's realpath.
        state.path_input = "/home/b".into();
        assert_eq!(
            state.selected_path(Some("/home/b"), true),
            Some("/home/b".into())
        );
        // The browse failed: nothing is selected.
        assert_eq!(state.selected_path(None, true), None);
        // Unmounted while browsing: nothing is selected either.
        assert_eq!(state.selected_path(Some("/home/b"), false), None);
    }

    #[test]
    fn the_select_button_says_what_it_will_do() {
        let mut state = PickerState::new(None);
        assert_eq!(state.select_label(true, &en), en("i18n.checking"));
        assert_eq!(
            state.select_label(false, &en),
            en("directoryPicker.selectThisFolder")
        );
        state.loading = false;
        state.current_path = "/home/a".into();
        state.path_input = "/home/a".into();
        assert_eq!(
            state.select_title(&en, &en_params),
            en("directoryPicker.selectCurrentDirectory")
        );
        state.path_input = " /home/b ".into();
        assert_eq!(
            state.select_title(&en, &en_params),
            en_params("directoryPicker.selectTypedPath", &[("path", "/home/b")])
        );
        // A blank typed path falls back to the current-directory word.
        state.path_input = "   ".into();
        assert_eq!(
            state.select_title(&en, &en_params),
            en("directoryPicker.selectCurrentDirectory")
        );
        assert!(state.go_disabled());
    }

    #[test]
    fn the_go_button_and_submit_need_text() {
        let mut state = PickerState::new(Some("  "));
        assert!(state.go_disabled());
        assert_eq!(state.submitted_path(), None);
        state.loading = false;
        state.path_input = " /tmp ".into();
        assert!(!state.go_disabled());
        assert_eq!(state.submitted_path(), Some("/tmp".into()));
    }

    #[test]
    fn creating_needs_a_folder_and_a_name() {
        let mut state = PickerState::new(None);
        assert!(!state.create_allowed());
        state.current_path = "/home/a".into();
        assert!(!state.create_allowed());
        state.directory_name = "  new ".into();
        assert!(state.create_allowed());
        state.creating = true;
        assert!(!state.create_allowed());
        assert!(!state.close_create_allowed());
        state.creating = false;
        assert!(state.close_create_allowed());
    }

    #[test]
    fn the_backdrop_rules_match_source() {
        assert!(backdrop_escape(false, 0));
        assert!(!backdrop_escape(true, 0));
        assert!(!backdrop_escape(false, 229));
        // Only a press that began on the backdrop dismisses it, and never while busy.
        assert!(backdrop_click_dismisses(true, true, false));
        assert!(!backdrop_click_dismisses(false, true, false));
        assert!(!backdrop_click_dismisses(true, false, false));
        assert!(!backdrop_click_dismisses(true, true, true));
        // The create dialog's backdrop has no busy guard.
        assert!(create_backdrop_click_closes(true, true));
        assert!(!create_backdrop_click_closes(true, false));
        assert!(create_dialog_stops_propagation());
    }
}
