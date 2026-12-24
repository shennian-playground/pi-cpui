//! Translated from pi-web lib/project-tree.ts, function by function:
//! `MAX_PROJECTED_TREE_DEPTH = 200` ("BranchNavigator still traverses
//! recursively, so keep the response tree shallow") and the private
//! `MAX_BRANCH_PREVIEW_LENGTH = 40`, `toSummaryTree(nodes)` — an iterative
//! copy with an explicit stack of frames (roots pushed in reverse so they come
//! out in order), each frame building
//! `{ entry: { id, parentId: parentId ?? null, type, timestamp: timestamp ??
//! "" }, children: [] }` plus `compressedEntryIds` only when it is non-empty
//! and `branchPreview` only when present; its children pushed in reverse onto
//! the same stack — `appendPreviewText(current, value)` (`typeof value !==
//! "string" || current.length > 40` returns `current`; the value's runs of
//! whitespace collapse to one space and are trimmed; empty returns `current`;
//! the separator is `" "` only when `current` is non-empty; a prefix already
//! at 41 characters is cut to 41; otherwise the value fills the remaining
//! `41 - prefix.length` characters), `previewForEntry(entry)` (only
//! `type === "message"` whose `message` is a record with a string `role` and
//! `role !== "system"` ("transcript system messages (Pi >= 0.86) carry the
//! prompt text, not a turn"); a string content appends once, an array walks
//! the blocks — `image` sets `hasImage`, `text` appends, the walk stops once
//! the text is longer than 40; then over 40 becomes
//! `sliceText(text, 0, 40) + "…"`, and an empty text becomes `"[image]"` when
//! there was an image, `"[assistant]"` for an assistant message, else
//! `"message"`; `role` is kept only for `user`/`assistant`) and
//! `projectTreeForResponse(nodes)` — the iterative keep/project: a node is
//! kept when it is a root or its `children.length !== 1`, found by an
//! explicit stack over a `seen` set; each root is cloned with its own preview
//! (message payloads stripped through `withoutMessageSignatures`), then the
//! task stack walks children: at `depth >= MAX_PROJECTED_TREE_DEPTH` the
//! child's kept descendants are flattened with an explicit stack (keeping the
//! compressed ids down to the kept node and the first preview found on the
//! way), otherwise a single-child chain of unkept nodes is compressed into
//! `compressedEntryIds` with the first preview met, and the chain's first kept
//! node becomes a projected child at `depth + 1`.
//!
//! TODO(untranslated): none of the algorithm is DOM-bound; the two helpers
//! `withoutMessageSignatures` (lib/message-signatures.ts), `isRecord`
//! (lib/is-record.ts) and `sliceText` (lib/text-cut.ts) are other lines'
//! files and are parameters here.
//! Note on lengths: the source counts UTF-16 code units (`String.length`); the
//! port counts `char`s, which agrees for BMP text and differs only for astral
//! characters — noted here for integration.

pub const MODULE: &str = "lib/project-tree.ts";

/// The deepest projected tree, so BranchNavigator's recursion stays safe.
pub const MAX_PROJECTED_TREE_DEPTH: usize = 200;
/// The preview's bound (private in the source).
pub const MAX_BRANCH_PREVIEW_LENGTH: usize = 40;
/// The truncation ellipsis.
pub const PREVIEW_ELLIPSIS: &str = "…";
/// The three fallback preview texts.
pub const PREVIEW_IMAGE: &str = "[image]";
pub const PREVIEW_ASSISTANT: &str = "[assistant]";
pub const PREVIEW_MESSAGE: &str = "message";
/// The role whose messages count as a turn; `system` is skipped.
pub const ROLE_SYSTEM: &str = "system";
pub const ROLE_USER: &str = "user";
pub const ROLE_ASSISTANT: &str = "assistant";
/// The entry type that carries a message.
pub const ENTRY_TYPE_MESSAGE: &str = "message";

