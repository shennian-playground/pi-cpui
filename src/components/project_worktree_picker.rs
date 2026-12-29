//! Translated from pi-web components/ProjectWorktreePicker.tsx (picker core).
//!
//! The project and worktree in use, and the two menus that change them: the
//! files' (stacked in the files tab, a row below the sessions) and the bar's
//! above a fresh composer (inline). The owner keeps the cwd; the picker only
//! reports what was chosen. Picking the checkout in use does nothing, and so
//! does picking the project in use while its worktrees are listed: that would
//! move a worktree back to the root. Without the list (a removed checkout, a
//! subdirectory) the project is the way back to its root.

/// The component's name.
pub const PROJECT_WORKTREE_PICKER_COMPONENT: &str = "ProjectWorktreePicker";

/// The remove form's name.
pub const WORKTREE_REMOVE_FORM_COMPONENT: &str = "WorktreeRemoveForm";

/// Narrower than this, a files box's menu keeps this width instead of the box's.
pub const STACKED_MENU_MIN_WIDTH: f64 = 220.0;

/// The project menu's minimum width.
pub const PROJECT_MENU_MIN_WIDTH: f64 = 260.0;

/// The worktree menu's minimum width.
pub const WORKTREE_MENU_MIN_WIDTH: f64 = 240.0;

/// The project filter appears past this many projects on a desktop (`minChoices`
/// is `classic ? 9 : undefined`, i.e. past 8 of them).
pub const PROJECT_FILTER_MIN_CHOICES_CLASSIC: usize = 9;

/// The picker's layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerLayout {
    /// The bar above a fresh composer.
    Inline,
    /// The files tab: one under the other.
    Stacked,
    /// The files below the sessions: side by side in one row.
    Row,
}

impl PickerLayout {
    pub fn as_str(self) -> &'static str {
        match self {
            PickerLayout::Inline => "inline",
            PickerLayout::Stacked => "stacked",
            PickerLayout::Row => "row",
        }
    }

    /// The picker's class: `project-picker is-${layout}`.
    pub fn picker_class(self) -> String {
        format!("project-picker is-{}", self.as_str())
    }

    /// `stacked = layout !== "inline"` — the files' picker, either way its boxes
    /// are laid out.
    pub fn stacked(self) -> bool {
        self != PickerLayout::Inline
    }

    pub fn inline(self) -> bool {
        self == PickerLayout::Inline
    }
}

/// The picker's two controls. A pick names the one it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectWorktreeControl {
    Project,
    Worktree,
}

impl ProjectWorktreeControl {
    pub fn as_str(self) -> &'static str {
        match self {
            ProjectWorktreeControl::Project => "project",
            ProjectWorktreeControl::Worktree => "worktree",
        }
    }
}

/// How a linked checkout's removal went: a checkout with changes waits for a
/// force.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeRemoval {
    Removed,
    Dirty,
    Error(String),
}

/// Substitute the home dir prefix with `~` (display only; the boxes cut the path
/// at its left).
pub fn display_path(path: &str, home_dir: Option<&str>) -> String {
    match home_dir {
        Some(home_dir) if !home_dir.is_empty() && path.starts_with(home_dir) => {
            format!("~{}", &path[home_dir.len()..])
        }
        _ => path.to_string(),
    }
}

/// `worktreeLabel(worktree)`: `worktree.branch ?? projectNameOf(worktree.path)`.
pub fn worktree_label(branch: Option<&str>, _path: &str, folder_name: &str) -> String {
    match branch {
        Some(branch) => branch.to_string(),
        None => folder_name.to_string(),
    }
}

/// The menu's width: at least as wide as its box, as main's dropdowns were.
pub fn picker_menu_width(
    layout: PickerLayout,
    kind: ProjectWorktreeControl,
    rect_width: f64,
) -> f64 {
    let minimum = if layout.stacked() {
        STACKED_MENU_MIN_WIDTH
    } else if kind == ProjectWorktreeControl::Project {
        PROJECT_MENU_MIN_WIDTH
    } else {
        WORKTREE_MENU_MIN_WIDTH
    };
    minimum.max(rect_width.round())
}

/// In the row the worktree box is the right one, narrower than its menu: the
/// menu grows leftward from its right edge, over the sidebar rather than past it
/// over the chat.
pub fn picker_menu_align(layout: PickerLayout, kind: ProjectWorktreeControl) -> &'static str {
    if layout == PickerLayout::Row && kind == ProjectWorktreeControl::Worktree {
        "end"
    } else {
        "start"
    }
}

/// `nextId()`: one per opening, and a new one for the "New worktree…" form.
pub fn next_menu_id(current: u64) -> u64 {
    current + 1
}

/// A new body is a new menu: what the list was still waiting for is dropped.
pub fn menu_body_replaces(id: u64) -> u64 {
    id
}

/// The project item's label: a desktop shows the whole path, unless the user
/// named the project — then that name alone, in the same code type; the tooltip
/// keeps the path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectItemLabel {
    pub label: String,
    pub note: Option<String>,
    pub mono: bool,
    pub path: bool,
}

