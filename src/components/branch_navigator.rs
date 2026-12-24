//! Translated from pi-web components/BranchNavigator.tsx, function by function:
//! `buildActivePath` (an explicit stack, not recursion), `isMessageEntry`,
//! `compressChain` (the skipped count, the first preview, the label entry and
//! every id the row stands for), `rowEntryLabels`, `selectTopLevelBranches`,
//! `getLabel` (cut at 40 code points, `[assistant]` for a blank assistant
//! message, else the entry type), `hasSessionBranches`, `TreeNodeView`'s
//! decisions (active/on-path colours, the role badge's two looks, the skipped
//! marker, the label list and its tooltip), and the panel's inline/dropdown
//! geometry, the locked notice, the three no-branch reasons and the chevron.
//!
//! TODO(untranslated): the React tree (`useState`/`useMemo`/`useCallback`,
//! `useEffect` with `ResizeObserver`, the inline `<button>` and the two `<svg>`
//! icons, the `onMouseEnter`/`onMouseLeave` colour swap) — DOM and elements;
//! the geometry, decisions and text they carry are below.
//!
//! `SessionTreeNode`, `SessionEntry` and `BranchPreview` (lib/types.ts) and
//! `EntryLabels` (lib/entry-labels.ts) are not in `src/lib`; the shapes they
//! need are declared here for integration to move to `src/lib/types.rs`.

pub const MODULE: &str = "components/BranchNavigator.tsx";

pub const BRANCH_ROW_HEIGHT: f32 = 24.0;
pub const BRANCH_GUTTER_WIDTH: f32 = 16.0;
pub const BRANCH_DOT_SIZE: f32 = 7.0;
pub const BRANCH_FONT_SIZE: f32 = 11.0;
/// The connector's vertical line and the horizontal one to the dot.
pub const BRANCH_LINE_LEFT: f32 = 7.0;
pub const BRANCH_LINE_WIDTH: f32 = 1.0;
pub const BRANCH_LINE_LENGTH: f32 = 9.0;
pub const BRANCH_DOT_MARGIN_RIGHT: f32 = 6.0;
pub const BRANCH_DOT_TRANSITION: &str = "background 0.12s";
pub const BRANCH_BORDER: &str = "var(--border)";
pub const BRANCH_ACTIVE_COLOR: &str = "var(--accent)";
pub const BRANCH_ON_PATH_COLOR: &str = "var(--text-muted)";
pub const BRANCH_DOT_BORDER: &str = "1px solid var(--text-dim)";
pub const BRANCH_LABEL_COLOR_ACTIVE: &str = "var(--text)";
pub const BRANCH_LABEL_COLOR_ON_PATH: &str = "var(--text-muted)";
pub const BRANCH_LABEL_COLOR: &str = "var(--text-dim)";
pub const BRANCH_LABEL_WEIGHT_ACTIVE: u32 = 500;
pub const BRANCH_LABEL_WEIGHT: u32 = 400;

/// The role badge: 9px monospace in `lineHeight: 16px`, a 3px radius and
/// `0 4px` padding.
pub const BADGE_FONT_SIZE: f32 = 9.0;
pub const BADGE_FONT_FAMILY: &str = "var(--font-mono)";
pub const BADGE_RADIUS: f32 = 3.0;
pub const BADGE_PADDING: (f32, f32) = (0.0, 4.0);
pub const BADGE_MARGIN_RIGHT: f32 = 5.0;
pub const BADGE_LINE_HEIGHT: &str = "16px";
pub const BADGE_USER_COLOR: &str = "var(--accent)";
pub const BADGE_USER_BACKGROUND: &str = "rgba(37,99,235,0.08)";
pub const BADGE_USER_BORDER: &str = "rgba(37,99,235,0.2)";
pub const BADGE_ASSISTANT_COLOR: &str = "var(--text-dim)";
pub const BADGE_ASSISTANT_BACKGROUND: &str = "var(--bg-hover)";
pub const BADGE_ASSISTANT_BORDER: &str = "var(--border)";
pub const BADGE_USER_TEXT: &str = "U";
pub const BADGE_ASSISTANT_TEXT: &str = "A";

/// The skipped marker: `+{skipped}` at 10px.
pub const SKIPPED_FONT_SIZE: f32 = 10.0;
pub const SKIPPED_MARGIN_RIGHT: f32 = 5.0;
/// The label cut: 40 code points.
pub const LABEL_MAX_CHARS: usize = 40;

/// pi's entry labels on a row: 11px, `maxWidth: 50%`, a 10px icon and `·`
/// between them.
pub const LABELS_FONT_SIZE: f32 = 11.0;
pub const LABELS_MAX_WIDTH: &str = "50%";
pub const LABELS_GAP: f32 = 3.0;
pub const LABELS_MARGIN_RIGHT: f32 = 6.0;
pub const LABELS_ICON_SIZE: f32 = 10.0;
pub const LABELS_SEPARATOR: &str = " · ";

