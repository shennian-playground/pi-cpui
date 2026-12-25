//! Translated from pi-web hooks/useTurnNavigation.ts, function by function:
//! `getUserPreview` (a string content trimmed as it is; a block list keeps
//! only `type === "text"` blocks, joined with `"\n"` and trimmed),
//! `countToolCalls` (0 unless `role === "assistant"` and the content is a
//! list; counts `type === "toolCall"` blocks — "a reply can both answer and
//! call tools, so this counts blocks rather than text-less messages"),
//! `getAssistantAnswerMarkdown` (the answer blocks of
//! `splitFinalAssistantBlocks`, text blocks joined with `"\n\n"` and trimmed),
//! `createTurnNodes` (`topRatio: 0`, `targetTurn`, `index`),
//! `NAVIGATION_ACTIVE_LOCK_MS = 1600` and `MEASURE_THROTTLE_MS = 150`,
//! `lockActiveNode` (a lock until `now + 1600` and the index set),
//! `syncActiveNode` (a live lock pins the index; otherwise the node whose
//! measured `scrollTop` is nearest `scrollTop + clientHeight * 0.3`, ties
//! keeping the earlier node, and none when nothing was measured),
//! `updateScroll` (`scrollHeight - clientHeight > 20` shows the rail),
//! `measureNow` (walk the messages with the streaming reply appended last;
//! a non-anchor non-assistant message only contributes its labels to the
//! current turn; an anchor opens a new turn with `scrollTop = elementRect.top -
//! containerRect.top + scrollEl.scrollTop` or null, and its labels copied; a
//! reply's labels append, its tool calls count, and its answer markdown makes
//! a preview; a turn opened by a hidden message takes its first reply's top as
//! its `scrollTop`; then nodes are built, `allNodesRef` and the state set,
//! `visible` recomputed and the active node synced; and a pending navigation is
//! applied — an assistant target from the preview's element, a heading from
//! the `h1, h2, h3` at the index, both with `top - containerTop + scrollTop` —
//! scrolling to `max(0, targetTop - clientHeight * 0.3)` smoothly and locking
//! the node), `measureNodes` (one throttled measure per 150 ms),
//! `scrollToNode` (lock, reveal when the turn was never measured, else scroll
//! to `max(0, scrollTop - clientHeight * 0.3)`), `scrollToAssistant` and
//! `scrollToHeading` (the same anchor view, `behavior: "smooth"`), the
//! `ResizeObserver` layout effect, the 50 ms effect on the messages and the
//! scroll listener while active.
//!
//! TODO(untranslated): `getBoundingClientRect`, `scrollTo`, `querySelectorAll`,
//! `ResizeObserver`, `Element` handles and `setTimeout` — DOM; the measure,
//! the anchor arithmetic, the lock and all four jump targets are below.
//! TODO(untranslated): `useState`/`useRef`/`useEffect`/`useLayoutEffect` —
//! React; the state is `TurnNavigationState`.
//! Integration: `hasTurnRef`, `isHiddenMessage`, `splitFinalAssistantBlocks`
//! (lib/message-display.ts) and the message types (lib/types.ts) are other
//! lines' files; the message shapes are reduced here to what the functions
//! read.

pub const MODULE: &str = "hooks/useTurnNavigation.ts";

/// A navigation lock holds the active node this long.
pub const NAVIGATION_ACTIVE_LOCK_MS: u64 = 1600;
/// Measure throttling: one measure per this long.
pub const MEASURE_THROTTLE_MS: u64 = 150;
/// `visible`: `scrollHeight - clientHeight > 20`.
pub const RAIL_VISIBLE_OVERFLOW_PX: f64 = 20.0;
/// The active node is the one nearest this share of the viewport.
pub const ACTIVE_NODE_FOCUS_RATIO: f64 = 0.3;
/// The jump target leaves this share of the viewport above the target.
pub const JUMP_OFFSET_RATIO: f64 = 0.3;
/// The selector the heading jumps use.
pub const HEADING_SELECTOR: &str = "h1, h2, h3";
/// The effect that measures after a message/labels change.
pub const MEASURE_DEBOUNCE_MS: u64 = 50;
/// The two joiners.
pub const USER_PREVIEW_JOINER: &str = "\n";
pub const ASSISTANT_PREVIEW_JOINER: &str = "\n\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentBlock {
    Text(String),
    ToolCall,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentMessage {
    pub role: String,
    /// `None` when the content is a plain string.
    pub blocks: Option<Vec<ContentBlock>>,
    pub text: Option<String>,
}

