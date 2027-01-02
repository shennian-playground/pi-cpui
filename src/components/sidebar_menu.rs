//! Translated from pi-web components/SidebarMenu.tsx.
//!
//! The session sidebar's popup menu: a row's ⋯ or right-click menu, a project
//! group's menu; also the project and worktree menus of the files tab and of
//! the bar above a fresh composer. On a desktop it is a small menu placed at a
//! point or beside a button; on a phone (`sheet`) a bottom sheet over its own
//! backdrop. Either way it is portaled to `document.body`: the mobile sidebar
//! drawer moves with `transform`, which would make a `position: fixed` menu
//! inside it fixed to the 280px drawer instead of the screen.
//!
//! What it shows and whether it is open come from the parent; the menu keeps
//! only its filter field's text.
//!
//! Done: CPUI row menu in session_sidebar (row_menu_path), placement/filter/key rules here.

/// Distance the menu keeps from the edges of the visible viewport.
pub const MENU_MARGIN: f32 = 8.0;
/// Gap between a button and the menu it opened.
pub const ANCHOR_GAP: f32 = 4.0;
pub const DEFAULT_MENU_WIDTH: f32 = 208.0;
/// The selectors the menu finds its parts by.
pub const ITEM_SELECTOR: &str = "[data-sidebar-menu-item]";
pub const FILTER_SELECTOR: &str = "[data-sidebar-menu-filter]";
pub const AUTOFOCUS_SELECTOR: &str = "[data-sidebar-menu-autofocus]";
pub const FOCUSABLE_SELECTOR: &str = "button, input, textarea, select, a[href], [tabindex]";
/// A row of the session tree, where most openers sit.
pub const ROW_SELECTOR: &str = "[data-row-key]";
/// How long the click that closed a menu is swallowed.
pub const SWALLOW_CLICK_MS: u64 = 1_000;
/// The check mark's size in a choice row.
pub const CHECK_ICON_SIZE: f32 = 13.0;

pub fn sidebar_menu_filter_min_choices() -> usize {
    SIDEBAR_MENU_FILTER_MIN_CHOICES
}

/// `SIDEBAR_MENU_FILTER_MIN_CHOICES`: choices needed for the filter field.
pub const SIDEBAR_MENU_FILTER_MIN_CHOICES: usize = 8;

/// An icon button at the end of an item's row with an action of its own (a
/// worktree's remove).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarMenuSecondaryAction {
    /// Its accessible name and tooltip.
    pub label: String,
    pub danger: bool,
    pub disabled: bool,
}

/// One item of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidebarMenuItem {
    Item {
        id: String,
        label: String,
        /// One letter that activates the item while the menu has focus.
        shortcut: Option<String>,
        /// Right-aligned hint shown instead of the shortcut (a worktree's
        /// "main").
        note: Option<String>,
        /// Tooltip: what the label shortens (a project's full path).
        title: Option<String>,
        /// A choice: a check mark (true) or an empty slot (false).
        checked: Option<bool>,
        mono: bool,
        /// A path (or a branch): cut at its left.
        path: bool,
        danger: bool,
        disabled: bool,
        /// Shown on the right of a disabled item, in place of its shortcut.
        disabled_reason: Option<String>,
        /// Shown before the note: a project's running and unread counts.
        badge: Option<String>,
        /// Arrow keys reach it right after its item.
        secondary: Option<SidebarMenuSecondaryAction>,
    },
    Separator { id: String },
    Header { id: String, label: String },
    /// Shown as given in the item's place; its buttons mark themselves as
    /// items.
    Custom { id: String },
}

impl SidebarMenuItem {
    /// A plain action item.
    pub fn action(id: &str, label: &str) -> Self {
        SidebarMenuItem::Item {
            id: id.to_string(),
            label: label.to_string(),
            shortcut: None,
            note: None,
            title: None,
            checked: None,
            mono: false,
            path: false,
            danger: false,
            disabled: false,
            disabled_reason: None,
            badge: None,
            secondary: None,
        }
    }

    /// A choice item, checked or not.
    pub fn choice(id: &str, label: &str, checked: bool) -> Self {
        match Self::action(id, label) {
            SidebarMenuItem::Item { id, label, shortcut, note, title, mono, path, danger, disabled, disabled_reason, badge, secondary, .. } => {
                SidebarMenuItem::Item {
                    id,
                    label,
                    shortcut,
                    note,
                    title,
                    checked: Some(checked),
                    mono,
                    path,
                    danger,
                    disabled,
                    disabled_reason,
                    badge,
                    secondary,
                }
            }
            other => other,
        }
    }

    pub fn id(&self) -> &str {
        match self {
            SidebarMenuItem::Item { id, .. } => id,
            SidebarMenuItem::Separator { id } => id,
            SidebarMenuItem::Header { id, .. } => id,
            SidebarMenuItem::Custom { id } => id,
        }
    }

    /// `isChoice`: an item with a `checked` slot.
    pub fn is_choice(&self) -> bool {
        matches!(self, SidebarMenuItem::Item { checked: Some(_), .. })
    }

    /// `!item.disabled` for an item; anything else is never activated.
    pub fn is_disabled(&self) -> bool {
        matches!(self, SidebarMenuItem::Item { disabled: true, .. })
    }
}

/// `SidebarMenuAnchor`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SidebarMenuAnchor {
    /// A right-click: the menu opens at the pointer.
    Point { x: f32, y: f32 },
    /// A button: the menu opens below it, lined up with its edge.
    Rect { left: f32, top: f32, right: f32, bottom: f32, align_end: bool },
}

/// `SidebarMenuCloseReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarMenuCloseReason {
    Escape,
    Outside,
    Select,
    Cancel,
}

/// A field above the items that narrows the menu's choices (the items with
/// `checked`) by label, note and title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarMenuFilter {
    pub placeholder: String,
    /// Shown when no choice matches.
    pub empty_label: String,
    /// Choices needed for the field, if not the default (a classic project
    /// menu's 9).
    pub min_choices: Option<usize>,
}

/// The visible viewport, in its own coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidebarMenuViewport {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

/// Where a desktop menu of `size` goes, in viewport coordinates.
pub fn place_sidebar_menu(
    anchor: SidebarMenuAnchor,
    size: (f32, f32),
    viewport: SidebarMenuViewport,
    margin: f32,
) -> (f32, f32) {
    let (size_width, size_height) = size;
    let min_left = viewport.left + margin;
    let min_top = viewport.top + margin;
    let max_right = viewport.left + viewport.width - margin;
    let max_bottom = viewport.top + viewport.height - margin;
    let (left, top) = match anchor {
        SidebarMenuAnchor::Point { x, y } => {
            let left = if x + size_width > max_right && x - size_width >= min_left { x - size_width } else { x };
            let top = if y + size_height > max_bottom && y - size_height >= min_top { y - size_height } else { y };
            (left, top)
        }
        SidebarMenuAnchor::Rect { left, top, right, bottom, align_end } => {
            let left = if align_end { right - size_width } else { left };
            let below = bottom + ANCHOR_GAP;
            let above = top - ANCHOR_GAP - size_height;
            let top = if below + size_height > max_bottom && above >= min_top { above } else { below };
            (left, top)
        }
    };
    (
        min_left.max(left.min(max_right - size_width)),
        min_top.max(top.min(max_bottom - size_height)),
    )
}

/// The enabled item a typed letter activates: its `shortcut`, case-insensitive
/// (Shift+D still means D, and tells Delete to skip its confirmation).
pub fn find_sidebar_menu_shortcut<'a>(items: &'a [SidebarMenuItem], key: &str) -> Option<&'a SidebarMenuItem> {
    if key.chars().count() != 1 {
        return None;
    }
    let wanted = key.to_lowercase();
    items.iter().find(|item| match item {
        SidebarMenuItem::Item { shortcut: Some(shortcut), disabled: false, .. } => shortcut.to_lowercase() == wanted,
        _ => false,
    })
}

/// `hasCustomMenuBody`: two conditional bodies side by side arrive as an array
/// (`[false, false]` while neither shows), which is no body.
pub fn has_custom_menu_body(child_count: usize) -> bool {
    child_count > 0
}

/// Whether `items` have enough choices for a filter field.
pub fn sidebar_menu_has_filter(items: &[SidebarMenuItem], min_choices: Option<usize>) -> bool {
    let min_choices = min_choices.unwrap_or(SIDEBAR_MENU_FILTER_MIN_CHOICES);
    items.iter().filter(|item| item.is_choice()).count() >= min_choices
}

/// The items a filter `query` leaves: the choices whose label, note or title
/// contains it (case-insensitive), and every item that is not a choice.
pub fn filter_sidebar_menu_items(items: &[SidebarMenuItem], query: &str) -> Vec<SidebarMenuItem> {
    let wanted = query.trim().to_lowercase();
    if wanted.is_empty() {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|item| match item {
            SidebarMenuItem::Item { label, note, title, checked: Some(_), .. } => [Some(label.as_str()), note.as_deref(), title.as_deref()]
                .iter()
                .flatten()
                .any(|text| text.to_lowercase().contains(&wanted)),
            _ => true,
        })
        .cloned()
        .collect()
}

/// The input types a field the keys belong to is not: arrows move its caret
/// and letters are typed into it.
pub const NON_TEXT_INPUT_TYPES: [&str; 9] =
    ["button", "checkbox", "radio", "range", "reset", "submit", "image", "color", "file"];

/// `isTextEntry`: whether the focused element takes typed letters.
pub fn is_text_entry(tag: &str, input_type: &str, content_editable: bool) -> bool {
    if content_editable {
        return true;
    }
    if tag == "TEXTAREA" || tag == "SELECT" {
        return true;
    }
    if tag != "INPUT" {
        return false;
    }
    let kind = if input_type.is_empty() { "text".to_string() } else { input_type.to_lowercase() };
    !NON_TEXT_INPUT_TYPES.contains(&kind.as_str())
}

/// `isFocusable`: not disabled, not `aria-disabled`, and laid out.
pub fn is_focusable(disabled: bool, aria_disabled: bool, rendered: bool) -> bool {
    !disabled && !aria_disabled && rendered
}

/// Where focus goes back to when a menu closes: its opener, while it is on the
/// page and rendered — else the first control of the opener's row that can take
/// focus (a tree row's ⋯ shows only while the row is hovered or focused, so
/// once the menu has closed it can be `display: none`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuFocusReturn {
    /// `focus()` on the opener itself.
    Opener,
    /// The n-th control of the opener's row (`tabIndex >= 0` and focusable).
    RowControl(usize),
    None,
}

pub fn menu_focus_return_target(
    opener_connected: bool,
    opener_rendered: bool,
    opener_in_row: bool,
    row_focusable_indices: &[usize],
) -> MenuFocusReturn {
    if !opener_connected {
        return MenuFocusReturn::None;
    }
    if opener_rendered {
        return MenuFocusReturn::Opener;
    }
    if !opener_in_row {
        return MenuFocusReturn::None;
    }
    match row_focusable_indices.first() {
        Some(index) => MenuFocusReturn::RowControl(*index),
        None => MenuFocusReturn::None,
    }
}

/// Whether keyboard focus on the row's main button shows its actions again:
/// the opener is back, so it takes focus as if it had never been hidden.
pub fn refocus_opener_after_row_control(opener_rendered: bool, target_is_opener: bool) -> bool {
    !target_is_opener && opener_rendered
}

/// What focus goes to when the menu opens: a control marked to take it, else
/// the first enabled item, else the custom body's first control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuFocusTarget {
    /// Index into the surface's `[data-sidebar-menu-autofocus]` controls.
    Marked(usize),
    /// Index into its enabled items.
    Item(usize),
    /// Index into its tabbable controls.
    Control(usize),
    None,
}

pub fn initial_focus_target(marked_focusable: &[usize], item_count: usize, control_count: usize) -> MenuFocusTarget {
    if let Some(index) = marked_focusable.first() {
        return MenuFocusTarget::Marked(*index);
    }
    if item_count > 0 {
        return MenuFocusTarget::Item(0);
    }
    if control_count > 0 {
        return MenuFocusTarget::Control(0);
    }
    MenuFocusTarget::None
}