/// The branch icon: a trunk with a branch off it.
pub const BRANCH_ICON_SIZE: f32 = 12.0;
pub const BRANCH_ICON_VIEW_BOX: [f32; 4] = [0.0, 0.0, 24.0, 24.0];
pub const BRANCH_ICON_STROKE: f32 = 2.0;
pub const BRANCH_ICON_TRUNK: (f32, f32, f32, f32) = (6.0, 3.0, 6.0, 15.0);
pub const BRANCH_ICON_TOP_CIRCLE: (f32, f32, f32) = (18.0, 6.0, 3.0);
pub const BRANCH_ICON_BOTTOM_CIRCLE: (f32, f32, f32) = (6.0, 18.0, 3.0);
pub const BRANCH_ICON_CURVE: &str = "M18 9a9 9 0 0 1-9 9";

/// The chevron: 10px, `marginLeft: 2`, turning 180° when open.
pub const CHEVRON_SIZE: f32 = 10.0;
pub const CHEVRON_VIEW_BOX: [f32; 4] = [0.0, 0.0, 10.0, 10.0];
pub const CHEVRON_STROKE: f32 = 1.6;
pub const CHEVRON_MARGIN_LEFT: f32 = 2.0;
pub const CHEVRON_POINTS: &str = "2 3.5 5 6.5 8 3.5";
pub const CHEVRON_OPEN_TRANSFORM: &str = "rotate(180deg)";
pub const CHEVRON_CLOSED_TRANSFORM: &str = "none";
pub const CHEVRON_TRANSITION: &str = "transform 0.15s";

/// The inline trigger and its dropdown.
pub const INLINE_BUTTON_GAP: f32 = 6.0;
pub const INLINE_BUTTON_PADDING: (f32, f32) = (0.0, 12.0);
pub const INLINE_BUTTON_BORDER_RIGHT: &str = "1px solid var(--border)";
pub const INLINE_BUTTON_OPEN_BACKGROUND: &str = "var(--bg-selected)";
pub const INLINE_BUTTON_OPEN_BORDER_TOP: &str = "2px solid var(--accent)";
pub const INLINE_BUTTON_BORDER_TOP: &str = "2px solid transparent";
pub const INLINE_BUTTON_COLOR_OPEN: &str = "var(--text)";
pub const INLINE_BUTTON_COLOR: &str = "var(--text-muted)";
pub const INLINE_BUTTON_FONT_SIZE: f32 = 11.0;
pub const DROPDOWN_BACKGROUND: &str = "var(--bg-panel)";
pub const DROPDOWN_BORDER_BOTTOM: &str = "1px solid var(--border)";
pub const DROPDOWN_Z_INDEX: i32 = 500;
/// The tree's box: `4px 12px 8px 12px`, at most 260px tall and scrolling.
pub const TREE_PADDING: (f32, f32, f32, f32) = (4.0, 12.0, 8.0, 12.0);
pub const TREE_MAX_HEIGHT: f32 = 260.0;

/// The block layout's header and overlay.
pub const HEADER_GAP: f32 = 6.0;
pub const HEADER_PADDING: (f32, f32) = (5.0, 12.0);
pub const HEADER_FONT_SIZE: f32 = 11.0;
pub const PANEL_BORDER_BOTTOM: &str = "1px solid var(--border)";
pub const PANEL_BACKGROUND: &str = "var(--bg)";
pub const PANEL_SHADOW: &str = "0 4px 12px rgba(0,0,0,0.1)";
pub const PANEL_Z_INDEX: i32 = 100;
/// The locked notice and the empty message.
pub const LOCKED_NOTICE_PADDING: (f32, f32) = (2.0, 0.0);
pub const LOCKED_NOTICE_FONT_SIZE: f32 = 11.0;
pub const LOCKED_NOTICE_COLOR: &str = "var(--text-dim)";
pub const EMPTY_PADDING: (f32, f32) = (10.0, 16.0);
pub const EMPTY_FONT_SIZE: f32 = 12.0;
pub const EMPTY_COLOR: &str = "var(--text-muted)";
pub const ITALIC: &str = "italic";

/// `BranchPreview` (lib/types.ts).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchPreview {
    pub role: Option<String>,
    pub text: String,
}

/// The part of `SessionEntry` (`@earendil-works/pi-coding-agent`) the panel
/// reads: the type, the message's role and its content blocks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEntry {
    pub id: String,
    /// The entry's `type`: "message", "label", "usage", …
    pub entry_type: String,
    pub message: Option<EntryMessage>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryMessage {
    pub role: String,
    pub content: EntryContent,
}

/// `AgentMessage["content"]`: a string, or blocks whose `type === "text"` carry
/// the `text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryContent {
    Text(String),
    Blocks(Vec<ContentBlock>),
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentBlock {
    pub block_type: String,
    pub text: Option<String>,
}

/// `SessionTreeNode`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SessionTreeNode {
    pub entry: SessionEntry,
    pub children: Vec<SessionTreeNode>,
    pub label: Option<String>,
    pub compressed_entry_ids: Option<Vec<String>>,
    pub branch_preview: Option<BranchPreview>,
}

impl Default for SessionEntry {
    fn default() -> Self {
        Self {
            id: String::new(),
            entry_type: String::new(),
            message: None,
        }
    }
}

/// `EntryLabels`: `Record<string, string>`.
pub type EntryLabels = Vec<(String, String)>;

fn label_of(labels: &EntryLabels, id: &str) -> Option<String> {
    labels
        .iter()
        .find(|(key, _)| key == id)
        .map(|(_, label)| label.clone())
}

