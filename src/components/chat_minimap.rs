//! Translated from pi-web components/ChatMinimap.tsx.
//!
//! The rail beside the chat that lists the branch's turns: one node per turn,
//! numbered, with a hover preview listing the user's text, the entry labels and
//! an outline of each reply. Clicking a node scrolls the chat to that turn; a
//! lock keeps the preview open.
//!
//! TODO(untranslated): ChatMinimap/ChatMinimapTurnsList/AssistantOutline the
//! React trees, the CSS module styles, `useTurnNavigation()`, the drag
//! listeners on `window`, the `ResizeObserver` and the scroll calls — DOM
//! behaviour with no Rust equivalent. What is translated: the geometry
//! (`layoutNodes`, `railHeight`, the preview's scroll), the pointer → node hit
//! test, the turn numbering and tool badge, the preview's show/hide/lock state
//! machine, and the outline's heading indexes.

use crate::lib::lib_i18n_messages_en::message;

/// The rail's width in px.
pub const MINIMAP_WIDTH: f32 = 36.0;
/// The largest gap between two nodes.
pub const MAX_NODE_GAP: f32 = 50.0;
/// Space above the first node.
pub const MINIMAP_PADDING: f32 = 12.0;
/// The lock button sits at the bottom of the rail (6px inset + 30px): nodes
/// stop above it so the last turn stays visible and clickable.
pub const MINIMAP_BOTTOM_PADDING: f32 = 36.0 + MINIMAP_PADDING;
/// The lock's inset and size, which make up `MINIMAP_BOTTOM_PADDING`.
pub const LOCK_INSET: f32 = 6.0;
pub const LOCK_SIZE: f32 = 30.0;
/// How long a hovered preview stays after the pointer leaves.
pub const PREVIEW_HIDE_DELAY_MS: u64 = 250;
/// The rail's line and the node square.
pub const RAIL_WIDTH: f32 = 1.0;
pub const NODE_SIZE: f32 = 8.0;
pub const NODE_RADIUS: f32 = 2.0;
pub const NODE_BORDER: f32 = 1.5;
/// The smallest hit radius around a node when the nodes do not fill the rail.
pub const MIN_HIT_RADIUS: f32 = 10.0;
/// A count above this shows `99+`.
pub const TOOL_BADGE_MAX: u32 = 99;
/// The height assumed before the rail has been measured.
pub const DEFAULT_MINIMAP_HEIGHT: f32 = 600.0;
/// `data-minimap-*` attributes the rail sets.
pub const NODE_INDEX_ATTRIBUTE: &str = "data-minimap-node-index";
pub const NODE_ACTIVE_ATTRIBUTE: &str = "data-minimap-node-active";
pub const NODE_LABELLED_ATTRIBUTE: &str = "data-minimap-node-labelled";
pub const EARLIER_ATTRIBUTE: &str = "data-minimap-earlier";
pub const LOCK_ATTRIBUTE: &str = "data-minimap-lock";
pub const PREVIEW_BOX_ATTRIBUTE: &str = "data-minimap-preview-box";
pub const PREVIEW_EARLIER_ATTRIBUTE: &str = "data-minimap-preview-earlier";
pub const PREVIEW_INDEX_ATTRIBUTE: &str = "data-minimap-preview-index";
pub const PREVIEW_USER_ATTRIBUTE: &str = "data-minimap-preview-user";
pub const PREVIEW_ASSISTANT_ATTRIBUTE: &str = "data-minimap-preview-assistant";
pub const TURN_INDEX_ATTRIBUTE: &str = "data-turn-index";
pub const TURN_EARLIER_ATTRIBUTE: &str = "data-turn-earlier";
pub const TURN_ACTIVE_ATTRIBUTE: &str = "data-turn-active";
pub const TURN_LABEL_ATTRIBUTE: &str = "data-turn-label";
pub const TURN_ASSISTANT_ATTRIBUTE: &str = "data-turn-assistant";
/// `data-preview-heading-index` on an outline heading.
pub const PREVIEW_HEADING_INDEX_ATTRIBUTE: &str = "data-preview-heading-index";

/// The i18n keys the rail and its preview read.
pub const CHAT_MINIMAP_KEYS: [&str; 8] = [
    "chatMinimap.earlierTurns",
    "chatMinimap.extensionTurn",
    "chatMinimap.toolCalls",
    "chatMinimap.locateAssistant",
    "chatMinimap.lockPreview",
    "chatMinimap.unlockPreview",
    "chat.entryLabel",
    "chat.modelOnboardingAll",
];