/// What focus goes to when the menu's body is swapped while it stays open: the
/// new body's marked control, not the list's filter field above it (first in
/// the page, it took the focus when the menu opened and would keep it). Back
/// to the list nothing else is marked, so the filter takes it again.
pub fn menu_body_focus_target(
    marked: &[MarkedControl],
    item_count: usize,
    control_count: usize,
) -> MenuFocusTarget {
    let marked_focusable: Vec<usize> = marked
        .iter()
        .enumerate()
        .filter(|(_, control)| !control.is_filter && control.focusable)
        .map(|(index, _)| index)
        .collect();
    match marked_focusable.first() {
        Some(index) => MenuFocusTarget::Marked(*index),
        None => initial_focus_target(&[], item_count, control_count),
    }
}

/// A `[data-sidebar-menu-autofocus]` control, as far as focus decisions need it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkedControl {
    /// It is the filter field (`FILTER_SELECTOR`).
    pub is_filter: bool,
    pub focusable: bool,
}

/// Whether Tab (or Shift+Tab) from `active` takes focus out of the menu: no
/// tabbable element of the menu follows it (precedes it).
pub fn tab_leaves_surface(following_tabbables: usize) -> bool {
    following_tabbables == 0
}

/// The events the menu stops before they reach the session row underneath.
pub const ISOLATED_EVENTS: [&str; 11] = [
    "click", "dblclick", "mousedown", "mouseup", "pointerdown", "pointerup", "keydown", "keyup", "focus", "blur", "contextmenu",
];

/// A row's classes.
pub fn menu_item_class_name(choice: bool, danger: bool, checked: bool) -> String {
    let mut parts = vec!["sidebar-menu-item"];
    if choice {
        parts.push("is-choice");
    }
    if danger {
        parts.push("is-danger");
    }
    if checked {
        parts.push("is-checked");
    }
    parts.join(" ")
}

/// The label's classes.
pub fn menu_label_class_name(mono: bool, path: bool) -> String {
    let mut parts = vec!["sidebar-menu-label"];
    if mono {
        parts.push("is-mono");
    }
    if path {
        parts.push("is-path");
    }
    parts.join(" ")
}

/// What a row shows at its end, if anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItemTrailing {
    /// A disabled item's reason, in place of its shortcut.
    DisabledReason(String),
    Note(String),
    Shortcut(String),
    Nothing,
}

pub fn menu_item_trailing(
    disabled: bool,
    disabled_reason: Option<&str>,
    note: Option<&str>,
    shortcut: Option<&str>,
) -> MenuItemTrailing {
    if disabled {
        if let Some(reason) = disabled_reason {
            return MenuItemTrailing::DisabledReason(reason.to_string());
        }
    }
    if let Some(note) = note {
        return MenuItemTrailing::Note(note.to_string());
    }
    if let Some(shortcut) = shortcut {
        return MenuItemTrailing::Shortcut(shortcut.to_string());
    }
    MenuItemTrailing::Nothing
}

/// The row's ARIA: a choice is a radio, anything else a menuitem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuItemAria<'a> {
    pub role: &'static str,
    pub checked: Option<bool>,
    pub disabled: bool,
    pub keyshortcuts: Option<&'a str>,
    /// Items themselves are not tabbable: arrows move between them.
    pub tab_index: i32,
}

pub fn menu_item_aria<'a>(choice: bool, checked: Option<bool>, disabled: bool, shortcut: Option<&'a str>) -> MenuItemAria<'a> {
    MenuItemAria {
        role: if choice { "menuitemradio" } else { "menuitem" },
        checked: if choice { checked } else { None },
        disabled,
        keyshortcuts: if !disabled { shortcut } else { None },
        tab_index: -1,
    }
}

/// The secondary action's classes.
pub fn secondary_class_name(danger: bool) -> &'static str {
    if danger {
        "sidebar-menu-secondary is-danger"
    } else {
        "sidebar-menu-secondary"
    }
}

/// Whether the row wraps its item in a `sidebar-menu-row`: only with a
/// secondary action.
pub fn item_row_wrapper(has_secondary: bool, choice: bool) -> Option<&'static str> {
    if !has_secondary {
        return None;
    }
    Some(if choice { "sidebar-menu-row is-choice" } else { "sidebar-menu-row" })
}

/// How the menu draws one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuListEntry {
    Separator { id: String },
    Header { id: String, label: String },
    Custom { id: String },
    Item { id: String },
}

pub fn menu_list_entries(items: &[SidebarMenuItem]) -> Vec<MenuListEntry> {
    items
        .iter()
        .map(|item| match item {
            SidebarMenuItem::Separator { id } => MenuListEntry::Separator { id: id.clone() },
            SidebarMenuItem::Header { id, label } => MenuListEntry::Header { id: id.clone(), label: label.clone() },
            SidebarMenuItem::Custom { id } => MenuListEntry::Custom { id: id.clone() },
            SidebarMenuItem::Item { id, .. } => MenuListEntry::Item { id: id.clone() },
        })
        .collect()
}

/// What the surface's body is: a custom body, the items alone, or the filter,
/// the list and a footer inside a dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuSurfaceBody {
    pub custom: bool,
    pub filtered: bool,
    pub has_footer: bool,
    /// `menuRole`: a plain list is a menu; a body with parts is not.
    pub list_role: Option<&'static str>,
}

pub fn menu_surface_body(
    custom: bool,
    filter: Option<&SidebarMenuFilter>,
    items: &[SidebarMenuItem],
    has_footer: bool,
) -> MenuSurfaceBody {
    let has_footer = !custom && has_footer;
    let filtered = filter.is_some() && !custom && sidebar_menu_has_filter(items, filter.and_then(|filter| filter.min_choices));
    MenuSurfaceBody {
        custom,
        filtered,
        has_footer,
        list_role: if custom || filtered || has_footer { None } else { Some("menu") },
    }
}

/// The items the surface lists.
pub fn menu_surface_items<'a>(items: &'a [SidebarMenuItem], filter: Option<&SidebarMenuFilter>, custom: bool, query: &str) -> Vec<SidebarMenuItem> {
    let filtered = filter.is_some() && !custom && sidebar_menu_has_filter(items, filter.and_then(|filter| filter.min_choices));
    if filtered {
        filter_sidebar_menu_items(items, query)
    } else {
        items.to_vec()
    }
}

/// Whether the filter's "nothing matches" line shows.
pub fn shows_menu_filter_empty(shown: &[SidebarMenuItem], query: &str) -> bool {
    !query.trim().is_empty() && !shown.iter().any(|item| item.is_choice())
}

/// The surface's class and role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuSurfaceChrome {
    pub class: &'static str,
    pub role: &'static str,
}

pub fn menu_surface_chrome(classic: bool, body: &MenuSurfaceBody) -> MenuSurfaceChrome {
    MenuSurfaceChrome {
        class: if classic { "sidebar-menu is-classic" } else { "sidebar-menu" },
        role: body.list_role.unwrap_or("dialog"),
    }
}

/// Whether the menu renders at all: open, portaled, and either a sheet or
/// anchored.
pub fn menu_visible(open: bool, portal_target: bool, sheet: bool, anchored: bool) -> bool {
    open && portal_target && (sheet || anchored)
}

/// The activate rule: a disabled item does nothing; the item's `onSelect` runs
/// with a `keepOpen` it may call, and the menu closes with "select" only when
/// it did not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuActivation {
    Ignored,
    CloseAfterSelect,
    KeepOpen,
}

pub fn menu_activation(disabled: bool, keep_open: bool) -> MenuActivation {
    if disabled {
        MenuActivation::Ignored
    } else if keep_open {
        MenuActivation::KeepOpen
    } else {
        MenuActivation::CloseAfterSelect
    }
}

/// What a key does to the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuKey {
    /// Nothing: not ours, composing, or a text field's own key.
    Ignore,
    /// Escape with text in the filter: clear it and focus the field.
    ClearFilter,
    /// Escape: close with this reason.
    Close(SidebarMenuCloseReason),
    /// An arrow, Home or End: move focus to this enabled item's index.
    FocusItem(usize),
    /// A typed letter: activate this item (by id).
    Shortcut { id: String },
}

/// The key state machine, in the order the handler checks.
#[allow(clippy::too_many_arguments)]
pub fn menu_key(
    key: &str,
    shift: bool,
    composing: bool,
    key_code: u16,
    target_inside: bool,
    target_on_page: bool,
    target_is_text_entry: bool,
    target_is_filter: bool,
    filter_query: &str,
    enabled_item_count: usize,
    target_item_index: Option<usize>,
    shortcut: Option<&str>,
    custom_body: bool,
    following_tabbables: usize,
) -> MenuKey {
    if composing || key_code == 229 {
        return MenuKey::Ignore;
    }
    if key == "Escape" {
        if target_is_filter && !filter_query.is_empty() {
            return MenuKey::ClearFilter;
        }
        return MenuKey::Close(SidebarMenuCloseReason::Escape);
    }
    if key == "Tab" {
        // No focus trap: Tab out of the menu closes it.
        if !target_inside || tab_leaves_surface(following_tabbables) {
            return MenuKey::Close(SidebarMenuCloseReason::Outside);
        }
        return MenuKey::Ignore;
    }
    if !target_inside && !target_on_page {
        return MenuKey::Ignore;
    }
    // The filter field keeps its letters and caret keys; Up and Down go on to
    // the items.
    let leaves_filter = (key == "ArrowDown" || key == "ArrowUp") && target_is_filter;
    if target_inside && target_is_text_entry && !leaves_filter {
        return MenuKey::Ignore;
    }
    if key == "ArrowDown" || key == "ArrowUp" || key == "Home" || key == "End" {
        if enabled_item_count == 0 {
            return MenuKey::Ignore;
        }
        let index = target_item_index;
        let next = match key {
            "Home" => 0,
            "End" => enabled_item_count - 1,
            "ArrowDown" => index.map(|index| (index + 1) % enabled_item_count).unwrap_or(0),
            _ => index
                .map(|index| (index + enabled_item_count - 1) % enabled_item_count)
                .unwrap_or(enabled_item_count - 1),
        };
        let _ = shift;
        return MenuKey::FocusItem(next);
    }
    if key.chars().count() != 1 {
        return MenuKey::Ignore;
    }
    if custom_body {
        return MenuKey::Ignore;
    }
    match shortcut {
        Some(id) => MenuKey::Shortcut { id: id.to_string() },
        None => MenuKey::Ignore,
    }
}

/// A press anywhere else closes a desktop menu and goes on to whatever it was
/// on; a press on the opener swallows its coming click, so a second click on ⋯
/// closes the menu instead of closing and reopening it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPointerDown {
    Ignore,
    CloseOutside,
    /// Close, and swallow the next click on the opener.
    CloseAndSwallow,
}

pub fn menu_pointer_down(target_inside: bool, opener_contains_target: bool, primary_button: bool, sheet: bool) -> MenuPointerDown {
    if sheet || target_inside {
        return MenuPointerDown::Ignore;
    }
    if opener_contains_target && primary_button {
        MenuPointerDown::CloseAndSwallow
    } else {
        MenuPointerDown::CloseOutside
    }
}

/// The question body's markup: a heading, its notes and the red answer; on a
/// phone the sheet's own Cancel is the other answer, so the body leaves its
/// Cancel out there, while on a desktop it takes the focus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuQuestionParts {
    pub heading: String,
    pub heading_title: Option<String>,
    pub notes: Vec<String>,
    pub confirm_label: String,
    pub confirm_disabled: bool,
    pub cancel: Option<String>,
    pub cancel_autofocus: bool,
}