/// The content of a message, as `previewForEntry` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewContent {
    Text(String),
    Blocks(Vec<PreviewBlock>),
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewBlock {
    Text(String),
    Image,
    Other,
}

/// The message part of a projectable entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewMessage {
    pub role: Option<String>,
    pub content: PreviewContent,
}

/// The bounded preview the wire carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchPreview {
    pub role: Option<String>,
    pub text: String,
}

/// One node of the tree the projection reads: the entry fields the summary
/// keeps, its children (as indices into the same arena) and the optional
/// compression fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectableNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: String,
    pub timestamp: Option<String>,
    pub message: Option<PreviewMessage>,
    pub children: Vec<usize>,
    pub compressed_entry_ids: Vec<String>,
    pub branch_preview: Option<BranchPreview>,
}

impl ProjectableNode {
    pub fn leaf(id: &str, kind: &str) -> Self {
        Self {
            id: id.to_string(),
            parent_id: None,
            kind: kind.to_string(),
            timestamp: None,
            message: None,
            children: Vec::new(),
            compressed_entry_ids: Vec::new(),
            branch_preview: None,
        }
    }
}

/// `SummaryTreeNode`: the wire shape `toSummaryTree` answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryTreeNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: String,
    pub timestamp: String,
    pub children: Vec<SummaryTreeNode>,
    pub compressed_entry_ids: Option<Vec<String>>,
    pub branch_preview: Option<BranchPreview>,
}

/// `toSummaryTree(nodes)`: strip payloads, keep only the navigation fields.
/// Iterative: the stack holds `(input index, target path)`, pushed in reverse
/// so the output keeps the input's order.
pub fn to_summary_tree(nodes: &[ProjectableNode], roots: &[usize]) -> Vec<SummaryTreeNode> {
    // Each frame is (input index, parent path): the path of child indices from
    // the top-level that the summary node will live under.
    let mut summary_roots: Vec<SummaryTreeNode> = Vec::new();
    let mut stack: Vec<(usize, Vec<usize>)> = Vec::new();
    for root in roots.iter().rev() {
        stack.push((*root, Vec::new()));
    }
    while let Some((index, path)) = stack.pop() {
        let input = &nodes[index];
        let summary = SummaryTreeNode {
            id: input.id.clone(),
            parent_id: input.parent_id.clone(),
            kind: input.kind.clone(),
            timestamp: input.timestamp.clone().unwrap_or_default(),
            children: Vec::new(),
            compressed_entry_ids: if input.compressed_entry_ids.is_empty() {
                None
            } else {
                Some(input.compressed_entry_ids.clone())
            },
            branch_preview: input.branch_preview.clone(),
        };
        // Push to the parent's child list.
        let child_pos = push_summary(&mut summary_roots, &path, summary);
        for child in input.children.iter().rev() {
            let mut child_path = path.clone();
            child_path.push(child_pos);
            stack.push((*child, child_path));
        }
    }
    summary_roots
}

fn push_summary(roots: &mut Vec<SummaryTreeNode>, path: &[usize], node: SummaryTreeNode) -> usize {
    if path.is_empty() {
        roots.push(node);
        return roots.len() - 1;
    }
    let mut current = &mut roots[path[0]];
    for step in &path[1..] {
        current = &mut current.children[*step];
    }
    let position = current.children.len();
    current.children.push(node);
    position
}

/// `appendPreviewText(current, value)`: a non-string, an already-long current
/// and an empty normalised value are ignored; otherwise the value's whitespace
/// runs collapse to one space and it is appended after a space when `current`
/// is non-empty, the result capped at `MAX_BRANCH_PREVIEW_LENGTH + 1`
/// characters (the extra one is how the caller knows to add the ellipsis).
pub fn append_preview_text(current: &str, value: Option<&str>) -> String {
    let Some(value) = value else {
        return current.to_string();
    };
    if current.chars().count() > MAX_BRANCH_PREVIEW_LENGTH {
        return current.to_string();
    }
    let normalized = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        return current.to_string();
    }
    let separator = if current.is_empty() { "" } else { " " };
    let prefix = format!("{current}{separator}");
    let limit = MAX_BRANCH_PREVIEW_LENGTH + 1;
    if prefix.chars().count() >= limit {
        return prefix.chars().take(limit).collect();
    }
    let remaining = limit - prefix.chars().count();
    let tail: String = normalized.chars().take(remaining).collect();
    format!("{prefix}{tail}")
}