pub fn project_item_label(
    classic: bool,
    alias: Option<&str>,
    name: &str,
    note: Option<&str>,
    root: &str,
    home_dir: Option<&str>,
) -> ProjectItemLabel {
    let whole_path = classic && alias.is_none();
    if whole_path {
        ProjectItemLabel {
            label: display_path(root, home_dir),
            note: None,
            mono: classic,
            path: true,
        }
    } else {
        ProjectItemLabel {
            label: name.to_string(),
            note: note.map(|note| note.to_string()),
            mono: classic,
            path: false,
        }
    }
}

/// The owners ignore a pick of the folder already in use — but without the
/// worktree list the project is the way back to its root.
pub fn project_pick_reports(choice_key: &str, project_key: Option<&str>, has_worktrees: bool) -> bool {
    match project_key {
        Some(project_key) => choice_key != project_key || !has_worktrees,
        None => true,
    }
}

/// The project menu separates the choices from the two folder items only when
/// there are choices: no project yet (a first run) shows the items alone, with
/// no line above them.
pub fn project_separator_shown(choice_count: usize) -> bool {
    choice_count > 0
}

/// "Open another project…" / "Custom path…": the label's key.
pub fn open_folder_key(classic: bool) -> &'static str {
    if classic {
        "sidebar.customPath"
    } else {
        "sidebar.openOtherProject"
    }
}

/// The worktree row's label: classic shows the branch, else the path with the
/// home dir as `~`; a sheet shows the branch, else the folder's name.
pub fn worktree_item_label(
    classic: bool,
    branch: Option<&str>,
    path: &str,
    home_dir: Option<&str>,
    folder_name: &str,
) -> String {
    if classic {
        match branch {
            Some(branch) => branch.to_string(),
            None => display_path(path, home_dir),
        }
    } else {
        worktree_label(branch, path, folder_name)
    }
}

/// The `sidebar.main` note on a worktree row: classic shows it for the main
/// checkout.
pub fn worktree_item_note(classic: bool, is_main: bool) -> Option<&'static str> {
    if classic && is_main {
        Some("sidebar.main")
    } else {
        None
    }
}

/// A remove button on a linked checkout: only where the files tab passed
/// `onRemoveWorktree`, and never on the main checkout.
pub fn worktree_remove_shown(has_remove_handler: bool, is_main: bool) -> bool {
    has_remove_handler && !is_main
}

/// `disabled: menu?.removing` — a checkout is being removed, so the remove
/// buttons wait.
pub fn worktree_remove_disabled(removing: bool) -> bool {
    removing
}

/// The "New worktree…" item is gone in classic while its form shows below the
/// list.
pub fn new_worktree_item_shown(classic: bool, body_kind_create: bool) -> bool {
    !(classic && body_kind_create)
}

/// A worktree is picked only when it differs from the one in use, and only with
/// a project.
pub fn worktree_pick_reports(
    has_project: bool,
    worktree_path: &str,
    current_path: Option<&str>,
) -> bool {
    has_project && Some(worktree_path) != current_path
}

/// A classic worktree menu's question for a checkout with changes, in that
/// checkout's row: the custom body replaces the item for that checkout only.
pub fn worktree_confirm_row(classic: bool, body_is_remove: bool, body_dirty: bool, worktree_path: &str, row_path: &str) -> bool {
    classic && body_is_remove && body_dirty && worktree_path == row_path
}

/// The menu's filter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickerFilter {
    pub placeholder: &'static str,
    pub empty_label: &'static str,
    pub min_choices: Option<usize>,
}

pub fn picker_filter(kind: ProjectWorktreeControl, classic: bool) -> PickerFilter {
    match kind {
        ProjectWorktreeControl::Project => PickerFilter {
            placeholder: "sidebar.filterProjects",
            empty_label: "sidebar.noMatchingProjects",
            // Main showed the projects' field only past 8 of them.
            min_choices: if classic {
                Some(PROJECT_FILTER_MIN_CHOICES_CLASSIC)
            } else {
                None
            },
        },
        ProjectWorktreeControl::Worktree => PickerFilter {
            placeholder: "sidebar.filterWorktrees",
            empty_label: "sidebar.noMatchingWorktrees",
            min_choices: None,
        },
    }
}

/// A dot in the files' project box: something runs or waits in another project.
pub fn picker_other_activity(
    stacked: bool,
    has_activity: bool,
    project_key: Option<&str>,
    activity: &[(String, u32, u32)],
) -> bool {
    if !stacked || !has_activity {
        return false;
    }
    activity.iter().any(|(key, running, unread)| {
        Some(key.as_str()) != project_key && (*running > 0 || *unread > 0)
    })
}

/// `focusKey={body ? `${body.kind}:${body.kind === "remove" && body.dirty}` :
/// "list"}`.
pub fn picker_focus_key(body: Option<(&str, bool)>) -> String {
    match body {
        Some((kind, dirty)) => format!("{}:{}", kind, kind == "remove" && dirty),
        None => "list".to_string(),
    }
}

/// `focusCancel={body?.kind === "remove"}`.
pub fn picker_focus_cancel(body_is_remove: bool) -> bool {
    body_is_remove
}

/// The project button's class: `is-project`, plus `is-empty` while there is no
/// project.
pub fn project_button_class(has_project: bool) -> &'static str {
    if has_project {
        "project-picker-button is-project"
    } else {
        "project-picker-button is-project is-empty"
    }
}

/// The project button's title: `project?.root ?? ""`.
pub fn project_button_title(project_root: Option<&str>) -> String {
    project_root.unwrap_or("").to_string()
}