pub fn menu_question_parts(
    heading: &str,
    heading_title: Option<&str>,
    notes: &[String],
    confirm_label: &str,
    confirm_disabled: bool,
    cancel_label: &str,
    sheet: bool,
) -> MenuQuestionParts {
    MenuQuestionParts {
        heading: heading.to_string(),
        heading_title: heading_title.map(str::to_string),
        notes: notes.to_vec(),
        confirm_label: confirm_label.to_string(),
        confirm_disabled,
        cancel: if sheet { None } else { Some(cancel_label.to_string()) },
        cancel_autofocus: !sheet,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn viewport() -> SidebarMenuViewport {
        SidebarMenuViewport { left: 0.0, top: 0.0, width: 1200.0, height: 800.0 }
    }

    #[test]
    fn sidebar_menu_matches_source() {
        assert_eq!(MENU_MARGIN, 8.0);
        assert_eq!(ANCHOR_GAP, 4.0);
        assert_eq!(DEFAULT_MENU_WIDTH, 208.0);
        assert_eq!(SIDEBAR_MENU_FILTER_MIN_CHOICES, 8);
        assert_eq!(sidebar_menu_filter_min_choices(), 8);
        assert_eq!(CHECK_ICON_SIZE, 13.0);
        assert_eq!(SWALLOW_CLICK_MS, 1_000);
    }

    #[test]
    fn a_point_opens_at_the_pointer_and_flips_when_it_does_not_fit() {
        let size = (200.0, 300.0);
        assert_eq!(place_sidebar_menu(SidebarMenuAnchor::Point { x: 100.0, y: 100.0 }, size, viewport(), 8.0), (100.0, 100.0));
        // Past the right edge: it opens to the pointer's left.
        assert_eq!(place_sidebar_menu(SidebarMenuAnchor::Point { x: 1150.0, y: 100.0 }, size, viewport(), 8.0), (950.0, 100.0));
        // Past the bottom: above the pointer.
        assert_eq!(place_sidebar_menu(SidebarMenuAnchor::Point { x: 100.0, y: 700.0 }, size, viewport(), 8.0), (100.0, 400.0));
        // Neither side fits: it stays at the pointer and is clamped.
        let narrow = SidebarMenuViewport { left: 0.0, top: 0.0, width: 300.0, height: 400.0 };
        let (left, top) = place_sidebar_menu(SidebarMenuAnchor::Point { x: 200.0, y: 300.0 }, size, narrow, 8.0);
        assert_eq!(left, 92.0);
        assert_eq!(top, 92.0);
    }

    #[test]
    fn a_button_opens_below_it_or_above_when_there_is_no_room() {
        let size = (200.0, 300.0);
        let rect = |top: f32, bottom: f32, align_end: bool| SidebarMenuAnchor::Rect { left: 100.0, top, right: 340.0, bottom, align_end };
        // `start` lines up with the button's left.
        assert_eq!(place_sidebar_menu(rect(100.0, 132.0, false), size, viewport(), 8.0), (100.0, 136.0));
        // `end` lines up with its right.
        assert_eq!(place_sidebar_menu(rect(100.0, 132.0, true), size, viewport(), 8.0), (140.0, 136.0));
        // No room below but some above: it opens above.
        assert_eq!(place_sidebar_menu(rect(500.0, 532.0, false), size, viewport(), 8.0), (100.0, 196.0));
        // Clamped into the viewport when neither fits.
        let (_, top) = place_sidebar_menu(rect(760.0, 792.0, false), size, viewport(), 8.0);
        assert_eq!(top, 456.0);
    }

    #[test]
    fn shortcuts_are_one_letter_and_case_insensitive() {
        let mut archive = SidebarMenuItem::action("archive", "Archive");
        if let SidebarMenuItem::Item { shortcut, .. } = &mut archive {
            *shortcut = Some("A".to_string());
        }
        let mut pinned = SidebarMenuItem::action("pin", "Pin");
        if let SidebarMenuItem::Item { shortcut, disabled, .. } = &mut pinned {
            *shortcut = Some("P".to_string());
            *disabled = true;
        }
        let items = vec![archive, pinned, SidebarMenuItem::Separator { id: "sep".into() }];
        assert_eq!(find_sidebar_menu_shortcut(&items, "a").map(SidebarMenuItem::id), Some("archive"));
        assert_eq!(find_sidebar_menu_shortcut(&items, "A").map(SidebarMenuItem::id), Some("archive"));
        // A disabled item is never activated by its letter.
        assert_eq!(find_sidebar_menu_shortcut(&items, "p"), None);
        assert_eq!(find_sidebar_menu_shortcut(&items, "ab"), None);
        assert_eq!(find_sidebar_menu_shortcut(&[], "a"), None);
    }

    #[test]
    fn filter_rules() {
        assert!(!has_custom_menu_body(0));
        assert!(has_custom_menu_body(1));
        let choices: Vec<SidebarMenuItem> = (0..8).map(|index| SidebarMenuItem::choice(&format!("c{index}"), &format!("Choice {index}"), false)).collect();
        assert!(sidebar_menu_has_filter(&choices, None));
        assert!(!sidebar_menu_has_filter(&choices[..7], None));
        // A classic project menu's own minimum.
        assert!(sidebar_menu_has_filter(&choices[..7], Some(7)));
        assert!(choices[0].is_choice());
        assert!(!SidebarMenuItem::action("a", "Archive").is_choice());

        let mut items = choices.clone();
        items.push(SidebarMenuItem::action("new", "New worktree…"));
        let kept = filter_sidebar_menu_items(&items, "  choice 3 ");
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0].id(), "c3");
        // Not a choice: always shown.
        assert_eq!(kept[1].id(), "new");
        assert_eq!(filter_sidebar_menu_items(&items, "").len(), 9);
        assert_eq!(filter_sidebar_menu_items(&items, "zzz").len(), 1);
    }

    #[test]
    fn a_filtered_choice_matches_its_note_and_title() {
        let mut item = SidebarMenuItem::choice("wt", "feature/login", false);
        if let SidebarMenuItem::Item { note, title, .. } = &mut item {
            *note = Some("main".to_string());
            *title = Some("/Users/ada/projects/pi-web".to_string());
        }
        let items = vec![item];
        assert_eq!(filter_sidebar_menu_items(&items, "MAIN").len(), 1);
        assert_eq!(filter_sidebar_menu_items(&items, "ada/projects").len(), 1);
        assert_eq!(filter_sidebar_menu_items(&items, "login").len(), 1);
        assert_eq!(filter_sidebar_menu_items(&items, "other").len(), 0);
    }

    #[test]
    fn text_entries_keep_their_keys() {
        assert!(is_text_entry("TEXTAREA", "", false));
        assert!(is_text_entry("SELECT", "", false));
        assert!(is_text_entry("DIV", "", true));
        assert!(is_text_entry("INPUT", "", false));
        assert!(is_text_entry("INPUT", "text", false));
        assert!(is_text_entry("INPUT", "search", false));
        for kind in NON_TEXT_INPUT_TYPES {
            assert!(!is_text_entry("INPUT", kind, false), "{kind} is not a text entry");
        }
        assert!(!is_text_entry("BUTTON", "", false));
        assert!(!is_text_entry("A", "", false));
        assert!(is_focusable(false, false, true));
        assert!(!is_focusable(true, false, true));
        assert!(!is_focusable(false, true, true));
        assert!(!is_focusable(false, false, false));
    }

    #[test]
    fn focus_returns_to_the_opener_or_its_row() {
        assert_eq!(menu_focus_return_target(false, true, true, &[0]), MenuFocusReturn::None);
        assert_eq!(menu_focus_return_target(true, true, true, &[]), MenuFocusReturn::Opener);
        // Hidden: the row's first focusable control takes it.
        assert_eq!(menu_focus_return_target(true, false, true, &[2, 3]), MenuFocusReturn::RowControl(2));
        assert_eq!(menu_focus_return_target(true, false, true, &[]), MenuFocusReturn::None);
        assert_eq!(menu_focus_return_target(true, false, false, &[1]), MenuFocusReturn::None);
        assert!(refocus_opener_after_row_control(true, false));
        assert!(!refocus_opener_after_row_control(false, false));
        assert!(!refocus_opener_after_row_control(true, true));
    }

    #[test]
    fn focus_targets_on_opening_and_on_a_body_swap() {
        assert_eq!(initial_focus_target(&[1], 3, 4), MenuFocusTarget::Marked(1));
        assert_eq!(initial_focus_target(&[], 3, 4), MenuFocusTarget::Item(0));
        assert_eq!(initial_focus_target(&[], 0, 4), MenuFocusTarget::Control(0));
        assert_eq!(initial_focus_target(&[], 0, 0), MenuFocusTarget::None);

        let marked = [
            MarkedControl { is_filter: true, focusable: true },
            MarkedControl { is_filter: false, focusable: true },
        ];
        assert_eq!(menu_body_focus_target(&marked, 3, 4), MenuFocusTarget::Marked(1));
        let filter_only = [MarkedControl { is_filter: true, focusable: true }];
        assert_eq!(menu_body_focus_target(&filter_only, 3, 4), MenuFocusTarget::Item(0));
        let disabled = [MarkedControl { is_filter: false, focusable: false }];
        assert_eq!(menu_body_focus_target(&disabled, 0, 2), MenuFocusTarget::Control(0));
    }

    #[test]
    fn tab_leaves_and_rows_markup() {
        assert!(tab_leaves_surface(0));
        assert!(!tab_leaves_surface(1));
        assert_eq!(ISOLATED_EVENTS.len(), 11);
        assert_eq!(ISOLATED_EVENTS[10], "contextmenu");

        assert_eq!(menu_item_class_name(true, false, true), "sidebar-menu-item is-choice is-checked");
        assert_eq!(menu_item_class_name(false, true, false), "sidebar-menu-item is-danger");
        assert_eq!(menu_label_class_name(true, true), "sidebar-menu-label is-mono is-path");
        assert_eq!(menu_label_class_name(false, false), "sidebar-menu-label");
        assert_eq!(
            menu_item_trailing(true, Some("last checkout"), Some("main"), Some("R")),
            MenuItemTrailing::DisabledReason("last checkout".into())
        );
        assert_eq!(menu_item_trailing(true, None, Some("main"), Some("R")), MenuItemTrailing::Note("main".into()));
        assert_eq!(menu_item_trailing(false, Some("x"), None, Some("R")), MenuItemTrailing::Shortcut("R".into()));
        assert_eq!(menu_item_trailing(false, None, None, None), MenuItemTrailing::Nothing);

        let aria = menu_item_aria(true, Some(true), false, Some("R"));
        assert_eq!(aria.role, "menuitemradio");
        assert_eq!(aria.checked, Some(true));
        assert_eq!(aria.keyshortcuts, Some("R"));
        assert_eq!(aria.tab_index, -1);
        let aria = menu_item_aria(false, Some(true), true, Some("R"));
        assert_eq!(aria.role, "menuitem");
        assert_eq!(aria.checked, None);
        assert!(aria.disabled);
        assert_eq!(aria.keyshortcuts, None);

        assert_eq!(secondary_class_name(true), "sidebar-menu-secondary is-danger");
        assert_eq!(secondary_class_name(false), "sidebar-menu-secondary");
        assert_eq!(item_row_wrapper(true, true), Some("sidebar-menu-row is-choice"));
        assert_eq!(item_row_wrapper(true, false), Some("sidebar-menu-row"));
        assert_eq!(item_row_wrapper(false, true), None);
    }

    #[test]
    fn list_entries_and_surface_body() {
        let items = vec![
            SidebarMenuItem::Header { id: "h".into(), label: "Project".into() },
            SidebarMenuItem::action("open", "Open"),
            SidebarMenuItem::Separator { id: "s".into() },
            SidebarMenuItem::Custom { id: "c".into() },
        ];
        let entries = menu_list_entries(&items);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0], MenuListEntry::Header { id: "h".into(), label: "Project".into() });
        assert_eq!(entries[2], MenuListEntry::Separator { id: "s".into() });

        let plain = menu_surface_body(false, None, &items, false);
        assert!(!plain.custom && !plain.filtered && !plain.has_footer);
        assert_eq!(plain.list_role, Some("menu"));
        let chrome = menu_surface_chrome(false, &plain);
        assert_eq!(chrome.class, "sidebar-menu");
        assert_eq!(chrome.role, "menu");
        assert_eq!(menu_surface_chrome(true, &plain).class, "sidebar-menu is-classic");

        // A custom body is no list and no footer.
        let custom = menu_surface_body(true, None, &items, true);
        assert!(custom.custom);
        assert!(!custom.has_footer);
        assert_eq!(custom.list_role, None);
        assert_eq!(menu_surface_chrome(false, &custom).role, "dialog");

        // Eight choices bring the filter, which turns the body into a dialog.
        let choices: Vec<SidebarMenuItem> = (0..8).map(|index| SidebarMenuItem::choice(&format!("c{index}"), &format!("Choice {index}"), false)).collect();
        let filter = SidebarMenuFilter { placeholder: "Filter projects".into(), empty_label: "No matches".into(), min_choices: None };
        let body = menu_surface_body(false, Some(&filter), &choices, false);
        assert!(body.filtered);
        assert_eq!(body.list_role, None);
        assert_eq!(menu_surface_items(&choices, Some(&filter), false, "Choice 1").len(), 1);
        assert_eq!(menu_surface_items(&choices, Some(&filter), false, "").len(), 8);
        assert!(shows_menu_filter_empty(&menu_surface_items(&choices, Some(&filter), false, "zzz"), "zzz"));
        assert!(!shows_menu_filter_empty(&choices, ""));
    }

    #[test]
    fn visibility_and_activation() {
        assert!(menu_visible(true, true, false, true));
        assert!(!menu_visible(true, true, false, false));
        assert!(menu_visible(true, true, true, false));
        assert!(!menu_visible(true, false, true, true));
        assert!(!menu_visible(false, true, true, true));
        assert_eq!(menu_activation(true, false), MenuActivation::Ignored);
        assert_eq!(menu_activation(false, false), MenuActivation::CloseAfterSelect);
        assert_eq!(menu_activation(false, true), MenuActivation::KeepOpen);
    }

    #[test]
    fn the_key_state_machine() {
        let base = |key: &'static str| {
            menu_key(key, false, false, 0, true, false, false, false, "", 3, Some(0), None, false, 0)
        };
        // Escape closes; with text in the filter it clears it first.
        assert_eq!(base("Escape"), MenuKey::Close(SidebarMenuCloseReason::Escape));
        assert_eq!(
            menu_key("Escape", false, false, 0, true, false, true, true, "arch", 3, None, None, false, 0),
            MenuKey::ClearFilter
        );
        // An IME's Escape belongs to it.
        assert_eq!(menu_key("Escape", false, true, 0, true, false, false, false, "", 3, None, None, false, 0), MenuKey::Ignore);
        assert_eq!(menu_key("Escape", false, false, 229, true, false, false, false, "", 3, None, None, false, 0), MenuKey::Ignore);
        // Tab out of the menu closes it; inside with more tabbables it does not.
        assert_eq!(menu_key("Tab", false, false, 0, false, false, false, false, "", 3, None, None, false, 0), MenuKey::Close(SidebarMenuCloseReason::Outside));
        assert_eq!(menu_key("Tab", false, false, 0, true, false, false, false, "", 3, None, None, false, 0), MenuKey::Close(SidebarMenuCloseReason::Outside));
        assert_eq!(menu_key("Tab", false, false, 0, true, false, false, false, "", 3, None, None, false, 1), MenuKey::Ignore);
        // Arrows walk the enabled items and wrap.
        assert_eq!(base("ArrowDown"), MenuKey::FocusItem(1));
        assert_eq!(base("ArrowUp"), MenuKey::FocusItem(2));
        assert_eq!(menu_key("ArrowDown", false, false, 0, true, false, false, false, "", 3, None, None, false, 0), MenuKey::FocusItem(0));
        assert_eq!(menu_key("ArrowUp", false, false, 0, true, false, false, false, "", 3, None, None, false, 0), MenuKey::FocusItem(2));
        assert_eq!(menu_key("ArrowUp", false, false, 0, true, false, false, false, "", 3, Some(2), None, false, 0), MenuKey::FocusItem(1));
        assert_eq!(base("Home"), MenuKey::FocusItem(0));
        assert_eq!(base("End"), MenuKey::FocusItem(2));
        assert_eq!(menu_key("ArrowDown", false, false, 0, true, false, false, false, "", 0, None, None, false, 0), MenuKey::Ignore);
        // A text field keeps its keys, but Up and Down leave the filter.
        assert_eq!(menu_key("a", false, false, 0, true, false, true, false, "", 3, None, Some("archive"), false, 0), MenuKey::Ignore);
        assert_eq!(
            menu_key("ArrowDown", false, false, 0, true, false, true, true, "", 3, None, None, false, 0),
            MenuKey::FocusItem(0)
        );
        // A letter activates its item, unless the body is custom.
        assert_eq!(base("A"), MenuKey::Ignore);
        assert_eq!(
            menu_key("a", false, false, 0, true, false, false, false, "", 3, None, Some("archive"), false, 0),
            MenuKey::Shortcut { id: "archive".into() }
        );
        assert_eq!(
            menu_key("a", false, false, 0, true, false, false, false, "", 3, None, Some("archive"), true, 0),
            MenuKey::Ignore
        );
        // A key on the page (focus fell to body) still reaches the items.
        assert_eq!(menu_key("ArrowDown", false, false, 0, false, true, false, false, "", 3, None, None, false, 0), MenuKey::FocusItem(0));
        // A key elsewhere is not ours.
        assert_eq!(menu_key("ArrowDown", false, false, 0, false, false, false, false, "", 3, None, None, false, 0), MenuKey::Ignore);
    }

    #[test]
    fn a_press_outside_closes_and_a_press_on_the_opener_swallows_its_click() {
        assert_eq!(menu_pointer_down(true, false, true, false), MenuPointerDown::Ignore);
        assert_eq!(menu_pointer_down(false, false, true, true), MenuPointerDown::Ignore);
        assert_eq!(menu_pointer_down(false, true, true, false), MenuPointerDown::CloseAndSwallow);
        assert_eq!(menu_pointer_down(false, true, false, false), MenuPointerDown::CloseOutside);
        assert_eq!(menu_pointer_down(false, false, true, false), MenuPointerDown::CloseOutside);
    }

    #[test]
    fn the_question_body() {
        let notes = vec!["This removes the checkout at /tmp/wt.".to_string()];
        let desktop = menu_question_parts("Remove worktree?", Some("/tmp/wt"), &notes, "Remove", false, "Cancel", false);
        assert_eq!(desktop.heading, "Remove worktree?");
        assert_eq!(desktop.heading_title.as_deref(), Some("/tmp/wt"));
        assert_eq!(desktop.notes.len(), 1);
        assert_eq!(desktop.confirm_label, "Remove");
        assert!(!desktop.confirm_disabled);
        assert_eq!(desktop.cancel.as_deref(), Some("Cancel"));
        assert!(desktop.cancel_autofocus);

        let phone = menu_question_parts("Remove worktree?", None, &notes, "Remove", true, "Cancel", true);
        assert_eq!(phone.cancel, None);
        assert!(!phone.cancel_autofocus);
        assert!(phone.confirm_disabled);
    }
}