/// `getUserPreview`: a string content trimmed; a block list keeps the text
/// blocks, joined with `"\n"`, trimmed.
pub fn get_user_preview(message: &AgentMessage) -> String {
    if let Some(text) = &message.text {
        return text.trim().to_string();
    }
    let lines: Vec<&str> = message
        .blocks
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .filter_map(|block| match block {
            ContentBlock::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    lines.join(USER_PREVIEW_JOINER).trim().to_string()
}

/// `countToolCalls`: only an assistant message with a block list, and only
/// `toolCall` blocks.
pub fn count_tool_calls(message: &AgentMessage) -> usize {
    if message.role != "assistant" {
        return 0;
    }
    message
        .blocks
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .filter(|block| matches!(block, ContentBlock::ToolCall))
        .count()
}

/// `getAssistantAnswerMarkdown`: only an assistant message; its answer blocks'
/// text joined with `"\n\n"`, trimmed. `split` is the caller's
/// `splitFinalAssistantBlocks` reduced to the answer blocks.
pub fn get_assistant_answer_markdown(
    message: &AgentMessage,
    answer_blocks: impl Fn(&AgentMessage) -> Vec<ContentBlock>,
) -> String {
    if message.role != "assistant" {
        return String::new();
    }
    answer_blocks(message)
        .iter()
        .filter_map(|block| match block {
            ContentBlock::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(ASSISTANT_PREVIEW_JOINER)
        .trim()
        .to_string()
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssistantPreview {
    pub markdown: String,
    /// Whether the preview has an element to measure/scroll to (the source's
    /// `element: HTMLDivElement | null`).
    pub has_element: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TurnInfo {
    pub user_preview: String,
    pub assistant_previews: Vec<AssistantPreview>,
    pub scroll_top: Option<f64>,
    pub tool_count: usize,
    pub labels: Vec<String>,
}

impl TurnInfo {
    pub fn new(user_preview: String, labels: Vec<String>, scroll_top: Option<f64>) -> Self {
        Self {
            user_preview,
            assistant_previews: Vec::new(),
            scroll_top,
            tool_count: 0,
            labels,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeInfo {
    pub top_ratio: f64,
    pub target_turn: TurnInfo,
    pub index: usize,
}

/// `createTurnNodes`.
pub fn create_turn_nodes(turns: Vec<TurnInfo>) -> Vec<NodeInfo> {
    turns
        .into_iter()
        .enumerate()
        .map(|(index, turn)| NodeInfo {
            top_ratio: 0.0,
            target_turn: turn,
            index,
        })
        .collect()
}

/// One message as `measureNow` walks it: whether it is an anchor, its labels,
/// whether it has an element and where that element sits in the container's
/// scroll coordinates (`element.top - container.top + scrollTop`).
#[derive(Debug, Clone, PartialEq)]
pub struct MeasuredMessage {
    pub message: AgentMessage,
    pub is_anchor: bool,
    pub labels: Vec<String>,
    /// `None` when the message renders no element (a hidden anchor).
    pub element_scroll_top: Option<f64>,
    /// The answer blocks, for `getAssistantAnswerMarkdown`.
    pub answer_blocks: Vec<ContentBlock>,
    /// `isHiddenMessage(message)` for the anchor this message opens
    /// (`true` when the message renders no element of its own).
    pub hidden_message: bool,
}

/// `measureNow`'s walk: returns the turns it built. The streaming reply, when
/// given, is appended last and is never an anchor.
pub fn measure_turns(
    messages: &[MeasuredMessage],
    streaming: Option<MeasuredMessage>,
) -> Vec<TurnInfo> {
    let mut all: Vec<MeasuredMessage> = messages.to_vec();
    if let Some(streaming) = streaming {
        all.push(streaming);
    }
    let mut turns: Vec<TurnInfo> = Vec::new();
    let mut current: Option<TurnInfo> = None;
    let mut current_hidden = false;
    for measured in &all {
        let is_anchor = measured.is_anchor;
        let labels = &measured.labels;
        if !is_anchor && measured.message.role != "assistant" {
            // Neither a turn nor a reply: its labels count in its turn.
            if !labels.is_empty() {
                if let Some(turn) = current.as_mut() {
                    turn.labels.extend(labels.clone());
                }
            }
            continue;
        }
        if is_anchor {
            if let Some(turn) = current.take() {
                turns.push(turn);
            }
            current_hidden = measured.hidden_message;
            current = Some(TurnInfo::new(
                get_user_preview(&measured.message),
                labels.clone(),
                measured.element_scroll_top,
            ));
            continue;
        }
        let Some(turn) = current.as_mut() else {
            continue;
        };
        // A turn a hidden message opened starts where its first reply shows.
        if turn.scroll_top.is_none()
            && measured.element_scroll_top.is_some()
            && current_hidden
        {
            turn.scroll_top = measured.element_scroll_top;
        }
        turn.labels.extend(labels.clone());
        turn.tool_count += count_tool_calls(&measured.message);
        let answer_blocks = if measured.answer_blocks.is_empty() {
            measured.message.blocks.clone().unwrap_or_default()
        } else {
            measured.answer_blocks.clone()
        };
        let markdown =
            get_assistant_answer_markdown(&measured.message, |_| answer_blocks.clone());
        if !markdown.is_empty() {
            turn.assistant_previews.push(AssistantPreview {
                markdown,
                has_element: measured.element_scroll_top.is_some(),
            });
        }
    }
    if let Some(turn) = current.take() {
        turns.push(turn);
    }
    turns
}

/// `syncActiveNode`'s unlocked choice: the measured node nearest
/// `scrollTop + clientHeight * 0.3`, ties keeping the earlier node.
pub fn nearest_node_index(scroll_top: f64, client_height: f64, nodes: &[NodeInfo]) -> Option<usize> {
    let focus_top = scroll_top + client_height * ACTIVE_NODE_FOCUS_RATIO;
    let measured: Vec<&NodeInfo> = nodes
        .iter()
        .filter(|node| node.target_turn.scroll_top.is_some())
        .collect();
    let mut best: Option<&NodeInfo> = None;
    for node in measured {
        let distance = (node.target_turn.scroll_top.unwrap_or(0.0) - focus_top).abs();
        let best_distance = best
            .map(|best| {
                (best.target_turn.scroll_top.unwrap_or(0.0) - focus_top).abs()
            })
            .unwrap_or(f64::INFINITY);
        // Strictly nearer: a tie keeps the earlier node, as `reduce` does.
        if best.is_none() || distance < best_distance {
            best = Some(node);
        }
    }
    best.map(|node| node.index)
}

/// `updateScroll`'s visibility: `scrollHeight - clientHeight > 20`.
pub fn rail_visible(scroll_height: f64, client_height: f64) -> bool {
    scroll_height - client_height > RAIL_VISIBLE_OVERFLOW_PX
}

/// `scrollToNode`'s target: `Math.max(0, scrollTop - clientHeight * 0.3)`.
pub fn node_scroll_target(scroll_top: f64, client_height: f64) -> f64 {
    (scroll_top - client_height * JUMP_OFFSET_RATIO).max(0.0)
}

/// `scrollToAssistant`/`scrollToHeading`'s target:
/// `Math.max(0, elementTop - containerTop + scrollTop - clientHeight * 0.3)`.
pub fn element_scroll_target(
    element_top: f64,
    container_top: f64,
    scroll_top: f64,
    client_height: f64,
) -> f64 {
    (element_top - container_top + scroll_top - client_height * JUMP_OFFSET_RATIO).max(0.0)
}

/// `shouldMeasure = active || pending`.
pub fn should_measure(active: bool, pending: bool) -> bool {
    active || pending
}

/// What a jump asks for: which anchor of which node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JumpTarget {
    User,
    Assistant { assistant_index: usize },
    Heading { assistant_index: usize, heading_index: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingNavigation {
    pub node_index: usize,
    pub target: JumpTarget,
}

/// A jump's decision: scroll now, or reveal history and wait for a measure.
#[derive(Debug, Clone, PartialEq)]
pub enum JumpDecision {
    Scroll { target_top: f64, behavior: &'static str },
    RevealPending(PendingNavigation),
}

/// `scrollToNode`'s decision.
pub fn node_jump(node: &NodeInfo, client_height: f64) -> JumpDecision {
    match node.target_turn.scroll_top {
        Some(scroll_top) => JumpDecision::Scroll {
            target_top: node_scroll_target(scroll_top, client_height),
            behavior: "auto",
        },
        None => JumpDecision::RevealPending(PendingNavigation {
            node_index: node.index,
            target: JumpTarget::User,
        }),
    }
}

/// `scrollToAssistant`'s decision.
pub fn assistant_jump(
    node: &NodeInfo,
    assistant_index: usize,
    assistant_element_scroll_top: Option<f64>,
    _container_top: f64,
    _scroll_top: f64,
    client_height: f64,
) -> JumpDecision {
    match node
        .target_turn
        .assistant_previews
        .get(assistant_index)
        .filter(|preview| preview.has_element)
        .and_then(|_| assistant_element_scroll_top)
    {
        Some(element_scroll_top) => JumpDecision::Scroll {
            // The source computes it from the element's rect and the container's;
            // the caller hands that absolute top in.
            target_top: (element_scroll_top - client_height * JUMP_OFFSET_RATIO).max(0.0),
            behavior: "smooth",
        },
        None => JumpDecision::RevealPending(PendingNavigation {
            node_index: node.index,
            target: JumpTarget::Assistant { assistant_index },
        }),
    }
}

/// `scrollToHeading`'s decision: a missing answer or heading does nothing at
/// all (the source returns without a pending reveal for a missing heading
/// after a found answer).
pub fn heading_jump(
    node: &NodeInfo,
    assistant_index: usize,
    heading_index: usize,
    answer_present: bool,
    heading_element_scroll_top: Option<f64>,
    client_height: f64,
) -> Option<JumpDecision> {
    if !answer_present {
        return Some(JumpDecision::RevealPending(PendingNavigation {
            node_index: node.index,
            target: JumpTarget::Heading {
                assistant_index,
                heading_index,
            },
        }));
    }
    let heading = heading_element_scroll_top?;
    Some(JumpDecision::Scroll {
        target_top: (heading - client_height * JUMP_OFFSET_RATIO).max(0.0),
        behavior: "smooth",
    })
}

/// The lock the active node holds after a jump.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ActiveLock {
    pub index: Option<usize>,
    pub until: u64,
}

impl ActiveLock {
    /// `lockActiveNode(index)`: lock until `now + NAVIGATION_ACTIVE_LOCK_MS`.
    pub fn lock(&mut self, index: usize, now: u64) {
        self.index = Some(index);
        self.until = now + NAVIGATION_ACTIVE_LOCK_MS;
    }

    /// Whether the lock still holds.
    pub fn holds(&self, now: u64) -> bool {
        self.index.is_some() && now < self.until
    }
}

/// The hook's state.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TurnNavigationState {
    pub nodes: Vec<NodeInfo>,
    pub active_index: Option<usize>,
    pub visible: bool,
    pub pending: bool,
    pub lock: ActiveLock,
    pub pending_navigation: Option<PendingNavigation>,
    pub measure_throttle_armed: bool,
}

impl TurnNavigationState {
    /// `syncActiveNode` with the lock: a held lock pins the index; otherwise
    /// the nearest measured node, or none.
    pub fn sync_active_node(&mut self, scroll_top: f64, client_height: f64, now: u64) {
        if self.lock.holds(now) {
            self.active_index = self.lock.index;
            return;
        }
        self.lock = ActiveLock::default();
        self.active_index = nearest_node_index(scroll_top, client_height, &self.nodes);
    }

    /// After a measure: nodes replaced, the rail's visibility recomputed and
    /// the active node synced.
    pub fn after_measure(&mut self, turns: Vec<TurnInfo>, scroll_top: f64, scroll_height: f64, client_height: f64, now: u64) {
        self.nodes = create_turn_nodes(turns);
        self.visible = rail_visible(scroll_height, client_height);
        self.sync_active_node(scroll_top, client_height, now);
    }

    /// `measureNodes`: arms one throttle timer only.
    pub fn measure_nodes(&mut self) -> bool {
        if self.measure_throttle_armed {
            return false;
        }
        self.measure_throttle_armed = true;
        true
    }

    /// `revealPending`: remember the pending navigation and ask for history.
    pub fn reveal_pending(&mut self, pending: PendingNavigation) {
        self.pending_navigation = Some(pending);
        self.pending = true;
    }

    /// The pending navigation landing: clears the pending flag and locks the
    /// node. Returns the node index it locked, when the node exists and has a
    /// target top.
    pub fn land_pending(&mut self, target_top: Option<f64>, now: u64) -> Option<usize> {
        let pending = self.pending_navigation.clone()?;
        let node = self.nodes.get(pending.node_index)?;
        target_top?;
        self.pending_navigation = None;
        self.pending = false;
        let index = node.index;
        self.lock.lock(index, now);
        self.active_index = Some(index);
        Some(index)
    }

    /// `scrollToNode`: locks the node BEFORE checking whether it was
    /// measured; an unmeasured turn reveals history and waits.
    pub fn begin_node_jump(
        &mut self,
        node_index: usize,
        client_height: f64,
        now: u64,
    ) -> Option<JumpDecision> {
        let node = self.nodes.get(node_index)?.clone();
        self.lock.lock(node.index, now);
        self.active_index = Some(node.index);
        let decision = node_jump(&node, client_height);
        if let JumpDecision::RevealPending(pending) = &decision {
            self.reveal_pending(pending.clone());
        }
        Some(decision)
    }

    /// `scrollToAssistant`: a missing preview element reveals and waits
    /// without locking; a present one scrolls smoothly and locks.
    pub fn begin_assistant_jump(
        &mut self,
        node_index: usize,
        assistant_index: usize,
        assistant_element_scroll_top: Option<f64>,
        client_height: f64,
        now: u64,
    ) -> Option<JumpDecision> {
        let node = self.nodes.get(node_index)?.clone();
        let decision = assistant_jump(
            &node,
            assistant_index,
            assistant_element_scroll_top,
            0.0,
            0.0,
            client_height,
        );
        match &decision {
            JumpDecision::RevealPending(pending) => self.reveal_pending(pending.clone()),
            JumpDecision::Scroll { .. } => {
                self.lock.lock(node.index, now);
                self.active_index = Some(node.index);
            }
        }
        Some(decision)
    }

    /// `scrollToHeading`: a missing answer reveals (without locking); an
    /// existing answer with a missing heading does nothing at all; a present
    /// heading scrolls and locks.
    pub fn begin_heading_jump(
        &mut self,
        node_index: usize,
        assistant_index: usize,
        heading_index: usize,
        answer_present: bool,
        heading_element_scroll_top: Option<f64>,
        client_height: f64,
        now: u64,
    ) -> Option<JumpDecision> {
        let node = self.nodes.get(node_index)?.clone();
        let decision = heading_jump(
            &node,
            assistant_index,
            heading_index,
            answer_present,
            heading_element_scroll_top,
            client_height,
        )?;
        match &decision {
            JumpDecision::RevealPending(pending) => self.reveal_pending(pending.clone()),
            JumpDecision::Scroll { .. } => {
                self.lock.lock(node.index, now);
                self.active_index = Some(node.index);
            }
        }
        Some(decision)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(role: &str, text: Option<&str>, blocks: Option<Vec<ContentBlock>>) -> AgentMessage {
        AgentMessage {
            role: role.to_string(),
            blocks,
            text: text.map(|text| text.to_string()),
        }
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(NAVIGATION_ACTIVE_LOCK_MS, 1600);
        assert_eq!(MEASURE_THROTTLE_MS, 150);
        assert_eq!(RAIL_VISIBLE_OVERFLOW_PX, 20.0);
        assert_eq!(ACTIVE_NODE_FOCUS_RATIO, 0.3);
        assert_eq!(JUMP_OFFSET_RATIO, 0.3);
        assert_eq!(HEADING_SELECTOR, "h1, h2, h3");
        assert_eq!(MEASURE_DEBOUNCE_MS, 50);
        assert_eq!(USER_PREVIEW_JOINER, "\n");
        assert_eq!(ASSISTANT_PREVIEW_JOINER, "\n\n");
    }

    #[test]
    fn previews_match_source() {
        let plain = message("user", Some("  hello  "), None);
        assert_eq!(get_user_preview(&plain), "hello");
        let blocks = message(
            "user",
            None,
            Some(vec![
                ContentBlock::Text("a".into()),
                ContentBlock::ToolCall,
                ContentBlock::Text("b".into()),
            ]),
        );
        assert_eq!(get_user_preview(&blocks), "a\nb");
        // Nothing but non-text blocks: an empty preview.
        let empty = message("user", None, Some(vec![ContentBlock::ToolCall]));
        assert_eq!(get_user_preview(&empty), "");
    }

    #[test]
    fn tool_calls_count_blocks_on_assistant_messages_only() {
        let assistant = message(
            "assistant",
            None,
            Some(vec![
                ContentBlock::Text("answer".into()),
                ContentBlock::ToolCall,
                ContentBlock::ToolCall,
            ]),
        );
        assert_eq!(count_tool_calls(&assistant), 2);
        assert_eq!(
            count_tool_calls(&message("user", Some("hi"), None)),
            0
        );
        // No block list at all.
        assert_eq!(count_tool_calls(&message("assistant", Some("x"), None)), 0);
    }

    #[test]
    fn the_answer_markdown_joins_its_text_blocks() {
        let assistant = message("assistant", None, None);
        let markdown = get_assistant_answer_markdown(&assistant, |_| {
            vec![
                ContentBlock::Text("first".into()),
                ContentBlock::ToolCall,
                ContentBlock::Text("second".into()),
            ]
        });
        assert_eq!(markdown, "first\n\nsecond");
        // A non-assistant message has no answer.
        let user = message("user", Some("hi"), None);
        assert_eq!(
            get_assistant_answer_markdown(&user, |_| vec![ContentBlock::Text("x".into())]),
            ""
        );
    }
}

#[cfg(test)]
mod use_turn_navigation_extra_tests {
    use super::*;

    fn measured(message: AgentMessage, is_anchor: bool, scroll_top: Option<f64>) -> MeasuredMessage {
        MeasuredMessage {
            message,
            is_anchor,
            labels: Vec::new(),
            element_scroll_top: scroll_top,
            answer_blocks: Vec::new(),
            hidden_message: false,
        }
    }

    #[test]
    fn the_walk_builds_one_turn_per_anchor() {
        let messages = vec![
            measured(
                AgentMessage {
                    role: "user".into(),
                    blocks: None,
                    text: Some("ask".into()),
                },
                true,
                Some(0.0),
            ),
            measured(
                AgentMessage {
                    role: "assistant".into(),
                    blocks: Some(vec![ContentBlock::Text("answer".into())]),
                    text: None,
                },
                false,
                Some(40.0),
            ),
        ];
        let turns = measure_turns(&messages, None);
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].user_preview, "ask");
        assert_eq!(turns[0].scroll_top, Some(0.0));
        assert_eq!(turns[0].assistant_previews.len(), 1);
        assert_eq!(turns[0].assistant_previews[0].markdown, "answer");
    }

    #[test]
    fn a_streaming_reply_joins_the_last_turn_but_is_never_an_anchor() {
        let messages = vec![measured(
            AgentMessage {
                role: "user".into(),
                blocks: None,
                text: Some("ask".into()),
            },
            true,
            Some(0.0),
        )];
        let streaming = measured(
            AgentMessage {
                role: "assistant".into(),
                blocks: Some(vec![ContentBlock::Text("partial".into())]),
                text: None,
            },
            false,
            None,
        );
        let turns = measure_turns(&messages, Some(streaming));
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].assistant_previews.len(), 1);
        assert!(!turns[0].assistant_previews[0].has_element);
    }

    #[test]
    fn a_non_anchor_non_assistant_message_only_feeds_its_turn() {
        let mut tool = measured(
            AgentMessage {
                role: "tool".into(),
                blocks: None,
                text: None,
            },
            false,
            Some(80.0),
        );
        tool.labels = vec!["a".into(), "b".into()];
        let messages = vec![
            measured(
                AgentMessage {
                    role: "user".into(),
                    blocks: None,
                    text: Some("ask".into()),
                },
                true,
                Some(0.0),
            ),
            tool,
        ];
        let turns = measure_turns(&messages, None);
        assert_eq!(turns[0].labels, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(turns[0].assistant_previews.len(), 0);
    }

    #[test]
    fn a_reply_counts_its_tool_calls_and_previews() {
        let mut reply = measured(
            AgentMessage {
                role: "assistant".into(),
                blocks: Some(vec![ContentBlock::ToolCall, ContentBlock::Text("x".into())]),
                text: None,
            },
            false,
            Some(50.0),
        );
        reply.answer_blocks = vec![ContentBlock::Text("x".into())];
        let messages = vec![
            measured(
                AgentMessage {
                    role: "user".into(),
                    blocks: None,
                    text: Some("ask".into()),
                },
                true,
                Some(0.0),
            ),
            reply,
        ];
        let turns = measure_turns(&messages, None);
        assert_eq!(turns[0].tool_count, 1);
        assert_eq!(turns[0].assistant_previews.len(), 1);
        assert!(turns[0].assistant_previews[0].has_element);
    }

    #[test]
    fn the_nearest_node_wins_and_ties_keep_the_earlier() {
        let turns = vec![
            TurnInfo::new("a".into(), vec![], Some(0.0)),
            TurnInfo::new("b".into(), vec![], Some(500.0)),
            TurnInfo::new("c".into(), vec![], Some(1000.0)),
        ];
        let nodes = create_turn_nodes(turns);
        // focusTop = 0 + 100*0.3 = 30: the first node is nearest.
        assert_eq!(nearest_node_index(0.0, 100.0, &nodes), Some(0));
        // focusTop = 170: the second node (500) is 330 away, the first 170: still
        // the first... until focusTop passes 250.
        assert_eq!(nearest_node_index(140.0, 100.0, &nodes), Some(0));
        assert_eq!(nearest_node_index(260.0, 100.0, &nodes), Some(1));
        // A tie keeps the earlier node.
        let tie = create_turn_nodes(vec![
            TurnInfo::new("a".into(), vec![], Some(0.0)),
            TurnInfo::new("b".into(), vec![], Some(60.0)),
        ]);
        // focusTop = 30: both 30 away, the earlier (index 0) wins.
        assert_eq!(nearest_node_index(0.0, 100.0, &tie), Some(0));
    }

    #[test]
    fn an_unmeasured_node_is_skipped() {
        let nodes = create_turn_nodes(vec![
            TurnInfo::new("a".into(), vec![], None),
            TurnInfo::new("b".into(), vec![], Some(200.0)),
        ]);
        assert_eq!(nearest_node_index(0.0, 100.0, &nodes), Some(1));
        let none = create_turn_nodes(vec![TurnInfo::new("a".into(), vec![], None)]);
        assert_eq!(nearest_node_index(0.0, 100.0, &none), None);
    }

    #[test]
    fn the_active_lock_holds_until_it_expires() {
        let mut lock = ActiveLock::default();
        assert!(!lock.holds(1000));
        lock.lock(2, 1000);
        assert!(lock.holds(1000));
        assert!(lock.holds(2599));
        assert!(!lock.holds(2600));
    }

    #[test]
    fn a_lock_pins_the_active_node() {
        let mut state = TurnNavigationState::default();
        state.nodes = create_turn_nodes(vec![
            TurnInfo::new("a".into(), vec![], Some(0.0)),
            TurnInfo::new("b".into(), vec![], Some(500.0)),
        ]);
        state.lock.lock(1, 1000);
        state.sync_active_node(0.0, 100.0, 1200);
        // The lock pins node 1 even though node 0 is nearer.
        assert_eq!(state.active_index, Some(1));
        // After it expires the nearest wins again.
        state.sync_active_node(0.0, 100.0, 3000);
        assert_eq!(state.active_index, Some(0));
        assert!(!state.lock.holds(3000));
    }

    #[test]
    fn the_rail_shows_only_with_real_overflow() {
        assert!(rail_visible(1200.0, 500.0));
        assert!(!rail_visible(520.0, 500.0));
        assert!(!rail_visible(500.0, 500.0));
    }

    #[test]
    fn the_jump_targets_match_source() {
        assert_eq!(node_scroll_target(1000.0, 400.0), 880.0);
        assert_eq!(node_scroll_target(10.0, 400.0), 0.0);
        assert_eq!(element_scroll_target(500.0, 100.0, 200.0, 400.0), 480.0);
    }

    #[test]
    fn a_node_jump_reveals_when_the_turn_was_never_measured() {
        let measured_node = NodeInfo {
            top_ratio: 0.0,
            target_turn: TurnInfo::new("a".into(), vec![], Some(1000.0)),
            index: 0,
        };
        assert_eq!(
            node_jump(&measured_node, 400.0),
            JumpDecision::Scroll {
                target_top: 880.0,
                behavior: "auto"
            }
        );
        let unmeasured = NodeInfo {
            target_turn: TurnInfo::new("a".into(), vec![], None),
            index: 3,
            ..measured_node.clone()
        };
        assert_eq!(
            node_jump(&unmeasured, 400.0),
            JumpDecision::RevealPending(PendingNavigation {
                node_index: 3,
                target: JumpTarget::User
            })
        );
    }

    #[test]
    fn an_assistant_jump_needs_its_element() {
        let mut turn = TurnInfo::new("a".into(), vec![], Some(0.0));
        turn.assistant_previews.push(AssistantPreview {
            markdown: "x".into(),
            has_element: false,
        });
        let node = NodeInfo {
            top_ratio: 0.0,
            target_turn: turn,
            index: 0,
        };
        assert_eq!(
            assistant_jump(&node, 0, Some(600.0), 100.0, 200.0, 400.0),
            JumpDecision::RevealPending(PendingNavigation {
                node_index: 0,
                target: JumpTarget::Assistant { assistant_index: 0 }
            })
        );

        let mut turn = TurnInfo::new("a".into(), vec![], Some(0.0));
        turn.assistant_previews.push(AssistantPreview {
            markdown: "x".into(),
            has_element: true,
        });
        let node = NodeInfo {
            top_ratio: 0.0,
            target_turn: turn,
            index: 0,
        };
        assert_eq!(
            assistant_jump(&node, 0, Some(600.0), 100.0, 200.0, 400.0),
            JumpDecision::Scroll {
                target_top: 480.0,
                behavior: "smooth"
            }
        );
    }

    #[test]
    fn a_heading_jump_without_an_answer_reveals() {
        let node = NodeInfo {
            top_ratio: 0.0,
            target_turn: TurnInfo::new("a".into(), vec![], Some(0.0)),
            index: 2,
        };
        assert_eq!(
            heading_jump(&node, 0, 1, false, None, 400.0),
            Some(JumpDecision::RevealPending(PendingNavigation {
                node_index: 2,
                target: JumpTarget::Heading {
                    assistant_index: 0,
                    heading_index: 1
                }
            }))
        );
        // The answer is there but the heading index is not: nothing happens.
        assert_eq!(heading_jump(&node, 0, 1, true, None, 400.0), None);
        assert_eq!(
            heading_jump(&node, 0, 1, true, Some(700.0), 400.0),
            Some(JumpDecision::Scroll {
                target_top: 580.0,
                behavior: "smooth"
            })
        );
    }

    #[test]
    fn the_pending_navigation_lands_once_and_locks() {
        let mut state = TurnNavigationState::default();
        state.reveal_pending(PendingNavigation {
            node_index: 0,
            target: JumpTarget::User,
        });
        assert!(state.pending);
        // The node does not exist yet: it stays pending.
        assert_eq!(state.land_pending(Some(0.0), 1000), None);
        assert!(state.pending);

        state.nodes = create_turn_nodes(vec![TurnInfo::new("a".into(), vec![], Some(0.0))]);
        // A null target top keeps it pending too.
        assert_eq!(state.land_pending(None, 1000), None);
        assert!(state.pending);

        assert_eq!(state.land_pending(Some(0.0), 1000), Some(0));
        assert!(!state.pending);
        assert!(state.lock.holds(1500));
        assert_eq!(state.active_index, Some(0));
    }

    #[test]
    fn the_throttle_and_the_measure_guard_match_source() {
        let mut state = TurnNavigationState::default();
        assert!(state.measure_nodes());
        assert!(!state.measure_nodes());
        state.measure_throttle_armed = false;
        assert!(state.measure_nodes());
        assert!(should_measure(true, false));
        assert!(should_measure(false, true));
        assert!(!should_measure(false, false));
    }

    #[test]
    fn a_measure_updates_nodes_visibility_and_the_active_node() {
        let mut state = TurnNavigationState::default();
        state.after_measure(
            vec![
                TurnInfo::new("a".into(), vec![], Some(0.0)),
                TurnInfo::new("b".into(), vec![], Some(900.0)),
            ],
            0.0,
            1400.0,
            400.0,
            1000,
        );
        assert!(state.visible);
        assert_eq!(state.active_index, Some(0));
        assert_eq!(state.nodes.len(), 2);
        // A page too short to scroll hides the rail.
        state.after_measure(vec![TurnInfo::new("a".into(), vec![], Some(0.0))], 0.0, 400.0, 400.0, 1000);
        assert!(!state.visible);
    }
}

#[cfg(test)]
mod use_turn_navigation_depth_tests {
    use super::*;

    fn msg(role: &str, text: Option<&str>, blocks: Option<Vec<ContentBlock>>) -> AgentMessage {
        AgentMessage {
            role: role.to_string(),
            blocks,
            text: text.map(|text| text.to_string()),
        }
    }

    fn measured(
        message: AgentMessage,
        is_anchor: bool,
        scroll_top: Option<f64>,
        hidden_message: bool,
    ) -> MeasuredMessage {
        MeasuredMessage {
            message,
            is_anchor,
            labels: Vec::new(),
            element_scroll_top: scroll_top,
            answer_blocks: Vec::new(),
            hidden_message,
        }
    }

    #[test]
    fn a_hidden_anchor_takes_the_first_replys_scroll_top() {
        let messages = vec![
            measured(msg("user", Some("hidden"), None), true, None, true),
            measured(
                msg("assistant", None, Some(vec![ContentBlock::Text("reply".into())])),
                false,
                Some(120.0),
                false,
            ),
        ];
        let turns = measure_turns(&messages, None);
        assert_eq!(turns[0].scroll_top, Some(120.0));
        assert_eq!(turns[0].assistant_previews.len(), 1);
        // A visible anchor keeps its own measured scroll top.
        let visible = vec![
            measured(msg("user", Some("shown"), None), true, Some(40.0), false),
            measured(
                msg("assistant", None, Some(vec![ContentBlock::Text("reply".into())])),
                false,
                Some(120.0),
                false,
            ),
        ];
        assert_eq!(measure_turns(&visible, None)[0].scroll_top, Some(40.0));
    }

    #[test]
    fn a_pending_node_jump_locks_even_when_it_must_reveal() {
        let mut state = TurnNavigationState::default();
        state.nodes = create_turn_nodes(vec![
            TurnInfo::new("a".into(), vec![], None),
            TurnInfo::new("b".into(), vec![], Some(500.0)),
        ]);
        let decision = state.begin_node_jump(0, 400.0, 1000).unwrap();
        assert_eq!(
            decision,
            JumpDecision::RevealPending(PendingNavigation {
                node_index: 0,
                target: JumpTarget::User
            })
        );
        // Locked immediately by scrollToNode before the reveal.
        assert!(state.lock.holds(1200));
        assert_eq!(state.active_index, Some(0));
        assert!(state.pending);
        // A measured node scrolls and locks too.
        let decision = state.begin_node_jump(1, 400.0, 1000).unwrap();
        assert_eq!(
            decision,
            JumpDecision::Scroll {
                target_top: 380.0,
                behavior: "auto"
            }
        );
        assert_eq!(state.lock.index, Some(1));
    }

    #[test]
    fn assistant_jump_locks_only_when_it_scrolls() {
        let mut turn = TurnInfo::new("a".into(), vec![], Some(0.0));
        turn.assistant_previews.push(AssistantPreview {
            markdown: "x".into(),
            has_element: false,
        });
        let mut state = TurnNavigationState::default();
        state.nodes = create_turn_nodes(vec![turn]);
        assert!(matches!(
            state.begin_assistant_jump(0, 0, None, 400.0, 1000).unwrap(),
            JumpDecision::RevealPending(_)
        ));
        assert!(!state.lock.holds(1000));
        assert!(state.pending);

        let mut turn = TurnInfo::new("a".into(), vec![], Some(0.0));
        turn.assistant_previews.push(AssistantPreview {
            markdown: "x".into(),
            has_element: true,
        });
        state.nodes = create_turn_nodes(vec![turn]);
        assert!(matches!(
            state.begin_assistant_jump(0, 0, Some(600.0), 400.0, 1000).unwrap(),
            JumpDecision::Scroll { .. }
        ));
        assert!(state.lock.holds(1000));
    }

    #[test]
    fn heading_jump_with_missing_heading_does_nothing_and_missing_answer_reveals() {
        let mut state = TurnNavigationState::default();
        state.nodes = create_turn_nodes(vec![TurnInfo::new("a".into(), vec![], Some(0.0))]);
        // Answer exists (heading present true) but heading index missing.
        assert!(state
            .begin_heading_jump(0, 0, 1, true, None, 400.0, 1000)
            .is_none());
        assert!(!state.pending);
        assert!(!state.lock.holds(1000));
        // Answer missing: reveal pending.
        assert!(matches!(
            state.begin_heading_jump(0, 0, 1, false, None, 400.0, 1000).unwrap(),
            JumpDecision::RevealPending(_)
        ));
        assert!(state.pending);
        // Heading found: scroll and lock.
        assert!(matches!(
            state.begin_heading_jump(0, 0, 1, true, Some(700.0), 400.0, 1000).unwrap(),
            JumpDecision::Scroll { .. }
        ));
        assert!(state.lock.holds(1000));
    }
}