/// The worktree button's title: the current checkout's path, else "switch
/// worktree".
pub fn worktree_button_title(current_path: Option<&str>) -> String {
    match current_path {
        Some(path) => format!("sidebar.worktreePath {}", path),
        None => "sidebar.switchWorktree".to_string(),
    }
}

/// The worktree button's text: the current branch, else its path, else an
/// ellipsis while nothing is known.
pub fn worktree_button_label(
    current_branch: Option<&str>,
    current_path: Option<&str>,
    home_dir: Option<&str>,
) -> String {
    match (current_branch, current_path) {
        (Some(branch), _) => branch.to_string(),
        (None, Some(path)) => display_path(path, home_dir),
        (None, None) => "…".to_string(),
    }
}

/// The `sidebar.main` note is only in the files tab: in the row the box is a
/// share of a narrow sidebar and the branch needs the room.
pub fn worktree_main_note_shown(is_main: bool, layout: PickerLayout) -> bool {
    is_main && layout == PickerLayout::Stacked
}

/// The count note: `stacked && worktrees.length > 1`.
pub fn worktree_count_shown(layout: PickerLayout, worktree_count: usize) -> bool {
    layout.stacked() && worktree_count > 1
}

/// A disabled box saying why: `!worktrees && stacked && worktreeHint`.
pub fn worktree_hint_shown(has_worktrees: bool, layout: PickerLayout, has_hint: bool) -> bool {
    !has_worktrees && layout.stacked() && has_hint
}

/// A linked checkout's branch icon in the accent, as the main checkout's is not.
pub fn worktree_icon_class(is_linked: bool) -> &'static str {
    if is_linked {
        "project-picker-icon is-linked"
    } else {
        "project-picker-icon"
    }
}

/// What the picker does after a create answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateWorktreeOutcome {
    /// `{ error }`: the form shows it and stays open.
    ShowError(String),
    /// The menu closed meanwhile: the worktree exists, and the sidebar lists it,
    /// but nobody asked to move there any more.
    Drop,
    /// Close the menu and pick the new checkout.
    Pick { cwd: String, project_key: String, project_root: String },
}

pub fn create_worktree_outcome(
    mounted: bool,
    menu_id_unchanged: bool,
    result: Result<String, String>,
    project_key: &str,
    project_root: &str,
) -> Option<CreateWorktreeOutcome> {
    if !mounted {
        return None;
    }
    match result {
        Err(error) => Some(CreateWorktreeOutcome::ShowError(error)),
        Ok(path) => {
            if !menu_id_unchanged {
                return Some(CreateWorktreeOutcome::Drop);
            }
            Some(CreateWorktreeOutcome::Pick {
                cwd: path,
                project_key: project_key.to_string(),
                project_root: project_root.to_string(),
            })
        }
    }
}

/// The body after a removal answered: removed goes back to the list, which the
/// owner fetches again; a dirty checkout keeps asking, a failure shows what went
/// wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoveWorktreeBody {
    List,
    Remove {
        dirty: bool,
        busy: bool,
        error: Option<String>,
    },
}

pub fn remove_worktree_body(
    result: &WorktreeRemoval,
    body_is_remove: bool,
    body_dirty: bool,
) -> RemoveWorktreeBody {
    match result {
        WorktreeRemoval::Removed => RemoveWorktreeBody::List,
        WorktreeRemoval::Dirty => RemoveWorktreeBody::Remove {
            dirty: true,
            busy: false,
            error: None,
        },
        WorktreeRemoval::Error(error) => RemoveWorktreeBody::Remove {
            dirty: body_is_remove && body_dirty,
            busy: false,
            error: Some(error.clone()),
        },
    }
}

/// The guard before a create or a remove starts.
pub fn picker_action_allowed(has_menu: bool, body_is_create: bool, has_project: bool) -> bool {
    has_menu && body_is_create && has_project
}

/// `removeWorktree`'s guard.
pub fn remove_action_allowed(has_menu: bool, has_project: bool, has_handler: bool) -> bool {
    has_menu && has_project && has_handler
}

/// The i18n keys the picker renders.
pub const PICKER_KEY_USE_DEFAULT_DIRECTORY: &str = "sidebar.useDefaultDirectory";
pub const PICKER_KEY_MAIN: &str = "sidebar.main";
pub const PICKER_KEY_NEW_WORKTREE: &str = "sidebar.newWorktree";
pub const PICKER_KEY_SWITCH_WORKTREE: &str = "sidebar.switchWorktree";
pub const PICKER_KEY_WORKTREE_PATH: &str = "sidebar.worktreePath";
pub const PICKER_KEY_REMOVE_WORKTREE_TITLE: &str = "sidebar.removeWorktreeTitle";
pub const PICKER_KEY_REMOVE_WORKTREE_HEADING: &str = "sidebar.removeWorktreeHeading";
pub const PICKER_KEY_FORCE_REMOVE_CHECKOUT: &str = "sidebar.forceRemoveCheckout";
pub const PICKER_KEY_FORCE: &str = "sidebar.force";
pub const PICKER_KEY_CANCEL: &str = "sidebar.cancel";
pub const PICKER_KEY_NEW_ACTIVITY: &str = "sidebar.newActivity";
pub const PICKER_KEY_WORKSPACE_PROJECT: &str = "workspace.project";