// ---------------------------------------------------------------------------
// The events around a menu.

/// `swallowNextClickOn`: the opener was pressed while its menu was open, so that
/// press closed the menu — and its click must not open it again. Without this a
/// second click on ⋯ would close and reopen the menu instead of closing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClickSwallow {
    /// The listener is added in the capture phase, on the document, so it runs
    /// before the opener's own handler.
    pub capture: bool,
    /// It is removed on the first click, whatever it hit.
    pub stops_on_first_click: bool,
    /// …and at this point regardless, so a press that never became a click
    /// does not swallow a later one.
    pub timeout_ms: u64,
}

pub fn click_swallow() -> ClickSwallow {
    ClickSwallow { capture: true, stops_on_first_click: true, timeout_ms: SWALLOW_CLICK_MS }
}

/// Whether the swallowed click is prevented: only one that hit the opener or
/// something inside it.
pub fn click_is_swallowed(opener_contains_target: bool) -> bool {
    opener_contains_target
}

/// `activateOnEnter`: Enter activates the row — but not a keypress an IME is
/// composing (which is a confirmation, not an Enter), and not `keyCode` 229,
/// which some browsers report while composing.
pub fn enter_activates(key: &str, composing: bool, key_code: u32) -> bool {
    key == "Enter" && !composing && key_code != 229
}

/// `stopReactPropagation`: the portal is outside the sidebar in the page, but
/// React still bubbles its events to the components that rendered it — a click
/// on an item would reach the session row underneath and select it, so events
/// stop at the menu.
pub fn menu_stops_propagation() -> bool {
    true
}

#[cfg(test)]
mod event_tests {
    use super::*;

    #[test]
    fn the_swallowed_click() {
        let swallow = click_swallow();
        assert!(swallow.capture && swallow.stops_on_first_click);
        assert_eq!(swallow.timeout_ms, SWALLOW_CLICK_MS);
        assert!(click_is_swallowed(true));
        assert!(!click_is_swallowed(false));
    }

    #[test]
    fn enter_activates_a_row() {
        assert!(enter_activates("Enter", false, 13));
        // Composing: the Enter is the IME's confirmation.
        assert!(!enter_activates("Enter", true, 13));
        assert!(!enter_activates("Enter", false, 229));
        assert!(!enter_activates(" ", false, 32));
        assert!(menu_stops_propagation());
    }
}

#[cfg(test)]
mod sidebar_menu_depth_tests {
    use super::*;

    fn key(
        key: &str,
        target_inside: bool,
        target_on_page: bool,
        target_is_text_entry: bool,
        target_is_filter: bool,
        filter_query: &str,
        enabled_item_count: usize,
        target_item_index: Option<usize>,
        shortcut: Option<&str>,
        custom_body: bool,
        following_tabbables: usize,
    ) -> MenuKey {
        menu_key(
            key,
            false,
            false,
            0,
            target_inside,
            target_on_page,
            target_is_text_entry,
            target_is_filter,
            filter_query,
            enabled_item_count,
            target_item_index,
            shortcut,
            custom_body,
            following_tabbables,
        )
    }

    #[test]
    fn filter_counts_only_choices_and_keeps_structure() {
        let items = vec![
            SidebarMenuItem::choice("a", "Alpha", true),
            SidebarMenuItem::action("b", "Beta"),
            SidebarMenuItem::Separator { id: "s".into() },
            SidebarMenuItem::Header { id: "h".into(), label: "Header".into() },
            SidebarMenuItem::Custom { id: "c".into() },
            SidebarMenuItem::choice("d", "Delta", false),
        ];
        assert!(!sidebar_menu_has_filter(&items, Some(3)));
        assert!(sidebar_menu_has_filter(&items, Some(2)));
        assert_eq!(sidebar_menu_filter_min_choices(), 8);
        let filtered = filter_sidebar_menu_items(&items, "  alpha ");
        assert_eq!(
            filtered.iter().map(SidebarMenuItem::id).collect::<Vec<_>>(),
            vec!["a", "b", "s", "h", "c"]
        );
        assert_eq!(filter_sidebar_menu_items(&items, "").len(), items.len());
        assert!(filter_sidebar_menu_items(&items, "nomatch")
            .iter()
            .all(|item| !item.is_choice()));
    }

    #[test]
    fn text_entry_and_focusable_rules() {
        for kind in ["button", "checkbox", "RADIO", "file"] {
            assert!(!is_text_entry("INPUT", kind, false));
        }
        assert!(is_text_entry("INPUT", "text", false));
        assert!(is_text_entry("INPUT", "", false));
        assert!(is_text_entry("INPUT", "checkbox", true));
        assert!(is_text_entry("TEXTAREA", "checkbox", false));
        assert!(is_text_entry("SELECT", "", false));
        assert!(!is_text_entry("DIV", "", false));
        assert!(is_focusable(false, false, true));
        assert!(!is_focusable(true, false, true));
        assert!(!is_focusable(false, true, true));
        assert!(!is_focusable(false, false, false));
    }