/// A tree node with no children and no metadata: a leaf.
pub fn leaf(id: &str, entry_type: &str) -> SessionTreeNode {
    SessionTreeNode {
        entry: SessionEntry {
            id: id.to_string(),
            entry_type: entry_type.to_string(),
            message: None,
        },
        children: Vec::new(),
        label: None,
        compressed_entry_ids: None,
        branch_preview: None,
    }
}

/// A `message` entry whose content is a string.
pub fn message_entry(id: &str, role: &str, text: &str) -> SessionTreeNode {
    SessionTreeNode {
        entry: SessionEntry {
            id: id.to_string(),
            entry_type: "message".into(),
            message: Some(EntryMessage {
                role: role.to_string(),
                content: EntryContent::Text(text.to_string()),
            }),
        },
        ..leaf(id, "message")
    }
}

/// A `message` entry whose content is text blocks.
pub fn blocks_entry(id: &str, role: &str, texts: &[&str]) -> SessionTreeNode {
    SessionTreeNode {
        entry: SessionEntry {
            id: id.to_string(),
            entry_type: "message".into(),
            message: Some(EntryMessage {
                role: role.to_string(),
                content: EntryContent::Blocks(
                    texts
                        .iter()
                        .map(|text| ContentBlock {
                            block_type: "text".into(),
                            text: Some(text.to_string()),
                        })
                        .collect(),
                ),
            }),
        },
        ..leaf(id, "message")
    }
}

/// `buildActivePath`: the ids on the path from a root to `target`, found with an
/// explicit stack because a linear session is a chain as deep as its entry
/// count.
pub fn build_active_path(nodes: &[SessionTreeNode], target_id: Option<&str>) -> Vec<String> {
    let Some(target) = target_id else {
        return Vec::new();
    };
    let mut stack: Vec<(&SessionTreeNode, Vec<String>)> = nodes
        .iter()
        .map(|node| (node, vec![node.entry.id.clone()]))
        .collect();
    while let Some((node, path)) = stack.pop() {
        let compressed_hit = node
            .compressed_entry_ids
            .as_ref()
            .is_some_and(|ids| ids.iter().any(|id| id == target));
        if node.entry.id == target || compressed_hit {
            return path;
        }
        for child in &node.children {
            let mut next = path.clone();
            next.push(child.entry.id.clone());
            stack.push((child, next));
        }
    }
    Vec::new()
}

/// `isMessageEntry`: a message entry that is not a system message (a system
/// message holds the prompt, not a turn, so it never labels a branch).
pub fn is_message_entry(entry: &SessionEntry) -> bool {
    entry.entry_type == "message"
        && entry
            .message
            .as_ref()
            .is_some_and(|message| message.role != "system")
}

/// `compressChain`'s result.
#[derive(Clone, Debug, PartialEq)]
pub struct CompressedChain {
    pub node: SessionTreeNode,
    pub skipped: usize,
    pub branch_preview: Option<BranchPreview>,
    pub label_entry: SessionEntry,
    pub entry_ids: Vec<String>,
}

/// `compressChain`: a visible linear chain compressed into its first branching
/// or leaf node, the server's compressed ids counted as skipped, and every id
/// the row stands for in order.
pub fn compress_chain(node: &SessionTreeNode) -> CompressedChain {
    let mut current = node.clone();
    let mut branch_preview = current.branch_preview.clone();
    let mut label_entry: Option<SessionEntry> = if is_message_entry(&current.entry) {
        Some(current.entry.clone())
    } else {
        None
    };
    let mut skipped = current
        .compressed_entry_ids
        .as_ref()
        .map(Vec::len)
        .unwrap_or(0);
    let mut entry_ids: Vec<String> = current
        .compressed_entry_ids
        .clone()
        .unwrap_or_default()
        .into_iter()
        .chain(std::iter::once(current.entry.id.clone()))
        .collect();
    while current.children.len() == 1 {
        current = current.children[0].clone();
        if branch_preview.is_none() {
            branch_preview = current.branch_preview.clone();
        }
        if label_entry.is_none() && is_message_entry(&current.entry) {
            label_entry = Some(current.entry.clone());
        }
        skipped += 1 + current
            .compressed_entry_ids
            .as_ref()
            .map(Vec::len)
            .unwrap_or(0);
        entry_ids.extend(current.compressed_entry_ids.clone().unwrap_or_default());
        entry_ids.push(current.entry.id.clone());
    }
    CompressedChain {
        label_entry: label_entry.unwrap_or_else(|| current.entry.clone()),
        node: current,
        skipped,
        branch_preview,
        entry_ids,
    }
}

/// `rowEntryLabels`: a row's labels in the entries' order; a missing label is
/// skipped and an empty one is skipped too (the source's `if (label)`).
pub fn row_entry_labels(entry_ids: &[String], labels: Option<&EntryLabels>) -> Vec<String> {
    let Some(labels) = labels else {
        return Vec::new();
    };
    entry_ids
        .iter()
        .filter_map(|entry_id| label_of(labels, entry_id))
        .filter(|label| !label.is_empty())
        .collect()
}