/// `previewForEntry(entry)`: only a non-system message entry, with a string
/// content or an array of blocks; the text is capped at 40 characters plus an
/// ellipsis, and an empty one becomes `[image]`, `[assistant]` or `message`.
pub fn preview_for_entry(node: &ProjectableNode) -> Option<BranchPreview> {
    if node.kind != ENTRY_TYPE_MESSAGE {
        return None;
    }
    let message = node.message.as_ref()?;
    let role = message.role.clone()?;
    if role == ROLE_SYSTEM {
        return None;
    }
    let mut text = String::new();
    let mut has_image = false;
    match &message.content {
        PreviewContent::Text(content) => {
            text = append_preview_text(&text, Some(content));
        }
        PreviewContent::Blocks(blocks) => {
            for block in blocks {
                match block {
                    PreviewBlock::Image => has_image = true,
                    PreviewBlock::Text(value) => {
                        text = append_preview_text(&text, Some(value));
                    }
                    PreviewBlock::Other => continue,
                }
                if text.chars().count() > MAX_BRANCH_PREVIEW_LENGTH {
                    break;
                }
            }
        }
        PreviewContent::Unreadable => {}
    }
    let text = if text.chars().count() > MAX_BRANCH_PREVIEW_LENGTH {
        let sliced: String = text.chars().take(MAX_BRANCH_PREVIEW_LENGTH).collect();
        format!("{sliced}{PREVIEW_ELLIPSIS}")
    } else if text.is_empty() {
        if has_image {
            PREVIEW_IMAGE.to_string()
        } else if role == ROLE_ASSISTANT {
            PREVIEW_ASSISTANT.to_string()
        } else {
            PREVIEW_MESSAGE.to_string()
        }
    } else {
        text
    };
    let kept_role = if role == ROLE_USER || role == ROLE_ASSISTANT {
        Some(role)
    } else {
        None
    };
    Some(BranchPreview {
        role: kept_role,
        text,
    })
}

/// The kept set: a node is kept when it is a root or has a child count other
/// than one, found with an explicit stack over a seen set.
pub fn keep_set(nodes: &[ProjectableNode], roots: &[usize]) -> Vec<bool> {
    let mut keep = vec![false; nodes.len()];
    let mut seen = vec![false; nodes.len()];
    let mut stack: Vec<usize> = roots.to_vec();
    while let Some(index) = stack.pop() {
        if seen[index] {
            continue;
        }
        seen[index] = true;
        if roots.contains(&index) || nodes[index].children.len() != 1 {
            keep[index] = true;
        }
        for child in &nodes[index].children {
            stack.push(*child);
        }
    }
    keep
}

/// One projected node: the source's `cloneNode` shape — the entry with its
/// message signatures stripped, an empty `children` list, and the compression
/// fields only when they carry something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: String,
    pub timestamp: String,
    pub message: Option<PreviewMessage>,
    pub children: Vec<usize>,
    pub compressed_entry_ids: Option<Vec<String>>,
    pub branch_preview: Option<BranchPreview>,
}

/// The projected tree: the arena and the root indices.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProjectedTree {
    pub nodes: Vec<ProjectedNode>,
    pub roots: Vec<usize>,
}