    #[test]
    fn focus_return_and_initial_targets_pick_the_first_eligible_control() {
        assert_eq!(menu_focus_return_target(false, true, true, &[1]), MenuFocusReturn::None);
        assert_eq!(menu_focus_return_target(true, true, false, &[]), MenuFocusReturn::Opener);
        assert_eq!(menu_focus_return_target(true, false, false, &[1]), MenuFocusReturn::None);
        assert_eq!(menu_focus_return_target(true, false, true, &[4, 7]), MenuFocusReturn::RowControl(4));
        assert_eq!(menu_focus_return_target(true, false, true, &[]), MenuFocusReturn::None);
        assert!(refocus_opener_after_row_control(true, false));
        assert!(!refocus_opener_after_row_control(false, false));
        assert!(!refocus_opener_after_row_control(true, true));
        assert_eq!(initial_focus_target(&[2, 3], 4, 5), MenuFocusTarget::Marked(2));
        assert_eq!(initial_focus_target(&[], 4, 5), MenuFocusTarget::Item(0));
        assert_eq!(initial_focus_target(&[], 0, 5), MenuFocusTarget::Control(0));
        assert_eq!(initial_focus_target(&[], 0, 0), MenuFocusTarget::None);
        let marked = [
            MarkedControl { is_filter: true, focusable: true },
            MarkedControl { is_filter: false, focusable: false },
            MarkedControl { is_filter: false, focusable: true },
        ];
        assert_eq!(menu_body_focus_target(&marked, 4, 5), MenuFocusTarget::Marked(2));
        assert_eq!(menu_body_focus_target(&marked[..2], 4, 5), MenuFocusTarget::Item(0));
        assert!(tab_leaves_surface(0));
        assert!(!tab_leaves_surface(1));
    }

    #[test]
    fn trailing_aria_and_visibility_rules() {
        assert_eq!(
            menu_item_trailing(true, Some("why"), Some("note"), Some("x")),
            MenuItemTrailing::DisabledReason("why".into())
        );
        assert_eq!(
            menu_item_trailing(true, None, Some("note"), Some("x")),
            MenuItemTrailing::Note("note".into())
        );
        assert_eq!(
            menu_item_trailing(false, Some("why"), None, Some("x")),
            MenuItemTrailing::Shortcut("x".into())
        );
        assert_eq!(menu_item_trailing(false, None, None, None), MenuItemTrailing::Nothing);
        let aria = menu_item_aria(true, Some(true), true, Some("a"));
        assert_eq!(aria.role, "menuitemradio");
        assert_eq!(aria.checked, Some(true));
        assert!(aria.disabled);
        assert_eq!(aria.keyshortcuts, None);
        assert_eq!(aria.tab_index, -1);
        assert_eq!(menu_item_aria(false, None, false, None).role, "menuitem");
        assert_eq!(menu_item_class_name(true, true, true), "sidebar-menu-item is-choice is-danger is-checked");
        assert_eq!(menu_label_class_name(true, false), "sidebar-menu-label is-mono");
        assert_eq!(secondary_class_name(true), "sidebar-menu-secondary is-danger");
        assert!(menu_visible(true, true, false, true));
        assert!(menu_visible(true, true, true, false));
        assert!(!menu_visible(true, true, false, false));
        assert!(!menu_visible(false, true, true, true));
        assert_eq!(menu_activation(true, true), MenuActivation::Ignored);
        assert_eq!(menu_activation(false, true), MenuActivation::KeepOpen);
        assert_eq!(menu_activation(false, false), MenuActivation::CloseAfterSelect);
    }

    #[test]
    fn keyboard_state_machine_covers_filter_arrows_and_shortcuts() {
        assert_eq!(
            key("Escape", true, true, true, true, "left", 3, None, None, false, 1),
            MenuKey::ClearFilter
        );
        assert_eq!(
            key("Escape", true, true, true, true, "", 3, None, None, false, 1),
            MenuKey::Close(SidebarMenuCloseReason::Escape)
        );
        assert_eq!(
            key("Tab", false, true, false, false, "", 3, None, None, false, 5),
            MenuKey::Close(SidebarMenuCloseReason::Outside)
        );
        assert_eq!(
            key("Tab", true, true, false, false, "", 3, None, None, false, 5),
            MenuKey::Ignore
        );
        assert_eq!(
            key("Tab", true, true, false, false, "", 3, None, None, false, 0),
            MenuKey::Close(SidebarMenuCloseReason::Outside)
        );
        assert_eq!(
            key("ArrowDown", true, true, true, true, "q", 3, None, None, false, 1),
            MenuKey::FocusItem(0)
        );
        assert_eq!(
            key("ArrowDown", true, true, true, true, "q", 3, Some(2), None, false, 1),
            MenuKey::FocusItem(0)
        );
        assert_eq!(
            key("ArrowUp", true, true, true, true, "q", 3, None, None, false, 1),
            MenuKey::FocusItem(2)
        );
        assert_eq!(
            key("ArrowUp", true, true, false, false, "", 3, Some(0), None, false, 1),
            MenuKey::FocusItem(2)
        );
        assert_eq!(
            key("End", true, true, false, false, "", 3, None, None, false, 1),
            MenuKey::FocusItem(2)
        );
        assert_eq!(
            key("Home", true, true, false, false, "", 3, Some(1), None, false, 1),
            MenuKey::FocusItem(0)
        );
        assert_eq!(
            key("ArrowDown", true, true, false, false, "", 0, None, None, false, 1),
            MenuKey::Ignore
        );
        assert_eq!(
            key("a", true, true, true, false, "", 3, None, Some("id"), false, 1),
            MenuKey::Ignore
        );
        assert_eq!(
            key("a", false, true, false, false, "", 3, None, Some("id"), false, 1),
            MenuKey::Shortcut { id: "id".into() }
        );
        assert_eq!(
            key("a", true, true, false, false, "", 3, None, Some("id"), true, 1),
            MenuKey::Ignore
        );
        assert_eq!(
            key("a", false, false, false, false, "", 3, None, Some("id"), false, 1),
            MenuKey::Ignore
        );
        assert_eq!(
            key("Shift", true, true, false, false, "", 3, None, Some("id"), false, 1),
            MenuKey::Ignore
        );
    }

    #[test]
    fn pointer_and_question_parts_follow_sheet_rules() {
        assert_eq!(menu_pointer_down(true, true, true, false), MenuPointerDown::Ignore);
        assert_eq!(menu_pointer_down(false, true, true, true), MenuPointerDown::Ignore);
        assert_eq!(menu_pointer_down(false, true, true, false), MenuPointerDown::CloseAndSwallow);
        assert_eq!(menu_pointer_down(false, true, false, false), MenuPointerDown::CloseOutside);
        assert_eq!(menu_pointer_down(false, false, true, false), MenuPointerDown::CloseOutside);
        let desktop = menu_question_parts(
            "Delete?",
            Some("Delete project"),
            &["Note".into()],
            "Delete",
            true,
            "Cancel",
            false,
        );
        assert_eq!(desktop.cancel.as_deref(), Some("Cancel"));
        assert!(desktop.cancel_autofocus);
        assert_eq!(desktop.notes, vec!["Note".to_string()]);
        assert!(desktop.confirm_disabled);
        let sheet = menu_question_parts("Delete?", None, &[], "Delete", false, "Cancel", true);
        assert_eq!(sheet.cancel, None);
        assert!(!sheet.cancel_autofocus);
        assert_eq!(sheet.heading_title, None);
    }
}

// ── The floating sidebar menus (SessionSidebar.tsx menu kinds) ──────────

/// One floating menu: its kind, the archive project it belongs to (group
/// menu), and its anchor button rectangle.
#[derive(Debug, Clone, PartialEq)]
pub enum ArchiveMenu {
    Bar,
    Group(String),
    Row(String),
}

/// The one floating SidebarMenu that is open (`menu` in SessionSidebar.tsx):
/// at most one at a time across the whole sidebar — a normal session row
/// menu, a project group menu, the archive view's three kinds, and the
/// files Upload menu. Each carries its anchor rect recorded when its ⋯ /
/// trigger was clicked.
#[derive(Debug, Clone, PartialEq)]
pub enum ShellMenu {
    Row(String),
    Group(String),
    Archive(ArchiveMenu),
    Upload,
    /// The files tab's file/folder row menu: (path, is_dir, name).
    File(String, bool, String),
}

impl ShellMenu {
    /// The menu surface width (`menuWidth` in SessionSidebar.tsx): 208
    /// default, 264 for a project group, 280 for the archive bar, 248 for an
    /// archive project.
    pub fn width(&self) -> f32 {
        match self {
            ShellMenu::Group(_) => 264.0,
            ShellMenu::Archive(ArchiveMenu::Bar) => 280.0,
            ShellMenu::Archive(ArchiveMenu::Group(_)) => 248.0,
            ShellMenu::Row(_)
            | ShellMenu::Archive(ArchiveMenu::Row(_))
            | ShellMenu::Upload
            | ShellMenu::File(..) => DEFAULT_MENU_WIDTH,
        }
    }

    /// The opener button's anchor rect (x, y, w, h).
    pub fn anchor(&self, shell: &crate::app::Shell) -> (f32, f32, f32, f32) {
        match self {
            ShellMenu::Row(_) => shell.row_menu_anchor,
            ShellMenu::Group(_) => shell.group_menu_anchor,
            ShellMenu::Upload => shell.upload_menu_anchor,
            ShellMenu::File(..) => shell.file_menu_anchor,
            ShellMenu::Archive(ArchiveMenu::Bar) => shell.archive_menu_anchor,
            ShellMenu::Archive(ArchiveMenu::Group(_)) => shell.archive_group_menu_anchor,
            ShellMenu::Archive(ArchiveMenu::Row(_)) => shell.archived_menu_anchor,
        }
    }
}

/// The single sidebar menu that is open, in pi-web precedence: a normal row
/// menu, a group menu, then the archive menus (row, archive-group, bar),
/// then the files upload menu.
pub fn open_shell_menu(shell: &crate::app::Shell) -> Option<ShellMenu> {
    if let Some(path) = &shell.row_menu_path {
        return Some(ShellMenu::Row(path.clone()));
    }
    if let Some(key) = &shell.group_menu {
        return Some(ShellMenu::Group(key.clone()));
    }
    if let Some(menu) = open_archive_menu(shell) {
        return Some(ShellMenu::Archive(menu));
    }
    if shell.upload_menu_open {
        return Some(ShellMenu::Upload);
    }
    if let Some((path, is_dir, name)) = &shell.file_menu {
        return Some(ShellMenu::File(path.clone(), *is_dir, name.clone()));
    }
    None
}

/// Close every floating sidebar menu.
pub fn close_shell_menus(shell: &mut crate::app::Shell) {
    shell.row_menu_path = None;
    shell.group_menu = None;
    shell.archive_bar_menu = false;
    shell.archive_group_menu = None;
    shell.archived_menu = None;
    shell.upload_menu_open = false;
    shell.file_menu = None;
    shell.sidebar_menu_keys = Default::default();
    shell.pending_sidebar_action = None;
}

/// The metadata the open menu's actions need: which row context the row
/// menu was built for and the project of a group menu.
pub struct ShellMenuContext {
    pub row_context: crate::lib::sidebar_menus::SessionRowContext,
    pub group_project: Option<crate::lib::sidebar_menus::SidebarProject>,
}