/// `chatMinimap_width()`: the rail's width as a whole number of px.
pub fn chat_minimap_width() -> u32 {
    MINIMAP_WIDTH as u32
}

/// One turn as the rail places it: its index and its top as a fraction of the
/// rail's height (`topRatio`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionedNode {
    pub index: usize,
    pub top_ratio: f64,
}

/// `NodeLayout`.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeLayout {
    pub nodes: Vec<PositionedNode>,
    pub gap: f32,
    /// The nodes fill the rail, so a pointer anywhere maps to the nearest one.
    pub fills_height: bool,
}

/// `layoutNodes`: one node per turn, evenly spaced from `MINIMAP_PADDING`,
/// never further apart than `MAX_NODE_GAP`.
pub fn layout_nodes(all_nodes: &[usize], minimap_height: f32) -> NodeLayout {
    if all_nodes.is_empty() {
        return NodeLayout { nodes: Vec::new(), gap: MAX_NODE_GAP, fills_height: false };
    }
    let height = minimap_height.max(1.0);
    let usable_height = (height - MINIMAP_PADDING - MINIMAP_BOTTOM_PADDING).max(0.0);
    if all_nodes.len() == 1 {
        return NodeLayout {
            nodes: vec![PositionedNode { index: all_nodes[0], top_ratio: (MINIMAP_PADDING / height) as f64 }],
            gap: MAX_NODE_GAP,
            fills_height: false,
        };
    }
    let natural_gap = usable_height / (all_nodes.len() - 1) as f32;
    let gap = natural_gap.min(MAX_NODE_GAP);
    NodeLayout {
        nodes: all_nodes
            .iter()
            .enumerate()
            .map(|(position, index)| PositionedNode {
                index: *index,
                top_ratio: (MINIMAP_PADDING as f64 + position as f64 * gap as f64) / height as f64,
            })
            .collect(),
        gap,
        fills_height: natural_gap <= MAX_NODE_GAP,
    }
}

/// `minimapHasRows`: a loaded turn, or turns above the loaded page.
pub fn minimap_has_rows(loaded_turns: usize, turns_before: usize) -> bool {
    loaded_turns > 0 || turns_before > 0
}

/// The rail's line: from the first node to the last, at least 1px.
pub fn rail_height(positioned_nodes: &[PositionedNode], minimap_height: f32) -> f32 {
    let last_top = match positioned_nodes.last() {
        Some(node) => (node.top_ratio as f32) * minimap_height,
        None => MINIMAP_PADDING,
    };
    (last_top - MINIMAP_PADDING).max(1.0)
}

/// A pointer's ratio down the rail, clamped to `[0, 1]`.
pub fn pointer_ratio(client_y: f32, rect_top: f32, rect_height: f32) -> f64 {
    if rect_height <= 0.0 {
        return 0.0;
    }
    (((client_y - rect_top) / rect_height).max(0.0).min(1.0)) as f64
}

/// `findNearestNode`: the node a pointer at `ratio` points at. When the nodes
/// do not fill the rail, a pointer further than the hit radius from the nearest
/// one finds nothing.
pub fn find_nearest_node(layout: &NodeLayout, height: f32, ratio: f64) -> Option<usize> {
    if layout.nodes.is_empty() || height <= 0.0 {
        return None;
    }
    let clamped_ratio = ratio.max(0.0).min(1.0);
    let pointer_y = (clamped_ratio as f32 * height).max(0.0).min(height);
    let first_node_y = layout.nodes[0].top_ratio as f32 * height;
    let node_index = if layout.gap > 0.0 {
        (((pointer_y - first_node_y) / layout.gap).round() as i64).max(0).min(layout.nodes.len() as i64 - 1) as usize
    } else {
        0
    };
    let nearest = layout.nodes[node_index];
    if !layout.fills_height {
        let node_y = nearest.top_ratio as f32 * height;
        let hit_radius = (layout.gap / 2.0).max(MIN_HIT_RADIUS);
        if (pointer_y - node_y).abs() > hit_radius {
            return None;
        }
    }
    Some(nearest.index)
}

/// The turn's number: `turnsBefore + index + 1`, padded to two digits.
pub fn turn_number_text(turns_before: usize, index: usize) -> String {
    format!("{:02}", turns_before + index + 1)
}