/// The remove form's classes.
pub const WORKTREE_FORM_CLASS: &str = "sidebar-worktree-form";
pub const WORKTREE_FORM_BUTTONS_CLASS: &str = "sidebar-worktree-form-buttons";
pub const WORKTREE_FORCE_CLASS: &str = "sidebar-worktree-force";
pub const WORKTREE_CANCEL_CLASS: &str = "sidebar-worktree-cancel";
pub const WORKTREE_ERROR_CLASS: &str = "sidebar-worktree-error";
pub const WORKTREE_MESSAGE_CLASS: &str = "sidebar-worktree-message";
pub const WORKTREE_CONFIRM_CLASS: &str = "sidebar-worktree-confirm";
pub const WORKTREE_CONFIRM_TEXT_CLASS: &str = "sidebar-worktree-confirm-text";
pub const SIDEBAR_MENU_HEADER_CLASS: &str = "sidebar-menu-header";
pub const SIDEBAR_MENU_AUTOFOCUS_ATTR: &str = "data-sidebar-menu-autofocus";
pub const SIDEBAR_MENU_ITEM_ATTR: &str = "data-sidebar-menu-item";

/// The remove form's parts: the heading, the dirty question, and the buttons.
/// Focus starts on a Cancel, so Enter does not discard the checkout's changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveFormParts {
    pub show_heading: bool,
    pub show_force: bool,
    pub show_cancel: bool,
    pub show_buttons: bool,
    pub show_error: bool,
}

pub fn remove_form_parts(
    has_heading: bool,
    dirty: bool,
    has_error: bool,
    show_cancel: bool,
) -> RemoveFormParts {
    RemoveFormParts {
        show_heading: has_heading,
        show_force: dirty,
        show_cancel,
        show_buttons: dirty || show_cancel,
        show_error: has_error,
    }
}

/// The menu title for the body that replaces the list.
pub fn picker_menu_title(
    classic: bool,
    kind: Option<ProjectWorktreeControl>,
    body_kind: Option<&str>,
    new_worktree_title: &str,
    remove_name: &str,
) -> String {
    if classic {
        if kind == Some(ProjectWorktreeControl::Worktree) {
            return "sidebar.switchWorktree".to_string();
        }
    }
    match body_kind {
        Some("create") => new_worktree_title.to_string(),
        Some("remove") => format!("sidebar.removeWorktreeHeading {}", remove_name),
        _ => match kind {
            Some(ProjectWorktreeControl::Project) => "workspace.project".to_string(),
            Some(ProjectWorktreeControl::Worktree) => "sidebar.switchWorktree".to_string(),
            None => String::new(),
        },
    }
}

// `useImperativeHandle`/`useId`, `SidebarMenu` and `SidebarIcons`,
// `ActivitySummary` (components/SessionTree), `WorktreeCreateForm`,
// `currentWorktreeOf`/`describeProjectChoices`/`projectChoices`
// (lib/new-session-context), `projectNameOf` (lib/session-tree) and
// `errorMessage` (lib/errors) — React rendering and those lookups are not
// translated here.


/// What a pick from the project menu asks the owner to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectMenuAction {
    /// Switch to this project root (`cwd`).
    Pick(String),
    /// `sidebar.useDefaultDirectory`: today's default directory.
    DefaultDirectory,
    /// `sidebar.customPath`: open the DirectoryPicker.
    CustomPath,
}

fn menu_badge_width(running: u32, awaiting: u32, unread: u32) -> i32 {
    let part = |n: u32, glyph: i32| -> i32 {
        if n == 0 { 0 } else { glyph + 3 + (n.to_string().len() as i32) * 6 }
    };
    let mut w = 0;
    let mut count = 0;
    for (n, glyph) in [(running, 10), (awaiting, 6), (unread, 6)] {
        if n > 0 {
            if count > 0 { w += 8; }
            w += part(n, glyph);
            count += 1;
        }
    }
    w
}