/// Build the open floating sidebar menu's items from the shell state
/// (lib/sidebar_menus.rs: sessionMenuItems / groupMenuItems / archive menus /
/// uploadMenuItems / buildFileMenuItems).
pub fn build_shell_menu_items(
    shell: &crate::app::Shell,
    menu: &ShellMenu,
) -> (Vec<crate::lib::sidebar_menus::SidebarMenuEntry>, ShellMenuContext) {
    use crate::lib::sidebar_menus::{
        group_menu_items, session_menu_items, upload_menu_items, GroupMenuInput,
        SessionRowContext, SidebarFamilyStatus, SidebarMenuEntry, SidebarProject,
    };
    let t = crate::components::session_sidebar::archive_menu_t;
        // The items as the web's `lib/sidebar-menus.ts` builds them.
        let mut items: Vec<SidebarMenuEntry> = Vec::new();
        let mut row_context = SessionRowContext::All;
        let mut group_project: Option<SidebarProject> = None;
        if let ShellMenu::Row(path) = &menu {
            if let Some((name, row)) = shell.groups.iter().find_map(|(name, rows)| {
                rows.iter().find(|r| &r.path == path).map(|r| (name, r))
            }) {
                let row_id = row.id.clone();
                let pinned = shell.pinned_ids.contains(&row_id);
                row_context = if pinned { SessionRowContext::Pinned } else { SessionRowContext::All };
                let running = shell.session_is_running(&row.path, &row_id);
                let unread = crate::lib::running_poll::unread_ids().iter().any(|id| {
                    let id8: String = row_id.chars().take(8).collect();
                    id == &row_id || (!id8.is_empty() && id.starts_with(&id8))
                });
                let _ = name;
                let status = SidebarFamilyStatus { transient: false, unread, running };
                items = session_menu_items(row_context, status, &t);
            }
        }
        if let ShellMenu::Group(key) = &menu {
            let projects = crate::components::session_sidebar::project_list(shell);
            let current_cwd = shell.selected_path.clone();
            let tree_projects: Vec<crate::lib::session_tree::SidebarProject> = projects.iter().map(|p| {
                let current = shell.groups.iter().find(|(_, rows)| {
                    rows.first().map(|r| &r.cwd == &p.key).unwrap_or(false)
                }).map(|(_, rows)| rows.iter().any(|r| r.path == current_cwd)).unwrap_or(false);
                crate::lib::session_tree::SidebarProject {
                    key: p.key.clone(), root: p.root.clone(), name: p.name.clone(),
                    custom_name: p.custom_name.clone(), pinned: p.pinned, current,
                }
            }).collect();
            let project = projects.iter().find(|p| &p.key == key).cloned();
            if let Some(project) = project {
                let rows: Vec<_> = shell.groups.iter()
                    .find(|(_, rows)| rows.first().map(|r| &r.cwd == key).unwrap_or(false))
                    .map(|(_, rows)| rows.clone())
                    .unwrap_or_default();
                let now_ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64).unwrap_or(0);
                let older_cutoff = now_ms - 7 * 24 * 3600 * 1000;
                let live: Vec<_> = rows.iter().filter(|r| !r.hidden && !shell.is_archived(r)).collect();
                let older_count = live.iter().filter(|r| (r.modified_ms as i64) < older_cutoff).count();
                let all_count = live.len();
                let archived_count = rows.iter().filter(|r| shell.is_archived(r)).count();
                let deletable_count = rows.len();
                let expansion: Vec<(String, bool)> = shell.group_expansion.iter()
                    .map(|(k, v)| (k.clone(), *v)).collect();
                let input = GroupMenuInput {
                    project: project.clone(),
                    projects: projects.clone(),
                    group_expansion: expansion.clone(),
                    older_count,
                    all_count,
                    archived_count,
                    deletable_count,
                    file_manager_label: Some(crate::components::session_sidebar::file_manager_label()),
                };
                let up = crate::lib::session_tree::adjacent_project_move(
                    &tree_projects, key, crate::lib::session_tree::ProjectMoveDirection::Up);
                let down = crate::lib::session_tree::adjacent_project_move(
                    &tree_projects, key, crate::lib::session_tree::ProjectMoveDirection::Down);
                let tree_lookup: Vec<crate::lib::session_tree::SidebarProject> = tree_projects.clone();
                items = group_menu_items(&input, up.map(|m| crate::lib::sidebar_menus::ProjectMove {
                    anchor_key: m.anchor_key,
                    position: match m.position {
                        crate::lib::session_ui_state_shared::ProjectMovePosition::Before => crate::lib::sidebar_menus::ProjectMovePosition::Before,
                        crate::lib::session_ui_state_shared::ProjectMovePosition::After => crate::lib::sidebar_menus::ProjectMovePosition::After,
                    },
                }), down.map(|m| crate::lib::sidebar_menus::ProjectMove {
                    anchor_key: m.anchor_key,
                    position: match m.position {
                        crate::lib::session_ui_state_shared::ProjectMovePosition::Before => crate::lib::sidebar_menus::ProjectMovePosition::Before,
                        crate::lib::session_ui_state_shared::ProjectMovePosition::After => crate::lib::sidebar_menus::ProjectMovePosition::After,
                    },
                }), |p, exp| {
                    tree_lookup.iter().find(|tp| tp.key == p.key)
                        .map(|tp| crate::lib::session_tree::is_group_expanded(tp, exp))
                        .unwrap_or(p.pinned)
                }, &t);
                group_project = Some(project);
            }
        }
        if let ShellMenu::Archive(amenu) = &menu {
            let projects = crate::components::session_sidebar::archive_projects(shell);
            match amenu {
                ArchiveMenu::Bar => {
                    let collapsed = crate::components::session_sidebar::load_archive_collapsed(shell);
                    let group_count = projects.len();
                    let folded_count = projects.iter()
                        .filter(|p| collapsed.iter().any(|k| k == &p.key)).count();
                    let all_count: usize = projects.iter().map(|p| p.rows.len()).sum();
                    let cutoff = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as i64).unwrap_or(0) - 30 * 24 * 3600 * 1000;
                    let old_count: usize = projects.iter().flat_map(|p| p.rows.iter())
                        .filter(|r| (r.archived_at as i64) < cutoff).count();
                    let input = crate::lib::sidebar_menus::ArchiveMenuInput {
                        group_count, folded_count, all_count, old_count,
                    };
                    items = crate::lib::sidebar_menus::archive_menu_items(&input, &t);
                }
                ArchiveMenu::Group(key) => {
                    let count = projects.iter().find(|p| &p.key == key)
                        .map(|p| p.rows.len()).unwrap_or(0);
                    items = crate::lib::sidebar_menus::archive_group_menu_items(count, &t);
                }
                ArchiveMenu::Row(_) => {
                    let status = SidebarFamilyStatus::default();
                    items = session_menu_items(SessionRowContext::Archive, status, &t);
                }
            }
        }
        if matches!(menu, ShellMenu::Upload) {
            items = upload_menu_items(&t);
        }
        if let ShellMenu::File(_, is_dir, _) = &menu {
            let label = crate::components::session_sidebar::file_manager_label();
            items = crate::lib::sidebar_menus::file_menu_items(
                *is_dir, &t, true, Some(label.as_str()));
        }


    (items, ShellMenuContext { row_context, group_project })
}

/// Handle the keyboard for the open sidebar menu before any other widget in
/// the frame (the composer's input history, slash palette and the terminal
/// take Up/Down/Enter). Runs at the top of `ui()`, so arrows and a typed
/// shortcut letter reach the menu first; the renderer then draws with the
/// active item highlighted and consumes the returned action.
pub fn preempt_sidebar_menu_keys(shell: &mut crate::app::Shell, ui: &mut cpui::Ui<'_>) {
    let Some(menu) = open_shell_menu(shell) else { return };
    let (items, _) = build_shell_menu_items(shell, &menu);
    let menu_id = format!("{:?}", menu);
    if let Some(id) = shell.sidebar_menu_keys.update(ui, &menu_id, &items) {
        shell.pending_sidebar_action = Some((menu, id));
    }
}

/// Draw the open floating sidebar menu: its items (lib/sidebar_menus.rs), a
/// delete question when asked, and its item actions (SessionSidebar.tsx
/// `runSessionAction` / `groupMenuItems` actions / archive actions).
/// One entry for every sidebar popup: the row, project group, archive bar /
/// group / row, files upload and files row menus.
pub fn show_shell_menu(shell: &mut crate::app::Shell, ui: &mut cpui::Ui<'_>) {
        use crate::components::sidebar_menu::{
            close_shell_menus, open_shell_menu, place_sidebar_menu, ArchiveMenu,
            ShellMenu, SidebarMenuAnchor, SidebarMenuViewport, MENU_MARGIN,
        };
        use crate::lib::sidebar_menus::{
            group_menu_items, session_menu_items, upload_menu_items, GroupMenuInput,
            SessionRowContext, SidebarFamilyStatus, SidebarMenuEntry, SidebarProject,
        };
        let Some(menu) = open_shell_menu(shell) else {
            shell.sidebar_menu_keys = Default::default();
            shell.pending_sidebar_action = None;
            return;
        };
        let (vw, vh) = ui.window_size();
        // Close a row/group menu when its row/group is no longer on the page
        // (SessionSidebar.tsx: a visible row that left the tree takes its menu
        // with it).
        if let ShellMenu::Row(path) = &menu {
            let exists = shell.groups.iter().any(|(_, rows)| {
                rows.iter().any(|r| &r.path == path && !r.hidden && !shell.is_archived(r))
            });
            if !exists {
                close_shell_menus(shell);
                return;
            }
        }
        if let ShellMenu::Group(key) = &menu {
            let exists = shell.groups.iter().any(|(_, rows)| {
                rows.first().map(|r| &r.cwd == key).unwrap_or(false)
            });
            if shell.sidebar_panel == Some("归档") || !exists {
                close_shell_menus(shell);
                return;
            }
        }
        // The archive view's menus belong to the archive page only.
        if matches!(menu, ShellMenu::Archive(_)) && shell.sidebar_panel != Some("归档") {
            shell.archive_delete_confirm = None;
            close_shell_menus(shell);
            return;
        }
        // Escape closes any open sidebar menu.
        if ui.key_pressed(cpui::Key::Escape) {
            close_shell_menus(shell);
            shell.archive_delete_confirm = None;
            shell.session_rename = None;
            shell.session_delete_confirm = None;
            shell.group_rename = None;
            shell.group_delete_confirm = None;
            return;
        }
        let (ax, ay, aw, ah) = menu.anchor(shell);
        let t = crate::components::session_sidebar::archive_menu_t;

        let (all_items, ctx) = build_shell_menu_items(shell, &menu);
        let mut items = all_items.clone();
        let row_context = ctx.row_context;
        let group_project = ctx.group_project;
        // The delete question replaces a menu's body (askArchiveDelete /
        // askProjectDelete): heading, notes, Delete N / Cancel.
        let question = if let ShellMenu::Archive(a) = &menu {
            shell.archive_delete_confirm.clone().filter(|(scope, _)| match a {
                ArchiveMenu::Bar => scope == "old" || scope == "all",
                ArchiveMenu::Group(key) => scope == key,
                ArchiveMenu::Row(path) => scope == &format!("row:{path}"),
            })
        } else {
            None
        };
        let group_question = if let ShellMenu::Group(key) = &menu {
            if shell.group_delete_confirm.as_deref() == Some(key.as_str()) {
                Some(key.clone())
            } else { None }
        } else { None };

        let est_h: f32 = if question.is_some() || group_question.is_some() {
            112.0
        } else {
            // The filter field's row (36px) and the narrowed list stand above
            // the items when the menu has choices.
            let filtered = crate::lib::sidebar_menus::entries_have_filter(&items, None);
            let shown = if filtered {
                crate::lib::sidebar_menus::filter_menu_entries(&items, &shell.sidebar_menu_keys.filter)
            } else {
                items.clone()
            };
            crate::ui::sidebar_menu_height(&shown) + if filtered { 40.0 } else { 0.0 }
        };
        let width = menu.width();
        let (left, top) = place_sidebar_menu(
            SidebarMenuAnchor::Rect {
                left: ax, top: ay, right: ax + aw, bottom: ay + ah, align_end: true,
            },
            (width, est_h),
            SidebarMenuViewport { left: 0.0, top: 0.0, width: vw, height: vh },
            MENU_MARGIN,
        );
        // Click outside the menu closes it: a full-window transparent backdrop
        // below the floating panel takes the press.
        let (_, backdrop) = ui.column().absolute().left(0).top(0)
            .w(vw as i32).h(vh as i32).children_with_response(|_| {});
        if backdrop.clicked() {
            close_shell_menus(shell);
            shell.archive_delete_confirm = None;
            shell.session_rename = None;
            shell.session_delete_confirm = None;
            shell.group_rename = None;
            shell.group_delete_confirm = None;
            return;
        }
        // The keyboard action was recorded at the top of the frame by
        // `preempt_sidebar_menu_keys` (so the composer could not take the key).
        let keyboard_action = shell
            .pending_sidebar_action
            .take()
            .and_then(|(m, id)| if m == menu { Some(id) } else { None });
        let active_index = shell.sidebar_menu_keys.active;
        let mut action: Option<String> = keyboard_action;
        let mut confirm_done = false;
        let mut cancel_done = false;
        crate::ui::sidebar_menu_surface(ui, left, top, width, |ui| {
            if let Some((scope, count)) = &question {
                let section = if scope == "old" || scope == "all" { Some(scope.as_str()) } else { None };
                let projects = crate::components::session_sidebar::archive_projects(shell);
                let project_name = match &menu {
                    ShellMenu::Archive(ArchiveMenu::Group(key)) => projects.iter()
                        .find(|p| &p.key == key).map(|p| p.name.as_str()),
                    _ => None,
                };
                let q = archive_delete_question_text(
                    section, project_name, *count);
                let (confirmed, cancelled) = crate::ui::menu_question_answers(
                    ui, &q.0, &q.1, *count);
                if confirmed && *count > 0 { confirm_done = true; }
                if cancelled { cancel_done = true; }
            } else if let Some(key) = &group_question {
                let rows_len = shell.groups.iter()
                    .find(|(_, rows)| rows.first().map(|r| &r.cwd == key).unwrap_or(false))
                    .map(|(_, rows)| rows.len()).unwrap_or(0);
                let project = group_project.as_ref();
                let q = crate::lib::sidebar_menus::project_delete_question(
                    &SidebarProject {
                        key: project.map(|p| p.key.clone()).unwrap_or_else(|| key.clone()),
                        root: project.map(|p| p.root.clone()).unwrap_or_else(|| key.clone()),
                        name: project.map(|p| p.name.clone()).unwrap_or_else(|| key.clone()),
                        pinned: project.map(|p| p.pinned).unwrap_or(false),
                        custom_name: project.and_then(|p| p.custom_name.clone()),
                    },
                    &vec![String::new(); rows_len],
                    0,
                    &t,
                );
                let heading = crate::lib::lib_i18n_format::interpolate_message(
                    &q.heading,
                    &[("name", project.map(|p| p.name.as_str()).unwrap_or(key.as_str()))],
                );
                let (confirmed, cancelled) = crate::ui::menu_question_answers(
                    ui, &heading, &q.notes, q.count);
                if confirmed { confirm_done = true; }
                if cancelled { cancel_done = true; }
            } else {
                // The filter field (choices >= 8) stands above the list, as in
                // web SidebarMenuSurface; the list it narrows is what is drawn.
                let mut query = shell.sidebar_menu_keys.filter.clone();
                let shown = crate::ui::sidebar_menu_filter(
                    ui,
                    &items,
                    &mut query,
                    "筛选…",
                    "没有匹配项",
                );
                if query != shell.sidebar_menu_keys.filter {
                    shell.sidebar_menu_keys.filter = query;
                }
                if action.is_none() {
                    action = crate::ui::sidebar_menu_entries(ui, &shown, active_index);
                } else {
                    let _ = crate::ui::sidebar_menu_entries(ui, &shown, active_index);
                }
            }
        });
        if cancel_done {
            if question.is_some() { shell.archive_delete_confirm = None; }
            if group_question.is_some() { shell.group_delete_confirm = None; }
            if shell.session_delete_confirm.is_some() { shell.session_delete_confirm = None; }
            return;
        }
        if confirm_done {
            if let Some((scope, _)) = shell.archive_delete_confirm.take() {
                crate::components::session_sidebar::archive_delete(shell, &scope);
                close_shell_menus(shell);
                return;
            }
            if let Some(key) = group_question.clone() {
                let rows: Vec<_> = shell.groups.iter()
                    .find(|(_, rows)| rows.first().map(|r| r.cwd == key).unwrap_or(false))
                    .map(|(_, rows)| rows.iter().map(|r| r.path.clone()).collect())
                    .unwrap_or_default();
                for p in rows { let _ = std::fs::remove_file(&p); }
                shell.groups.retain(|(name, _)| name != &key);
                shell.group_delete_confirm = None;
                close_shell_menus(shell);
                return;
            }
        }
        if let Some(id) = action {
            if matches!(menu, ShellMenu::Upload) {
                match id.as_str() {
                    "upload-files" => { ui.show_file_dialog("upload-files", cpui::FileDialog::open_files()); }
                    "upload-folder" => { ui.show_file_dialog("upload-folder", cpui::FileDialog::open_folder()); }
                    _ => {}
                }
                close_shell_menus(shell);
                return;
            }
            run_shell_menu_action(shell, &menu, &id, row_context, group_project.as_ref());
        }
    
}