/// The label list's `title`: one `chat.entryLabel` line per label.
pub fn labels_title(
    labels: &[String],
    t_params: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    labels
        .iter()
        .map(|label| t_params("chat.entryLabel", &[("label", label)]))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The label list's text: ` · ` between them.
pub fn labels_text(labels: &[String]) -> String {
    labels.join(LABELS_SEPARATOR)
}

/// `selectTopLevelBranches`: with several roots the roots are the branches;
/// otherwise the children of the first branching node.
pub fn select_top_level_branches(tree: &[SessionTreeNode]) -> Vec<SessionTreeNode> {
    if tree.len() > 1 {
        return tree.to_vec();
    }
    let Some(first) = tree.first() else {
        return Vec::new();
    };
    let first = compress_chain(first).node;
    if first.children.len() > 1 {
        first.children
    } else {
        Vec::new()
    }
}

/// `getLabel`: the message's text (blocks joined by a space), cut at 40 code
/// points with `…`; `[assistant]` for a blank assistant message; else the entry
/// type.
pub fn get_label(entry: &SessionEntry) -> String {
    if entry.entry_type == "message" && is_message_entry(entry) {
        if let Some(message) = &entry.message {
            let mut text = match &message.content {
                EntryContent::Text(text) => text.clone(),
                EntryContent::Blocks(blocks) => blocks
                    .iter()
                    .filter(|block| block.block_type == "text")
                    .filter_map(|block| block.text.clone())
                    .collect::<Vec<_>>()
                    .join(" "),
                EntryContent::Other => String::new(),
            };
            // Cut by code points: a cut through an emoji would show half of it.
            let points: Vec<char> = text.chars().collect();
            if points.len() > LABEL_MAX_CHARS {
                text = format!("{}…", points[..LABEL_MAX_CHARS].iter().collect::<String>());
            }
            if !text.is_empty() {
                return text;
            }
            if message.role == "assistant" {
                return "[assistant]".to_string();
            }
        }
    }
    entry.entry_type.clone()
}

/// `hasSessionBranches`: any node with more than one child, or several roots.
pub fn has_session_branches(nodes: &[SessionTreeNode]) -> bool {
    // Sessions branched from the very first message have multiple root nodes.
    if nodes.len() > 1 {
        return true;
    }
    let mut stack: Vec<&SessionTreeNode> = nodes.iter().collect();
    while let Some(node) = stack.pop() {
        if node.children.len() > 1 {
            return true;
        }
        for child in &node.children {
            stack.push(child);
        }
    }
    false
}

/// A row as `TreeNodeView` decides it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchRow {
    pub id: String,
    pub label: String,
    pub active: bool,
    pub on_path: bool,
    pub skipped: usize,
    pub entry_labels: Vec<String>,
    pub role: Option<RowRole>,
    pub dot_background: &'static str,
    pub dot_border: &'static str,
    pub label_color: &'static str,
    pub label_weight: u32,
    pub cursor: &'static str,
    /// The children's `parentLines`, one bool per depth.
    pub parent_lines: Vec<bool>,
    pub is_last: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowRole {
    User,
    Assistant,
}

impl RowRole {
    pub fn text(self) -> &'static str {
        match self {
            Self::User => BADGE_USER_TEXT,
            Self::Assistant => BADGE_ASSISTANT_TEXT,
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Self::User => BADGE_USER_COLOR,
            Self::Assistant => BADGE_ASSISTANT_COLOR,
        }
    }

    pub fn background(self) -> &'static str {
        match self {
            Self::User => BADGE_USER_BACKGROUND,
            Self::Assistant => BADGE_ASSISTANT_BACKGROUND,
        }
    }

    pub fn border(self) -> &'static str {
        match self {
            Self::User => BADGE_USER_BORDER,
            Self::Assistant => BADGE_ASSISTANT_BORDER,
        }
    }
}

/// The role the badge shows: the preview's role, else the label entry's own —
/// and only for a message entry.
pub fn row_role(preview: Option<&BranchPreview>, label_entry: &SessionEntry) -> Option<RowRole> {
    match preview {
        Some(preview) => match preview.role.as_deref() {
            Some("user") => Some(RowRole::User),
            Some("assistant") => Some(RowRole::Assistant),
            _ => None,
        },
        None => {
            if !is_message_entry(label_entry) {
                return None;
            }
            match label_entry
                .message
                .as_ref()
                .map(|message| message.role.as_str())
            {
                Some("user") => Some(RowRole::User),
                Some("assistant") => Some(RowRole::Assistant),
                _ => None,
            }
        }
    }
}

/// `TreeNodeView`'s body for one node.
pub fn branch_row(
    node: &SessionTreeNode,
    active_path_ids: &[String],
    is_last: bool,
    parent_lines: &[bool],
    selectable: bool,
    labels: Option<&EntryLabels>,
) -> BranchRow {
    let chain = compress_chain(node);
    let entry_labels = row_entry_labels(&chain.entry_ids, labels);
    let is_active = active_path_ids.iter().any(|id| *id == chain.node.entry.id);
    let is_on_path = active_path_ids.iter().any(|id| *id == node.entry.id)
        || active_path_ids.iter().any(|id| *id == chain.node.entry.id);
    let label = chain
        .branch_preview
        .as_ref()
        .map(|preview| preview.text.clone())
        .unwrap_or_else(|| get_label(&chain.label_entry));
    let role = row_role(chain.branch_preview.as_ref(), &chain.label_entry);
    BranchRow {
        id: chain.node.entry.id.clone(),
        label,
        active: is_active,
        on_path: is_on_path,
        skipped: chain.skipped,
        entry_labels,
        role,
        dot_background: if is_active {
            BRANCH_ACTIVE_COLOR
        } else if is_on_path {
            BRANCH_ON_PATH_COLOR
        } else {
            BRANCH_BORDER
        },
        dot_border: if is_active { "none" } else { BRANCH_DOT_BORDER },
        label_color: if is_active {
            BRANCH_LABEL_COLOR_ACTIVE
        } else if is_on_path {
            BRANCH_LABEL_COLOR_ON_PATH
        } else {
            BRANCH_LABEL_COLOR
        },
        label_weight: if is_active {
            BRANCH_LABEL_WEIGHT_ACTIVE
        } else {
            BRANCH_LABEL_WEIGHT
        },
        cursor: if selectable { "pointer" } else { "default" },
        parent_lines: parent_lines.to_vec(),
        is_last,
    }
}