/// The tool badge: nothing at zero, `99+` above 99.
pub fn tool_badge_text(count: u32) -> Option<String> {
    if count == 0 {
        return None;
    }
    if count > TOOL_BADGE_MAX {
        Some(format!("{}", TOOL_BADGE_MAX).to_string() + "+")
    } else {
        Some(count.to_string())
    }
}

/// `chatMinimap.toolCalls` with its count, English table.
pub fn tool_badge_title(count: u32) -> String {
    let template = message("chatMinimap.toolCalls").unwrap_or("chatMinimap.toolCalls");
    crate::lib::lib_i18n_format::interpolate_message(template, &[("count", &count.to_string())])
}

/// `chatMinimap.earlierTurns` with its count.
pub fn earlier_turns_label(count: usize) -> String {
    let template = message("chatMinimap.earlierTurns").unwrap_or("chatMinimap.earlierTurns");
    crate::lib::lib_i18n_format::interpolate_message(template, &[("count", &count.to_string())])
}

/// `chatMinimap.extensionTurn` with the custom message's type.
pub fn extension_turn_label(custom_type: &str) -> String {
    let template = message("chatMinimap.extensionTurn").unwrap_or("chatMinimap.extensionTurn");
    crate::lib::lib_i18n_format::interpolate_message(template, &[("type", custom_type)])
}

/// The lock's `title`: `unlockPreview` while locked, else `lockPreview`.
pub fn lock_title(locked: bool) -> &'static str {
    let key = if locked { "chatMinimap.unlockPreview" } else { "chatMinimap.lockPreview" };
    message(key).unwrap_or(key)
}

/// The node's paint: labelled nodes take the accent, active ones a stronger
/// grey, and the nearest one grows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodePaint {
    Labelled,
    Active,
    Idle,
}

impl NodePaint {
    pub fn background(self) -> &'static str {
        match self {
            NodePaint::Labelled => "var(--accent)",
            NodePaint::Active => "rgba(128,128,128,0.42)",
            NodePaint::Idle => "rgba(128,128,128,0.16)",
        }
    }

    pub fn border(self) -> &'static str {
        match self {
            NodePaint::Labelled => "var(--accent)",
            NodePaint::Active => "rgba(128,128,128,0.95)",
            NodePaint::Idle => "rgba(128,128,128,0.58)",
        }
    }
}

/// `labelled ? accent : isActive ? active : idle`.
pub fn node_paint(labelled: bool, active: bool) -> NodePaint {
    if labelled {
        NodePaint::Labelled
    } else if active {
        NodePaint::Active
    } else {
        NodePaint::Idle
    }
}

/// The node's `boxShadow`: active nodes get a ring in the panel's color.
pub fn node_box_shadow(active: bool) -> &'static str {
    if active {
        "0 0 0 2px var(--bg-panel)"
    } else {
        "none"
    }
}

/// The node's `transform`: the nearest one grows to 1.25.
pub fn node_scale(nearest: bool) -> &'static str {
    if nearest {
        "scale(1.25)"
    } else {
        "scale(1)"
    }
}

/// The hover preview's state: whether it shows, and the lock that keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MinimapPreviewState {
    pub hovered: bool,
    pub locked: bool,
    /// `mouseYRatio`: the pointer's place while the preview is open.
    pub mouse_y_ratio: Option<u32>,
    /// A hide is scheduled (`previewHideTimerRef`).
    pub hide_scheduled: bool,
}

/// What a preview interaction does, so the caller can run the timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimapPreviewAction {
    None,
    Show,
    ScheduleHide,
    CancelHide,
}

impl MinimapPreviewState {
    /// `showPreview()`: a locked preview does not open on hover.
    pub fn show_preview(&mut self) -> MinimapPreviewAction {
        if self.locked {
            return MinimapPreviewAction::None;
        }
        self.hovered = true;
        self.hide_scheduled = false;
        MinimapPreviewAction::Show
    }

    /// `schedulePreviewHide()`: hides after `PREVIEW_HIDE_DELAY_MS`.
    pub fn schedule_preview_hide(&mut self) -> MinimapPreviewAction {
        self.hide_scheduled = true;
        MinimapPreviewAction::ScheduleHide
    }

    /// The timer firing: the preview closes and the pointer's place goes.
    pub fn hide_now(&mut self) {
        self.hovered = false;
        self.mouse_y_ratio = None;
        self.hide_scheduled = false;
    }