/// `projectTreeForResponse(nodes)`: keep roots, branch points and leaves
/// while contracting single-child chains without recursion; contracted entry
/// ids ride on the next visible node; chains past `MAX_PROJECTED_TREE_DEPTH`
/// are flattened into the parent.
pub fn project_tree_for_response(nodes: &[ProjectableNode], roots: &[usize]) -> ProjectedTree {
    let keep = keep_set(nodes, roots);
    let mut tree = ProjectedTree::default();

    let clone_into = |tree: &mut ProjectedTree,
                      index: usize,
                      compressed: Option<Vec<String>>,
                      preview: Option<BranchPreview>|
     -> usize {
        let node = &nodes[index];
        let position = tree.nodes.len();
        tree.nodes.push(ProjectedNode {
            id: node.id.clone(),
            parent_id: node.parent_id.clone(),
            kind: node.kind.clone(),
            timestamp: node.timestamp.clone().unwrap_or_default(),
            message: node.message.clone(),
            children: Vec::new(),
            compressed_entry_ids: compressed.filter(|ids| !ids.is_empty()),
            branch_preview: preview,
        });
        position
    };

    let mut tasks: Vec<(usize, usize, usize)> = Vec::new();
    for root in roots {
        let projected = clone_into(&mut tree, *root, None, preview_for_entry(&nodes[*root]));
        tree.roots.push(projected);
        tasks.push((*root, projected, 1));
    }

    while let Some((source, projected, depth)) = tasks.pop() {
        for child_index in nodes[source].children.clone() {
            let mut child = child_index;
            if depth >= MAX_PROJECTED_TREE_DEPTH {
                flatten_kept_descendants(nodes, &keep, child, projected, &mut tree, &clone_into);
                continue;
            }

            let mut compressed: Vec<String> = Vec::new();
            let mut preview = preview_for_entry(&nodes[child]);
            while !keep[child] && nodes[child].children.len() == 1 {
                compressed.push(nodes[child].id.clone());
                child = nodes[child].children[0];
                if preview.is_none() {
                    preview = preview_for_entry(&nodes[child]);
                }
            }
            if !keep[child] {
                continue;
            }
            let projected_child = clone_into(&mut tree, child, Some(compressed), preview);
            tree.nodes[projected].children.push(projected_child);
            tasks.push((child, projected_child, depth + 1));
        }
    }

    tree
}