/// A node's whole subtree as rows: the source renders each child with
/// `parentLines: [...parentLines, !isLast]`, and the top row's `isLast` comes
/// from the panel's own list.
pub fn branch_rows(
    node: &SessionTreeNode,
    active_path_ids: &[String],
    is_last: bool,
    parent_lines: &[bool],
    selectable: bool,
    labels: Option<&EntryLabels>,
) -> Vec<BranchRow> {
    let mut rows = Vec::new();
    collect_rows(
        node,
        active_path_ids,
        is_last,
        parent_lines,
        selectable,
        labels,
        &mut rows,
    );
    rows
}

fn collect_rows(
    node: &SessionTreeNode,
    active_path_ids: &[String],
    is_last: bool,
    parent_lines: &[bool],
    selectable: bool,
    labels: Option<&EntryLabels>,
    rows: &mut Vec<BranchRow>,
) {
    // The children are the compressed node's; each is rendered as its own node,
    // as the source passes the raw child.
    let chain = compress_chain(node);
    rows.push(branch_row(
        node,
        active_path_ids,
        is_last,
        parent_lines,
        selectable,
        labels,
    ));
    let child_count = chain.node.children.len();
    for (index, child) in chain.node.children.iter().enumerate() {
        let mut next = parent_lines.to_vec();
        next.push(!is_last);
        collect_rows(
            child,
            active_path_ids,
            index == child_count - 1,
            &next,
            selectable,
            labels,
            rows,
        );
    }
}

/// The panel's inline dropdown position: `top: rect.bottom`, `left: rect.left`,
/// `width: rect.width`.
pub fn dropdown_position(rect: (f64, f64, f64, f64)) -> (f64, f64, f64) {
    let (_x, _y, width, height) = rect;
    (rect.1 + height, rect.0, width)
}

/// The inline trigger's colours: hover always reads `--text`; leaving restores
/// the open/closed colour.
pub fn inline_trigger_color(open: bool) -> &'static str {
    if open {
        INLINE_BUTTON_COLOR_OPEN
    } else {
        INLINE_BUTTON_COLOR
    }
}

/// The inline trigger's `display`: `none` while another control supplies the
/// trigger.
pub fn inline_button_display(hide_inline_button: bool) -> &'static str {
    if hide_inline_button {
        "none"
    } else {
        "flex"
    }
}

/// The branch icon's colour: the accent while there is content, else dim.
pub fn branch_icon_color(has_content: bool) -> &'static str {
    if has_content {
        "var(--accent)"
    } else {
        "var(--text-dim)"
    }
}

/// The chevron's transform.
pub fn chevron_transform(open: bool) -> &'static str {
    if open {
        CHEVRON_OPEN_TRANSFORM
    } else {
        CHEVRON_CLOSED_TRANSFORM
    }
}

/// `noBranchReason`: no session, else no branches, else none.
pub fn no_branch_reason(
    has_session: bool,
    tree: &[SessionTreeNode],
    t: &dyn Fn(&str) -> String,
) -> Option<String> {
    if !has_session {
        Some(t("i18n.noActiveSession"))
    } else if !has_session_branches(tree) {
        Some(t("i18n.noBranches"))
    } else {
        None
    }
}

/// The empty message of the block layout: the reason, else the no-branches word.
pub fn empty_message(reason: Option<String>, t: &dyn Fn(&str) -> String) -> String {
    reason.unwrap_or_else(|| t("i18n.noBranches"))
}

/// Whether the panel has rows to show.
pub fn has_content(reason: Option<&String>, top_level: &[SessionTreeNode]) -> bool {
    reason.is_none() && !top_level.is_empty()
}

/// The locked notice's word.
pub fn locked_notice(t: &dyn Fn(&str) -> String) -> String {
    t("i18n.branchesLockedWhileRunning")
}

/// The trigger's accessible name and its word.
pub fn branches_label(t: &dyn Fn(&str) -> String) -> String {
    t("i18n.branches")
}

/// Whether a row can be clicked: switching is off while the session runs.
pub fn selectable(locked: bool) -> bool {
    !locked
}