/// Run one item of the open floating sidebar menu.
fn run_shell_menu_action(
    shell: &mut crate::app::Shell,
    menu: &ShellMenu,
    id: &str,
    row_context: crate::lib::sidebar_menus::SessionRowContext,
    group_project: Option<&crate::lib::sidebar_menus::SidebarProject>,
) {
        use crate::components::sidebar_menu::{close_shell_menus, ArchiveMenu, ShellMenu};
        match menu {
            ShellMenu::Row(path) => {
                let (title, cwd, row_id) = shell.groups.iter().find_map(|(_, rows)| {
                    rows.iter().find(|r| &r.path == path)
                        .map(|r| (r.title.clone(), r.cwd.clone(), r.id.clone()))
                }).unwrap_or_else(|| (String::new(), String::new(), String::new()));
                match id {
                    "pin" | "unpin" => {
                        shell.pin_session(path);
                        close_shell_menus(shell);
                    }
                    "rename" => {
                        shell.session_rename = Some((path.clone(), title));
                        close_shell_menus(shell);
                    }
                    "fork" => match crate::lib::pi_rpc_events::fork_session_branch(path) {
                        Ok((p, _)) => {
                            let t = p.rsplit('/').next().unwrap_or(&p).to_string();
                            shell.file_notice = format!("已分叉：{t}");
                        }
                        Err(e) => shell.file_notice = e,
                    },
                    "mark-read" => {
                        crate::lib::running_poll::clear_unread(path);
                        close_shell_menus(shell);
                    }
                    "mark-unread" => {
                        crate::lib::running_poll::mark_unread(path);
                        close_shell_menus(shell);
                    }
                    "archive" => {
                        shell.archive_session(path);
                        close_shell_menus(shell);
                    }
                    "unarchive" => {
                        shell.unarchive_session(path);
                        close_shell_menus(shell);
                    }
                    "insert-into-chat" => {
                        let id = path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl")
                            .rsplit('_').next().unwrap_or("").to_string();
                        let ids: Vec<String> = shell.attached_refs.iter().map(|r| r.id.clone()).collect();
                        if crate::components::chat_input::can_add_session_reference(&ids, &id) {
                            shell.attached_refs.push(crate::lib::session_reference_target::SessionReferenceTarget {
                                id, title, cwd: Some(cwd), modified: None,
                            });
                        }
                        close_shell_menus(shell);
                    }
                    "open-new-tab" => {
                        shell.open_agent_tab(path);
                        close_shell_menus(shell);
                    }
                    "copy-id" => {
                        let sid = path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl")
                            .rsplit('_').next().unwrap_or("").to_string();
                        crate::clipboard::copy_text(sid);
                        close_shell_menus(shell);
                    }
                    "delete" => {
                        shell.session_delete_confirm = Some(path.clone());
                        shell.row_menu_path = Some(path.clone());
                    }
                    _ => { close_shell_menus(shell); }
                }
            }
            ShellMenu::Group(key) => {
                let Some(project) = group_project.cloned().or_else(|| {
                    crate::components::session_sidebar::project_list(shell)
                        .into_iter().find(|p| &p.key == key)
                }) else { close_shell_menus(shell); return };
                let all: Vec<String> = shell.groups.iter()
                    .filter_map(|(_, rows)| rows.first().map(|r| r.cwd.clone())).collect();
                match id {
                    "rename-save" => {
                        if let Some((k, name)) = shell.group_rename.take() {
                            let trimmed = name.trim().to_string();
                            if trimmed.is_empty() { shell.project_names.remove(&k); }
                            else { shell.project_names.insert(k, trimmed); }
                            shell.save_project_state();
                        }
                        close_shell_menus(shell);
                    }
                    "pin-project" => { shell.pin_project(&project.key); close_shell_menus(shell); }
                    "rename-project" => {
                        shell.group_rename = Some((project.key.clone(), project.name.clone()));
                        close_shell_menus(shell);
                    }
                    "reset-project-name" => {
                        shell.project_names.remove(&project.key);
                        shell.save_project_state();
                        close_shell_menus(shell);
                    }
                    "open-in-files" => {
                        if !project.key.is_empty() { shell.open_project(&project.key); }
                        shell.right_panel_open = true;
                        close_shell_menus(shell);
                    }
                    "open-new-tab" => { shell.open_agent_tab(""); close_shell_menus(shell); }
                    "open-in-file-manager" => {
                        if !project.key.is_empty() {
                            let _ = std::process::Command::new("xdg-open").arg(&project.key).spawn();
                        }
                        close_shell_menus(shell);
                    }
                    "move-up" | "move-down" => {
                        shell.move_project(&project.key, if id == "move-up" { -1 } else { 1 }, &all);
                        close_shell_menus(shell);
                    }
                    "collapse-others" | "expand-all" => {
                        let expand = id == "expand-all";
                        let this_name = shell.groups.iter()
                            .find(|(_, rows)| rows.first().map(|r| r.cwd == project.key).unwrap_or(false))
                            .map(|(name, _)| name.clone());
                        for (name, _) in shell.groups.clone() {
                            let v = if expand { true } else { Some(&name) == this_name.as_ref() };
                            shell.group_expansion.insert(name, v);
                        }
                        shell.persist_group_expansion();
                        close_shell_menus(shell);
                    }
                    "archive-older" | "archive-all" => {
                        let cutoff = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis() as i64).unwrap_or(0) - 7 * 24 * 3600 * 1000;
                        let rows: Vec<_> = shell.groups.iter()
                            .find(|(_, rows)| rows.first().map(|r| r.cwd == *key).unwrap_or(false))
                            .map(|(_, rows)| rows.clone()).unwrap_or_default();
                        let paths: Vec<String> = rows.iter().filter(|r| {
                            !r.hidden && !shell.is_archived(r)
                                && (id == "archive-all" || (r.modified_ms as i64) < cutoff)
                        }).map(|r| r.path.clone()).collect();
                        for path in paths { shell.archive_session(&path); }
                        close_shell_menus(shell);
                    }
                    "view-archived" => {
                        shell.sidebar_panel = Some("归档");
                        close_shell_menus(shell);
                    }
                    "delete-all" => {
                        shell.group_delete_confirm = Some(project.key.clone());
                        // keep the menu open showing the question
                    }
                    _ => { close_shell_menus(shell); }
                }
            }
            ShellMenu::Archive(ArchiveMenu::Bar) => match id {
                "collapse-all" | "expand-all" => {
                    let collapsed = crate::components::session_sidebar::load_archive_collapsed(shell);
                    let projects = crate::components::session_sidebar::archive_projects(shell);
                    let keys: Vec<String> = projects.iter().map(|p| p.key.clone()).collect();
                    let next = crate::components::session_sidebar::set_all_archive_groups_expanded(
                        &collapsed, &keys, id == "expand-all");
                    crate::components::session_sidebar::save_archive_collapsed(shell, &next);
                    close_shell_menus(shell);
                }
                "restore-all" => {
                    crate::components::session_sidebar::archive_restore(shell, "all");
                    close_shell_menus(shell);
                }
                "delete-old" | "delete-all" => {
                    let scope = if id == "delete-old" { "old" } else { "all" };
                    let projects = crate::components::session_sidebar::archive_projects(shell);
                    let cutoff = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as i64).unwrap_or(0) - 30 * 24 * 3600 * 1000;
                    let count = projects.iter().flat_map(|p| p.rows.iter()).filter(|r| {
                        if scope == "all" { true } else { (r.archived_at as i64) < cutoff }
                    }).count();
                    shell.archive_delete_confirm = Some((scope.to_string(), count));
                    shell.archive_bar_menu = true;
                }
                _ => { close_shell_menus(shell); }
            },
            ShellMenu::Archive(ArchiveMenu::Group(key)) => match id {
                "restore-all" => {
                    let projects = crate::components::session_sidebar::archive_projects(shell);
                    if let Some(p) = projects.iter().find(|p| &p.key == key) {
                        for r in &p.rows { shell.unarchive_session(&r.path); }
                    }
                    close_shell_menus(shell);
                }
                "delete-all" => {
                    let projects = crate::components::session_sidebar::archive_projects(shell);
                    let count = projects.iter().find(|p| &p.key == key).map(|p| p.rows.len()).unwrap_or(0);
                    shell.archive_delete_confirm = Some((key.clone(), count));
                    shell.archive_group_menu = Some(key.clone());
                }
                _ => { close_shell_menus(shell); }
            },
            ShellMenu::Archive(ArchiveMenu::Row(path)) => {
                let projects = crate::components::session_sidebar::archive_projects(shell);
                match id {
                    "unarchive" => { shell.unarchive_session(path); close_shell_menus(shell); }
                    "pin" => { shell.pin_session(path); close_shell_menus(shell); }
                    "rename" => {
                        let title = projects.iter().flat_map(|p| p.rows.iter())
                            .find(|r| &r.path == path).map(|r| r.title.clone()).unwrap_or_default();
                        shell.session_rename = Some((path.clone(), title));
                        close_shell_menus(shell);
                    }
                    "fork" => match crate::lib::pi_rpc_events::fork_session_branch(path) {
                        Ok((p, _)) => {
                            let t = p.rsplit('/').next().unwrap_or(&p).to_string();
                            shell.file_notice = format!("已分叉：{t}");
                            close_shell_menus(shell);
                        }
                        Err(e) => shell.file_notice = e,
                    },
                    "insert-into-chat" => {
                        let sid = path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl")
                            .rsplit('_').next().unwrap_or("").to_string();
                        let ids: Vec<String> = shell.attached_refs.iter().map(|r| r.id.clone()).collect();
                        if crate::components::chat_input::can_add_session_reference(&ids, &sid) {
                            let title = projects.iter().flat_map(|p| p.rows.iter())
                                .find(|r| &r.path == path).map(|r| r.title.clone()).unwrap_or_default();
                            let cwd = projects.iter().find(|p| p.rows.iter().any(|r| &r.path == path))
                                .map(|p| p.key.clone());
                            shell.attached_refs.push(crate::lib::session_reference_target::SessionReferenceTarget {
                                id: sid, title, cwd, modified: None,
                            });
                        }
                        close_shell_menus(shell);
                    }
                    "open-new-tab" => { shell.open_agent_tab(path); close_shell_menus(shell); }
                    "copy-id" => {
                        let sid = path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl")
                            .rsplit('_').next().unwrap_or("").to_string();
                        crate::clipboard::copy_text(sid);
                        close_shell_menus(shell);
                    }
                    "delete" => {
                        shell.archive_delete_confirm = Some((format!("row:{path}"), 1));
                        shell.archived_menu = Some(path.clone());
                    }
                    _ => { close_shell_menus(shell); }
                }
            }
            ShellMenu::Upload => {
                close_shell_menus(shell);
            }
            ShellMenu::File(path, is_dir, name) => {
                match id {
                    "mention" => {
                        let cwd = shell.files_cwd();
                        let rel = path.strip_prefix(&format!("{cwd}/")).unwrap_or(path).to_string();
                        shell.input.push_str(&format!("@{rel} "));
                    }
                    "copy-path" => crate::clipboard::copy_text(path.clone()),
                    "download" => {
                        let home = std::env::var("HOME").unwrap_or_default();
                        let dest = format!("{home}/Downloads/{name}");
                        match std::fs::copy(path, &dest) {
                            Ok(_) => shell.file_notice = format!("已下载到 {dest}"),
                            Err(e) => shell.file_notice = format!("下载失败：{e}"),
                        }
                    }
                    "reveal" => {
                        let parent = std::path::Path::new(path).parent()
                            .map(|p| p.to_string_lossy().into_owned())
                            .unwrap_or_else(|| path.clone());
                        let _ = std::process::Command::new("xdg-open").arg(parent).spawn();
                    }
                    "rename" => shell.file_rename = Some((path.clone(), name.clone())),
                    "new-folder" => {
                        shell.creating_folder = true;
                        shell.new_folder_name.clear();
                    }
                    "delete" => shell.file_delete_confirm = Some(path.clone()),
                    _ => {}
                }
                let _ = is_dir;
                close_shell_menus(shell);
            }
        }
    
}