/// ProjectWorktreePicker's classic project menu body (SidebarMenu is-classic):
/// choices with whole paths (home as ~), check 10 accent, activity badges,
/// divider lines under choices, a 1px separator then the two folder actions.
/// Returns the clicked action (the owner closes the menu and performs it).
pub fn render_classic_project_menu(
    ui: &mut cpui::Ui<'_>,
    projects: &[String],
    current_cwd: &str,
    home_dir: Option<&str>,
    activity: &dyn Fn(&str) -> (u32, u32, u32),
    filter: &mut String,
    menu_w: i32,
) -> Option<ProjectMenuAction> {
    use crate::icons::{self, WebIcon};
    use crate::theme;
    let inner_w = (menu_w - 2).max(0);
    let mut action: Option<ProjectMenuAction> = None;
    let classic_filter = projects.len() >= PROJECT_FILTER_MIN_CHOICES_CLASSIC;
    if classic_filter {
        ui.row().w(inner_w).px(8).py(6).children(|ui| {
            ui.row().w((inner_w - 16).max(0)).h(24).px(8).items_center()
                .rounded(5).border(1, theme::c(theme::BORDER()))
                .bg(theme::c(theme::PANEL()))
                .children(|ui| {
                    ui.text_input(filter).unframed().w_fill()
                        .placeholder("筛选项目…");
                });
        });
    }
    let query = if classic_filter { filter.trim().to_lowercase() } else { String::new() };
    let shown: Vec<&String> = projects.iter().filter(|cwd| {
        if query.is_empty() { return true; }
        let label = display_path(cwd, home_dir).to_lowercase();
        label.contains(&query) || cwd.to_lowercase().contains(&query)
    }).collect();
    if shown.is_empty() && classic_filter {
        let (_, empty) = ui.row().w(inner_w).px(10).py(8).children_with_response(|ui| {
            ui.text("没有匹配的项目").text_size(11).text_color(theme::c(theme::DIM()));
        });
        let _ = empty;
    }
    for cwd in &shown {
        let checked = cwd.as_str() == current_cwd;
        let label = display_path(cwd, home_dir);
        let (running, awaiting, unread) = activity(cwd);
        let badge_w = menu_badge_width(running, awaiting, unread);
        let trailing = if badge_w > 0 { badge_w + 7 } else { 0 };
        let label_w = (inner_w - 20 - 10 - 7 - trailing).max(0);
        let (_, item) = ui.row().w(inner_w).h(32).px(10).gap(7).items_center()
            .border_b(1, theme::c(theme::BORDER()))
            .hover(|s| s.bg(theme::c(theme::HOVER())))
            .children_with_response(|ui| {
                ui.row().w(10).justify_center().children(|ui| {
                    if checked {
                        icons::draw(ui, WebIcon::Check, 10.0, theme::c(theme::ACCENT()));
                    }
                });
                let color = if checked { theme::TEXT() } else { theme::MUTED() };
                ui.text(label.as_str()).w(label_w).text_size(11).mono().truncate()
                    .text_color(theme::c(color));
                if badge_w > 0 {
                    ui.row().gap(8).items_center().children(|ui| {
                        if running > 0 {
                            ui.row().gap(3).items_center().children(|ui| {
                                icons::draw(ui, WebIcon::Spinner, 10.0, theme::c(theme::ACCENT()));
                                ui.text(&running.to_string()).text_size(11)
                                    .text_color(theme::c(theme::DIM()));
                            });
                        }
                        if awaiting > 0 {
                            ui.row().gap(3).items_center().children(|ui| {
                                ui.canvas(6.0, 6.0).pointer_events_none().paint(|p| {
                                    p.rounded(cpui::Rect::new(0.0, 0.0, 6.0, 6.0), 3.0,
                                        cpui::Color::hex(0xd97706));
                                });
                                ui.text(&awaiting.to_string()).text_size(11)
                                    .text_color(theme::c(theme::DIM()));
                            });
                        }
                        if unread > 0 {
                            ui.row().gap(3).items_center().children(|ui| {
                                ui.canvas(6.0, 6.0).pointer_events_none().paint(|p| {
                                    p.rounded(cpui::Rect::new(0.0, 0.0, 6.0, 6.0), 3.0,
                                        cpui::Color::hex(0x0891b2));
                                });
                                ui.text(&unread.to_string()).text_size(11)
                                    .text_color(theme::c(theme::DIM()));
                            });
                        }
                    });
                }
            });
        crate::components::settings_pages::ptr(ui, &item);
        ui.tooltip(&item, cwd.as_str());
        if item.clicked() {
            action = Some(ProjectMenuAction::Pick(cwd.to_string()));
        }
    }
    if project_separator_shown(projects.len()) {
        // The menu's separator (sidebar-menu-separator) after the last
        // choice's own bottom border: a double line before the folder actions.
        ui.column().w(inner_w).h(1).bg(theme::c(theme::BORDER())).children(|_| {});
    }
    for (icon, label, act) in [
        (WebIcon::Folder, "使用默认目录", ProjectMenuAction::DefaultDirectory),
        (WebIcon::Plus, "自定义路径…", ProjectMenuAction::CustomPath),
    ] {
        let (_, item) = ui.row().w(inner_w).h(32).px(10).gap(7).items_center()
            .hover(|s| s.bg(theme::c(theme::HOVER())))
            .children_with_response(|ui| {
                ui.row().w(10).justify_center().children(|ui| {
                    icons::draw(ui, icon, 10.0, theme::c(theme::MUTED()));
                });
                ui.text(label).text_size(11).truncate().text_color(theme::c(theme::MUTED()));
            });
        crate::components::settings_pages::ptr(ui, &item);
        if item.clicked() {
            action = Some(act);
        }
    }
    action
}

/// Actions of the classic worktree menu (ProjectWorktreePicker worktree
/// menu): switch checkout, open the create form, submit/cancel it.
pub enum WorktreeMenuAction {
    Pick(String),
    NewWorktree,
    Create,
    Cancel,
}