    /// `cancelPreviewHide()`.
    pub fn cancel_preview_hide(&mut self) -> MinimapPreviewAction {
        if !self.hide_scheduled {
            return MinimapPreviewAction::None;
        }
        self.hide_scheduled = false;
        MinimapPreviewAction::CancelHide
    }

    /// `toggleLock()`: locking closes the hover preview and forgets the
    /// pointer; unlocking waits for the next hover.
    pub fn toggle_lock(&mut self) -> bool {
        self.locked = !self.locked;
        if self.locked {
            self.hide_scheduled = false;
            self.hovered = false;
            self.mouse_y_ratio = None;
        }
        self.locked
    }

    /// Whether the preview box renders: hovered, and something to list.
    pub fn preview_visible(&self, loaded_turns: usize, turns_before: usize) -> bool {
        self.hovered && minimap_has_rows(loaded_turns, turns_before)
    }
}

/// What a press on the rail does: with no loaded turn the rail's only target is
/// the earlier turns, so the chat scrolls to its top instead of to a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimapPress {
    /// `scrollContainer.scrollTo({ top: 0, behavior: "smooth" })`.
    ScrollToTop,
    /// Jump to the node nearest the pointer.
    JumpToNode(usize),
    /// Nothing under the pointer.
    Nothing,
}

pub fn minimap_press(layout: &NodeLayout, height: f32, ratio: f64, loaded_turns: usize, turns_before: usize) -> MinimapPress {
    if loaded_turns == 0 {
        return if turns_before > 0 { MinimapPress::ScrollToTop } else { MinimapPress::Nothing };
    }
    match find_nearest_node(layout, height, ratio) {
        Some(index) => MinimapPress::JumpToNode(index),
        None => MinimapPress::Nothing,
    }
}

/// The preview's scroll: the nearest turn centred in the box, never above its
/// top.
pub fn preview_scroll_top(item_offset_top: f32, box_client_height: f32, item_offset_height: f32) -> f32 {
    (item_offset_top - (box_client_height - item_offset_height) / 2.0).max(0.0)
}

/// One node of the preview's markdown tree (`PreviewAstNode`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewAstNode {
    /// `heading`, `paragraph`, `html`, `footnoteDefinition`…
    pub kind: String,
    pub depth: Option<u8>,
    pub value: Option<String>,
    pub children: Vec<PreviewAstNode>,
}

/// `renderedHeadingIndexes`: each heading's place among the h1-h3 the
/// transcript renders. Headings the outline leaves out count too: one in a
/// quote or a list, and a raw `<h2>`.
pub fn rendered_heading_indexes(nodes: &[PreviewAstNode]) -> Vec<(usize, usize)> {
    let mut indexes: Vec<(usize, usize)> = Vec::new();
    let mut next = 0usize;
    fn visit(node: &PreviewAstNode, indexes: &mut Vec<(usize, usize)>, next: &mut usize, path: &mut Vec<usize>) {
        // A footnote's text renders at the reply's end.
        if node.kind == "footnoteDefinition" {
            return;
        }
        if node.kind == "heading" && node.depth.map(|depth| depth <= 3).unwrap_or(false) {
            indexes.push((node_identity(path), *next));
            *next += 1;
        } else if node.kind == "html" {
            let value = node.value.clone().unwrap_or_default();
            let count = count_raw_headings(&value);
            for _ in 0..count {
                indexes.push((node_identity(path), *next));
                *next += 1;
            }
        }
        for (position, child) in node.children.iter().enumerate() {
            path.push(position);
            visit(child, indexes, next, path);
            path.pop();
        }
    }
    for (position, node) in nodes.iter().enumerate() {
        let mut path = vec![position];
        visit(node, &mut indexes, &mut next, &mut path);
    }
    indexes
}

/// A stable identity for an AST node: the path of child positions from the
/// root. The source keys a `Map` by object identity; a path is the same thing
/// for a tree that does not change while it is read.
fn node_identity(path: &[usize]) -> usize {
    path.iter().fold(0usize, |hash, position| hash.wrapping_mul(31).wrapping_add(*position + 1))
}