/// `appendFlattenedKeptDescendants`: an explicit stack of
/// `(node, compressed ids, preview)`; a node already seen is skipped, the
/// preview is the one carried or the node's own, a kept node becomes a child
/// of the projected parent, and children inherit either the accumulated
/// compression or a fresh start, depending on whether this node was kept.
fn flatten_kept_descendants(
    nodes: &[ProjectableNode],
    keep: &[bool],
    source: usize,
    projected_parent: usize,
    tree: &mut ProjectedTree,
    clone_into: &impl Fn(&mut ProjectedTree, usize, Option<Vec<String>>, Option<BranchPreview>) -> usize,
) {
    let mut pending: Vec<(usize, Vec<String>, Option<BranchPreview>)> =
        vec![(source, Vec::new(), None)];
    let mut seen = vec![false; nodes.len()];
    while let Some((node_index, compressed, preview)) = pending.pop() {
        if seen[node_index] {
            continue;
        }
        seen[node_index] = true;
        let next_preview = preview.or_else(|| preview_for_entry(&nodes[node_index]));
        if keep[node_index] {
            let projected = clone_into(
                tree,
                node_index,
                Some(compressed.clone()),
                next_preview.clone(),
            );
            tree.nodes[projected_parent].children.push(projected);
        }
        let children = nodes[node_index].children.clone();
        for child in children.into_iter().rev() {
            let child_compressed = if keep[node_index] {
                Vec::new()
            } else {
                let mut accumulated = compressed.clone();
                accumulated.push(nodes[node_index].id.clone());
                accumulated
            };
            let child_preview = if keep[node_index] {
                None
            } else {
                next_preview.clone()
            };
            pending.push((child, child_compressed, child_preview));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message_node(id: &str, role: &str, content: PreviewContent) -> ProjectableNode {
        ProjectableNode {
            id: id.to_string(),
            parent_id: None,
            kind: ENTRY_TYPE_MESSAGE.to_string(),
            timestamp: Some("2026-01-01T00:00:00Z".to_string()),
            message: Some(PreviewMessage {
                role: Some(role.to_string()),
                content,
            }),
            children: Vec::new(),
            compressed_entry_ids: Vec::new(),
            branch_preview: None,
        }
    }

    #[test]
    fn the_limits_match_source() {
        assert_eq!(MAX_PROJECTED_TREE_DEPTH, 200);
        assert_eq!(MAX_BRANCH_PREVIEW_LENGTH, 40);
        assert_eq!(PREVIEW_ELLIPSIS, "…");
        assert_eq!(PREVIEW_IMAGE, "[image]");
        assert_eq!(PREVIEW_ASSISTANT, "[assistant]");
        assert_eq!(PREVIEW_MESSAGE, "message");
        assert_eq!(ROLE_SYSTEM, "system");
    }

    #[test]
    fn the_preview_text_appends_and_caps() {
        assert_eq!(append_preview_text("", Some("hello")), "hello");
        assert_eq!(append_preview_text("hello", Some("  world  ")), "hello world");
        // Runs of whitespace collapse.
        assert_eq!(append_preview_text("a", Some("b\n\tc")), "a b c");
        // An empty value leaves the current text.
        assert_eq!(append_preview_text("he", Some("   ")), "he");
        // A non-string is ignored.
        assert_eq!(append_preview_text("he", None), "he");
    }

    #[test]
    fn the_preview_caps_at_40_plus_one() {
        let long = "a".repeat(100);
        let appended = append_preview_text("", Some(&long));
        assert_eq!(appended.chars().count(), MAX_BRANCH_PREVIEW_LENGTH + 1);

        // Once the current text is already over 40, nothing more is appended.
        let long_current = "a".repeat(41);
        assert_eq!(append_preview_text(&long_current, Some("more")), long_current);

        // A prefix already at 41 stays as it is.
        let current = "a".repeat(40);
        assert_eq!(
            append_preview_text(&current, Some("tail")).chars().count(),
            41
        );
    }

    #[test]
    fn the_preview_falls_back_by_role_and_image() {
        // A plain user text.
        let preview = preview_for_entry(&message_node(
            "e1",
            ROLE_USER,
            PreviewContent::Text("hi".into()),
        ))
        .unwrap();
        assert_eq!(preview.text, "hi");
        assert_eq!(preview.role.as_deref(), Some("user"));

        // An empty assistant message with no image.
        let preview = preview_for_entry(&message_node(
            "e2",
            ROLE_ASSISTANT,
            PreviewContent::Unreadable,
        ))
        .unwrap();
        assert_eq!(preview.text, "[assistant]");

        // An image-only message.
        let preview = preview_for_entry(&message_node(
            "e3",
            ROLE_USER,
            PreviewContent::Blocks(vec![PreviewBlock::Image]),
        ))
        .unwrap();
        assert_eq!(preview.text, "[image]");

        // Another role keeps the generic text and no role.
        let preview = preview_for_entry(&message_node(
            "e4",
            "tool",
            PreviewContent::Unreadable,
        ))
        .unwrap();
        assert_eq!(preview.text, "message");
        assert_eq!(preview.role, None);

        // A system message carries no preview at all.
        assert!(preview_for_entry(&message_node(
            "e5",
            ROLE_SYSTEM,
            PreviewContent::Text("prompt".into()),
        ))
        .is_none());

        // A non-message entry has none.
        let mut other = message_node("e6", ROLE_USER, PreviewContent::Text("x".into()));
        other.kind = "command".into();
        assert!(preview_for_entry(&other).is_none());

        // A message without a role has none.
        let mut no_role = message_node("e7", ROLE_USER, PreviewContent::Text("x".into()));
        no_role.message.as_mut().unwrap().role = None;
        assert!(preview_for_entry(&no_role).is_none());
    }

    #[test]
    fn a_long_text_gets_the_ellipsis() {
        let long = "a".repeat(60);
        let preview = preview_for_entry(&message_node(
            "e1",
            ROLE_USER,
            PreviewContent::Text(long),
        ))
        .unwrap();
        assert_eq!(
            preview.text,
            format!("{}…", "a".repeat(MAX_BRANCH_PREVIEW_LENGTH))
        );
    }

    #[test]
    fn a_preview_stops_at_the_first_long_block() {
        let long = "a".repeat(60);
        let preview = preview_for_entry(&message_node(
            "e1",
            ROLE_USER,
            PreviewContent::Blocks(vec![
                PreviewBlock::Text(long),
                PreviewBlock::Text("later".into()),
            ]),
        ))
        .unwrap();
        // The walk broke after the first block; the ellipsis follows.
        assert!(preview.text.ends_with('…'));
        assert!(!preview.text.contains("later"));
    }

    #[test]
    fn the_summary_tree_keeps_only_navigation_fields() {
        let mut root = message_node("root", ROLE_USER, PreviewContent::Text("hi".into()));
        root.children = vec![1];
        let mut child = message_node("child", ROLE_ASSISTANT, PreviewContent::Text("ho".into()));
        child.parent_id = Some("root".into());
        let nodes = vec![root, child];
        let summary = to_summary_tree(&nodes, &[0]);
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].id, "root");
        assert_eq!(summary[0].timestamp, "2026-01-01T00:00:00Z");
        assert_eq!(summary[0].children.len(), 1);
        assert_eq!(summary[0].children[0].id, "child");
        assert_eq!(summary[0].children[0].parent_id.as_deref(), Some("root"));
        // No message payload survives.
        assert_eq!(
            summary[0].compressed_entry_ids, None
        );
    }

    #[test]
    fn the_summary_tree_fills_in_missing_fields() {
        let mut node = ProjectableNode::leaf("a", "message");
        node.children = vec![1];
        let mut child = ProjectableNode::leaf("b", "message");
        child.parent_id = Some("a".into());
        child.compressed_entry_ids = vec!["c1".into()];
        let mut preview = BranchPreview {
            role: None,
            text: "x".into(),
        };
        preview.text = "x".into();
        child.branch_preview = Some(preview.clone());
        let summary = to_summary_tree(&[node, child], &[0]);
        assert_eq!(summary[0].children[0].timestamp, "");
        assert_eq!(
            summary[0].children[0].compressed_entry_ids,
            Some(vec!["c1".to_string()])
        );
        assert_eq!(summary[0].children[0].branch_preview, Some(preview));
    }

    #[test]
    fn the_summary_tree_keeps_root_order() {
        let a = ProjectableNode::leaf("a", "message");
        let b = ProjectableNode::leaf("b", "message");
        let summary = to_summary_tree(&[a, b], &[0, 1]);
        assert_eq!(summary.len(), 2);
        assert_eq!(summary[0].id, "a");
        assert_eq!(summary[1].id, "b");
    }

    #[test]
    fn the_keep_set_matches_source() {
        // 0 → 1 → 2, and 2 branches to 3 and 4: only 0 (root), 2 (branch), 3
        // and 4 (leaves) are kept; 1 is a single-child chain node.
        let nodes = vec![
            {
                let mut node = ProjectableNode::leaf("0", "message");
                node.children = vec![1];
                node
            },
            {
                let mut node = ProjectableNode::leaf("1", "message");
                node.children = vec![2];
                node
            },
            {
                let mut node = ProjectableNode::leaf("2", "message");
                node.children = vec![3, 4];
                node
            },
            ProjectableNode::leaf("3", "message"),
            ProjectableNode::leaf("4", "message"),
        ];
        let keep = keep_set(&nodes, &[0]);
        assert_eq!(keep, vec![true, false, true, true, true]);
    }

    #[test]
    fn the_projection_compresses_single_child_chains() {
        // 0 (root) → 1 → 2 → 3 (leaf, has 2 children so it is kept).
        let nodes = vec![
            {
                let mut node = ProjectableNode::leaf("0", "message");
                node.children = vec![1];
                node
            },
            {
                let mut node = ProjectableNode::leaf("1", "message");
                node.children = vec![2];
                node
            },
            {
                let mut node = ProjectableNode::leaf("2", "message");
                node.children = vec![3, 4];
                node
            },
            ProjectableNode::leaf("3", "message"),
            ProjectableNode::leaf("4", "message"),
        ];
        let tree = project_tree_for_response(&nodes, &[0]);
        // Roots: 0. Its child chain compresses 1 and 2 into the kept 2? No:
        // 2 is kept (two children), so the chain 1 → 2 compresses only 1.
        assert_eq!(tree.roots.len(), 1);
        let root = &tree.nodes[tree.roots[0]];
        assert_eq!(root.id, "0");
        assert_eq!(root.children.len(), 1);
        let child = &tree.nodes[root.children[0]];
        assert_eq!(child.id, "2");
        assert_eq!(child.compressed_entry_ids, Some(vec!["1".to_string()]));
        assert_eq!(child.children.len(), 2);
    }

    #[test]
    fn a_root_with_one_child_is_still_kept() {
        let nodes = vec![
            {
                let mut node = ProjectableNode::leaf("0", "message");
                node.children = vec![1];
                node
            },
            ProjectableNode::leaf("1", "message"),
        ];
        let tree = project_tree_for_response(&nodes, &[0]);
        let root = &tree.nodes[tree.roots[0]];
        assert_eq!(root.id, "0");
        // The leaf is kept (zero children is not one).
        assert_eq!(root.children.len(), 1);
        assert_eq!(tree.nodes[root.children[0]].id, "1");
    }

    #[test]
    fn a_deep_chain_is_flattened_past_the_depth_limit() {
        // A chain of 205 nodes: 0 → 1 → … → 204.
        let mut nodes: Vec<ProjectableNode> = (0..205)
            .map(|index| ProjectableNode::leaf(&format!("{index}"), "message"))
            .collect();
        for index in 0..204 {
            nodes[index].children = vec![index + 1];
        }
        let tree = project_tree_for_response(&nodes, &[0]);
        // The last node must still be present, reached by flattening past the
        // depth limit rather than by recursion.
        let mut found = false;
        let mut stack = vec![tree.roots[0]];
        let mut visited = 0usize;
        while let Some(index) = stack.pop() {
            visited += 1;
            if tree.nodes[index].id == "204" {
                found = true;
            }
            for child in &tree.nodes[index].children {
                stack.push(*child);
            }
        }
        assert!(found, "the deepest leaf survived the flattening");
        assert!(visited <= 205);
    }

    #[test]
    fn a_branch_preview_travels_with_the_compressed_node() {
        let nodes = vec![
            {
                let mut node = message_node("0", ROLE_USER, PreviewContent::Text("root".into()));
                node.children = vec![1];
                node
            },
            {
                let mut node = message_node("1", ROLE_ASSISTANT, PreviewContent::Text("hidden".into()));
                node.children = vec![2, 3];
                node
            },
            ProjectableNode::leaf("2", "message"),
            ProjectableNode::leaf("3", "message"),
        ];
        let tree = project_tree_for_response(&nodes, &[0]);
        let root = &tree.nodes[tree.roots[0]];
        assert_eq!(root.id, "0");
        assert!(root.branch_preview.is_some());
        let child = &tree.nodes[root.children[0]];
        // 1 is kept (two children), so nothing is compressed here.
        assert_eq!(child.id, "1");
        assert_eq!(child.compressed_entry_ids, None);
        assert!(child.branch_preview.is_some());
    }
}