/// The classic worktree menu (sidebar-menu is-classic): rows with a 10px
/// check slot (accent on the current checkout), mono 11px branch or display
/// path, 10px dim "主分支" note on the main checkout, bottom border, then the
/// "新建 worktree…" row with Plus, and the create form below the list when
/// open (input border accent, mono 11, Create/Cancel 23px pills, danger
/// error line).
pub fn render_classic_worktree_menu(
    ui: &mut cpui::Ui<'_>,
    worktrees: &[crate::lib::worktree::WorktreeInfo],
    current_path: Option<&str>,
    home_dir: Option<&str>,
    menu_w: i32,
    create_open: bool,
    branch: &mut String,
    error: &str,
    busy: bool,
) -> Option<WorktreeMenuAction> {
    use crate::icons::{self, WebIcon};
    use crate::theme;
    let inner_w = (menu_w - 2).max(0);
    let mut action: Option<WorktreeMenuAction> = None;
    for worktree in worktrees {
        let checked = current_path == Some(worktree.path.as_str());
        let label = worktree_item_label(true, worktree.branch.as_deref(), &worktree.path, home_dir, "");
        let note = worktree_item_note(true, worktree.is_main);
        let note_w = if note.is_some() { 38 } else { 0 };
        let label_w = (inner_w - 20 - 10 - 7 - note_w).max(0);
        let (_, item) = ui.row().w(inner_w).h(32).px(10).gap(7).items_center()
            .border_b(1, theme::c(theme::BORDER()))
            .hover(|s| s.bg(theme::c(theme::HOVER())))
            .children_with_response(|ui| {
                ui.row().w(10).justify_center().children(|ui| {
                    if checked {
                        icons::draw(ui, WebIcon::Check, 10.0, theme::c(theme::ACCENT()));
                    }
                });
                let color = if checked { theme::TEXT() } else { theme::MUTED() };
                ui.text(label.as_str()).w(label_w).text_size(11).mono().truncate()
                    .text_color(theme::c(color));
                if let Some(note) = note {
                    let label = crate::lib::lib_i18n_messages_zh_cn::message(note).unwrap_or(note);
                    ui.text(label).text_size(10).text_color(theme::c(theme::DIM()));
                }
            });
        crate::components::settings_pages::ptr(ui, &item);
        ui.tooltip(&item, worktree.path.as_str());
        if item.clicked() && !checked {
            action = Some(WorktreeMenuAction::Pick(worktree.path.clone()));
        }
    }
    if !create_open {
        let (_, item) = ui.row().w(inner_w).h(32).px(10).gap(7).items_center()
            .hover(|s| s.bg(theme::c(theme::HOVER())))
            .children_with_response(|ui| {
                ui.row().w(10).justify_center().children(|ui| {
                    icons::draw(ui, WebIcon::Plus, 10.0, theme::c(theme::MUTED()));
                });
                ui.text("新建 worktree…").text_size(11).truncate()
                    .text_color(theme::c(theme::MUTED()));
            });
        crate::components::settings_pages::ptr(ui, &item);
        if item.clicked() {
            action = Some(WorktreeMenuAction::NewWorktree);
        }
    } else {
        let form_w = (inner_w - 16).max(0);
        ui.column().w(inner_w).px(8).py(6).gap(0).children(|ui| {
            ui.row().w(form_w).h(27).px(8).items_center().rounded(5)
                .border(1, theme::c(theme::ACCENT()))
                .bg(theme::c(theme::BG()))
                .children(|ui| {
                    let submitted = ui.text_input(branch).unframed()
                        .w((form_w - 18).max(30)).mono()
                        .placeholder("分支名称").submitted();
                    if submitted && !busy && !branch.trim().is_empty() {
                        action = Some(WorktreeMenuAction::Create);
                    }
                });
            ui.row().w(form_w).mt(5).gap(5).children(|ui| {
                let btn_w = ((form_w - 5) / 2).max(30);
                let can_create = !busy && !branch.trim().is_empty();
                let (_, create_btn) = ui.row().w(btn_w).h(23).items_center().justify_center()
                    .rounded(5)
                    .border(1, theme::c(if can_create { theme::ACCENT() } else { theme::BORDER() }))
                    .bg(theme::c(if can_create { theme::ACCENT() } else { theme::PANEL() }))
                    .children_with_response(|ui| {
                        ui.text(if busy { "创建中…" } else { "创建" }).text_size(11)
                            .font_semibold()
                            .text_color(theme::c(if can_create { 0x182234 } else { theme::DIM() }));
                    });
                crate::components::settings_pages::ptr(ui, &create_btn);
                if create_btn.clicked() && can_create {
                    action = Some(WorktreeMenuAction::Create);
                }
                let (_, cancel_btn) = ui.row().w(btn_w).h(23).items_center().justify_center()
                    .rounded(5).border(1, theme::c(theme::BORDER()))
                    .bg(theme::c(theme::HOVER()))
                    .children_with_response(|ui| {
                        ui.text("取消").text_size(11).text_color(theme::c(theme::MUTED()));
                    });
                crate::components::settings_pages::ptr(ui, &cancel_btn);
                if cancel_btn.clicked() {
                    action = Some(WorktreeMenuAction::Cancel);
                }
            });
            if !error.is_empty() {
                ui.text(error).mt(5).w(form_w).text_size(11).line_height(14.85)
                    .text_color(theme::c(theme::DANGER()));
            }
        });
    }
    action
}