/// `<h[1-3](?=[\s/>])` in a raw HTML value, after the comments are removed.
pub fn count_raw_headings(value: &str) -> usize {
    let without_comments = strip_html_comments(value);
    let characters: Vec<char> = without_comments.chars().collect();
    let mut count = 0;
    let mut index = 0;
    while index + 2 < characters.len() {
        if characters[index] == '<' && (characters[index + 1] == 'h' || characters[index + 1] == 'H') {
            let digit = characters[index + 2];
            if ('1'..='3').contains(&digit) {
                if let Some(next) = characters.get(index + 3) {
                    if next.is_whitespace() || *next == '/' || *next == '>' {
                        count += 1;
                    }
                }
            }
        }
        index += 1;
    }
    count
}

/// `value.replace(/<!--[\s\S]*?-->/g, "")`.
fn strip_html_comments(value: &str) -> String {
    let mut result = String::new();
    let mut rest = value;
    while let Some(start) = rest.find("<!--") {
        result.push_str(&rest[..start]);
        match rest[start..].find("-->") {
            Some(end) => rest = &rest[start + end + 3..],
            None => return result,
        }
    }
    result.push_str(rest);
    result
}

/// What the preview's remark plugin leaves the tree holding: the h1-h3 when
/// there are any, else the first paragraph, else nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewOutline {
    Headings(Vec<PreviewAstNode>),
    Paragraph(PreviewAstNode),
    Empty,
}

pub fn remark_preview_outline(nodes: &[PreviewAstNode]) -> PreviewOutline {
    let headings: Vec<PreviewAstNode> = nodes
        .iter()
        .filter(|node| node.kind == "heading" && node.depth.map(|depth| depth <= 3).unwrap_or(false))
        .cloned()
        .collect();
    if !headings.is_empty() {
        return PreviewOutline::Headings(headings);
    }
    match nodes.iter().find(|node| node.kind == "paragraph") {
        Some(paragraph) => PreviewOutline::Paragraph(paragraph.clone()),
        None => PreviewOutline::Empty,
    }
}

/// `getPreviewHeadingIndex`: a number, or a string of digits, else nothing.
pub fn preview_heading_index(value: Option<&str>) -> Option<usize> {
    let value = value?;
    if value.is_empty() || !value.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    value.parse::<usize>().ok()
}

/// A heading's outline props: `data-level` and its index (absent while the
/// heading has none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewHeadingProps {
    pub level: u8,
    pub dir: &'static str,
    /// `disabled={headingIndex === null || !onClick}`.
    pub disabled: bool,
}