/// The single archive menu that is open, in web precedence: a row menu, an
/// archive-group menu, then the bar's.
pub fn open_archive_menu(shell: &crate::app::Shell) -> Option<ArchiveMenu> {
    if let Some(path) = &shell.archived_menu {
        return Some(ArchiveMenu::Row(path.clone()));
    }
    if let Some(key) = &shell.archive_group_menu {
        return Some(ArchiveMenu::Group(key.clone()));
    }
    if shell.archive_bar_menu {
        return Some(ArchiveMenu::Bar);
    }
    None
}

/// The menu surface width (`menuWidth` in SessionSidebar.tsx): 208 default,
/// 248 for an archive project's menu, 280 for the bar's.
pub fn archive_menu_width(menu: &ArchiveMenu) -> f32 {
    match menu {
        ArchiveMenu::Bar => 280.0,
        ArchiveMenu::Group(_) => 248.0,
        ArchiveMenu::Row(_) => DEFAULT_MENU_WIDTH,
    }
}

/// Maps a `lib/sidebar-menus.ts` icon name to its CPUI drawing.
pub fn menu_icon_web(name: &str) -> Option<crate::icons::WebIcon> {
    use crate::icons::WebIcon;
    match name {
        "open-new-tab" => Some(WebIcon::External),
        "message" => Some(WebIcon::MessagePlus),
        "copy" => Some(WebIcon::Copy),
        "pin" => Some(WebIcon::Lock),
        "pin-off" => Some(WebIcon::Unlock),
        "pencil" => Some(WebIcon::Edit),
        "fork" => Some(WebIcon::Branch),
        "dot-outline" | "dot" => Some(WebIcon::Check),
        "archive" => Some(WebIcon::Archive),
        "restore" => Some(WebIcon::Restore),
        "trash" => Some(WebIcon::Trash),
        "folder" => Some(WebIcon::Folder),
        "folder-open" => Some(WebIcon::FolderOpen),
        "file" => Some(WebIcon::File),
        "chevron" => Some(WebIcon::ChevronRight),
        "chevron-up" => Some(WebIcon::ChevronUp),
        "chevron-down" => Some(WebIcon::ChevronDown),
        "mention" => Some(WebIcon::Mention),
        "download" => Some(WebIcon::Download),
        "folder-plus" => Some(WebIcon::FolderPlus),
        _ => None,
    }
}

/// The heading and notes of an archive delete question (`archiveDeleteQuestion`).
pub fn archive_delete_question_text(
    section: Option<&str>,
    project: Option<&str>,
    count: usize,
) -> (String, Vec<String>) {
    let t = crate::components::session_sidebar::archive_menu_t;
    let heading = match project {
        Some(_) => {
            let template = crate::lib::lib_i18n_messages_zh_cn::message("sidebar.deleteArchivedInProjectHeading")
                .unwrap_or("sidebar.deleteArchivedInProjectHeading");
            crate::lib::lib_i18n_format::interpolate_message(template, &[("name", project.unwrap_or(""))])
        }
        None => {
            let key = if section == Some("old") {
                "sidebar.deleteOldArchivedHeading"
            } else {
                "sidebar.deleteAllArchivedHeading"
            };
            t(key, None)
        }
    };
    let note = t("sidebar.deleteArchivedMessage", None);
    (heading, vec![note])
}

#[cfg(test)]
mod archive_menu_tests {
    use super::*;

    #[test]
    fn archive_menu_precedence_and_widths() {
        let mut shell = crate::app::Shell::default();
        assert_eq!(open_archive_menu(&shell), None);
        shell.archive_bar_menu = true;
        assert_eq!(open_archive_menu(&shell), Some(ArchiveMenu::Bar));
        shell.archive_group_menu = Some("/tmp".into());
        assert_eq!(open_archive_menu(&shell), Some(ArchiveMenu::Group("/tmp".into())));
        shell.archived_menu = Some("/tmp/a.jsonl".into());
        assert_eq!(open_archive_menu(&shell), Some(ArchiveMenu::Row("/tmp/a.jsonl".into())));
        assert_eq!(archive_menu_width(&ArchiveMenu::Bar), 280.0);
        assert_eq!(archive_menu_width(&ArchiveMenu::Group("/tmp".into())), 248.0);
        assert_eq!(archive_menu_width(&ArchiveMenu::Row("/tmp/a.jsonl".into())), 208.0);
    }

    #[test]
    fn archive_menu_icons_map_to_web_drawings() {
        assert_eq!(menu_icon_web("archive"), Some(crate::icons::WebIcon::Archive));
        assert_eq!(menu_icon_web("restore"), Some(crate::icons::WebIcon::Restore));
        assert_eq!(menu_icon_web("chevron"), Some(crate::icons::WebIcon::ChevronRight));
        assert_eq!(menu_icon_web("chevron-down"), Some(crate::icons::WebIcon::ChevronDown));
        assert_eq!(menu_icon_web("trash"), Some(crate::icons::WebIcon::Trash));
        assert_eq!(menu_icon_web("nope"), None);
    }

    #[test]
    fn shell_menu_widths_priorities_and_closing() {
        use super::*;
        let mut shell = crate::app::Shell::default();
        assert_eq!(open_shell_menu(&shell), None);
        shell.row_menu_path = Some("/a.jsonl".into());
        let m = open_shell_menu(&shell).unwrap();
        assert_eq!(m.width(), 208.0);
        // A group menu wins over archive menus but not over a row menu.
        shell.group_menu = Some("/tmp".into());
        assert_eq!(open_shell_menu(&shell), Some(ShellMenu::Row("/a.jsonl".into())));
        shell.row_menu_path = None;
        assert_eq!(open_shell_menu(&shell), Some(ShellMenu::Group("/tmp".into())));
        assert_eq!(open_shell_menu(&shell).unwrap().width(), 264.0);
        // Archive kinds: bar 280, archive group 248, archive row 208.
        shell.group_menu = None;
        shell.archive_bar_menu = true;
        assert_eq!(open_shell_menu(&shell).unwrap().width(), 280.0);
        shell.archive_group_menu = Some("/tmp".into());
        assert_eq!(open_shell_menu(&shell).unwrap().width(), 248.0);
        shell.archived_menu = Some("/a.jsonl".into());
        assert_eq!(open_shell_menu(&shell).unwrap().width(), 208.0);
        // The upload menu is last in precedence.
        shell.group_menu = None;
        shell.archive_bar_menu = false;
        shell.archive_group_menu = None;
        shell.archived_menu = None;
        shell.upload_menu_open = true;
        assert_eq!(open_shell_menu(&shell), Some(ShellMenu::Upload));
        assert_eq!(open_shell_menu(&shell).unwrap().width(), 208.0);
        close_shell_menus(&mut shell);
        assert_eq!(open_shell_menu(&shell), None);
    }

    #[test]
    fn archive_delete_question_headings() {
        let (heading, notes) = archive_delete_question_text(None, None, 52);
        assert_eq!(heading, "删除全部已归档会话");
        assert_eq!(notes, vec!["它们的子代理会话也会删除，且无法撤销。"]);
        let (heading, _) = archive_delete_question_text(Some("old"), None, 0);
        assert_eq!(heading, "删除 30 天前归档的会话");
        let (heading, _) = archive_delete_question_text(None, Some("tmp"), 3);
        assert_eq!(heading, "删除 tmp 的已归档会话");
    }
}