/// The row a click selects: the compressed node's id.
pub fn click_target(node: &SessionTreeNode) -> String {
    compress_chain(node).node.entry.id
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

    /// root(message) -> a(message) -> b(assistant), and root -> c(message).
    fn branching_tree() -> Vec<SessionTreeNode> {
        let mut root = message_entry("root", "user", "start");
        let mut a = message_entry("a", "assistant", "first answer");
        let b = message_entry("b", "user", "follow up");
        a.children = vec![b];
        let c = message_entry("c", "assistant", "other answer");
        root.children = vec![a, c];
        vec![root]
    }

    fn chain_tree() -> Vec<SessionTreeNode> {
        let mut a = message_entry("a", "user", "one");
        let b = message_entry("b", "assistant", "two");
        a.children = vec![b];
        vec![a]
    }

    #[test]
    fn module_and_geometry_match_source() {
        assert_eq!(MODULE, "components/BranchNavigator.tsx");
        assert_eq!(BRANCH_ROW_HEIGHT, 24.0);
        assert_eq!(BRANCH_GUTTER_WIDTH, 16.0);
        assert_eq!(BRANCH_DOT_SIZE, 7.0);
        assert_eq!(BRANCH_FONT_SIZE, 11.0);
        assert_eq!(BRANCH_LINE_LEFT, 7.0);
        assert_eq!(BRANCH_LINE_LENGTH, 9.0);
        assert_eq!(BRANCH_DOT_MARGIN_RIGHT, 6.0);
        assert_eq!(BADGE_FONT_SIZE, 9.0);
        assert_eq!(BADGE_LINE_HEIGHT, "16px");
        assert_eq!(SKIPPED_FONT_SIZE, 10.0);
        assert_eq!(LABEL_MAX_CHARS, 40);
        assert_eq!(LABELS_MAX_WIDTH, "50%");
        assert_eq!(BRANCH_ICON_SIZE, 12.0);
        assert_eq!(CHEVRON_SIZE, 10.0);
        assert_eq!(CHEVRON_MARGIN_LEFT, 2.0);
        assert_eq!(TREE_MAX_HEIGHT, 260.0);
        assert_eq!(DROPDOWN_Z_INDEX, 500);
        assert_eq!(PANEL_Z_INDEX, 100);
        assert_eq!(INLINE_BUTTON_PADDING, (0.0, 12.0));
    }

    #[test]
    fn the_active_path_is_the_way_to_the_leaf() {
        let tree = branching_tree();
        assert_eq!(build_active_path(&tree, Some("b")), vec!["root", "a", "b"]);
        assert_eq!(build_active_path(&tree, Some("c")), vec!["root", "c"]);
        assert_eq!(build_active_path(&tree, Some("root")), vec!["root"]);
        // No target: no path.
        assert!(build_active_path(&tree, None).is_empty());
        // A target the tree does not hold.
        assert!(build_active_path(&tree, Some("zzz")).is_empty());
        // A compressed id counts as the node it stands for.
        let mut compressed = message_entry("root", "user", "start");
        compressed.compressed_entry_ids = Some(vec!["hidden".into()]);
        let tree = vec![compressed];
        assert_eq!(build_active_path(&tree, Some("hidden")), vec!["root"]);
    }

    #[test]
    fn a_system_message_never_labels_a_branch() {
        let entry = message_entry("s", "system", "prompt");
        assert!(!is_message_entry(&entry.entry));
        let entry = message_entry("u", "user", "hello");
        assert!(is_message_entry(&entry.entry));
        assert!(!is_message_entry(&leaf("l", "label").entry));
        // A message entry with no message at all.
        let mut entry = leaf("m", "message");
        assert!(!is_message_entry(&entry.entry));
        entry.entry.message = Some(EntryMessage {
            role: "user".into(),
            content: EntryContent::Text("x".into()),
        });
        assert!(is_message_entry(&entry.entry));
    }

    #[test]
    fn a_linear_chain_compresses_into_one_row() {
        let tree = chain_tree();
        let chain = compress_chain(&tree[0]);
        assert_eq!(chain.node.entry.id, "b");
        assert_eq!(chain.skipped, 1);
        assert_eq!(chain.entry_ids, vec!["a", "b"]);
        assert_eq!(chain.label_entry.id, "a");
        assert!(chain.branch_preview.is_none());
        // A compressed chain counts its hidden ids as skipped too.
        let mut a = message_entry("a", "user", "one");
        a.compressed_entry_ids = Some(vec!["x".into(), "y".into()]);
        let mut b = message_entry("b", "assistant", "two");
        b.compressed_entry_ids = Some(vec!["z".into()]);
        a.children = vec![b];
        let chain = compress_chain(&a);
        assert_eq!(chain.skipped, 2 + 1 + 1);
        assert_eq!(chain.entry_ids, vec!["x", "y", "a", "z", "b"]);
        // A branching node compresses nothing.
        let tree = branching_tree();
        let chain = compress_chain(&tree[0]);
        assert_eq!(chain.node.entry.id, "root");
        assert_eq!(chain.skipped, 0);
        assert_eq!(chain.entry_ids, vec!["root"]);
    }

    #[test]
    fn the_first_preview_and_the_first_message_label_win() {
        let mut a = leaf("a", "label");
        let mut b = message_entry("b", "user", "the message");
        b.branch_preview = Some(BranchPreview {
            role: Some("user".into()),
            text: "preview".into(),
        });
        a.children = vec![b];
        let chain = compress_chain(&a);
        assert_eq!(chain.branch_preview.unwrap().text, "preview");
        assert_eq!(chain.label_entry.id, "b");
        // No message anywhere: the compressed node's own entry labels the row.
        let mut a = leaf("a", "usage");
        let b = leaf("b", "label");
        a.children = vec![b];
        let chain = compress_chain(&a);
        assert_eq!(chain.label_entry.entry_type, "label");
    }

    #[test]
    fn the_top_level_branches_follow_the_roots_or_the_first_split() {
        // Two roots: they are the branches.
        let roots = vec![
            message_entry("r1", "user", "a"),
            message_entry("r2", "user", "b"),
        ];
        assert_eq!(select_top_level_branches(&roots).len(), 2);
        // One root that splits: its children.
        let tree = branching_tree();
        let top = select_top_level_branches(&tree);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0].entry.id, "a");
        assert_eq!(top[1].entry.id, "c");
        // A linear session has no top-level branches.
        assert!(select_top_level_branches(&chain_tree()).is_empty());
        assert!(select_top_level_branches(&[]).is_empty());
    }

    #[test]
    fn branches_are_found_by_a_walk() {
        assert!(has_session_branches(&branching_tree()));
        assert!(!has_session_branches(&chain_tree()));
        assert!(!has_session_branches(&[]));
        // Several roots are branches by definition.
        let roots = vec![leaf("a", "message"), leaf("b", "message")];
        assert!(has_session_branches(&roots));
        // A split deep in the chain counts too.
        let mut a = message_entry("a", "user", "one");
        let mut b = message_entry("b", "assistant", "two");
        b.children = vec![
            message_entry("c", "user", "x"),
            message_entry("d", "user", "y"),
        ];
        a.children = vec![b];
        assert!(has_session_branches(&[a]));
    }

    #[test]
    fn labels_are_the_text_then_a_fallback() {
        assert_eq!(
            get_label(&message_entry("a", "user", "hello").entry),
            "hello"
        );
        // Blocks join with a space.
        assert_eq!(
            get_label(&blocks_entry("a", "assistant", &["one", "two"]).entry),
            "one two"
        );
        // A blank assistant message reads as [assistant].
        assert_eq!(
            get_label(&message_entry("a", "assistant", "").entry),
            "[assistant]"
        );
        // A blank user message falls through to the entry type.
        assert_eq!(get_label(&message_entry("a", "user", "").entry), "message");
        // A non-message entry reads its type.
        assert_eq!(get_label(&leaf("a", "usage").entry), "usage");
        // 40 code points are kept and an ellipsis added.
        let long = "x".repeat(41);
        let label = get_label(&message_entry("a", "user", &long).entry);
        assert_eq!(label, format!("{}…", "x".repeat(40)));
        // Exactly 40 is not cut.
        let exact = "y".repeat(40);
        assert_eq!(get_label(&message_entry("a", "user", &exact).entry), exact);
        // A multi-byte character is never cut in half.
        let wide = "中".repeat(41);
        let label = get_label(&message_entry("a", "user", &wide).entry);
        assert_eq!(label.chars().count(), 41);
        assert!(label.ends_with('…'));
    }

    #[test]
    fn row_labels_keep_the_entries_order() {
        let labels: EntryLabels = vec![
            ("b".to_string(), "two".to_string()),
            ("a".to_string(), "one".to_string()),
        ];
        assert_eq!(
            row_entry_labels(
                &["a".to_string(), "b".to_string(), "c".to_string()],
                Some(&labels)
            ),
            vec!["one", "two"]
        );
        assert!(row_entry_labels(&["a".to_string()], None).is_empty());
        assert!(row_entry_labels(&["c".to_string()], Some(&labels)).is_empty());
        assert_eq!(
            labels_text(&["one".to_string(), "two".to_string()]),
            "one · two"
        );
        assert_eq!(
            labels_title(&["one".to_string(), "two".to_string()], &en_params),
            format!(
                "{}\n{}",
                en_params("chat.entryLabel", &[("label", "one")]),
                en_params("chat.entryLabel", &[("label", "two")])
            )
        );
    }

    #[test]
    fn the_row_reads_its_path_and_role() {
        let tree = branching_tree();
        let active = build_active_path(&tree, Some("b"));
        // The first split's children are the rows.
        let top = select_top_level_branches(&tree);
        // "a" compresses to the leaf "b", which is the target: the row is both
        // on the path and active (`isActive` tests the compressed node).
        let row = branch_row(&top[0], &active, false, &[], true, None);
        assert!(row.on_path);
        assert!(row.active);
        assert_eq!(row.dot_background, BRANCH_ACTIVE_COLOR);
        assert_eq!(row.label_color, BRANCH_LABEL_COLOR_ACTIVE);
        assert_eq!(row.label, "first answer");
        assert_eq!(row.cursor, "pointer");
        let row = branch_row(&top[1], &active, true, &[], true, None);
        assert!(!row.on_path);
        assert_eq!(row.dot_background, BRANCH_BORDER);
        assert_eq!(row.label_color, BRANCH_LABEL_COLOR);
        // Locked: no pointer.
        let row = branch_row(&top[0], &active, false, &[], false, None);
        assert_eq!(row.cursor, "default");
        // The leaf itself is active.
        let leaf_row = branch_row(&top[0].children[0], &active, true, &[true], true, None);
        assert!(leaf_row.active);
        assert_eq!(leaf_row.dot_background, BRANCH_ACTIVE_COLOR);
        assert_eq!(leaf_row.dot_border, "none");
        assert_eq!(leaf_row.label_color, BRANCH_LABEL_COLOR_ACTIVE);
        assert_eq!(leaf_row.label_weight, 500);
    }

    #[test]
    fn the_role_badge_prefers_the_preview() {
        let entry = message_entry("a", "user", "x").entry;
        assert_eq!(row_role(None, &entry), Some(RowRole::User));
        assert_eq!(
            row_role(None, &message_entry("a", "assistant", "x").entry),
            Some(RowRole::Assistant)
        );
        // A system or tool message has no badge.
        assert_eq!(
            row_role(None, &message_entry("a", "toolResult", "x").entry),
            None
        );
        assert_eq!(row_role(None, &leaf("a", "usage").entry), None);
        // The preview's role wins, and a preview without one shows nothing.
        let preview = BranchPreview {
            role: Some("assistant".into()),
            text: "t".into(),
        };
        assert_eq!(row_role(Some(&preview), &entry), Some(RowRole::Assistant));
        let preview = BranchPreview {
            role: None,
            text: "t".into(),
        };
        assert_eq!(row_role(Some(&preview), &entry), None);
        // The badge's two looks.
        assert_eq!(RowRole::User.text(), "U");
        assert_eq!(RowRole::Assistant.text(), "A");
        assert_eq!(RowRole::User.color(), BADGE_USER_COLOR);
        assert_eq!(RowRole::Assistant.background(), BADGE_ASSISTANT_BACKGROUND);
        assert_eq!(RowRole::User.border(), BADGE_USER_BORDER);
    }

    #[test]
    fn the_skipped_marker_and_labels_ride_along() {
        let tree = chain_tree();
        let active = build_active_path(&tree, Some("b"));
        let labels: EntryLabels = vec![("b".to_string(), "renamed".to_string())];
        let row = branch_row(&tree[0], &active, false, &[], true, Some(&labels));
        assert_eq!(row.skipped, 1);
        assert_eq!(row.label, "one");
        assert_eq!(row.entry_labels, vec!["renamed"]);
        // The click selects the compressed node.
        assert_eq!(click_target(&tree[0]), "b");
    }

    #[test]
    fn the_no_branch_reasons_follow_the_source() {
        assert_eq!(
            no_branch_reason(false, &branching_tree(), &en),
            Some(en("i18n.noActiveSession"))
        );
        assert_eq!(
            no_branch_reason(true, &chain_tree(), &en),
            Some(en("i18n.noBranches"))
        );
        assert_eq!(no_branch_reason(true, &branching_tree(), &en), None);
        // The empty message falls back to the no-branches word.
        assert_eq!(empty_message(None, &en), en("i18n.noBranches"));
        assert_eq!(empty_message(Some("why".into()), &en), "why");
        assert!(has_content(
            None,
            &select_top_level_branches(&branching_tree())
        ));
        assert!(!has_content(
            Some(&"why".to_string()),
            &select_top_level_branches(&branching_tree())
        ));
        assert!(!has_content(
            None,
            &select_top_level_branches(&chain_tree())
        ));
        assert_eq!(locked_notice(&en), en("i18n.branchesLockedWhileRunning"));
        assert_eq!(branches_label(&en), en("i18n.branches"));
        assert!(!selectable(true));
        assert!(selectable(false));
        // Every word exists.
        for key in [
            "i18n.noActiveSession",
            "i18n.noBranches",
            "i18n.branches",
            "i18n.branchesLockedWhileRunning",
        ] {
            assert!(
                crate::lib::lib_i18n_messages_en::message(key).is_some(),
                "missing {key}"
            );
        }
    }

    #[test]
    fn the_inline_geometry_matches_source() {
        // top = rect.bottom, left = rect.left, width = rect.width.
        assert_eq!(
            dropdown_position((10.0, 20.0, 120.0, 30.0)),
            (50.0, 10.0, 120.0)
        );
        assert_eq!(inline_button_display(true), "none");
        assert_eq!(inline_button_display(false), "flex");
        assert_eq!(inline_trigger_color(true), INLINE_BUTTON_COLOR_OPEN);
        assert_eq!(inline_trigger_color(false), INLINE_BUTTON_COLOR);
        assert_eq!(branch_icon_color(true), "var(--accent)");
        assert_eq!(branch_icon_color(false), "var(--text-dim)");
        assert_eq!(chevron_transform(true), "rotate(180deg)");
        assert_eq!(chevron_transform(false), "none");
    }

    #[test]
    fn a_subtree_lists_its_rows_in_order() {
        let tree = branching_tree();
        let active = build_active_path(&tree, Some("b"));
        let top = select_top_level_branches(&tree);
        let rows: Vec<String> = top
            .iter()
            .enumerate()
            .flat_map(|(index, node)| branch_rows(node, &active, index == 1, &[], true, None))
            .map(|row| row.id)
            .collect();
        // "a" compresses with its only child "b"; "c" is its own row.
        assert_eq!(rows, vec!["b", "c"]);
        // The deeper row's indent guides say its ancestor has a sibling after it.
        let rows = branch_rows(&top[0], &active, false, &[true], true, None);
        assert_eq!(rows[0].parent_lines, vec![true]);
    }
}