pub fn preview_heading_props(level: u8, heading_index: Option<usize>, has_on_click: bool) -> PreviewHeadingProps {
    PreviewHeadingProps {
        level,
        dir: "auto",
        disabled: heading_index.is_none() || !has_on_click,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_minimap_matches_source() {
        assert_eq!(MINIMAP_WIDTH, 36.0);
        assert_eq!(MAX_NODE_GAP, 50.0);
        assert_eq!(MINIMAP_PADDING, 12.0);
        assert_eq!(MINIMAP_BOTTOM_PADDING, 48.0);
        assert_eq!(PREVIEW_HIDE_DELAY_MS, 250);
        assert_eq!(chat_minimap_width(), 36);
        assert_eq!(CHAT_MINIMAP_KEYS.len(), 8);
    }

    #[test]
    fn empty_and_single_node_layouts() {
        let empty = layout_nodes(&[], 600.0);
        assert!(empty.nodes.is_empty());
        assert_eq!(empty.gap, MAX_NODE_GAP);
        assert!(!empty.fills_height);

        let single = layout_nodes(&[0], 600.0);
        assert_eq!(single.nodes.len(), 1);
        assert_eq!(single.nodes[0].index, 0);
        assert_eq!(single.nodes[0].top_ratio, (MINIMAP_PADDING / 600.0) as f64);
        assert_eq!(single.gap, MAX_NODE_GAP);
        assert!(!single.fills_height);
    }

    #[test]
    fn many_nodes_cap_the_gap() {
        // 600 - 12 - 48 = 540 usable; 3 nodes -> natural gap 270 -> capped at 50.
        let layout = layout_nodes(&[0, 1, 2], 600.0);
        assert_eq!(layout.gap, 50.0);
        assert!(!layout.fills_height);
        assert_eq!(layout.nodes[1].top_ratio, ((12.0 + 50.0) / 600.0) as f64);
        assert_eq!(layout.nodes[2].top_ratio, ((12.0 + 100.0) / 600.0) as f64);

        // 15 nodes in 600px: natural gap 38.57 < 50, so the nodes fill the rail.
        let many = layout_nodes(&(0..15).collect::<Vec<_>>(), 600.0);
        assert!(many.fills_height);
        assert!(many.gap < MAX_NODE_GAP);
        assert_eq!(rail_height(&many.nodes, 600.0), (12.0 + 14.0 * many.gap - 12.0).max(1.0));
        // A rail shorter than the padding still has a 1px line.
        assert_eq!(rail_height(&[], 600.0), 1.0);
    }

    #[test]
    fn pointer_finds_the_nearest_node() {
        let layout = layout_nodes(&[0, 1, 2], 600.0);
        assert_eq!(find_nearest_node(&layout, 600.0, 0.0), Some(0));
        assert_eq!(find_nearest_node(&layout, 600.0, 62.0 / 600.0), Some(1));
        assert_eq!(find_nearest_node(&layout, 600.0, 112.0 / 600.0), Some(2));
        // Far from the nearest node (12px) with a 25px hit radius: still found.
        assert_eq!(find_nearest_node(&layout, 600.0, 30.0 / 600.0), Some(0));
        // Beyond the radius and not filling the rail: nothing.
        assert_eq!(find_nearest_node(&layout, 600.0, 45.0 / 600.0), Some(1));
        assert_eq!(find_nearest_node(&layout, 600.0, 200.0 / 600.0), None);
        assert_eq!(find_nearest_node(&layout, 0.0, 0.5), None);
        assert_eq!(find_nearest_node(&NodeLayout { nodes: Vec::new(), gap: 50.0, fills_height: false }, 600.0, 0.5), None);

        // A full rail maps everywhere.
        let full = layout_nodes(&(0..15).collect::<Vec<_>>(), 600.0);
        assert!(find_nearest_node(&full, 600.0, 0.5).is_some());
        assert_eq!(pointer_ratio(700.0, 100.0, 600.0), 1.0);
        assert_eq!(pointer_ratio(50.0, 100.0, 600.0), 0.0);
        assert_eq!(pointer_ratio(400.0, 100.0, 600.0), 0.5);
        assert_eq!(pointer_ratio(400.0, 100.0, 0.0), 0.0);
    }

    #[test]
    fn press_decisions() {
        let layout = layout_nodes(&[0, 1], 600.0);
        assert_eq!(minimap_press(&layout, 600.0, 0.0, 0, 3), MinimapPress::ScrollToTop);
        assert_eq!(minimap_press(&layout, 600.0, 0.0, 0, 0), MinimapPress::Nothing);
        assert_eq!(minimap_press(&layout, 600.0, 0.0, 2, 0), MinimapPress::JumpToNode(0));
        assert_eq!(minimap_press(&layout, 600.0, 400.0 / 600.0, 2, 0), MinimapPress::Nothing);
        assert!(minimap_has_rows(0, 2));
        assert!(minimap_has_rows(2, 0));
        assert!(!minimap_has_rows(0, 0));
    }

    #[test]
    fn numbering_and_badges() {
        assert_eq!(turn_number_text(0, 0), "01");
        assert_eq!(turn_number_text(9, 0), "10");
        assert_eq!(turn_number_text(5, 2), "08");
        assert_eq!(turn_number_text(98, 0), "99");
        assert_eq!(turn_number_text(99, 0), "100");
        assert_eq!(tool_badge_text(0), None);
        assert_eq!(tool_badge_text(7).as_deref(), Some("7"));
        assert_eq!(tool_badge_text(99).as_deref(), Some("99"));
        assert_eq!(tool_badge_text(100).as_deref(), Some("99+"));
        assert_eq!(tool_badge_title(2), "Tool calls this turn: 2");
        assert_eq!(earlier_turns_label(3), "Earlier turns not loaded: 3. Click to load");
        assert_eq!(extension_turn_label("codex"), "Started by an extension (codex)");
        assert_eq!(lock_title(false), "Lock: don't open the preview on hover");
        assert_eq!(lock_title(true), "Unlock the hover preview");
    }

    #[test]
    fn preview_state_machine() {
        let mut state = MinimapPreviewState::default();
        assert_eq!(state.show_preview(), MinimapPreviewAction::Show);
        assert!(state.hovered);
        assert!(state.preview_visible(2, 0));
        assert!(!state.preview_visible(0, 0));
        assert_eq!(state.schedule_preview_hide(), MinimapPreviewAction::ScheduleHide);
        assert!(state.hide_scheduled);
        state.mouse_y_ratio = Some(400);
        state.hide_now();
        assert!(!state.hovered);
        assert_eq!(state.mouse_y_ratio, None);
        assert!(!state.hide_scheduled);

        // A locked preview does not open on hover, and locking closes it.
        assert_eq!(state.show_preview(), MinimapPreviewAction::Show);
        assert!(state.toggle_lock());
        assert!(!state.hovered);
        assert_eq!(state.mouse_y_ratio, None);
        assert_eq!(state.show_preview(), MinimapPreviewAction::None);
        assert!(!state.hovered);
        assert!(!state.toggle_lock());
        assert_eq!(state.show_preview(), MinimapPreviewAction::Show);
        assert_eq!(state.cancel_preview_hide(), MinimapPreviewAction::None);
    }

    #[test]
    fn node_paint_and_preview_scroll() {
        assert_eq!(node_paint(true, false), NodePaint::Labelled);
        assert_eq!(node_paint(false, true), NodePaint::Active);
        assert_eq!(node_paint(false, false), NodePaint::Idle);
        assert_eq!(NodePaint::Labelled.background(), "var(--accent)");
        assert_eq!(NodePaint::Idle.border(), "rgba(128,128,128,0.58)");
        assert_eq!(node_box_shadow(true), "0 0 0 2px var(--bg-panel)");
        assert_eq!(node_box_shadow(false), "none");
        assert_eq!(node_scale(true), "scale(1.25)");
        assert_eq!(preview_scroll_top(500.0, 600.0, 100.0), 250.0);
        assert_eq!(preview_scroll_top(100.0, 600.0, 100.0), 0.0);
        assert_eq!(LOCK_INSET + LOCK_SIZE, 36.0);
    }

    #[test]
    fn heading_indexes_count_every_rendered_heading() {
        let tree = vec![
            PreviewAstNode {
                kind: "heading".into(),
                depth: Some(1),
                value: None,
                children: Vec::new(),
            },
            PreviewAstNode {
                kind: "html".into(),
                depth: None,
                value: Some("<!-- <h2> --><h2>x</h2><h4>y</h4>".into()),
                children: Vec::new(),
            },
            PreviewAstNode {
                kind: "footnoteDefinition".into(),
                depth: None,
                value: None,
                children: vec![PreviewAstNode {
                    kind: "heading".into(),
                    depth: Some(2),
                    value: None,
                    children: Vec::new(),
                }],
            },
            PreviewAstNode {
                kind: "blockquote".into(),
                depth: None,
                value: None,
                children: vec![PreviewAstNode {
                    kind: "heading".into(),
                    depth: Some(3),
                    value: None,
                    children: Vec::new(),
                }],
            },
            PreviewAstNode {
                kind: "heading".into(),
                depth: Some(5),
                value: None,
                children: Vec::new(),
            },
        ];
        let indexes = rendered_heading_indexes(&tree);
        // h1 (0), the raw <h2> (1), the quoted h3 (2); the footnote's and the h5 do not count.
        assert_eq!(indexes.len(), 3);
        let values: Vec<usize> = indexes.iter().map(|(_, index)| *index).collect();
        assert_eq!(values, vec![0, 1, 2]);
        assert_eq!(count_raw_headings("<h2>x</h2>"), 1);
        assert_eq!(count_raw_headings("<h2x>"), 0);
        assert_eq!(count_raw_headings("<!-- <h2> -->"), 0);
    }

    #[test]
    fn outline_keeps_headings_or_the_first_paragraph() {
        let heading = PreviewAstNode { kind: "heading".into(), depth: Some(2), value: None, children: Vec::new() };
        let paragraph = PreviewAstNode { kind: "paragraph".into(), depth: None, value: None, children: Vec::new() };
        let deep = PreviewAstNode { kind: "heading".into(), depth: Some(4), value: None, children: Vec::new() };
        assert_eq!(remark_preview_outline(&[deep.clone(), heading.clone()]), PreviewOutline::Headings(vec![heading]));
        assert_eq!(remark_preview_outline(&[deep, paragraph.clone()]), PreviewOutline::Paragraph(paragraph));
        assert_eq!(remark_preview_outline(&[]), PreviewOutline::Empty);
        assert_eq!(preview_heading_index(Some("3")), Some(3));
        assert_eq!(preview_heading_index(Some("x")), None);
        assert_eq!(preview_heading_index(None), None);
        let props = preview_heading_props(2, Some(1), true);
        assert!(!props.disabled);
        assert_eq!(props.dir, "auto");
        assert!(preview_heading_props(2, None, true).disabled);
        assert!(preview_heading_props(2, Some(1), false).disabled);
    }
}

#[cfg(test)]
mod chat_minimap_depth_tests {
    use super::*;

    #[test]
    fn keys_attributes_and_constants_match_the_source() {
        assert_eq!(
            CHAT_MINIMAP_KEYS,
            [
                "chatMinimap.earlierTurns",
                "chatMinimap.extensionTurn",
                "chatMinimap.toolCalls",
                "chatMinimap.locateAssistant",
                "chatMinimap.lockPreview",
                "chatMinimap.unlockPreview",
                "chat.entryLabel",
                "chat.modelOnboardingAll",
            ]
        );
        assert_eq!(NODE_INDEX_ATTRIBUTE, "data-minimap-node-index");
        assert_eq!(PREVIEW_BOX_ATTRIBUTE, "data-minimap-preview-box");
        assert_eq!(TURN_INDEX_ATTRIBUTE, "data-turn-index");
        assert_eq!(PREVIEW_HEADING_INDEX_ATTRIBUTE, "data-preview-heading-index");
        assert_eq!(NODE_SIZE, 8.0);
        assert_eq!(RAIL_WIDTH, 1.0);
    }

    #[test]
    fn one_node_and_empty_layout_keep_the_sources_defaults() {
        let single = layout_nodes(&[7], 600.0);
        assert_eq!(single.nodes.len(), 1);
        assert_eq!(single.nodes[0].index, 7);
        assert_eq!(single.gap, MAX_NODE_GAP);
        assert!(!single.fills_height);
        assert_eq!(rail_height(&single.nodes, 600.0), 1.0);
        assert_eq!(
            find_nearest_node(&single, 600.0, 0.02),
            Some(7)
        );
        assert_eq!(find_nearest_node(&single, 600.0, 0.5), None);
        assert_eq!(
            minimap_press(&layout_nodes(&[], 600.0), 600.0, 0.5, 0, 1),
            MinimapPress::ScrollToTop
        );
    }

    #[test]
    fn node_paint_switches_with_labelled_active_idle() {
        assert_eq!(node_paint(true, true), NodePaint::Labelled);
        assert_eq!(node_paint(false, true), NodePaint::Active);
        assert_eq!(node_paint(false, false), NodePaint::Idle);
        assert_eq!(NodePaint::Active.background(), "rgba(128,128,128,0.42)");
        assert_eq!(NodePaint::Active.border(), "rgba(128,128,128,0.95)");
        assert_eq!(NodePaint::Idle.background(), "rgba(128,128,128,0.16)");
        assert_eq!(node_scale(false), "scale(1)");
    }

    #[test]
    fn lock_titles_and_numbering_follow_source_keys() {
        assert_eq!(tool_badge_text(99), Some("99".to_string()));
        assert_eq!(tool_badge_text(100), Some("99+".to_string()));
        assert_eq!(tool_badge_title(1), "Tool calls this turn: 1");
        assert_eq!(earlier_turns_label(1), "Earlier turns not loaded: 1. Click to load");
        assert_eq!(extension_turn_label("foo"), "Started by an extension (foo)");
        assert_eq!(lock_title(false), "Lock: don't open the preview on hover");
        assert_eq!(lock_title(true), "Unlock the hover preview");
        assert_eq!(preview_scroll_top(0.0, 300.0, 100.0), 0.0);
        assert_eq!(preview_scroll_top(150.0, 300.0, 100.0), 50.0);
    }

    #[test]
    fn preview_heading_props_and_indexes_are_consistent() {
        assert_eq!(preview_heading_index(Some("0")), Some(0));
        assert_eq!(preview_heading_index(Some("-1")), None);
        assert_eq!(preview_heading_index(Some("12a")), None);
        assert_eq!(count_raw_headings("<h1>x</h1><H3>y</H3><h4>z</h4>"), 2);
        let props = preview_heading_props(3, Some(4), true);
        assert_eq!(props.level, 3);
        assert_eq!(props.dir, "auto");
        assert!(!props.disabled);
    }
}