// `useImperativeHandle`/`useId`, `SidebarMenu` and `SidebarIcons`,
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_worktree_picker_matches_source() {
        assert_eq!(PROJECT_WORKTREE_PICKER_COMPONENT, "ProjectWorktreePicker");
        assert_eq!(WORKTREE_REMOVE_FORM_COMPONENT, "WorktreeRemoveForm");
        assert_eq!(STACKED_MENU_MIN_WIDTH, 220.0);
        assert_eq!(PROJECT_MENU_MIN_WIDTH, 260.0);
        assert_eq!(WORKTREE_MENU_MIN_WIDTH, 240.0);
    }
    #[test]
    fn layout_classes() {
        assert_eq!(PickerLayout::Inline.picker_class(), "project-picker is-inline");
        assert_eq!(PickerLayout::Row.picker_class(), "project-picker is-row");
        assert!(PickerLayout::Stacked.stacked());
        assert!(!PickerLayout::Inline.stacked());
        assert!(PickerLayout::Inline.inline());
        assert_eq!(ProjectWorktreeControl::Worktree.as_str(), "worktree");
    }
    #[test]
    fn paths_and_labels() {
        assert_eq!(display_path("/home/u/p", Some("/home/u")), "~/p");
        assert_eq!(display_path("/home/u/p", Some("/home")), "~/u/p");
        assert_eq!(display_path("/other/p", Some("/home/u")), "/other/p");
        assert_eq!(display_path("/p", None), "/p");
        assert_eq!(display_path("/p", Some("")), "/p");
        assert_eq!(worktree_label(Some("main"), "/w/x", "x"), "main");
        assert_eq!(worktree_label(None, "/w/x", "x"), "x");
    }
    #[test]
    fn menu_geometry() {
        assert_eq!(picker_menu_width(PickerLayout::Stacked, ProjectWorktreeControl::Project, 100.0), 220.0);
        assert_eq!(picker_menu_width(PickerLayout::Stacked, ProjectWorktreeControl::Worktree, 300.0), 300.0);
        assert_eq!(picker_menu_width(PickerLayout::Inline, ProjectWorktreeControl::Project, 100.0), 260.0);
        assert_eq!(picker_menu_width(PickerLayout::Inline, ProjectWorktreeControl::Worktree, 100.0), 240.0);
        assert_eq!(picker_menu_width(PickerLayout::Inline, ProjectWorktreeControl::Worktree, 240.6), 241.0);
        assert_eq!(picker_menu_align(PickerLayout::Row, ProjectWorktreeControl::Worktree), "end");
        assert_eq!(picker_menu_align(PickerLayout::Row, ProjectWorktreeControl::Project), "start");
        assert_eq!(picker_menu_align(PickerLayout::Stacked, ProjectWorktreeControl::Worktree), "start");
        assert_eq!(next_menu_id(0), 1);
    }
    #[test]
    fn project_items() {
        let classic = project_item_label(true, None, "p", None, "/home/u/p", Some("/home/u"));
        assert_eq!(classic.label, "~/p");
        assert!(classic.path);
        assert!(classic.mono);
        assert_eq!(classic.note, None);
        // A named project shows its name, and keeps the note.
        let named = project_item_label(true, Some("Mine"), "p", Some("u"), "/home/u/p", Some("/home/u"));
        assert_eq!(named.label, "p");
        assert!(!named.path);
        assert_eq!(named.note.as_deref(), Some("u"));
        let sheet = project_item_label(false, None, "p", Some("u"), "/home/u/p", Some("/home/u"));
        assert_eq!(sheet.label, "p");
        assert!(!sheet.path);
        assert!(!sheet.mono);
        assert!(project_pick_reports("a", None, false));
        assert!(!project_pick_reports("a", Some("a"), true));
        assert!(project_separator_shown(1));
        assert!(!project_separator_shown(0));
        assert_eq!(open_folder_key(true), "sidebar.customPath");
        assert_eq!(open_folder_key(false), "sidebar.openOtherProject");
    }
    #[test]
    fn worktree_items() {
        assert_eq!(
            worktree_item_label(true, Some("dev"), "/w/dev", None, "dev"),
            "dev"
        );
        assert_eq!(
            worktree_item_label(true, None, "/home/u/w", Some("/home/u"), "w"),
            "~/w"
        );
        assert_eq!(
            worktree_item_label(false, None, "/home/u/w", Some("/home/u"), "w"),
            "w"
        );
        assert_eq!(worktree_item_note(true, true), Some("sidebar.main"));
        assert_eq!(worktree_item_note(false, true), None);
        assert!(worktree_remove_shown(true, false));
        assert!(!worktree_remove_shown(true, true));
        assert!(!worktree_remove_shown(false, false));
        assert!(worktree_remove_disabled(true));
        assert!(!new_worktree_item_shown(true, true));
        assert!(new_worktree_item_shown(true, false));
        assert!(new_worktree_item_shown(false, true));
        assert!(worktree_pick_reports(true, "/w/a", Some("/w/b")));
        assert!(!worktree_pick_reports(true, "/w/a", Some("/w/a")));
        assert!(!worktree_pick_reports(false, "/w/a", Some("/w/b")));
        assert!(worktree_confirm_row(true, true, true, "/w/a", "/w/a"));
        assert!(!worktree_confirm_row(true, true, true, "/w/a", "/w/b"));
        assert!(!worktree_confirm_row(false, true, true, "/w/a", "/w/a"));
    }
    #[test]
    fn filters_and_activity() {
        assert_eq!(picker_filter(ProjectWorktreeControl::Project, true).min_choices, Some(9));
        assert_eq!(picker_filter(ProjectWorktreeControl::Project, false).min_choices, None);
        assert_eq!(
            picker_filter(ProjectWorktreeControl::Project, true).placeholder,
            "sidebar.filterProjects"
        );
        assert_eq!(
            picker_filter(ProjectWorktreeControl::Worktree, true).empty_label,
            "sidebar.noMatchingWorktrees"
        );
        let activity = vec![
            ("a".to_string(), 1, 0),
            ("b".to_string(), 0, 2),
        ];
        assert!(picker_other_activity(true, true, Some("a"), &activity));
        assert!(!picker_other_activity(false, true, Some("a"), &activity));
        assert!(!picker_other_activity(true, false, Some("a"), &activity));
        assert!(!picker_other_activity(
            true,
            true,
            Some("b"),
            &[("b".to_string(), 0, 0)]
        ));
        assert_eq!(picker_focus_key(None), "list");
        assert_eq!(picker_focus_key(Some(("create", false))), "create:false");
        assert_eq!(picker_focus_key(Some(("remove", true))), "remove:true");
        assert_eq!(picker_focus_key(Some(("remove", false))), "remove:false");
        assert!(picker_focus_cancel(true));
        assert!(!picker_focus_cancel(false));
    }
    #[test]
    fn buttons() {
        assert_eq!(project_button_class(true), "project-picker-button is-project");
        assert_eq!(
            project_button_class(false),
            "project-picker-button is-project is-empty"
        );
        assert_eq!(project_button_title(Some("/p")), "/p");
        assert_eq!(project_button_title(None), "");
        assert_eq!(worktree_button_title(Some("/w")), "sidebar.worktreePath /w");
        assert_eq!(worktree_button_title(None), "sidebar.switchWorktree");
        assert_eq!(worktree_button_label(Some("dev"), Some("/w"), None), "dev");
        assert_eq!(
            worktree_button_label(None, Some("/home/u/w"), Some("/home/u")),
            "~/w"
        );
        assert_eq!(worktree_button_label(None, None, None), "…");
        assert!(worktree_main_note_shown(true, PickerLayout::Stacked));
        assert!(!worktree_main_note_shown(true, PickerLayout::Row));
        assert!(worktree_count_shown(PickerLayout::Row, 2));
        assert!(!worktree_count_shown(PickerLayout::Row, 1));
        assert!(worktree_hint_shown(false, PickerLayout::Stacked, true));
        assert!(!worktree_hint_shown(true, PickerLayout::Stacked, true));
        assert!(!worktree_hint_shown(false, PickerLayout::Inline, true));
        assert_eq!(worktree_icon_class(true), "project-picker-icon is-linked");
        assert_eq!(worktree_icon_class(false), "project-picker-icon");
    }
    #[test]
    fn create_and_remove_flows() {
        assert_eq!(
            create_worktree_outcome(true, true, Err("no".to_string()), "k", "/p"),
            Some(CreateWorktreeOutcome::ShowError("no".to_string()))
        );
        assert_eq!(
            create_worktree_outcome(true, true, Ok("/w".to_string()), "k", "/p"),
            Some(CreateWorktreeOutcome::Pick {
                cwd: "/w".to_string(),
                project_key: "k".to_string(),
                project_root: "/p".to_string()
            })
        );
        assert_eq!(
            create_worktree_outcome(true, false, Ok("/w".to_string()), "k", "/p"),
            Some(CreateWorktreeOutcome::Drop)
        );
        assert_eq!(
            create_worktree_outcome(false, true, Ok("/w".to_string()), "k", "/p"),
            None
        );
        assert_eq!(
            remove_worktree_body(&WorktreeRemoval::Removed, true, true),
            RemoveWorktreeBody::List
        );
        assert_eq!(
            remove_worktree_body(&WorktreeRemoval::Dirty, true, false),
            RemoveWorktreeBody::Remove {
                dirty: true,
                busy: false,
                error: None
            }
        );
        assert_eq!(
            remove_worktree_body(&WorktreeRemoval::Error("boom".to_string()), true, true),
            RemoveWorktreeBody::Remove {
                dirty: true,
                busy: false,
                error: Some("boom".to_string())
            }
        );
        assert!(picker_action_allowed(true, true, true));
        assert!(!picker_action_allowed(true, false, true));
        assert!(remove_action_allowed(true, true, true));
        assert!(!remove_action_allowed(true, true, false));
    }
    #[test]
    fn remove_form_and_titles() {
        assert_eq!(
            remove_form_parts(true, true, false, true),
            RemoveFormParts {
                show_heading: true,
                show_force: true,
                show_cancel: true,
                show_buttons: true,
                show_error: false
            }
        );
        assert!(!remove_form_parts(false, false, false, false).show_buttons);
        assert_eq!(
            picker_menu_title(true, Some(ProjectWorktreeControl::Worktree), None, "New", "dev"),
            "sidebar.switchWorktree"
        );
        assert_eq!(picker_menu_title(false, None, Some("create"), "New", "dev"), "New");
        assert_eq!(
            picker_menu_title(false, None, Some("remove"), "New", "dev"),
            "sidebar.removeWorktreeHeading dev"
        );
        assert_eq!(
            picker_menu_title(false, Some(ProjectWorktreeControl::Project), None, "New", "dev"),
            "workspace.project"
        );
        assert_eq!(PICKER_KEY_FORCE, "sidebar.force");
        assert_eq!(WORKTREE_FORCE_CLASS, "sidebar-worktree-force");
    }
}
