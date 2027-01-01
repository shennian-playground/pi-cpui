//! Mirrors pi-web components/ChatWindow.tsx.
//!
//! The transcript's grouping rules, the notice shelf's geometry, the extension
//! dialog and custom-panel state machines, and the page-load focus and update
//! checks are translated function by function; the React render bodies are
//! CPUI equivalent.

use cpui::Ui;

use crate::app::Shell;
use crate::theme::{self, c};

use super::chat_input::composer;
use super::message_view::{self, message};
use crate::lib::ansi::strip_ansi;
use crate::lib::chat_lazy_load::{
    prompt_anchor_spacer_height, visible_render_window, VISIBLE_PAGE_SIZE,
};
use crate::lib::done_chime::{DONE_CHIME_RECORD_MAX, DONE_CHIME_RECORD_MS, DONE_CHIME_SAME_EVENT_MS};
use crate::lib::extension_dialog_fit::{fit_extension_dialog_width, EXTENSION_DIALOG_BASE_WIDTH};
use crate::lib::message_display::{
    live_output_preview, turn_anchors, MessageContent as DisplayMessageContent, ContentBlock as DisplayContentBlock,
    TurnAnchorMessage, LIVE_OUTPUT_PREVIEW_LINES,
};
use crate::lib::model_onboarding::{shows_model_onboarding, ModelOnboardingState};
use crate::lib::notice_text::{split_notice_links, split_notice_text};
use crate::lib::panel_layout::layout;
use crate::lib::session_family::SIDE_BOUNDARY_MESSAGE_TYPE;
use crate::lib::stream_token_rate::stream_rate_key;
use crate::lib::turn_duration::format_turn_duration;

pub const MODULE: &str = "components/ChatWindow.tsx";
pub const CHAT_WINDOW_COMPONENT: &str = "ChatWindow";

// ── The chat's geometry ──────────────────────────────────────────────────────

pub const CHAT_MINIMAP_WIDTH: f32 = 36.0;
pub const CHAT_COLUMN_PADDING: f32 = 16.0;

// A one-line notice is exactly as tall as its entrance animation pins it, and
// its line sits dead centre: the two 1px borders, a 21px line box (14px at
// line-height 1.5) and this padding twice add up to 60px.
pub const NOTICE_MIN_HEIGHT_PX: f32 = 60.0;
pub const NOTICE_LINE_BOX_PX: f32 = 21.0;
/// `(NOTICE_MIN_HEIGHT_PX - 2 - NOTICE_LINE_BOX_PX) / 2`.
pub const NOTICE_TEXT_PADDING_Y_PX: f32 = (NOTICE_MIN_HEIGHT_PX - 2.0 - NOTICE_LINE_BOX_PX) / 2.0;
pub const NOTICE_MAX_HEIGHT_PX: f32 = 500.0;
pub const NOTICE_TEXT_MAX_HEIGHT_PX: f32 = NOTICE_MAX_HEIGHT_PX - 2.0;
/// The toast's own margin below the one above it, and the 7px type dot.
pub const NOTICE_ITEM_GAP: f32 = 6.0;
pub const NOTICE_DOT_SIZE: f32 = 7.0;
pub const NOTICE_RADIUS: f32 = 14.0;
pub const NOTICE_MAX_WIDTH: &str = "min(100%, 620px)";

pub const CUSTOM_UI_RESIZE_DELAY_MS: u64 = 120;
pub const CUSTOM_UI_MAX_WIDTH: &str = "min(920px, 100%)";
pub const CUSTOM_UI_MAX_HEIGHT: &str = "min(760px, 100%)";
pub const EXTENSION_DIALOG_MAX_HEIGHT: &str = "min(760px, 100%)";

/// The extension dialog's overlay padding, which its `100%` widths keep.
pub const EXTENSION_OVERLAY_PADDING: f32 = 20.0;

// ── The app update check ─────────────────────────────────────────────────────

/// `/api/app-update`'s answer, as the versions line reads it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AppUpdateResponse {
    pub update_available: bool,
    pub latest_version: String,
    pub release_url: String,
}

/// `appUpdateCheck` / `appUpdateFound`: one check per page.
///
/// Every fresh composer mounts the header again (each move of the new-session
/// bar does), and a link that turned up late each time would lengthen the
/// versions line under the reader's eyes; from the second header on it is there
/// in the first paint.
#[derive(Default)]
pub struct AppUpdateCache {
    /// `appUpdateCheck`: whether a check was started.
    started: bool,
    /// `appUpdateFound`: what the finished check found.
    pub found: Option<AppUpdateResponse>,
}

impl AppUpdateCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// `checkAppUpdate`'s start: whether this call is the one that fetches.
    pub fn start(&mut self) -> bool {
        if self.started {
            return false;
        }
        self.started = true;
        true
    }

    /// The response's decision: only an update that has a version and a page.
    pub fn accept(response: &AppUpdateResponse) -> Option<AppUpdateResponse> {
        if response.update_available
            && !response.latest_version.is_empty()
            && !response.release_url.is_empty()
        {
            Some(response.clone())
        } else {
            None
        }
    }

    /// The check's answer: remembered for the next header.
    pub fn finish(&mut self, result: Option<AppUpdateResponse>) -> Option<AppUpdateResponse> {
        self.found = result.clone();
        result
    }

    /// The check failed: a later header asks again.
    pub fn fail(&mut self) {
        self.started = false;
    }

    /// `NewSessionUpdateLink`'s first paint: the link, when an earlier header
    /// already found one.
    pub fn initial_link(&self) -> Option<AppUpdateResponse> {
        self.found.clone()
    }
}

/// `NewSessionUpdateLink`'s parts: the arrow, the version text and the link's
/// accessible name (the release-notes sentence for that version).
#[derive(Clone, Debug, PartialEq)]
pub struct NewSessionUpdateLink {
    pub arrow: &'static str,
    pub text: String,
    pub accessible_label: String,
    pub href: String,
}

pub fn new_session_update_link(
    update: &AppUpdateResponse,
    label: &dyn Fn(&str) -> String,
) -> NewSessionUpdateLink {
    NewSessionUpdateLink {
        arrow: "\u{2192}",
        text: format!("v{}", update.latest_version),
        accessible_label: label(&update.latest_version),
        href: update.release_url.clone(),
    }
}

/// The link's own icon: `M7 17 17 7` and `M7 7h10v10` at 10px.
pub const UPDATE_LINK_ICON_PATHS: [&str; 2] = ["M7 17 17 7", "M7 7h10v10"];

// ── A turn's grouping ────────────────────────────────────────────────────────

/// `hasFinalAssistantAnswer`: a reply whose answer holds an image or real text.
pub fn has_final_assistant_answer(message: &message_view::AgentMessage) -> bool {
    let message_view::AgentMessage::Assistant(assistant) = message else {
        return false;
    };
    let (answer_blocks, _) = message_view::split_final_assistant_blocks(assistant, false);
    answer_blocks.iter().any(|block| match block {
        message_view::AssistantContentBlock::Image(_) => true,
        message_view::AssistantContentBlock::Text(text) => !text.text.trim().is_empty(),
        _ => false,
    })
}

/// `findFinalAssistantIndex`: the last reply inside `(user_idx, end_idx)` that
/// answered, else the last reply of the segment, else `None` (the source's -1).
///
/// Two passes, as the source has: an answered reply wins wherever it is, and
/// only a segment without one falls back to its last reply.
pub fn find_final_assistant_index(
    messages: &[message_view::AgentMessage],
    user_idx: Option<usize>,
    end_idx: usize,
) -> Option<usize> {
    let start = user_idx.map(|idx| idx + 1).unwrap_or(0);
    if start >= end_idx {
        return None;
    }
    for candidate in (start..end_idx).rev() {
        if has_final_assistant_answer(&messages[candidate]) {
            return Some(candidate);
        }
    }
    for candidate in (start..end_idx).rev() {
        if messages[candidate].role() == "assistant" {
            return Some(candidate);
        }
    }
    None
}

/// `getUserInputText`: a user message's trimmed text, or `None` when blank.
pub fn get_user_input_text(message: &message_view::AgentMessage) -> Option<String> {
    message_view::get_user_input_text(message)
}

/// The composer's history: the last 50 distinct prompts, oldest first.
pub const INPUT_HISTORY_LIMIT: usize = 50;

pub fn input_history(messages: &[message_view::AgentMessage]) -> Vec<String> {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut history: Vec<String> = Vec::new();
    for message in messages.iter().rev() {
        let Some(text) = get_user_input_text(message) else {
            continue;
        };
        if !seen.insert(text.clone()) {
            continue;
        }
        history.push(text);
        if history.len() >= INPUT_HISTORY_LIMIT {
            break;
        }
    }
    history.reverse();
    history
}

// ── Process details ──────────────────────────────────────────────────────────

/// `ProcessDetailsGroup`'s state, and the parts its header reads.
#[derive(Clone, Debug, PartialEq)]
pub struct ProcessDetailsHeader {
    /// `expanded || reveal`: a reveal opens the fold for good.
    pub open: bool,
    /// The accessible name: the label, then each part, then the cache misses,
    /// joined by ` · `.
    pub aria_label: String,
    /// The parts drawn in the button, each in its own `<bdi>`.
    pub parts: Vec<String>,
    /// The cache-miss text after them, in the warning color.
    pub cache_miss_text: Option<String>,
    /// Folded: the header sticks to the transcript's top (`zIndex: 2`).
    pub sticky: bool,
}

pub const PROCESS_DETAILS_MARGIN_BOTTOM: f32 = 14.0;
pub const PROCESS_DETAILS_BODY_MARGIN_TOP: f32 = 8.0;
pub const PROCESS_DETAILS_HEADER_MIN_HEIGHT: f32 = 24.0;
pub const PROCESS_DETAILS_HEADER_PADDING_Y: f32 = 2.0;
pub const PROCESS_DETAILS_CHEVRON_SIZE: f32 = 12.0;
/// The sticky header's `top`: the transcript's `pt-4`, negated.
pub const PROCESS_DETAILS_STICKY_TOP: f32 = -16.0;

/// The parts `ProcessDetailsGroup` puts in its header.
///
/// Folded, the cost and the cache misses of the steps inside are added up here
/// (#1768, #1265); open, each shows under its step.
pub fn process_details_parts(
    message_count: usize,
    tool_call_count: usize,
    duration_ms: Option<f64>,
    cost: Option<f64>,
    open: bool,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Vec<String> {
    let mut parts = vec![format!(
        "{message_count} {}",
        t(
            if message_count == 1 {
                "chat.message"
            } else {
                "chat.messages"
            },
            &[]
        )
    )];
    if tool_call_count > 0 {
        parts.push(format!(
            "{tool_call_count} {}",
            t(
                if tool_call_count == 1 {
                    "chat.toolCall"
                } else {
                    "chat.toolCalls"
                },
                &[]
            )
        ));
    }
    if let Some(duration) = duration_ms {
        let time = format_turn_duration(duration);
        parts.push(t("chat.turnDuration", &[("time", &time)]));
    }
    if let Some(cost) = cost.filter(|_| !open) {
        parts.push(format!("${}", format!("{cost:.4}")));
    }
    parts
}

/// The whole header: the parts, the folded cache-miss text, the accessible name
/// and the sticky style.
#[allow(clippy::too_many_arguments)]
pub fn process_details_header(
    message_count: usize,
    tool_call_count: usize,
    duration_ms: Option<f64>,
    cost: Option<f64>,
    cache_misses: Option<&crate::lib::transcript_notices::CacheMissSummary>,
    expanded: bool,
    reveal: bool,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> ProcessDetailsHeader {
    let open = expanded || reveal;
    let parts = process_details_parts(message_count, tool_call_count, duration_ms, cost, open, t);
    let cache_miss_text = cache_misses.filter(|_| !open).map(|summary| {
        super::transcript_notices_comp::cache_miss_summary_text(
            t,
            summary.count,
            summary.missed_tokens as u64,
            summary.missed_cost,
        )
    });
    let mut label_parts: Vec<String> = vec![t("chat.processDetails", &[])];
    label_parts.extend(parts.iter().cloned());
    if let Some(text) = &cache_miss_text {
        label_parts.push(text.clone());
    }
    ProcessDetailsHeader {
        open,
        aria_label: label_parts.join(" \u{b7} "),
        parts,
        cache_miss_text,
        sticky: open,
    }
}

/// The header button's `title`: folded or open.
pub fn process_details_title(open: bool, t: &dyn Fn(&str) -> String) -> String {
    t(if open {
        "chat.collapseProcess"
    } else {
        "chat.expandProcess"
    })
}

/// The chevron's rotation: `rotate(90deg)` open, `none` folded.
pub fn process_details_chevron_rotation(open: bool) -> &'static str {
    if open {
        "rotate(90deg)"
    } else {
        "none"
    }
}

pub const PROCESS_DETAILS_CHEVRON_POINTS: &str = "4 2.5 7.5 6 4 9.5";

/// The scroll the header's own fold restores: the row the reading was on goes
/// back to where the header stood when it was clicked (#2113).
///
/// Folding drops the steps above the reading position; leaving the offset alone
/// would land it in whatever now sits below the turn.
pub fn fold_scroll_delta(header_top: f32, fold_from_top: Option<f32>) -> f32 {
    match fold_from_top {
        Some(from_top) => header_top - from_top,
        None => 0.0,
    }
}

// ── The page-load focus ──────────────────────────────────────────────────────

/// `composerFocusedOnPageLoad`: whether this page has already put the caret in
/// the main composer once (#1973).
///
/// Once per page: a session opened later from the sidebar leaves focus where it
/// was, and a new session focuses its own composer (#1313).
#[derive(Default)]
pub struct ComposerFocusState {
    pub focused_on_page_load: bool,
}

impl ComposerFocusState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether this mount takes the caret: not a panel chat, not after the page
    /// already did, and only with a composer to focus.
    pub fn claim(&mut self, panel: bool, has_composer: bool) -> bool {
        if panel || self.focused_on_page_load || !has_composer {
            return false;
        }
        self.focused_on_page_load = true;
        true
    }

    /// Whether the claimed caret is actually placed: not on a phone or tablet,
    /// whose keyboard would cover the page, and not over focus already moved.
    pub fn should_focus(is_mobile: bool, coarse_pointer: bool, active_is_body: bool) -> bool {
        if is_mobile || coarse_pointer {
            return false;
        }
        active_is_body
    }
}

// ── The completion sound ─────────────────────────────────────────────────────

/// `wrappedOnAgentEnd`: whether the chime rings for this end.
///
/// A run someone stopped did not finish anything, and one whose subagents still
/// work did not finish the task.
pub fn should_play_done_sound(
    completion_notifications_enabled: bool,
    sound_enabled: bool,
    aborted: bool,
    subagents_active: bool,
) -> bool {
    completion_notifications_enabled && sound_enabled && !aborted && !subagents_active
}

/// The chime's claim, once the sound is due: another page showing this session
/// got the same `agent_end` (#1688).
pub fn claim_done_sound(
    record: &mut Vec<(String, i64)>,
    session_id: Option<&str>,
    now_ms: i64,
) -> bool {
    let Some(session_id) = session_id else {
        return true;
    };
    let since = now_ms - DONE_CHIME_SAME_EVENT_MS as i64;
    if record.iter().any(|(key, at)| key == session_id && *at >= since) {
        return false;
    }
    if let Some(slot) = record.iter_mut().find(|(key, _)| key == session_id) {
        slot.1 = now_ms;
    } else {
        record.push((session_id.to_string(), now_ms));
    }
    record.retain(|(_, at)| now_ms - *at <= DONE_CHIME_RECORD_MS as i64);
    record.sort_by(|a, b| b.1.cmp(&a.1));
    record.truncate(DONE_CHIME_RECORD_MAX);
    true
}

// ── Side chat history ────────────────────────────────────────────────────────

/// `getSideChatHistoryState` (lib/session-family.ts): where a side chat's
/// inherited parent history sits, and whether it is folded away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SideChatHistoryState {
    /// The hidden boundary message's index, or `None` (the source's -1).
    pub boundary_index: Option<usize>,
    pub has_inherited: bool,
    pub collapsed: bool,
    /// The first message the transcript draws.
    pub display_offset: usize,
}

pub fn get_side_chat_history_state(
    messages: &[message_view::AgentMessage],
    has_earlier_messages: bool,
    expanded: bool,
) -> SideChatHistoryState {
    let boundary_index = messages.iter().position(|message| {
        matches!(message, message_view::AgentMessage::Custom(custom)
            if custom.custom_type == SIDE_BOUNDARY_MESSAGE_TYPE)
    });
    let has_inherited = match boundary_index {
        Some(0) => has_earlier_messages,
        Some(_) => true,
        None => false,
    };
    let collapsed = has_inherited && !expanded;
    SideChatHistoryState {
        boundary_index,
        has_inherited,
        collapsed,
        display_offset: if collapsed {
            boundary_index.unwrap_or(0)
        } else {
            0
        },
    }
}

/// `SideChatDivider`'s button: the arrow, then the label.
pub fn side_chat_divider(
    has_inherited: bool,
    expanded: bool,
    t: &dyn Fn(&str) -> String,
) -> SideChatDivider {
    if !has_inherited {
        return SideChatDivider {
            toggle: false,
            arrow: String::new(),
            label: t("sideChat.divider"),
        };
    }
    SideChatDivider {
        toggle: true,
        arrow: if expanded { "\u{25be}" } else { "\u{25b8}" }.to_string(),
        label: if expanded {
            t("sideChat.hideInherited")
        } else {
            t("sideChat.showInherited")
        },
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SideChatDivider {
    /// Whether the label is a button that unfolds the history.
    pub toggle: bool,
    pub arrow: String,
    pub label: String,
}

/// `SideChatDivider`'s row: `mb-4`, `gap-3`, the 1px rules either side.
pub const SIDE_DIVIDER_MARGIN_BOTTOM: f32 = 16.0;
pub const SIDE_DIVIDER_GAP: f32 = 12.0;

// ── The notice shelf ─────────────────────────────────────────────────────────

/// The toast's own colors: the type dot and the border.
pub fn notice_type_color(notice_type: &str) -> &'static str {
    match notice_type {
        "error" => "var(--danger)",
        "warning" => "var(--warning)",
        "success" => "var(--success)",
        _ => "var(--accent)",
    }
}

/// The dot's own offset: the text's vertical padding plus the line box less the
/// dot, so it sits on the first line's optical center.
pub fn notice_dot_margin_top() -> f32 {
    NOTICE_TEXT_PADDING_Y_PX + (NOTICE_LINE_BOX_PX - NOTICE_DOT_SIZE) / 2.0
}

/// A toast's margin below the one above it: none under the last.
pub fn notice_item_margin_bottom(index: usize, count: usize) -> f32 {
    if index + 1 == count {
        0.0
    } else {
        NOTICE_ITEM_GAP
    }
}

/// The floating shelf's own box: it never grows past the transcript's box and
/// scrolls there instead (#1780).
pub const NOTICE_SHELF_PADDING: [f32; 4] = [4.0, 12.0, 24.0, 12.0];
pub const NOTICE_SHELF_OFFSET: f32 = 12.0;
pub const NOTICE_SHELF_Z_INDEX: i32 = 40;

/// What the shelf draws: nothing at all with no notice.
pub fn notice_shelf_draws(count: usize) -> bool {
    count > 0
}

/// A notice's text, split into its terminal art and its links.
#[derive(Clone, Debug, PartialEq)]
pub struct NoticePartView {
    pub is_art: bool,
    /// Inside a non-art part, its links.
    pub links: Vec<NoticeLinkView>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NoticeLinkView {
    pub is_link: bool,
    pub text: String,
}

pub fn notice_part_views(message: &str) -> Vec<NoticePartView> {
    let message = super::extension_status_bar::sanitize_extension_status_text(message);
    split_notice_text(&message)
        .into_iter()
        .map(|part| {
            let is_art = part.kind == "art";
            NoticePartView {
                is_art,
                links: if is_art {
                    Vec::new()
                } else {
                    split_notice_links(&part.text)
                        .into_iter()
                        .map(|piece| NoticeLinkView {
                            is_link: piece.kind == "link",
                            text: piece.text,
                        })
                        .collect()
                },
            }
        })
        .collect()
}

/// The art block's font: a stack whose first font has the blocks too (the
/// bundled Noto subset has none, so spaces and blocks would come from fonts of
/// different widths).
pub const NOTICE_ART_FONT: &str = "Menlo, Consolas, 'DejaVu Sans Mono', monospace";

// ── The extension dialog ─────────────────────────────────────────────────────

/// `ExtensionDialogRequest`: the four blocking dialogs.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ExtensionDialogRequest {
    pub id: String,
    pub method: String,
    pub title: String,
    pub message: String,
    pub options: Vec<String>,
    pub placeholder: String,
    pub prefill: Option<String>,
    pub expires_at: Option<f64>,
}

/// `getExtensionDialogSummary`: a `select`'s first option, a `confirm`'s first
/// non-blank line; nothing for the two that type.
pub fn get_extension_dialog_summary(request: &ExtensionDialogRequest) -> Option<String> {
    if request.method == "select" && !request.options.is_empty() {
        return Some(strip_ansi(&request.options[0]));
    }
    if request.method == "confirm" {
        return strip_ansi(&request.message)
            .split('\n')
            .find(|line| !line.trim().is_empty())
            .map(|line| line.trim().to_string());
    }
    None
}

/// `ExtensionWaitingCount`'s text: `+N more`, or nothing at all.
pub fn extension_waiting_count_text(
    count: usize,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Option<String> {
    if count == 0 {
        return None;
    }
    Some(t(
        "chat.extensionMoreWaiting",
        &[("count", &count.to_string())],
    ))
}

/// The countdown's own text: `expires in Ns`.
pub fn extension_expiry_text(seconds: u64, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    t(
        "chat.extensionExpiresIn",
        &[("seconds", &seconds.to_string())],
    )
}

/// The dialog's own countdown: the request's expiry, in whole seconds left.
///
/// The server closes expired requests via `extension_ui_closed`; the dialog only
/// says how long is left.
pub fn extension_remaining_seconds(expires_at: Option<f64>, now_ms: f64) -> Option<u64> {
    let expires_at = expires_at?;
    Some((((expires_at - now_ms) / 1000.0).ceil().max(0.0)) as u64)
}

/// `ExtensionSizeIcon`: outward when folded, inward when expanded.
pub fn extension_size_icon_path(expanded: bool) -> &'static str {
    if expanded {
        "M3.5 1v2.5H1M6.5 1v2.5H9M6.5 9v-2.5H9M3.5 9v-2.5H1"
    } else {
        "M1 3.5V1h2.5M6.5 1H9v2.5M9 6.5V9H6.5M3.5 9H1V6.5"
    }
}

/// The dialog's own size: `Full` fills the overlay's box, else the fitted width.
pub fn extension_dialog_width(full: bool, fit_width: Option<f32>) -> String {
    if full {
        return "100%".to_string();
    }
    format!(
        "min({}px, 100%)",
        fit_width.unwrap_or(EXTENSION_DIALOG_BASE_WIDTH as f32) as i64
    )
}

/// The dialog's `maxHeight`: the whole box when full.
pub fn extension_dialog_max_height(full: bool) -> &'static str {
    if full {
        "100%"
    } else {
        EXTENSION_DIALOG_MAX_HEIGHT
    }
}

/// `ExtensionDialog`'s fitted width: only ever grows, so the dialog does not
/// jump while it is read.
pub fn extension_fit_width(dialog_width: f64, overflows: &[f64]) -> Option<f64> {
    fit_extension_dialog_width(dialog_width, overflows)
}

/// The fitted width after a measurement: the larger of the two.
pub fn extension_fit_width_kept(previous: Option<f32>, needed: Option<f32>) -> Option<f32> {
    match (previous, needed) {
        (None, next) => next,
        (Some(kept), None) => Some(kept),
        (Some(kept), Some(next)) => Some(kept.max(next)),
    }
}

/// The dialog's own initial value: an `editor` starts from its prefill.
pub fn extension_dialog_initial_value(request: &ExtensionDialogRequest) -> String {
    if request.method == "editor" {
        return request.prefill.clone().unwrap_or_default();
    }
    String::new()
}

/// What a submit sends: a `confirm` confirms, the two that type send the value.
pub fn extension_dialog_submit_is_confirm(method: &str) -> bool {
    method == "confirm"
}

/// The dialog's own footer: `Cancel`, then the confirm or submit button — a
/// `select` has no second button.
pub fn extension_dialog_buttons(method: &str) -> (&'static str, Option<&'static str>) {
    match method {
        "confirm" => ("chat.cancel", Some("chat.confirm")),
        "select" => ("chat.cancel", None),
        _ => ("chat.cancel", Some("chat.submit")),
    }
}

/// Which control takes focus on open: the confirm button, or a `select`'s first
/// option when it has one.
pub fn extension_dialog_autofocus(method: &str, option_count: usize) -> ExtensionDialogFocus {
    if method == "confirm" || (method == "select" && option_count == 0) {
        return ExtensionDialogFocus::ConfirmButton;
    }
    ExtensionDialogFocus::None
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExtensionDialogFocus {
    None,
    ConfirmButton,
}

/// `ExtensionDialog`'s Escape: cancel, unless the composition or a dead key
/// produced it.
pub fn extension_dialog_cancels(key: &str, is_composing: bool, key_code: u32) -> bool {
    key == "Escape" && !is_composing && key_code != 229
}

/// An `input`'s Enter: submit, unless the composition or a dead key produced it.
pub fn extension_input_submits(key: &str, is_composing: bool, key_code: u32) -> bool {
    key == "Enter" && !is_composing && key_code != 229
}

/// An `editor`'s submit: `Cmd`/`Ctrl` with Enter, as the source has it.
pub fn extension_editor_submits(
    key: &str,
    meta_or_ctrl: bool,
    is_composing: bool,
    key_code: u32,
) -> bool {
    meta_or_ctrl && key == "Enter" && !is_composing && key_code != 229
}

/// `ExtensionDialog`'s `select` keyboard navigation: which option takes focus.
///
/// The four arrows move one step and wrap; Home and End go to the ends.
pub fn extension_select_next(key: &str, index: usize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match key {
        "ArrowDown" | "ArrowRight" => Some((index + 1) % count),
        "ArrowUp" | "ArrowLeft" => Some((index + count - 1) % count),
        "Home" => Some(0),
        "End" => Some(count - 1),
        _ => None,
    }
}

/// The keys the `select`'s list handles.
pub fn extension_select_handles(key: &str) -> bool {
    matches!(
        key,
        "ArrowDown" | "ArrowRight" | "ArrowUp" | "ArrowLeft" | "Home" | "End"
    )
}

/// An option's own activation: Enter or space.
pub fn extension_option_activates(key: &str) -> bool {
    key == "Enter" || key == " "
}

pub const EXTENSION_OPTION_PADDING: &str = "9px 10px";
pub const EXTENSION_OPTION_RADIUS: i32 = 7;
/// The scroller's padding, so keyboard navigation never parks an option flush
/// against the edge, where scroll snapping cuts off its focus ring.
pub const EXTENSION_OPTION_SCROLL_MARGIN: f32 = 14.0;
pub const EXTENSION_DIALOG_BODY_PADDING: f32 = 14.0;
pub const EXTENSION_DIALOG_Z_INDEX: i32 = 90;
pub const EXTENSION_DIALOG_COLLAPSED_MAX_WIDTH: &str = "min(560px, 100%)";
pub const EXTENSION_ICON_BUTTON_SIZE: f32 = 28.0;
pub const EXTENSION_ICON_BUTTON_RADIUS: i32 = 6;
pub const EXTENSION_COLLAPSE_POINTS: &str = "2 3.5 5 6.5 8 3.5";
pub const EXTENSION_DIALOG_TITLE_MAX_HEIGHT: &str = "50vh";

// ── The extension custom panel ───────────────────────────────────────────────
//
// NOTE(integration): `normalizeCustomPanelLines` and the visible-character scan
// it needs belong in `src/lib/ansi.rs` (pi-web lib/ansi.ts). They are declared
// here because this line may not edit another line's lib file.

/// A terminal line's visible character: where it sits, what it is, and whether
/// it is painted (on a background colour or in reverse video, so even a space
/// shows).
#[derive(Clone, Debug, PartialEq)]
pub struct VisibleChar {
    pub start: usize,
    pub end: usize,
    pub ch: char,
    pub painted: bool,
}

#[derive(Clone, Copy, Default)]
struct SgrPaint {
    background: bool,
    reverse: bool,
}

/// `sgrAttributes`: one entry per attribute; an extended colour keeps its
/// arguments written with `;`.
fn sgr_attributes(params: &str) -> Vec<String> {
    let groups: Vec<&str> = params.split(';').collect();
    let mut attributes: Vec<String> = Vec::new();
    let mut index = 0usize;
    while index < groups.len() {
        let group = groups[index];
        if group.contains(':') {
            let parts: Vec<&str> = group.split(':').collect();
            let code = parts.first().copied().unwrap_or("");
            let mode = parts.get(1).copied().unwrap_or("");
            let args: Vec<&str> = parts.iter().skip(2).copied().collect();
            if matches!(code, "38" | "48" | "58") && mode == "5" {
                attributes.push(format!("{code};5;{}", args.first().copied().unwrap_or("")));
            } else if matches!(code, "38" | "48" | "58") && mode == "2" {
                let last_three: Vec<&str> = args[args.len().saturating_sub(3)..].to_vec();
                attributes.push(format!("{code};2;{}", last_three.join(";")));
            } else {
                attributes.push(group.to_string());
            }
            index += 1;
            continue;
        }
        if matches!(group, "38" | "48" | "58")
            && matches!(groups.get(index + 1).copied(), Some("5") | Some("2"))
        {
            let length = if groups[index + 1] == "5" { 3 } else { 5 };
            let end = (index + length).min(groups.len());
            attributes.push(groups[index..end].join(";"));
            index = end;
            continue;
        }
        attributes.push(if group.is_empty() {
            "0".to_string()
        } else {
            group
                .parse::<i64>()
                .map(|code| code.to_string())
                .unwrap_or_else(|_| group.to_string())
        });
        index += 1;
    }
    attributes
}

fn attribute_code(attribute: &str) -> i64 {
    attribute
        .split(';')
        .next()
        .and_then(|code| code.parse::<i64>().ok())
        .unwrap_or(-1)
}

fn is_background(attribute: &str) -> bool {
    let code = attribute_code(attribute);
    (40..=48).contains(&code) || (100..=107).contains(&code)
}

fn paint_after_sgr(params: &str, paint: SgrPaint) -> SgrPaint {
    let mut next = paint;
    for attribute in sgr_attributes(params) {
        match attribute.as_str() {
            "0" => {
                next.background = false;
                next.reverse = false;
            }
            "49" => next.background = false,
            "7" => next.reverse = true,
            "27" => next.reverse = false,
            _ if is_background(&attribute) => next.background = true,
            _ => {}
        }
    }
    next
}

/// An escape sequence's end at `start`, as `ANSI_ESCAPE_AT_RE` finds it.
fn escape_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = start + 1;
    match *bytes.get(i)? {
        b']' => {
            i += 1;
            while i < bytes.len() && bytes[i] != 0x07 && bytes[i] != 0x1b {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == 0x07 {
                return Some(i + 1);
            }
            if i + 1 < bytes.len() && bytes[i] == 0x1b && bytes[i + 1] == b'\\' {
                return Some(i + 2);
            }
            None
        }
        b'[' => {
            i += 1;
            while i < bytes.len() && (0x30..=0x3f).contains(&bytes[i]) {
                i += 1;
            }
            while i < bytes.len() && (0x20..=0x2f).contains(&bytes[i]) {
                i += 1;
            }
            if i < bytes.len() && (0x40..=0x7e).contains(&bytes[i]) {
                Some(i + 1)
            } else {
                None
            }
        }
        0x40..=0x5a | 0x5c..=0x5f => Some(i + 1),
        _ => None,
    }
}

/// `visibleCharPositions`: the characters a terminal line shows, each with
/// whether it is painted.
pub fn visible_char_positions(text: &str) -> Vec<VisibleChar> {
    let mut positions: Vec<VisibleChar> = Vec::new();
    let mut paint = SgrPaint::default();
    let mut i = 0usize;
    while i < text.len() {
        if text.as_bytes()[i] == 0x1b {
            // SGR, then any other escape.
            if let Some(rest) = text[i..].strip_prefix("\u{1b}[") {
                let params_end = rest
                    .find(|ch: char| !matches!(ch, '0'..='9' | ';' | ':'))
                    .unwrap_or(rest.len());
                if rest[params_end..].starts_with('m') {
                    paint = paint_after_sgr(&rest[..params_end], paint);
                    i += 2 + params_end + 1;
                    continue;
                }
            }
            if let Some(end) = escape_end(text, i) {
                i = end;
                continue;
            }
        }
        let Some(ch) = text[i..].chars().next() else {
            break;
        };
        positions.push(VisibleChar {
            start: i,
            end: i + ch.len_utf8(),
            ch,
            painted: paint.background || paint.reverse,
        });
        i += ch.len_utf8();
    }
    positions
}

fn remove_visible_char_at(text: &str, index: usize) -> String {
    let positions = visible_char_positions(text);
    let Some(position) = positions.get(index) else {
        return text.to_string();
    };
    format!("{}{}", &text[..position.start], &text[position.end..])
}

fn first_visible_char(text: &str) -> Option<char> {
    visible_char_positions(text)
        .first()
        .map(|position| position.ch)
}

fn last_non_space_visible_char_index(text: &str) -> Option<usize> {
    visible_char_positions(text)
        .iter()
        .rposition(|position| !position.ch.is_whitespace())
}

/// `trimEndVisibleSpaces`: drops the trailing spaces a line shows as nothing,
/// keeping the escapes between them.
fn trim_end_visible_spaces(text: &str) -> String {
    let positions = visible_char_positions(text);
    let mut next = text.to_string();
    for position in positions.iter().rev() {
        if position.painted || !position.ch.is_whitespace() {
            break;
        }
        next = format!("{}{}", &next[..position.start], &next[position.end..]);
    }
    next
}

/// Whether a plain line is a component's horizontal frame: a corner, rule
/// characters, a corner.
fn is_horizontal_frame_line(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    if chars.len() < 3 {
        return false;
    }
    let left = matches!(
        chars[0],
        '\u{250c}' | '\u{251c}' | '\u{2514}' | '\u{256d}' | '\u{2570}'
    );
    let right = matches!(
        chars[chars.len() - 1],
        '\u{2510}' | '\u{2524}' | '\u{2518}' | '\u{256e}' | '\u{256f}'
    );
    left && right
        && chars[1..chars.len() - 1]
            .iter()
            .all(|ch| matches!(ch, '\u{2500}' | '\u{252c}' | '\u{2534}' | '\u{253c}'))
}

/// `normalizeCustomPanelLines`: a component's lines as the panel draws them —
/// no frame rules, no side borders, no trailing spaces, and the fake cursor
/// resolved.
pub fn normalize_custom_panel_lines(lines: &[String]) -> Vec<String> {
    let mut normalized: Vec<String> = Vec::new();
    for raw_line in lines {
        let line_without_cursor = crate::lib::ansi::resolve_tui_cursor_markers(raw_line);
        let plain = strip_ansi(&line_without_cursor).trim_end().to_string();
        if is_horizontal_frame_line(&plain) {
            continue;
        }
        let mut line = line_without_cursor;
        if matches!(
            first_visible_char(&line),
            Some('\u{2502}') | Some('\u{2503}')
        ) {
            line = remove_visible_char_at(&line, 0);
            if first_visible_char(&line) == Some(' ') {
                line = remove_visible_char_at(&line, 0);
            }
        }
        if let Some(index) = last_non_space_visible_char_index(&line) {
            let positions = visible_char_positions(&line);
            let right = positions.get(index).map(|position| position.ch);
            if matches!(right, Some('\u{2502}') | Some('\u{2503}')) {
                line = remove_visible_char_at(&line, index);
            }
        }
        normalized.push(trim_end_visible_spaces(&line));
    }
    normalized
}

/// The panel's summary line: the first line that shows anything, stripped and
/// trimmed.
pub fn custom_panel_summary(lines: &[String]) -> Option<String> {
    lines
        .iter()
        .map(|line| strip_ansi(line))
        .find(|line| !line.trim().is_empty())
        .map(|line| line.trim().to_string())
}

/// The panel's close: a web card closes as its own `cancel()` would, a TUI
/// component gets Esc — pi's cancel key, the one extensions listen for.
pub const CUSTOM_PANEL_CANCEL_KEY: &str = "\u{1b}";

/// Whether the panel closes through its card rather than by sending Esc.
pub fn custom_panel_closes_through_card(has_card: bool) -> bool {
    has_card
}

/// The panel's own frame: `max-content` for a component's lines, the usual
/// width for a card.
pub fn custom_panel_width(has_card: bool) -> &'static str {
    if has_card {
        CUSTOM_UI_MAX_WIDTH
    } else {
        "max-content"
    }
}

pub const CUSTOM_UI_Z_INDEX: i32 = 95;
pub const CUSTOM_UI_COLLAPSED_MAX_WIDTH: &str = "min(920px, 100%)";
pub const CUSTOM_UI_HEADER_PADDING: &str = "10px 12px";
pub const CUSTOM_UI_LINES_PADDING: f32 = 14.0;
pub const CUSTOM_UI_LINES_FONT_SIZE: f32 = 13.0;
pub const CUSTOM_UI_LINES_LINE_HEIGHT: f32 = 1.45;
pub const CUSTOM_UI_SUMMARY_MAX_WIDTH: &str = "34%";

// ── The custom panel's terminal keys ─────────────────────────────────────────
//
// NOTE(integration): these belong in `src/lib/terminal-extra-keys.rs` (pi-web
// lib/terminal-extra-keys.ts), which is still a stub and owned by another line.

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TerminalModifiers {
    pub ctrl: bool,
    pub alt: bool,
}

/// `ctrlChar`: the control code a typed character becomes under Ctrl.
fn ctrl_char(ch: char) -> char {
    if ch.is_ascii_alphabetic() {
        return char::from_u32((ch.to_ascii_uppercase() as u32) & 0x1f).unwrap_or(ch);
    }
    let code = ch as u32;
    if (64..=95).contains(&code) {
        return char::from_u32(code & 0x1f).unwrap_or(ch);
    }
    match ch {
        ' ' => '\u{0}',
        '/' | '-' => '\u{1f}',
        '?' => '\u{7f}',
        _ => ch,
    }
}

/// `applyTerminalModifiers`: a single typed character under Ctrl and/or Alt.
pub fn apply_terminal_modifiers(data: &str, modifiers: TerminalModifiers) -> String {
    if (!modifiers.ctrl && !modifiers.alt) || data.chars().count() != 1 {
        return data.to_string();
    }
    let ch = data.chars().next().unwrap_or(' ');
    let ch = if modifiers.ctrl { ctrl_char(ch) } else { ch };
    if modifiers.alt {
        format!("\u{1b}{ch}")
    } else {
        ch.to_string()
    }
}

fn modifier_param(modifiers: TerminalModifiers) -> u32 {
    1 + if modifiers.alt { 2 } else { 0 } + if modifiers.ctrl { 4 } else { 0 }
}

/// `terminalExtraKeySequence`: the bytes a terminal sends for an extra key.
pub fn terminal_extra_key_sequence(
    key: &str,
    modifiers: TerminalModifiers,
    application_cursor_keys: bool,
) -> String {
    let modified = modifiers.ctrl || modifiers.alt;
    let cursor_final = match key {
        "ArrowUp" => Some('A'),
        "ArrowDown" => Some('B'),
        "ArrowRight" => Some('C'),
        "ArrowLeft" => Some('D'),
        "Home" => Some('H'),
        "End" => Some('F'),
        _ => None,
    };
    if let Some(final_) = cursor_final {
        if modified {
            return format!("\u{1b}[1;{}{final_}", modifier_param(modifiers));
        }
        return if application_cursor_keys {
            format!("\u{1b}O{final_}")
        } else {
            format!("\u{1b}[{final_}")
        };
    }
    if let Some(tilde) = match key {
        "PageUp" => Some(5),
        "PageDown" => Some(6),
        _ => None,
    } {
        return if modified {
            format!("\u{1b}[{tilde};{}~", modifier_param(modifiers))
        } else {
            format!("\u{1b}[{tilde}~")
        };
    }
    match key {
        "Escape" => {
            if modifiers.alt {
                "\u{1b}\u{1b}".to_string()
            } else {
                "\u{1b}".to_string()
            }
        }
        "Tab" => {
            if modifiers.alt {
                "\u{1b}\t".to_string()
            } else {
                "\t".to_string()
            }
        }
        // A terminal's Enter: CR, as xterm and pi's TUI read it.
        "Enter" => {
            if modifiers.alt {
                "\u{1b}\r".to_string()
            } else {
                "\r".to_string()
            }
        }
        other => apply_terminal_modifiers(other, modifiers),
    }
}

/// The panel is keyed by its request, so a pending CTRL or ALT ends with it.
pub const TERMINAL_EXTRA_KEY_ROWS: [[&str; 7]; 2] = [
    ["Escape", "/", "-", "Home", "ArrowUp", "End", "PageUp"],
    [
        "Tab",
        "ctrl",
        "alt",
        "ArrowLeft",
        "ArrowDown",
        "ArrowRight",
        "PageDown",
    ],
];

// ── The transcript's scroll model ────────────────────────────────────────────

/// The transcript's own scroll state, as far as the decisions go.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TranscriptScrollState {
    pub scroll_top: f32,
    pub client_height: f32,
    pub scroll_height: f32,
}

impl TranscriptScrollState {
    /// `shouldShowScrollToLatest`: a box that scrolls, and a reader away from
    /// the tail.
    pub fn shows_scroll_to_latest(&self, tolerance: f32) -> bool {
        crate::lib::chat_lazy_load::should_show_scroll_to_latest_with(
            self.scroll_top as f64,
            self.client_height as f64,
            self.scroll_height as f64,
            tolerance as f64,
        )
    }

    /// `isScrollAtTail`.
    pub fn at_tail(&self, tolerance: f32) -> bool {
        crate::lib::chat_lazy_load::is_scroll_at_tail_with(
            self.scroll_top as f64,
            self.client_height as f64,
            self.scroll_height as f64,
            tolerance as f64,
        )
    }
}

/// The prompt anchor's spacer: how much room the running turn needs under the
/// last prompt so its answer stays on screen.
pub fn transcript_prompt_anchor_height(
    target_top: f32,
    content_end: f32,
    client_height: f32,
) -> f32 {
    prompt_anchor_spacer_height(target_top as f64, content_end as f64, client_height as f64) as f32
}

/// The running command's own box: its last lines while it runs, at most as
/// many rows once wrapped, as pi's TUI previews a command.
pub fn pending_bash_preview(output: &str) -> String {
    live_output_preview(output)
}

/// The preview's height: `LIVE_OUTPUT_PREVIEW_LINES * 1.45em`.
pub fn pending_bash_preview_max_height() -> String {
    format!("{}em", LIVE_OUTPUT_PREVIEW_LINES as f64 * 1.45)
}

/// `StreamingReply`'s key: a new reply re-mounts the view.
pub fn streaming_reply_key(
    provider: Option<&str>,
    model: Option<&str>,
    timestamp: Option<f64>,
) -> Option<String> {
    stream_rate_key(provider, model, timestamp)
}

/// The folded process group's own cache misses: the notices of the messages
/// inside it, added up.
pub fn folded_cache_misses(
    notices: &[(bool, u64, f64)],
) -> Option<crate::lib::transcript_notices::CacheMissSummary> {
    let mut summary: Option<crate::lib::transcript_notices::CacheMissSummary> = None;
    for (missed, tokens, cost) in notices {
        if !*missed {
            continue;
        }
        let entry = summary.get_or_insert(crate::lib::transcript_notices::CacheMissSummary {
            count: 0,
            missed_tokens: 0.0,
            missed_cost: 0.0,
        });
        entry.count += 1;
        entry.missed_tokens += *tokens as f64;
        entry.missed_cost += *cost;
    }
    summary
}

/// The transcript's window: which rendered row it starts at.
pub fn transcript_window(rendered: usize, visible_count: usize) -> usize {
    visible_render_window(rendered as i64, visible_count as i64).start_index
}

/// Whether the sentinel shows: rows sliced off above, or earlier pages left.
pub fn transcript_has_more(start_index: usize, side_collapsed: bool, has_earlier: bool) -> bool {
    start_index > 0 || (!side_collapsed && has_earlier)
}

/// The transcript keeps its window at least as large as what is loaded, so a
/// prepended page is not sliced off the top.
pub fn transcript_visible_count(current: usize, loaded: usize) -> usize {
    current.max(loaded)
}

/// `revealHistoryForMinimap`: twice the loaded messages.
pub fn transcript_reveal_count(current: usize, loaded: usize) -> usize {
    current.max(loaded.saturating_mul(2))
}

/// `getVisibleRenderWindow` plus the page size: the window after one more page.
pub fn transcript_next_page(current: usize) -> usize {
    crate::lib::chat_lazy_load::next_visible_count(current, VISIBLE_PAGE_SIZE)
}

// ── What the transcript draws ────────────────────────────────────────────────

/// The fields turn grouping reads from a stored message.
pub fn turn_anchor_message(message: &message_view::AgentMessage) -> TurnAnchorMessage {
    let text_content = |content: &message_view::MessageContent| match content {
        message_view::MessageContent::Text(text) => DisplayMessageContent::Text(text.clone()),
        message_view::MessageContent::Blocks(blocks) => DisplayMessageContent::Blocks(
            blocks
                .iter()
                .map(|block| match block {
                    message_view::AssistantContentBlock::Text(text) => DisplayContentBlock {
                        kind: "text".to_string(),
                        text: Some(text.text.clone()),
                        thinking: None,
                        deferred: false,
                        tool_call_id: None,
                    },
                    message_view::AssistantContentBlock::Thinking(thinking) => DisplayContentBlock {
                        kind: "thinking".to_string(),
                        text: None,
                        thinking: Some(thinking.thinking.clone()),
                        deferred: thinking.deferred,
                        tool_call_id: None,
                    },
                    message_view::AssistantContentBlock::ToolCall(call) => DisplayContentBlock {
                        kind: "toolCall".to_string(),
                        text: None,
                        thinking: None,
                        deferred: false,
                        tool_call_id: Some(call.tool_call_id.clone()),
                    },
                    message_view::AssistantContentBlock::Image(_) => DisplayContentBlock {
                        kind: "image".to_string(),
                        text: None,
                        thinking: None,
                        deferred: false,
                        tool_call_id: None,
                    },
                })
                .collect(),
        ),
    };
    let content = match message {
        message_view::AgentMessage::User(user) => text_content(&user.content),
        message_view::AgentMessage::Assistant(assistant) => DisplayMessageContent::Blocks(
            assistant
                .content
                .iter()
                .map(|block| match block {
                    message_view::AssistantContentBlock::Text(text) => DisplayContentBlock {
                        kind: "text".to_string(),
                        text: Some(text.text.clone()),
                        thinking: None,
                        deferred: false,
                        tool_call_id: None,
                    },
                    message_view::AssistantContentBlock::Thinking(thinking) => DisplayContentBlock {
                        kind: "thinking".to_string(),
                        text: None,
                        thinking: Some(thinking.thinking.clone()),
                        deferred: thinking.deferred,
                        tool_call_id: None,
                    },
                    message_view::AssistantContentBlock::ToolCall(call) => DisplayContentBlock {
                        kind: "toolCall".to_string(),
                        text: None,
                        thinking: None,
                        deferred: false,
                        tool_call_id: Some(call.tool_call_id.clone()),
                    },
                    message_view::AssistantContentBlock::Image(_) => DisplayContentBlock {
                        kind: "image".to_string(),
                        text: None,
                        thinking: None,
                        deferred: false,
                        tool_call_id: None,
                    },
                })
                .collect(),
        ),
        message_view::AgentMessage::ToolResult(_) => DisplayMessageContent::Other,
        message_view::AgentMessage::Custom(custom) => text_content(&custom.content),
        message_view::AgentMessage::BashExecution(_) => DisplayMessageContent::Other,
    };
    let display = match message {
        message_view::AgentMessage::Custom(custom) => custom.display,
        _ => None,
    };
    let stop_reason = match message {
        message_view::AgentMessage::Assistant(assistant) => assistant.stop_reason.clone(),
        _ => None,
    };
    let custom_type = match message {
        message_view::AgentMessage::Custom(custom) => Some(custom.custom_type.clone()),
        _ => None,
    };
    TurnAnchorMessage {
        role: Some(message.role().to_string()),
        content,
        custom_type,
        display,
        stop_reason,
    }
}

/// The turn anchors of a transcript, as `getTurnAnchors` reads it.
pub fn display_turn_anchors(messages: &[message_view::AgentMessage], open_tail: bool) -> Vec<bool> {
    let anchors: Vec<TurnAnchorMessage> = messages.iter().map(turn_anchor_message).collect();
    turn_anchors(&anchors, open_tail)
}

/// `hasTurnRef`: whether the chat gives the message a scroll ref, which the
/// minimap reads in the same order.
pub fn has_turn_ref(message: &message_view::AgentMessage, is_anchor: bool) -> bool {
    if message.role() == "assistant" {
        return true;
    }
    is_anchor && !is_hidden_message(message)
}

/// `isHiddenMessage`: a custom message the app hides, or a blank prompt.
pub fn is_hidden_message(message: &message_view::AgentMessage) -> bool {
    match message {
        message_view::AgentMessage::Custom(custom) => custom.display != Some(true),
        message_view::AgentMessage::User(user) => {
            message_view::get_message_text(&user.content).trim().is_empty()
        }
        _ => false,
    }
}

/// How many of the drawn messages the minimap can name.
pub fn turn_ref_count(messages: &[message_view::AgentMessage], anchors: &[bool]) -> usize {
    messages
        .iter()
        .enumerate()
        .filter(|(index, message)| {
            has_turn_ref(message, anchors.get(*index).copied().unwrap_or(false))
        })
        .count()
}

/// `minimapHasRows` (ChatMinimap.tsx): a loaded turn, or turns above the page.
pub fn minimap_has_rows(loaded_turns: usize, turns_before: usize) -> bool {
    loaded_turns > 0 || turns_before > 0
}

/// `isEmptyNew`: a fresh session that has said nothing yet.
pub fn is_empty_new(
    is_new: bool,
    message_count: usize,
    is_streaming: bool,
    session_busy: bool,
) -> bool {
    is_new && message_count == 0 && !is_streaming && !session_busy
}

/// `showsModelOnboarding`: the fresh page's "Get started" step replaces the
/// brand and composer while no model is available.
pub fn offer_providers(
    is_empty_new: bool,
    can_open_settings: bool,
    models_listed: bool,
    model_count: usize,
    model_error: bool,
    missing_cwd: bool,
    expects_none: bool,
) -> bool {
    is_empty_new
        && can_open_settings
        && shows_model_onboarding(&ModelOnboardingState {
            models_listed,
            model_count,
            model_error: model_error.then(|| "error".to_string()),
            missing_cwd: missing_cwd.then(|| "missing".to_string()),
            expects_none,
        })
}

/// `showsMinimapRail`: the rail runs the chat's full height on a desktop, beside
/// the composer as well as the transcript (#2088).
pub fn shows_minimap_rail(is_mobile: bool, is_empty_new: bool) -> bool {
    !is_mobile && !is_empty_new
}

/// `transcriptShown`: the scroller draws once the session is read and is not the
/// fresh page.
pub fn transcript_shown(loading: bool, has_error: bool, is_empty_new: bool) -> bool {
    !loading && !has_error && !is_empty_new
}

/// The side history's own count for the minimap: a folded history has none.
pub fn visible_earlier_turn_count(collapsed: bool, earlier_turn_count: usize) -> usize {
    if collapsed {
        0
    } else {
        earlier_turn_count
    }
}

/// The display messages: a folded side history hides everything up to its
/// boundary.
pub fn display_messages(
    messages: &[message_view::AgentMessage],
    display_offset: usize,
) -> Vec<message_view::AgentMessage> {
    if display_offset == 0 {
        return messages.to_vec();
    }
    messages
        .get(display_offset..)
        .map(|slice| slice.to_vec())
        .unwrap_or_default()
}

/// The tool results the transcript's cards read: the active ones, then every
/// stored result by its call id.
pub fn tool_results_map(
    active: &std::collections::HashMap<String, message_view::ToolResultMessage>,
    messages: &[message_view::AgentMessage],
) -> std::collections::HashMap<String, message_view::ToolResultMessage> {
    let mut map = active.clone();
    for message in messages {
        if let message_view::AgentMessage::ToolResult(result) = message {
            map.insert(result.tool_call_id.clone(), result.clone());
        }
    }
    map
}

/// `isLiveTail`: the turn under way owns the last segment, so it draws flat.
pub fn is_live_tail(
    session_busy: bool,
    is_streaming: bool,
    end_idx: usize,
    message_count: usize,
    user_idx: Option<usize>,
    last_anchor_idx: Option<usize>,
) -> bool {
    (session_busy || is_streaming)
        && end_idx == message_count
        && user_idx.is_some()
        && user_idx == last_anchor_idx
}

/// Whether an assistant message shows its clock time.
///
/// The last reply of a segment does: the ones before it in the same segment do
/// not, and neither does the reply being streamed (the live bubble owns the
/// live timestamp).
pub fn assistant_shows_timestamp(
    messages: &[message_view::AgentMessage],
    anchors: &[bool],
    idx: usize,
    is_streaming: bool,
) -> bool {
    if messages.get(idx).map(|message| message.role()) != Some("assistant") {
        return false;
    }
    let mut show = true;
    for next in idx + 1..messages.len() {
        if anchors.get(next).copied().unwrap_or(false) {
            break;
        }
        if messages[next].role() == "assistant" {
            show = false;
            break;
        }
    }
    if show && is_streaming && idx + 1 == messages.len() {
        show = false;
    }
    show
}

/// The last prompt that is not hidden: the scroll target and the anchor for the
/// live tail.
pub fn last_user_index(
    messages: &[message_view::AgentMessage],
    display_offset: usize,
) -> Option<usize> {
    (display_offset..messages.len())
        .rev()
        .find(|index| messages[*index].role() == "user" && !is_hidden_message(&messages[*index]))
}

/// The last drawn turn's anchor: a compaction summary or a subagent completion
/// can sit after the last prompt and own the still-streaming segment.
pub fn last_anchor_index(anchors: &[bool], display_offset: usize) -> Option<usize> {
    (display_offset..anchors.len())
        .rev()
        .find(|index| anchors[*index])
}

/// Where each drawn message's scroll ref goes, in the order the minimap reads.
pub fn visible_ref_indexes(
    messages: &[message_view::AgentMessage],
    anchors: &[bool],
    display_offset: usize,
) -> std::collections::HashMap<usize, usize> {
    let mut map = std::collections::HashMap::new();
    let mut ref_index = 0usize;
    for index in display_offset..messages.len() {
        let is_anchor = anchors.get(index).copied().unwrap_or(false);
        if has_turn_ref(&messages[index], is_anchor) {
            map.insert(index, ref_index);
            ref_index += 1;
        }
    }
    map
}

// ── The toolbar's feed ───────────────────────────────────────────────────────

/// `statsKey`: the session stats' scalars, so a new object identity does not
/// loop the feed.
pub fn session_stats_key(
    stats: &crate::lib::session_stats::SessionFileStats,
    session_id: &str,
) -> String {
    [
        session_id.to_string(),
        String::new(),
        String::new(),
        stats.user_messages.to_string(),
        stats.assistant_messages.to_string(),
        stats.tool_calls.to_string(),
        stats.tool_results.to_string(),
        stats.total_messages.to_string(),
        stats.tokens.input.to_string(),
        stats.tokens.output.to_string(),
        stats.tokens.cache_read.to_string(),
        stats.tokens.cache_write.to_string(),
        stats.tokens.total.to_string(),
        format!("{}", stats.cost),
        String::new(),
    ]
    .join("|")
}

/// `ctxKey`: the context usage's three scalars.
pub fn context_usage_key(percent: Option<f64>, context_window: u64, tokens: Option<u64>) -> String {
    format!(
        "{}|{}|{}",
        percent
            .map(|value| format!("{value}"))
            .unwrap_or_else(|| "null".to_string()),
        context_window,
        tokens
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string())
    )
}

// ── The CPUI view ────────────────────────────────────────────────────────────

/// The chat's own column: the transcript's scroll, its notices, then the
/// composer and the extension status shelf.

/// The hero project menu, rendered last in the chat stack so it paints
/// over the composer (CPUI has no z-index; tree order is paint order).
fn hero_project_panel(shell: &mut Shell, ui: &mut Ui<'_>, origin: (i32, i32)) {
    if !shell.hero_project_menu_open && !shell.hero_worktree_menu_open { return; }
    let hero_cwd = shell.files_cwd();
    if shell.hero_worktree_menu_open {
        let menu_w = crate::components::project_worktree_picker::picker_menu_width(
            crate::components::project_worktree_picker::PickerLayout::Inline,
            crate::components::project_worktree_picker::ProjectWorktreeControl::Worktree,
            240.0,
        ) as i32;
        let rows_h = shell.worktrees.len() as i32 * 32
            + if !shell.hero_worktree_create_open { 32 } else {
                67 + if shell.hero_worktree_error.is_empty() { 0 } else { 20 }
            };
        let menu_h = rows_h + 2;
        let mut px = shell.hero_worktree_rect.0 as i32 - origin.0;
        let max_px = (ui.window_size().0 as i32 - origin.0 - menu_w - 8).max(8);
        px = px.clamp(8, max_px);
        let py = shell.hero_worktree_rect.1 as i32 + 30 - origin.1;
        let mut outside = false;
        if shell.hero_worktree_just_opened {
            shell.hero_worktree_just_opened = false;
        } else {
            for (l, t, w, h) in [
                (-3000, -3000, 6000, 3000 + py),
                (-3000, py + menu_h, 6000, 3000),
                (-3000, py, 3000 + px, menu_h),
                (px + menu_w, py, 3000, menu_h),
            ] {
                let (_, strip) = ui.column().absolute().left(l).top(t).w(w).h(h)
                    .children_with_response(|_| {});
                if strip.clicked() { outside = true; }
            }
        }
        if outside {
            shell.hero_worktree_menu_open = false;
            shell.hero_worktree_create_open = false;
            shell.hero_worktree_branch.clear();
            shell.hero_worktree_error.clear();
            return;
        }
        if ui.key_pressed(cpui::Key::Escape) {
            shell.hero_worktree_menu_open = false;
            shell.hero_worktree_create_open = false;
            shell.hero_worktree_branch.clear();
            shell.hero_worktree_error.clear();
            return;
        }
        let home = std::env::var("HOME").ok();
        let worktrees = shell.worktrees.clone();
        let current_path = shell.worktree_current_path.clone();
        let create_open = shell.hero_worktree_create_open;
        let busy = shell.hero_worktree_busy;
        let error = shell.hero_worktree_error.clone();
        let mut branch = std::mem::take(&mut shell.hero_worktree_branch);
        let mut action = None;
        ui.column().absolute().left(px).top(py).w(menu_w)
            .rounded(8).border(1, c(theme::BORDER()))
            .bg(c(theme::BG()))
            .shadow(20, 6, cpui::Color::hex(0x000000).alpha(0.10))
            .children(|ui| {
                action = crate::components::project_worktree_picker::render_classic_worktree_menu(
                    ui, &worktrees, current_path.as_deref(), home.as_deref(), menu_w,
                    create_open, &mut branch, &error, busy);
            });
        shell.hero_worktree_branch = branch;
        match action {
            Some(crate::components::project_worktree_picker::WorktreeMenuAction::Pick(path)) => {
                shell.hero_worktree_menu_open = false;
                shell.hero_worktree_create_open = false;
                if path != hero_cwd {
                    shell.open_project(&path);
                    shell.refresh_worktrees();
                }
            }
            Some(crate::components::project_worktree_picker::WorktreeMenuAction::NewWorktree) => {
                shell.hero_worktree_create_open = true;
                shell.hero_worktree_branch.clear();
                shell.hero_worktree_error.clear();
            }
            Some(crate::components::project_worktree_picker::WorktreeMenuAction::Cancel) => {
                shell.hero_worktree_create_open = false;
                shell.hero_worktree_branch.clear();
                shell.hero_worktree_error.clear();
            }
            Some(crate::components::project_worktree_picker::WorktreeMenuAction::Create) => {
                shell.create_hero_worktree();
            }
            None => {}
        }
        return;
    }
    if !shell.hero_project_menu_open { return; }
    let hero_projects = shell.project_roots();
    let menu_w = 260i32;
    let filter_extra = if hero_projects.len() >= crate::components::project_worktree_picker::PROJECT_FILTER_MIN_CHOICES_CLASSIC { 37 } else { 0 };
    let menu_h = (hero_projects.len() as i32) * 32
        + if hero_projects.is_empty() { 0 } else { 1 }
        + 64 + filter_extra + 2;
    let px = shell.hero_project_rect.0 as i32 - origin.0;
    let py = shell.hero_project_rect.1 as i32 + 30 - origin.1;
    if shell.hero_project_just_opened {
        shell.hero_project_just_opened = false;
    } else {
        let mut outside = false;
        for (l, t, w, h) in [
            (-3000, -3000, 6000, 3000 + py),
            (-3000, py + menu_h, 6000, 3000),
            (-3000, py, 3000 + px, menu_h),
            (px + menu_w, py, 3000, menu_h),
        ] {
            let (_, strip) = ui.column().absolute().left(l).top(t).w(w).h(h)
                .children_with_response(|_| {});
            if strip.clicked() { outside = true; }
        }
        if outside {
            shell.hero_project_menu_open = false;
            shell.hero_project_filter.clear();
            return;
        }
    }
    let mut filter = std::mem::take(&mut shell.hero_project_filter);
    let home = std::env::var("HOME").ok();
    let mut act = None;
    ui.column().absolute().left(px).top(py).w(menu_w)
        .rounded(8).border(1, c(theme::BORDER()))
        .bg(c(theme::BG()))
        .shadow(20, 6, cpui::Color::hex(0x000000).alpha(0.10))
        .children(|ui| {
            let activity = |cwd: &str| shell.project_activity(cwd);
            act = crate::components::project_worktree_picker::render_classic_project_menu(
                ui, &hero_projects, &hero_cwd, home.as_deref(), &activity, &mut filter, menu_w);
        });
    shell.hero_project_filter = filter;
    match act {
        Some(crate::components::project_worktree_picker::ProjectMenuAction::Pick(dir)) => {
            shell.hero_project_menu_open = false;
            shell.hero_project_filter.clear();
            if dir != hero_cwd { shell.open_project(&dir); }
        }
        Some(crate::components::project_worktree_picker::ProjectMenuAction::DefaultDirectory) => {
            shell.hero_project_menu_open = false;
            shell.hero_project_filter.clear();
            shell.open_default_project_dir();
        }
        Some(crate::components::project_worktree_picker::ProjectMenuAction::CustomPath) => {
            shell.hero_project_menu_open = false;
            shell.hero_project_filter.clear();
            shell.open_dir_picker();
        }
        None => {}
    }
}

/// pi-web GetStarted project step on the no-project page: the three
/// choices (GetStarted.tsx `ProjectChoices`): starter project, today's
/// empty folder, open folder. Cards 3 columns gap 10, padding 14, radius
/// 12, border; icon box 38x38 radius 10, accent glyph; name 14/600,
/// hint 12 muted, path 11 dim mono. Returns the clicked choice.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GetStartedChoice {
    Starter,
    Empty,
    OpenFolder,
}

pub fn get_started_project_page(shell: &mut Shell, ui: &mut Ui<'_>, width: i32, mobile: bool) -> Option<GetStartedChoice> {
    let home = std::env::var("HOME").unwrap_or_default();
    let offset_min: i64 = std::env::var("PI_CPUI_TZ_OFFSET_MIN")
        .ok().and_then(|v| v.parse().ok()).unwrap_or(480);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64).unwrap_or(0);
    let empty_path_full = crate::lib::default_cwd::default_cwd_path(&home, now, offset_min * 60);
    let empty_tilde = format!("~/pi-cwd/{}", empty_path_full.rsplit('/').next().unwrap_or(""));
    let starter_tilde = "~/pi-cwd/starter".to_string();
    let mut picked: Option<GetStartedChoice> = None;
    // GetStarted.tsx: numbered = model !== "hidden"; model pending while no
    // model has answered available (models listed and none).
    let numbered = shell.models_listed && shell.models.is_empty() && shell.model_error.is_none();
    // .project-onboarding-page: center in the chat area, padding 24 52 24 16
    // (16 on phones); .get-started max-width 820 centered.
    ui.column().w_fill().h_fill().justify_center().items_center()
        .pl(16).pr(if mobile { 16 } else { 52 })
        .children(|ui| {
        ui.column().w(width).gap(0).children(|ui| {
            ui.text("开始使用").text_size(18).font_semibold().line_height(27.0)
                .text_color(c(theme::TEXT()));
            ui.column().h(16).children(|_| {});
            if numbered {
                // Step title + marker: 20x20 circle, accent fill + number
                // for the active project step; border + dim number for the
                // pending model step.
                ui.row().gap(8).items_center().children(|ui| {
                    let circle = ui.column().w(20).h(20).items_center().justify_center()
                        .rounded(10).bg(c(theme::ACCENT()));
                    circle.children(|ui| {
                        ui.text("1").text_size(11).font_semibold().line_height(14.0)
                            .text_color(c(theme::ON_ACCENT()));
                    });
                    ui.text("选择项目").text_size(14).font_semibold().line_height(21.0)
                        .text_color(c(theme::TEXT()));
                });
            } else {
                ui.text("选择项目").text_size(14).font_semibold().line_height(21.0)
                    .text_color(c(theme::TEXT()));
            }
            ui.column().h(10).children(|_| {});
            if width <= 420 {
                // @container (max-width: 420px): one column, row cards
                // (icon left, text right), gap 10, option padding 14,
                // option flex-direction row gap 12.
                let (_, col_resp) = ui.column().w(width).gap(10).children_with_response(|ui| {
                    for (label, hint, path, icon, choice) in [
                        ("新手项目", "带你上手 Pi Web", Some(starter_tilde.as_str()), crate::icons::WebIcon::Sparkle, GetStartedChoice::Starter),
                        ("空项目", "新的空文件夹", Some(empty_tilde.as_str()), crate::icons::WebIcon::FolderPlus, GetStartedChoice::Empty),
                        ("打开文件夹…", "在已有的文件夹里工作", None, crate::icons::WebIcon::Folder, GetStartedChoice::OpenFolder),
                    ] {
                        if get_started_card(ui, width, label, hint, path, icon, true) {
                            picked = Some(choice);
                        }
                    }
                });
                crate::geom::record("get_started_grid", col_resp.rect());
            } else {
                let card_w = ((width - 20) / 3).max(0);
                let (_, row_resp) = ui.row().w(width).gap(10).items_start().col_weights(&[1.0, 1.0, 1.0]).children_with_response(|ui| {
                    for (label, hint, path, icon, choice) in [
                        ("新手项目", "带你上手 Pi Web", Some(starter_tilde.as_str()), crate::icons::WebIcon::Sparkle, GetStartedChoice::Starter),
                        ("空项目", "新的空文件夹", Some(empty_tilde.as_str()), crate::icons::WebIcon::FolderPlus, GetStartedChoice::Empty),
                        ("打开文件夹…", "在已有的文件夹里工作", None, crate::icons::WebIcon::Folder, GetStartedChoice::OpenFolder),
                    ] {
                        if get_started_card(ui, 0, label, hint, path, icon, false) {
                            picked = Some(choice);
                        }
                    }
                });
                crate::geom::record("get_started_grid", row_resp.rect());
            }
            if numbered {
                ui.column().h(20).children(|_| {});
                ui.row().gap(8).items_center().children(|ui| {
                    let circle = ui.column().w(20).h(20).items_center().justify_center()
                        .rounded(10).border(1, c(theme::BORDER()));
                    circle.children(|ui| {
                        ui.text("2").text_size(11).font_semibold().line_height(14.0)
                            .text_color(c(theme::DIM()));
                    });
                    ui.text("选择模型服务").text_size(14).font_semibold().line_height(21.0)
                        .text_color(c(theme::DIM()));
                });
            }
        });
    });
    picked
}

/// One `project-onboarding-option` card. `column` = desktop column layout
/// (icon above text), else phone row layout. Returns true when clicked.
fn get_started_card(
    ui: &mut Ui<'_>,
    card_w: i32,
    label: &str,
    hint: &str,
    path: Option<&str>,
    icon: crate::icons::WebIcon,
    phone_row: bool,
) -> bool {
    let card = ui.column().p(15).rounded(12)
        .border(1, c(theme::BORDER()))
        .bg(c(theme::PANEL()))
        .hover(|s| s.border(1, cpui::Color::hex(theme::ACCENT()).alpha(0.45)));
    let card = if card_w > 0 { card.w(card_w) } else { card.w_fill() };
    // Option border-box height: web 140.97 = pad 14*2 + border 2 + icon 38
    // + gap 14 + text rows 59. CPUI's border sits inside without adding
    // layout height, so pad 15 keeps content at the same offset and adds
    // the 2px back.
    let card = if phone_row { card } else { card.h(140) };
    let draw_parts = |ui: &mut Ui<'_>| {
        // Plain children: a nested responding container would swallow the
        // card's click (children_with_response gives it to the inner control).
        let icon_box = ui.column().w(38).h(38).items_center().justify_center()
            .rounded(10).border(1, c(theme::BORDER())).bg(c(theme::BG()));
        icon_box.children(|ui| {
            if icon == crate::icons::WebIcon::Sparkle {
                crate::icons::draw_sw(ui, icon, 20.0, c(theme::ACCENT()), 1.7);
            } else {
                crate::icons::draw(ui, icon, 20.0, c(theme::ACCENT()));
            }
        });
        ui.column().w_fill().gap(4).children(|ui| {
            ui.text(label).text_size(14).font_semibold().line_height(18.2)
                .text_color(c(theme::TEXT()));
            ui.text(hint).text_size(12).line_height(17.4)
                .text_color(c(theme::MUTED()));
            if let Some(path) = path {
                ui.text(path).text_size(11).mono().line_height(15.4)
                    .text_color(c(theme::DIM()));
            }
        });
    };
    let (_, resp) = card.children_with_response(|ui| {
        if phone_row {
            ui.row().w_fill().gap(12).items_start().children(draw_parts);
        } else {
            ui.column().w_fill().gap(14).items_start().children(draw_parts);
        }
    });
    crate::ui::ptr(ui, &resp);
    resp.clicked()
}

pub fn chat(shell: &mut Shell, ui: &mut Ui<'_>) {
    let __t0 = std::time::Instant::now();
    let lay = layout(ui, shell);
    // No-project page (AppShell showPlaceholder && !activeCwd): GetStarted
    // project step fills the chat area; no hero/composer.
    if shell.no_project {
        let chat_w = lay.width as i32 - lay.sidebar_w;
        let inner = (chat_w - if lay.mobile { 32 } else { 68 }).min(820).max(280);
        let choice = get_started_project_page(shell, ui, inner, lay.mobile);
        match choice {
            Some(GetStartedChoice::Starter) => shell.open_starter_project(),
            Some(GetStartedChoice::Empty) => shell.open_default_project_dir(),
            Some(GetStartedChoice::OpenFolder) => shell.open_dir_picker(),
            None => {}
        }
        return;
    }
    let messages = shell.messages.clone();
    crate::frame_log::section("chat_clone", __t0.elapsed());
    let waiting = shell.waiting();
    let streaming = shell.streaming();
    let queued = shell.queue.len() + shell.pending_queued;
    let expanded = shell.expanded_tools.clone();
    let empty_new = is_empty_new(false, messages.len(), streaming, streaming);
    let rail = false;
    let _ = shows_minimap_rail(lay.mobile, empty_new);
    // Empty new-session page: no transcript → no scrollbar gutter (10px);
    // web hero inner = min(820, chatW - 16 - 52) desktop, chatW - 32 mobile.
    let hero_w = if messages.is_empty() {
        // .new-session-hero-inner: max-width 820, width = chatW - 16 - 52
        // (16 left, 52 right; desktop) or chatW - 32 (mobile) — independent
        // of the transcript column's minimap/scrollbar room.
        let chat_w = lay.width as i32 - lay.sidebar_w;
        let inner = chat_w - if lay.mobile { 32 } else { 68 };
        inner.min(820).max(280)
    } else {
        lay.content_w
    };
    // Same inner box as the composer: 16 left, right 62 (52+scrollbar 10),
    // minus the 36 minimap column when CPUI lays it out as a flex column.
    let turns = messages
        .iter()
        .filter(|m| m.role == crate::model::Role::User)
        .count();
    let minimap_col = crate::components::minimap::minimap_visible(lay.width) && turns > 0;
    let pad_r = if lay.mobile { 16 } else if minimap_col { 26 } else { 62 };
    let mut toggled: Vec<usize> = Vec::new();

    ui.stack().fill().children(|ui| {
    ui.row().fill().children(|ui| {
        // Reserve the absolute minimap rail's 36px strip so the
        // transcript scrollbar stays left of the rail (web spacer).
        ui.column().fill().pr(if minimap_col { 36 } else { 0 }).children(|ui| {
            if messages.is_empty() {
                // pi-web .new-session-hero (globals.css:2505-2600): padding
                // 0 52 0 16; inner max-width 820 margin auto; brand row
                // gap12 mb20 (logo 40x40 /icons/icon-192.png, Pi Web mono
                // 22/700 lh1.15, meta mono 11 dim); context bar margin
                // 0 0 6 -6, project picker is-inline h26 px6 gap4
                // (icon 12, leaf mono 12 text, chevron 9).
                ui.spacer();
                let (_, hero_resp) = ui.row().w_fill()
                    .pl(16).pr(if lay.mobile { 16 } else { 52 }).pb(6)
                    .justify_center().children_with_response(|ui| {
                    let (_, inner_resp) = ui.column().w(hero_w).children_with_response(|ui| {
                        // "Get started" goes here when a folder is picked but no
                        // model is available: the folder step is done, the model
                        // step is the one left (GetStarted.tsx).
                        let offer = offer_providers(
                            messages.is_empty(),
                            true,
                            true,
                            shell.models.len(),
                            shell.model_error.is_some(),
                            shell.missing_cwd.is_some(),
                            false,
                        );
                        if offer {
                            let project_step = crate::components::get_started::GetStartedProjectStep::Done {
                                folder: shell.files_cwd(),
                            };
                            let model_step = crate::components::get_started::GetStartedModelStep::Models { targets: Vec::new() };
                            let spec = crate::components::get_started::get_started_spec(&project_step, &model_step);
                            ui.column().w_fill().gap(12).mb(16).children(|ui| {
                                ui.text(&spec.title).text_size(16).font_bold()
                                    .text_color(c(theme::TEXT()));
                                for step in &spec.steps {
                                    let done = step.state == "done";
                                    let marker = match &step.marker {
                                        crate::components::get_started::StepMarker::Number(n) => n.to_string(),
                                        crate::components::get_started::StepMarker::Check => "✓".to_string(),
                                        crate::components::get_started::StepMarker::None => String::new(),
                                    };
                                    ui.row().w_fill().gap(8).items_center().children(|ui| {
                                        if !marker.is_empty() {
                                            ui.text(marker).text_size(13).text_color(c(theme::ACCENT()));
                                        }
                                        ui.text(&step.title).text_size(13)
                                            .text_color(c(if done { theme::MUTED() } else { theme::TEXT() }));
                                    });
                                }
                                ui.text("尚未配置可用的模型。打开模型设置添加提供商或 API key。")
                                    .text_size(12).line_height(18.0).text_color(c(theme::DIM()));
                                if crate::ui::config_button(ui, "打开模型设置", 0, true, 120) {
                                    shell.sidebar_panel = Some("模型");
                                }
                            });
                            return;
                        }
                        // globals.css:2934 <=640: brand mb16, logo 32, name 20.
                        // globals.css:2934 <=640: logo 32, name 20, lh 23, brand mb16.
                        let logo_sz = if lay.mobile { 32 } else { 40 };
                        let name_fs = if lay.mobile { 20 } else { 22 };
                        let name_lh = if lay.mobile { 23 } else { 25 };
                        let (_, brand_resp) = ui.row().w_fill().gap(12).items_center()
                            .mb(if lay.mobile { 16 } else { 20 })
                            .children_with_response(|ui| {
                                let logo = ui.image(crate::icons::hero_logo()).size(logo_sz, logo_sz).response();
                                crate::geom::record("hero_logo", logo.rect());
                                let (_, text_resp) = ui.column().gap(2).children_with_response(|ui| {
                                    ui.text("Pi Web").text_size(name_fs).font_bold().mono()
                                        .line_height(name_lh).text_color(c(theme::TEXT()));
                                    let (_, meta_resp) = ui.row().gap(6).items_center()
                                        .children_with_response(|ui| {
                                            let (app_ver, pi_ver) = crate::lib::app_update::versions();
                                            ui.text(format!("web v{app_ver}")).text_size(11).mono()
                                                .text_color(c(theme::DIM()));
                                            let (latest, pending) = crate::lib::app_update::latest_version();
                                            if pending { ui.request_repaint(); }
                                            if let Some(latest) = latest.filter(|l| {
                                                crate::lib::app_update::is_newer_stable(l, app_ver)
                                            }) {
                                                ui.text("→").text_size(11).mono()
                                                    .text_color(c(theme::DIM()));
                                                let (_, upd) = ui.row().gap(3).items_center()
                                                    .children_with_response(|ui| {
                                                        ui.text(format!("v{latest}")).text_size(11).mono()
                                                            .font_semibold().text_color(c(theme::ACCENT()));
                                                        crate::icons::draw(ui, crate::icons::WebIcon::External, 10.0, c(theme::ACCENT()));
                                                    });
                                                crate::geom::record("hero_update", upd.rect());
                                            }
                                            ui.text("·").text_size(11).mono()
                                                .text_color(c(theme::DIM()));
                                            ui.text(format!("pi v{pi_ver}")).text_size(11).mono().truncate()
                                                .text_color(c(theme::DIM()));
                                        });
                                    crate::geom::record("hero_meta", meta_resp.rect());
                                });
                                crate::geom::record("hero_text", text_resp.rect());
                            });
                        crate::geom::record("hero_brand", brand_resp.rect());
                        // ProjectWorktreePicker inline project button +
                        // SidebarMenu: menu w260 (project min), anchor gap 4,
                        // panel p4 radius8 shadow 0 6px 20px rgba(0,0,0,0.10),
                        // filter input h28, items h28 px8 gap8 radius5,
                        // icon slot 14 (check 13 accent when current),
                        // separator, 使用默认目录 / 打开其他项目… rows.
                        let hero_cwd = shell.files_cwd();
                        let mut hero_projects: Vec<String> = Vec::new();
                        for (_, rows) in &shell.groups {
                            if let Some(row) = rows.first() {
                                if !row.cwd.is_empty() && !hero_projects.contains(&row.cwd) {
                                    hero_projects.push(row.cwd.clone());
                                }
                            }
                        }
                        if shell.worktree_cwd != hero_cwd || !shell.worktree_loaded {
                            shell.refresh_worktrees();
                        }
                        let show_worktree = shell.worktree_is_top_level && !shell.worktrees.is_empty();
                        let home_dir = std::env::var("HOME").ok();
                        let current_wt = shell.worktree_current_path.as_deref()
                            .and_then(|path| shell.worktrees.iter().find(|w| w.path == path));
                        let wt_branch = current_wt.and_then(|w| w.branch.clone())
                            .or_else(|| shell.worktree_branch.clone());
                        let wt_is_linked = current_wt.map(|w| !w.is_main).unwrap_or(false);
                        let wt_label = crate::components::project_worktree_picker::worktree_button_label(
                            wt_branch.as_deref(), shell.worktree_current_path.as_deref(),
                            home_dir.as_deref());
                        let wt_title = match shell.worktree_current_path.as_deref() {
                            Some(path) => format!("Worktree：{path}"),
                            None => "切换 worktree".to_string(),
                        };
                        let (_, ctx_resp) = ui.row().w_fill().ml(-6).h(28).items_center()
                            .children_with_response(|ui| {
                                ui.stack().children(|ui| {
                                    let btn = ui.row().h(26).px(6).gap(4).items_center().rounded(6);
                                    let btn = if shell.hero_project_menu_open {
                                        btn.bg(c(theme::HOVER()))
                                    } else {
                                        btn.hover(|s| s.bg(c(theme::HOVER())))
                                    };
                                    let (_, proj_resp) = btn.children_with_response(|ui| {
                                        crate::icons::draw(ui, crate::icons::WebIcon::Folder, 12.0, c(theme::DIM()));
                                        let leaf = hero_cwd.rsplit('/').next()
                                            .filter(|s| !s.is_empty()).unwrap_or(&hero_cwd).to_string();
                                        ui.text(leaf).text_size(12).mono().text_color(c(theme::TEXT()));
                                        crate::icons::draw(ui, crate::icons::WebIcon::ChevronDown, 9.0, c(theme::DIM()));
                                    });
                                    crate::geom::record("hero_project", proj_resp.rect());
                                    shell.hero_project_rect = (proj_resp.rect().x, proj_resp.rect().y);
                                    crate::ui::ptr(ui, &proj_resp);
                                    crate::ui::tooltip(ui, &proj_resp, hero_cwd.clone());
                                    if proj_resp.clicked() {
                                        shell.hero_project_menu_open = !shell.hero_project_menu_open;
                                        shell.hero_project_just_opened = shell.hero_project_menu_open;
                                        shell.hero_worktree_menu_open = false;
                                        if !shell.hero_project_menu_open {
                                            shell.hero_project_filter.clear();
                                        }
                                    }
                                });
                                if show_worktree {
                                    ui.stack().children(|ui| {
                                        let btn = ui.row().h(26).px(6).gap(4).items_center().rounded(6);
                                        let btn = if shell.hero_worktree_menu_open {
                                            btn.bg(c(theme::HOVER()))
                                        } else {
                                            btn.hover(|s| s.bg(c(theme::HOVER())))
                                        };
                                        let (_, wt_resp) = btn.children_with_response(|ui| {
                                            crate::icons::draw(ui, crate::icons::WebIcon::Branch, 11.0,
                                                c(if wt_is_linked { theme::ACCENT() } else { theme::DIM() }));
                                            ui.text(&wt_label).text_size(12).mono()
                                                .truncate().text_color(c(theme::DIM()));
                                            crate::icons::draw(ui, crate::icons::WebIcon::ChevronDown, 9.0, c(theme::DIM()));
                                        });
                                        crate::geom::record("hero_worktree", wt_resp.rect());
                                        shell.hero_worktree_rect = (wt_resp.rect().x, wt_resp.rect().y);
                                        crate::ui::ptr(ui, &wt_resp);
                                        crate::ui::tooltip(ui, &wt_resp, wt_title.clone());
                                        if wt_resp.clicked() {
                                            shell.hero_worktree_menu_open = !shell.hero_worktree_menu_open;
                                            shell.hero_worktree_just_opened = shell.hero_worktree_menu_open;
                                            shell.hero_project_menu_open = false;
                                            shell.hero_worktree_create_open = false;
                                            shell.hero_worktree_branch.clear();
                                            shell.hero_worktree_error.clear();
                                        }
                                    });
                                }
                                if (shell.hero_project_menu_open || shell.hero_worktree_menu_open)
                                    && ui.key_pressed(cpui::Key::Escape) {
                                    shell.hero_project_menu_open = false;
                                    shell.hero_project_filter.clear();
                                    shell.hero_worktree_menu_open = false;
                                    shell.hero_worktree_create_open = false;
                                    shell.hero_worktree_branch.clear();
                                    shell.hero_worktree_error.clear();
                                }
                            });
                        crate::geom::record("hero_context", ctx_resp.rect());
                    });
                    crate::geom::record("hero_inner", inner_resp.rect());
                });
                crate::geom::record("hero", hero_resp.rect());
            }
            // Virtual list: only visible rows are declared, however long
            // the session gets. Stick to the end while streaming.
            let toggled_cell = std::cell::RefCell::new(Vec::new());
            let model_label = shell.model_label.clone();
            // Web scroller padding-top 14 from body 36; CPUI body starts at
            // 37 (topbar border drawn as a row), so 13 lands rows at y=50.
            let strip_shown = agent_mini_strip(shell, ui);
            if !messages.is_empty() {
                ui.row().h(13).children(|_| {});
            }
            // Explicit viewport height: list fill does not grow in a
            // CPUI column, so it rendered only half the transcript.
            // Waiting/queued lines live in the transcript scroll in
            // pi-web (ChatWindow py-2 status line), so they never move
            // the composer: their height comes out of the list, not
            // added under it.
            let status_h = if waiting || streaming { 36 } else { 0 } + if queued > 0 { 20 } else { 0 };
            // Composer area height: chat-input shell padding + composer row
            // (idle 56; streaming 58 with run labels / 50 without; mobile 50)
            // + gap 8 + controls 32 → composer row height + 45.
            let composer_row_h = if lay.mobile { 50 } else if streaming {
                if lay.content_w > 480 { 58 } else { 50 }
            } else { 56 };
            let composer_area = composer_row_h + 45;
            let list_h = (ui.window_size().1 as i32 - 37 - 13 - composer_area - status_h - if strip_shown { 34 } else { 0 }).max(120);
            let win_start = messages.len().saturating_sub(shell.visible_count.max(50));
            // ProcessDetailsGroup (ChatWindow.tsx): a finished turn folds
            // its process rows behind one header; final answer stays out.
            #[derive(Clone)]
            enum DRow { Msg(usize), Fold(usize, String, bool), Thinking(usize) }
            let mut drows: Vec<DRow> = Vec::new();
            let mut turn_row_starts: Vec<usize> = Vec::new();
            let mut written_map: std::collections::HashMap<usize, Vec<String>> = std::collections::HashMap::new(); let mut final_set: std::collections::HashSet<usize> = std::collections::HashSet::new();
            {
                // Turn anchors (lib/message_display.rs getTurnAnchors):
                // isMessageGroupAnchor = user, or a shown custom message of
                // compaction / subagent-notification type; plus extension
                // messages that started a run (order rule). Built from the
                // simplified Message list: custom_type rides in `model`,
                // hidden custom messages never reach it (custom_row filters
                // display:false), stop_reason is not carried (started-run
                // inference treats a non-assistant before the stretch as not
                // ended; the common case — answers end with stop — holds).
                let anchor_msgs: Vec<crate::lib::message_display::TurnAnchorMessage> = messages.iter().map(|m| {
                    let role = match m.role {
                        crate::model::Role::User => "user",
                        crate::model::Role::Assistant => "assistant",
                        crate::model::Role::Tool => "toolResult",
                        crate::model::Role::Compaction => "custom",
                        crate::model::Role::Custom => "custom",
                    };
                    let custom_type = match m.role {
                        crate::model::Role::Compaction => Some("compaction".to_string()),
                        crate::model::Role::Custom => Some(m.model.clone()),
                        _ => None,
                    };
                    crate::lib::message_display::TurnAnchorMessage {
                        role: Some(role.to_string()),
                        content: crate::lib::message_display::MessageContent::Text(m.text.clone()),
                        custom_type,
                        display: Some(true),
                        stop_reason: None,
                    }
                }).collect();
                let anchor_flags = crate::lib::message_display::turn_anchors(&anchor_msgs, false);
                let is_anchor = |i: usize| -> bool { anchor_flags.get(i).copied().unwrap_or(false) };
                // Start at the turn boundary before the window, else a
                // mid-turn window shows raw process rows plus the next
                // turn's fold (double-fold look). Web groups whole turns.
                let mut i = win_start;
                while i > 0 && !is_anchor(i) { i -= 1; }
                while i < messages.len() {
                    if !is_anchor(i) {
                        drows.push(DRow::Msg(i)); i += 1; continue;
                    }
                    let user_idx = i;
                    turn_row_starts.push(drows.len());
                    let mut end = i + 1;
                    while end < messages.len() && !is_anchor(end) { end += 1; }
                    // findFinalAssistantIndex + splitFinalAssistantBlocks:
                    // the answer is text after the last tool call, so a
                    // partial text before tool rows is process, not the
                    // final answer. No trailing text = unanswered turn.
                    let final_idx = (user_idx + 1..end).rev().find(|j| {
                        messages[*j].role == crate::model::Role::Assistant
                            && !messages[*j].text.trim().is_empty()
                            && !messages[*j + 1..end].iter().any(|m| m.role == crate::model::Role::Tool)
                    });
                    let live = end == messages.len() && (waiting || streaming);
                    // TurnWrittenFiles: the finished turn's write/edit tool
                    // rows (detail = path), deduped first-seen, resolved
                    // against cwd; chips ride the final answer.
                    if let Some(f) = final_idx {
                        if !live {
                            let mut files: Vec<String> = Vec::new();
                            for m in &messages[user_idx + 1..end] {
                                if m.role != crate::model::Role::Tool { continue; }
                                let mut parts = m.text.splitn(4, '|');
                                let (Some(name), Some(detail), Some(duration)) =
                                    (parts.next(), parts.next(), parts.next()) else { continue };
                                if parts.next() == Some("1") { continue; }
                                if duration == "\u{8fd0}\u{884c}\u{4e2d}" || detail.is_empty() { continue; }
                                if name == "apply_patch" {
                                    // details.result.appliedFiles / preview / patch
                                    // document paths carried on the tool row.
                                    for raw in &m.written_files {
                                        let path = if raw.starts_with('/') { raw.clone() }
                                            else { format!("{}/{raw}", shell.files_cwd()) };
                                        if !files.contains(&path) { files.push(path); }
                                    }
                                    for line in detail.lines() {
                                        for prefix in ["*** Add File: ", "*** Update File: "] {
                                            if let Some(raw) = line.strip_prefix(prefix) {
                                                let raw = raw.trim();
                                                let path = if raw.starts_with('/') { raw.to_string() }
                                                    else { format!("{}/{raw}", shell.files_cwd()) };
                                                if !files.contains(&path) { files.push(path); }
                                            }
                                        }
                                    }
                                    continue;
                                }
                                if !crate::lib::turn_written_files::is_write_or_edit(name) { continue; }
                                let path = if detail.starts_with('/') {
                                    detail.to_string()
                                } else {
                                    format!("{}/{detail}", shell.files_cwd())
                                };
                                if !files.contains(&path) { files.push(path); }
                            }
                            if !files.is_empty() { written_map.insert(f, files); }
                        }
                    }
                    // ProcessDetailsGroup for every finished turn: with
                    // an answer it starts folded, without one expanded
                    // (defaultExpanded = !answered); manual toggle wins.
                    let process_end = final_idx.unwrap_or(end);
                    match final_idx {
                        _ if !live && process_end > user_idx + 1 => {
                            drows.push(DRow::Msg(user_idx));
                            let turn = &messages[user_idx + 1..process_end];
                            let msg_count = {
                                let n = turn.iter().filter(|m| matches!(m.role, crate::model::Role::Assistant | crate::model::Role::Custom) && (!m.text.trim().is_empty() || !m.thinking.trim().is_empty())).count();
                                if n > 0 { n } else { turn.len() }
                            };
                            let tool_count = turn.iter().filter(|m| m.role == crate::model::Role::Tool).count();
                            let mut parts = vec![format!("{msg_count} 条消息")];
                            if tool_count > 0 { parts.push(format!("{tool_count} 次工具调用")); }
                            let user_ts = messages[user_idx].timestamp_ms;
                            let final_ts = messages[process_end - 1].timestamp_ms;
                            if user_ts > 0 && final_ts >= user_ts {
                                let secs = (final_ts - user_ts) / 1000;
                                parts.push(if secs >= 60 { format!("耗时 {}m{}s", secs / 60, secs % 60) } else { format!("耗时 {secs}s") });
                            }
                            let answered = final_idx.is_some();
                            let open = if answered {
                                shell.expanded_turns.contains(&user_idx)
                            } else {
                                !shell.collapsed_turns.contains(&user_idx)
                            };
                            if let Some(f)=final_idx { final_set.insert(f); } drows.push(DRow::Fold(user_idx, parts.join(" · "), open));
                            if open {
                                for j in user_idx + 1..process_end { drows.push(DRow::Msg(j)); }
                                if let Some(f) = final_idx { final_set.insert(f); if !messages[f].thinking.trim().is_empty() { drows.push(DRow::Thinking(f)); } }
                            }
                            for j in process_end..end { drows.push(DRow::Msg(j)); }
                        }
                        _ => { for j in user_idx..end { drows.push(DRow::Msg(j)); } }
                    }
                    i = end;
                }
            }
            crate::frame_log::section("chat_drows", __t0.elapsed());
            let win_len = drows.len();
            let fold_toggled_cell = std::cell::RefCell::new(Vec::new());
            let open_file_cell = std::cell::RefCell::new(Vec::new());
            let total_msgs = messages.len();
            let list = if messages.is_empty() { None } else { Some(ui.list(win_len)
                .estimated_row_height(36)
                .stick_to_end()
                .h(list_h)
                // Stable row identity across prepends: distance from the
                // end. Without keys the offset stays put when older rows
                // load above, pinning the reader to the new top.
                .row_key(|row| match &drows[row] {
                    DRow::Msg(j) => (0u8, total_msgs - *j),
                    DRow::Fold(u, _, _) => (1u8, total_msgs - *u), DRow::Thinking(u) => (2u8, total_msgs - *u),
                })
                .show(|ui, row| {
                    let (index, fold_label) = match &drows[row] {
                        DRow::Msg(j) => (*j, None),
                        DRow::Fold(u, label, open) => (*u, Some((label.clone(), *open))),
                        DRow::Thinking(j) => (*j, None),
                    };
                    if matches!(drows[row], DRow::Thinking(_)) {
                        let th = messages[index].thinking.clone();
                        ui.row().w_fill().pl(16).pr(pad_r).mb(14).children(|ui| {
                            ui.spacer();
                            ui.column().w(lay.content_w).children(|ui| {
                                ui.text(th).text_size(12).text_color(c(theme::MUTED()));
                            });
                            ui.spacer();
                        });
                        return;
                    }
                    if let Some((label, open)) = fold_label {
                        ui.row().w_fill().pl(16).pr(pad_r).mb(14).children(|ui| {
                            ui.spacer();
                            let (_, resp) = ui.row().w(lay.content_w).gap(8).items_center().children_with_response(|ui| {
                                ui.row().w(14).items_center().justify_center().children(|ui| { ui.text(if open { "\u{2304}" } else { "\u{203a}" }).text_size(12).text_color(c(theme::MUTED())); });
                                ui.text(label).text_size(12).text_color(c(theme::MUTED()));
                            });
                            if resp.clicked() { fold_toggled_cell.borrow_mut().push((index, open)); }
                            ui.spacer();
                        });
                        return;
                    }
                    let msg = &messages[index];
                    ui.row().w_fill().pl(16).pr(pad_r).mb(16).children(|ui| {
                        ui.spacer();
                        ui.column().w(lay.content_w).children(|ui| {
                            let own_model = if msg.model.is_empty() { &model_label } else { &msg.model };
                            // Tool rows carry the model only on the owning
                            // message's first block (web header rule).
                            let header_label = if msg.role == crate::model::Role::Tool { &msg.model } else { own_model };
                            let process_label = String::new(); // fold header is DRow::Fold now
                            let written: &[String] = written_map.get(&index).map(|v| &v[..]).unwrap_or(&[]);
                            let (msg_toggled, open_path) = message(ui, msg.role, &msg.text, expanded.contains(&index), header_label, msg.input_tokens, msg.output_tokens, msg.cache_read, msg.timestamp_ms, &msg.tool_output, if final_set.contains(&index) { "" } else { &msg.thinking }, &process_label, lay.content_w, &msg.image, written, &msg.args_text, &msg.diff_text, msg.tokens_before, &msg.body_text, msg.duration_ms, &msg.details_text, &msg.cost_text, &msg.stop_reason, &msg.error_message, &msg.notices);
                            if msg_toggled {
                                toggled_cell.borrow_mut().push(index);
                            }
                            if let Some(path) = open_path {
                                open_file_cell.borrow_mut().push(path);
                            }
                        });
                        ui.spacer();
                    });
                })) };
            if let Some(list) = &list {
                crate::geom::record("chat_list", list.rect());
                // activeIndex (useTurnNavigation syncActiveNode): the turn
                // containing the top of the viewport; nearest-turn focus at
                // 30% of the viewport is approximated from the top row.
                let (top_row, offset_in_row) = ui.top_row(list);
                let focus_row = (top_row as f32 + offset_in_row / 36.0 + 0.3 * (list_h as f32 / 36.0)) as usize;
                let active = turn_row_starts.iter().copied().enumerate()
                    .filter(|(_, row)| *row <= focus_row).last().map(|(index, _)| index).unwrap_or(0);
                shell.active_turn = Some(active);
            } else {
                shell.active_turn = None;
            }
            // Lazy window (chat-lazy-load.ts): +50 per approach to the
            // top, not per frame. Web uses a sentinel; here require the
            // reader to leave the top before the next page can load,
            // else visible_count runs to full in a few frames.
            if win_start > 0 || shell.has_earlier {
                if let Some(list) = &list {
                    thread_local! {
                        static FRAME: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
                        static LAST_LOAD: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
                    }
                    let frame = FRAME.with(|f| { let v = f.get() + 1; f.set(v); v });
                    let top = ui.top_row(list).0;
                    // Cooldown, not leave-the-top re-arm: after a prepend
                    // the reader is still at the top, so requiring them
                    // to scroll away first deadlocks paging.
                    if top <= 1 && frame - LAST_LOAD.with(|l| l.get()) >= 10 {
                        LAST_LOAD.with(|l| l.set(frame));
                        shell.visible_count = shell.visible_count.saturating_add(50);
                        if shell.has_earlier && shell.visible_count + 50 >= messages.len() {
                            shell.load_older_page();
                        }
                        ui.request_repaint();
                    }
                }
            }
            if shell.scroll_tail && !shell.pending_switch && !messages.is_empty() {
                shell.scroll_tail = false;
                shell.jump_row = Some(win_len - 1);
            }
            if let Some(row) = shell.jump_row.take() {
                if let Some(list) = &list {
                    ui.scroll_to_row(list, row);
                }
            }
            toggled.extend(toggled_cell.into_inner());
            for path in open_file_cell.into_inner() {
                shell.open_file(&path);
            }
            for (user_idx, was_open) in fold_toggled_cell.into_inner() {
                if was_open {
                    shell.expanded_turns.remove(&user_idx);
                    shell.collapsed_turns.insert(user_idx);
                } else {
                    shell.collapsed_turns.remove(&user_idx);
                    shell.expanded_turns.insert(user_idx);
                }
            }
            // The waiting/queued lines sit in the same centred
            // content column as the messages and composer (same
            // pl/pr + spacer wrapper); bare rows here pinned them
            // to the chat column's left edge, half under the sidebar.
            if waiting || streaming {
                ui.row().w_fill().h(36).pl(16).pr(pad_r).items_center().children(|ui| {
                    ui.spacer();
                    // phaseLabel: py-2 text-[13px] text-muted, pulse,
                    // no spinner.
                    ui.row().w(lay.content_w).items_center().children(|ui| {
                        ui.text(if waiting { "正在等待模型…" } else { "正在运行…" })
                            .text_size(13)
                            .text_color(c(theme::MUTED()));
                    });
                    ui.spacer();
                });
            }
            if queued > 0 {
                ui.row().w_fill().h(20).pl(16).pr(pad_r).items_center().children(|ui| {
                    ui.spacer();
                    ui.column().w(lay.content_w).children(|ui| {
                        ui.text(format_args!("排队后续消息 {queued} 条"))
                            .text_size(12)
                            .text_color(c(theme::DIM()));
                    });
                    ui.spacer();
                });
            }
            { let __t = std::time::Instant::now(); composer(shell, ui); crate::frame_log::section("composer", __t.elapsed()); }
            if messages.is_empty() {
                // ChatWindow.tsx:1707: a flex-1 spacer under the composer
                // centres hero+composer in the empty new-session page.
                ui.spacer();
            }
        });
        // The minimap's room is kept while it hides: the column stays put when
        // it shows, and the composer's padding keeps matching it (#1991).
        if rail {
            ui.column()
                .w(CHAT_MINIMAP_WIDTH as i32)
                .h_fill()
                .children(|_| {});
        }
    });
    hero_project_panel(shell, ui, (lay.sidebar_w, 37));
    });
    for index in toggled {
        if !shell.expanded_tools.remove(&index) {
            shell.expanded_tools.insert(index);
        }
    }
}

// ── TODO ─────────────────────────────────────────────────────────────────────
//
//   (renderMessage, ProcessDetailsGroup's children, the leading-segment grouping)
//   needs React nodes; only its decisions are translated above
//   (find_final_assistant_index, is_live_tail, assistant_shows_timestamp,
//   process_details_header).
//   by another line.
//   useScrollbarVisibility / useMessageRefs — DOM scroll and IntersectionObserver
//   machinery with no CPUI equivalent; the numeric parts are translated above
//   (transcript_window, transcript_has_more, transcript_prompt_anchor_height).
//   front-end shell; AppUpdateCache.start/accept/finish/fail hold the state
//   machine.
//   call — ComposerFocusState decides; there is no DOM focus to place.
//   path (lib/done-chime.ts plus an AudioContext) has no CPUI equivalent.
//   DOM drag targets; lib/chat_drop.rs holds the upload plan.
//   highlight animation) — DOM measurements.
//   fork picker wiring, WebCardContext.Provider — each is its own component.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::lib_i18n_format::interpolate_message;
    use crate::lib::lib_i18n_messages_en::message as en_message;
    use message_view::{
        AgentMessage, AssistantContentBlock, AssistantMessage, CustomMessage, Json, MessageContent,
        TextContent, ToolCallContent, ToolResultMessage, UserMessage,
    };

    fn en(key: &str) -> String {
        en_message(key)
            .unwrap_or_else(|| panic!("missing i18n key {key}"))
            .to_string()
    }

    fn en_params(key: &str, params: &[(&str, &str)]) -> String {
        interpolate_message(&en(key), params)
    }

    fn t(key: &str, params: &[(&str, &str)]) -> String {
        interpolate_message(&en(key), params)
    }

    fn t1(key: &str) -> String {
        en(key)
    }

    fn user(text: &str) -> AgentMessage {
        AgentMessage::User(UserMessage {
            content: MessageContent::Text(text.into()),
            timestamp: None,
        })
    }

    fn assistant(text: &str, stop_reason: Option<&str>) -> AgentMessage {
        AgentMessage::Assistant(AssistantMessage {
            content: if text.is_empty() {
                Vec::new()
            } else {
                vec![AssistantContentBlock::Text(TextContent {
                    text: text.into(),
                })]
            },
            stop_reason: stop_reason.map(str::to_string),
            ..Default::default()
        })
    }

    fn tool_call(call_id: &str) -> AssistantContentBlock {
        AssistantContentBlock::ToolCall(ToolCallContent {
            tool_call_id: call_id.into(),
            tool_name: "read".into(),
            input: Json::Null,
            raw_input: None,
        })
    }

    fn assistant_with(
        blocks: Vec<AssistantContentBlock>,
        stop_reason: Option<&str>,
    ) -> AgentMessage {
        AgentMessage::Assistant(AssistantMessage {
            content: blocks,
            stop_reason: stop_reason.map(str::to_string),
            ..Default::default()
        })
    }

    fn custom(custom_type: &str, text: &str, display: Option<bool>) -> AgentMessage {
        AgentMessage::Custom(CustomMessage {
            custom_type: custom_type.into(),
            content: MessageContent::Text(text.into()),
            display,
            ..Default::default()
        })
    }

    // ── The app update check ────────────────────────────────────────────────

    #[test]
    fn the_update_check_runs_once_per_page() {
        let mut cache = AppUpdateCache::new();
        assert!(cache.start());
        // A second header mounts and asks: the first call already fetches.
        assert!(!cache.start());
        // It failed: a later header asks again.
        cache.fail();
        assert!(cache.start());
    }

    #[test]
    fn only_an_update_with_a_version_and_a_page_is_offered() {
        let full = AppUpdateResponse {
            update_available: true,
            latest_version: "1.2.3".into(),
            release_url: "https://example.com/r".into(),
        };
        assert_eq!(AppUpdateCache::accept(&full), Some(full.clone()));
        assert_eq!(
            AppUpdateCache::accept(&AppUpdateResponse {
                update_available: false,
                ..full.clone()
            }),
            None
        );
        assert_eq!(
            AppUpdateCache::accept(&AppUpdateResponse {
                latest_version: String::new(),
                ..full.clone()
            }),
            None
        );
        assert_eq!(
            AppUpdateCache::accept(&AppUpdateResponse {
                release_url: String::new(),
                ..full.clone()
            }),
            None
        );
    }

    #[test]
    fn the_second_header_has_the_link_in_its_first_paint() {
        let update = AppUpdateResponse {
            update_available: true,
            latest_version: "1.2.3".into(),
            release_url: "https://example.com/r".into(),
        };
        let mut cache = AppUpdateCache::new();
        assert_eq!(cache.initial_link(), None);
        assert_eq!(cache.finish(Some(update.clone())), Some(update.clone()));
        assert_eq!(cache.initial_link(), Some(update));
        // A failed check leaves nothing to show.
        let mut cache = AppUpdateCache::new();
        assert_eq!(cache.finish(None), None);
        assert_eq!(cache.initial_link(), None);
    }

    #[test]
    fn the_update_link_reads_as_an_arrow_and_a_version() {
        let update = AppUpdateResponse {
            update_available: true,
            latest_version: "1.2.3".into(),
            release_url: "https://example.com/r".into(),
        };
        let link = new_session_update_link(&update, &|version| {
            en_params("appUpdate.releaseNotes", &[("version", version)])
        });
        assert_eq!(link.arrow, "\u{2192}");
        assert_eq!(link.text, "v1.2.3");
        assert_eq!(link.href, "https://example.com/r");
        assert_eq!(
            link.accessible_label,
            "Pi Web v1.2.3 is available. View release notes"
        );
        assert_eq!(UPDATE_LINK_ICON_PATHS[0], "M7 17 17 7");
    }

    // ── A turn's grouping ───────────────────────────────────────────────────

    #[test]
    fn a_final_answer_needs_text_or_an_image() {
        assert!(has_final_assistant_answer(&assistant("done", Some("stop"))));
        assert!(!has_final_assistant_answer(&assistant("  ", Some("stop"))));
        assert!(!has_final_assistant_answer(&assistant("", Some("stop"))));
        assert!(!has_final_assistant_answer(&user("hi")));
        // A thought before the answer is not the answer.
        let thinking = assistant_with(
            vec![AssistantContentBlock::Thinking(
                message_view::ThinkingContent {
                    thinking: "hm".into(),
                    deferred: false,
                },
            )],
            Some("stop"),
        );
        assert!(!has_final_assistant_answer(&thinking));
        // An image is an answer.
        let image = assistant_with(
            vec![AssistantContentBlock::Image(
                message_view::ImageBlock::default(),
            )],
            Some("stop"),
        );
        assert!(has_final_assistant_answer(&image));
    }

    #[test]
    fn the_final_reply_is_the_last_answer_of_the_segment() {
        let messages = vec![
            user("go"),
            assistant("first", Some("stop")),
            assistant_with(vec![tool_call("t1")], Some("toolUse")),
            assistant("second", Some("stop")),
            assistant("streaming", None),
        ];
        // A later reply that answered wins over the last reply.
        assert_eq!(find_final_assistant_index(&messages, Some(0), 4), Some(3));
        // The first pass takes the last reply that answered, wherever it is: a
        // trailing tool-call reply is skipped over.
        assert_eq!(find_final_assistant_index(&messages, Some(0), 3), Some(1));
        assert_eq!(find_final_assistant_index(&messages, Some(0), 5), Some(4));
        // Nothing at all.
        assert_eq!(find_final_assistant_index(&messages, Some(4), 5), None);
        assert_eq!(find_final_assistant_index(&[user("only")], None, 1), None);
    }

    #[test]
    fn the_input_history_keeps_the_last_fifty_distinct_prompts() {
        let messages = vec![
            user("one"),
            assistant("a", Some("stop")),
            user("two"),
            user("one"),
            user("   "),
            user("three"),
        ];
        // Newest first while walking back, so the later copy of a repeated
        // prompt is the one kept: "one" was sent again after "two".
        assert_eq!(input_history(&messages), vec!["two", "one", "three"]);
        let many: Vec<AgentMessage> = (0..80).map(|index| user(&format!("p{index}"))).collect();
        let history = input_history(&many);
        assert_eq!(history.len(), INPUT_HISTORY_LIMIT);
        assert_eq!(history.first().map(String::as_str), Some("p30"));
        assert_eq!(history.last().map(String::as_str), Some("p79"));
    }

    // ── Process details ─────────────────────────────────────────────────────

    #[test]
    fn the_process_header_counts_what_it_holds() {
        let header =
            process_details_header(3, 2, Some(65_000.0), Some(0.1234), None, false, false, &t);
        assert!(!header.open);
        assert!(!header.sticky);
        assert_eq!(
            header.parts,
            vec![
                "3 messages".to_string(),
                "2 tool calls".to_string(),
                "took 1m 5s".to_string(),
                "$0.1234".to_string(),
            ]
        );
        assert_eq!(
            header.aria_label,
            "Process details \u{b7} 3 messages \u{b7} 2 tool calls \u{b7} took 1m 5s \u{b7} $0.1234"
        );
        assert_eq!(header.cache_miss_text, None);
    }

    #[test]
    fn an_open_process_header_drops_the_folded_sum() {
        let header = process_details_header(1, 0, None, Some(0.5), None, true, false, &t);
        assert!(header.open);
        assert!(header.sticky);
        assert_eq!(header.parts, vec!["1 message".to_string()]);
        // A reveal opens the fold for good.
        let revealed = process_details_header(1, 0, None, Some(0.5), None, false, true, &t);
        assert!(revealed.open);
        assert_eq!(revealed.parts.len(), 1);
    }

    #[test]
    fn a_folded_header_adds_up_the_cache_misses_inside() {
        let summary = crate::lib::transcript_notices::CacheMissSummary {
            count: 2,
            missed_tokens: 1_500.0,
            missed_cost: 0.03,
        };
        let folded = process_details_header(2, 1, None, None, Some(&summary), false, false, &t);
        let text = folded.cache_miss_text.clone().expect("cache miss text");
        assert!(text.contains("1.5k"), "got {text}");
        assert!(folded.aria_label.ends_with(&text));
        // Open, each shows under its own step.
        let open = process_details_header(2, 1, None, None, Some(&summary), true, false, &t);
        assert_eq!(open.cache_miss_text, None);
    }

    #[test]
    fn the_process_title_and_chevron_follow_the_fold() {
        assert_eq!(process_details_title(true, &t1), "Collapse process details");
        assert_eq!(process_details_title(false, &t1), "Expand process details");
        assert_eq!(process_details_chevron_rotation(true), "rotate(90deg)");
        assert_eq!(process_details_chevron_rotation(false), "none");
        assert_eq!(PROCESS_DETAILS_CHEVRON_POINTS, "4 2.5 7.5 6 4 9.5");
        assert_eq!(PROCESS_DETAILS_STICKY_TOP, -16.0);
    }

    #[test]
    fn folding_puts_the_header_back_where_it_was_clicked() {
        assert_eq!(fold_scroll_delta(120.0, Some(40.0)), 80.0);
        assert_eq!(fold_scroll_delta(120.0, None), 0.0);
        assert_eq!(fold_scroll_delta(10.0, Some(40.0)), -30.0);
    }

    // ── The page-load focus ─────────────────────────────────────────────────

    #[test]
    fn the_caret_goes_into_the_composer_once_per_page() {
        let mut state = ComposerFocusState::new();
        assert!(state.claim(false, true));
        // A session opened later from the sidebar leaves focus where it was.
        assert!(!state.claim(false, true));
        // A panel chat never takes it.
        let mut state = ComposerFocusState::new();
        assert!(!state.claim(true, true));
        assert!(!state.focused_on_page_load);
        // No composer, no claim.
        let mut state = ComposerFocusState::new();
        assert!(!state.claim(false, false));
    }

    #[test]
    fn a_phone_or_moved_focus_keeps_the_caret_out() {
        assert!(!ComposerFocusState::should_focus(true, false, true));
        assert!(!ComposerFocusState::should_focus(false, true, true));
        assert!(!ComposerFocusState::should_focus(false, false, false));
        assert!(ComposerFocusState::should_focus(false, false, true));
    }

    // ── The completion sound ────────────────────────────────────────────────

    #[test]
    fn only_a_finished_run_rings() {
        assert!(should_play_done_sound(true, true, false, false));
        assert!(!should_play_done_sound(true, true, true, false));
        assert!(!should_play_done_sound(true, true, false, true));
        assert!(!should_play_done_sound(true, false, false, false));
        assert!(!should_play_done_sound(false, true, false, false));
    }

    #[test]
    fn the_same_end_rings_once_across_pages() {
        let mut record: Vec<(String, i64)> = Vec::new();
        assert!(claim_done_sound(&mut record, Some("s1"), 10_000));
        // Another page showing the session got the same agent_end (#1688).
        assert!(!claim_done_sound(&mut record, Some("s1"), 10_500));
        // Past the same-event window it rings again.
        assert!(claim_done_sound(&mut record, Some("s1"), 20_000));
        // A session without an id has nothing to compare.
        assert!(claim_done_sound(&mut record, None, 20_000));
    }

    // ── Side chat history ───────────────────────────────────────────────────

    #[test]
    fn a_side_chats_inherited_history_folds_at_its_boundary() {
        let messages = vec![
            user("parent question"),
            assistant("parent answer", Some("stop")),
            custom(SIDE_BOUNDARY_MESSAGE_TYPE, "", None),
            user("side question"),
        ];
        let state = get_side_chat_history_state(&messages, false, false);
        assert_eq!(state.boundary_index, Some(2));
        assert!(state.has_inherited);
        assert!(state.collapsed);
        assert_eq!(state.display_offset, 2);
        let expanded = get_side_chat_history_state(&messages, false, true);
        assert!(!expanded.collapsed);
        assert_eq!(expanded.display_offset, 0);
    }

    #[test]
    fn a_boundary_at_the_start_inherits_only_with_earlier_pages() {
        let messages = vec![
            custom(SIDE_BOUNDARY_MESSAGE_TYPE, "", None),
            user("side question"),
        ];
        let state = get_side_chat_history_state(&messages, false, false);
        assert_eq!(state.boundary_index, Some(0));
        assert!(!state.has_inherited);
        assert!(!state.collapsed);
        let state = get_side_chat_history_state(&messages, true, false);
        assert!(state.has_inherited);
        assert!(state.collapsed);
        assert_eq!(state.display_offset, 0);
        // No boundary at all: a plain session.
        let state = get_side_chat_history_state(&[user("hi")], true, false);
        assert_eq!(state.boundary_index, None);
        assert!(!state.has_inherited);
        assert_eq!(state.display_offset, 0);
    }

    #[test]
    fn the_side_divider_toggles_only_with_inherited_history() {
        let divider = side_chat_divider(true, false, &t1);
        assert!(divider.toggle);
        assert_eq!(divider.arrow, "\u{25b8}");
        assert_eq!(divider.label, "Show parent history");
        let divider = side_chat_divider(true, true, &t1);
        assert_eq!(divider.arrow, "\u{25be}");
        assert_eq!(divider.label, "Hide parent history");
        let divider = side_chat_divider(false, false, &t1);
        assert!(!divider.toggle);
        assert_eq!(divider.arrow, "");
        assert_eq!(divider.label, "Side chat starts here");
        assert_eq!(SIDE_DIVIDER_MARGIN_BOTTOM, 16.0);
    }

    // ── The notice shelf ────────────────────────────────────────────────────

    #[test]
    fn a_toasts_dot_takes_its_types_colour() {
        assert_eq!(notice_type_color("error"), "var(--danger)");
        assert_eq!(notice_type_color("warning"), "var(--warning)");
        assert_eq!(notice_type_color("success"), "var(--success)");
        assert_eq!(notice_type_color("info"), "var(--accent)");
        assert_eq!(notice_type_color(""), "var(--accent)");
    }

    #[test]
    fn the_notice_geometry_sums_to_sixty() {
        assert_eq!(NOTICE_MIN_HEIGHT_PX, 60.0);
        assert_eq!(NOTICE_LINE_BOX_PX, 21.0);
        assert_eq!(NOTICE_TEXT_PADDING_Y_PX, 18.5);
        assert_eq!(NOTICE_TEXT_MAX_HEIGHT_PX, 498.0);
        // The dot sits on the first line's optical centre.
        assert_eq!(notice_dot_margin_top(), 18.5 + 7.0);
        assert_eq!(notice_item_margin_bottom(0, 3), 6.0);
        assert_eq!(notice_item_margin_bottom(2, 3), 0.0);
        assert!(!notice_shelf_draws(0));
        assert!(notice_shelf_draws(1));
    }

    #[test]
    fn a_notice_splits_into_art_and_links() {
        let parts = notice_part_views("see http://localhost:3000\n\u{2588}\u{2588}");
        assert_eq!(parts.len(), 2);
        assert!(!parts[0].is_art);
        assert_eq!(parts[0].links.len(), 3);
        assert!(parts[0].links[1].is_link);
        assert_eq!(parts[0].links[1].text, "http://localhost:3000");
        assert!(parts[1].is_art);
        assert!(parts[1].links.is_empty());
        assert!(NOTICE_ART_FONT.contains("Menlo"));
        assert_eq!(NOTICE_MAX_WIDTH, "min(100%, 620px)");
    }

    // ── The extension dialog ────────────────────────────────────────────────

    fn select_request() -> ExtensionDialogRequest {
        ExtensionDialogRequest {
            id: "r1".into(),
            method: "select".into(),
            title: "Pick one".into(),
            message: String::new(),
            options: vec!["\u{1b}[32mfirst\u{1b}[0m".into(), "second".into()],
            ..Default::default()
        }
    }

    #[test]
    fn a_dialogs_summary_reads_its_first_line() {
        let summary = get_extension_dialog_summary(&select_request());
        assert_eq!(summary.as_deref(), Some("first"));
        // A select without options has none.
        let empty = ExtensionDialogRequest {
            options: Vec::new(),
            ..select_request()
        };
        assert_eq!(get_extension_dialog_summary(&empty), None);
        let confirm = ExtensionDialogRequest {
            method: "confirm".into(),
            message: "\n  \u{1b}[1mDo it?\u{1b}[0m  \nsecond".into(),
            ..select_request()
        };
        assert_eq!(
            get_extension_dialog_summary(&confirm).as_deref(),
            Some("Do it?")
        );
        // The two that type have no summary.
        for method in ["input", "editor"] {
            let request = ExtensionDialogRequest {
                method: method.into(),
                message: "text".into(),
                ..select_request()
            };
            assert_eq!(get_extension_dialog_summary(&request), None);
        }
    }

    #[test]
    fn more_waiting_dialogs_count_themselves() {
        assert_eq!(extension_waiting_count_text(0, &t), None);
        assert_eq!(
            extension_waiting_count_text(2, &t).as_deref(),
            Some("+2 more")
        );
        assert_eq!(extension_expiry_text(30, &t), "expires in 30s");
    }

    #[test]
    fn the_countdown_rounds_up_and_never_goes_negative() {
        assert_eq!(
            extension_remaining_seconds(Some(10_000.0), 9_000.0),
            Some(1)
        );
        assert_eq!(
            extension_remaining_seconds(Some(10_500.0), 9_000.0),
            Some(2)
        );
        assert_eq!(
            extension_remaining_seconds(Some(9_000.0), 10_000.0),
            Some(0)
        );
        assert_eq!(extension_remaining_seconds(None, 10_000.0), None);
    }

    #[test]
    fn the_size_icon_points_out_when_folded() {
        assert_eq!(
            extension_size_icon_path(false),
            "M1 3.5V1h2.5M6.5 1H9v2.5M9 6.5V9H6.5M3.5 9H1V6.5"
        );
        assert_eq!(
            extension_size_icon_path(true),
            "M3.5 1v2.5H1M6.5 1v2.5H9M6.5 9v-2.5H9M3.5 9v-2.5H1"
        );
    }

    #[test]
    fn the_dialog_opens_at_the_base_width_and_grows() {
        assert_eq!(extension_dialog_width(false, None), "min(560px, 100%)");
        assert_eq!(
            extension_dialog_width(false, Some(680.0)),
            "min(680px, 100%)"
        );
        assert_eq!(extension_dialog_width(true, Some(680.0)), "100%");
        assert_eq!(extension_dialog_max_height(false), "min(760px, 100%)");
        assert_eq!(extension_dialog_max_height(true), "100%");
        // Only ever grows.
        assert_eq!(extension_fit_width(560.0, &[]), None);
        assert_eq!(extension_fit_width(560.0, &[40.0]), Some(600.0));
        assert_eq!(extension_fit_width_kept(None, Some(600.0)), Some(600.0));
        assert_eq!(extension_fit_width_kept(Some(600.0), None), Some(600.0));
        assert_eq!(
            extension_fit_width_kept(Some(640.0), Some(600.0)),
            Some(640.0)
        );
        assert_eq!(
            extension_fit_width_kept(Some(600.0), Some(640.0)),
            Some(640.0)
        );
    }

    #[test]
    fn an_editor_starts_from_its_prefill() {
        let request = ExtensionDialogRequest {
            method: "editor".into(),
            prefill: Some("existing".into()),
            ..select_request()
        };
        assert_eq!(extension_dialog_initial_value(&request), "existing");
        let request = ExtensionDialogRequest {
            method: "editor".into(),
            ..select_request()
        };
        assert_eq!(extension_dialog_initial_value(&request), "");
        let request = ExtensionDialogRequest {
            method: "input".into(),
            prefill: Some("ignored".into()),
            ..select_request()
        };
        assert_eq!(extension_dialog_initial_value(&request), "");
    }

    #[test]
    fn the_footer_buttons_follow_the_method() {
        assert_eq!(
            extension_dialog_buttons("confirm"),
            ("chat.cancel", Some("chat.confirm"))
        );
        // A select answers by picking an option: no second button.
        assert_eq!(extension_dialog_buttons("select"), ("chat.cancel", None));
        assert_eq!(
            extension_dialog_buttons("input"),
            ("chat.cancel", Some("chat.submit"))
        );
        assert_eq!(
            extension_dialog_buttons("editor"),
            ("chat.cancel", Some("chat.submit"))
        );
        assert!(extension_dialog_submit_is_confirm("confirm"));
        assert!(!extension_dialog_submit_is_confirm("input"));
        assert_eq!(
            extension_dialog_autofocus("confirm", 0),
            ExtensionDialogFocus::ConfirmButton
        );
        assert_eq!(
            extension_dialog_autofocus("select", 0),
            ExtensionDialogFocus::ConfirmButton
        );
        assert_eq!(
            extension_dialog_autofocus("select", 2),
            ExtensionDialogFocus::None
        );
    }

    #[test]
    fn escape_cancels_unless_it_is_a_composition() {
        assert!(extension_dialog_cancels("Escape", false, 27));
        assert!(!extension_dialog_cancels("Escape", true, 27));
        assert!(!extension_dialog_cancels("Escape", false, 229));
        assert!(!extension_dialog_cancels("Enter", false, 13));
        assert!(extension_input_submits("Enter", false, 13));
        assert!(!extension_input_submits("Enter", true, 13));
        assert!(!extension_input_submits("Enter", false, 229));
        assert!(extension_editor_submits("Enter", true, false, 13));
        assert!(!extension_editor_submits("Enter", false, false, 13));
    }

    #[test]
    fn the_select_moves_and_wraps() {
        assert_eq!(extension_select_next("ArrowDown", 0, 3), Some(1));
        assert_eq!(extension_select_next("ArrowRight", 2, 3), Some(0));
        assert_eq!(extension_select_next("ArrowUp", 0, 3), Some(2));
        assert_eq!(extension_select_next("ArrowLeft", 1, 3), Some(0));
        assert_eq!(extension_select_next("Home", 2, 3), Some(0));
        assert_eq!(extension_select_next("End", 0, 3), Some(2));
        assert_eq!(extension_select_next("a", 0, 3), None);
        assert_eq!(extension_select_next("ArrowDown", 0, 0), None);
        assert!(extension_select_handles("ArrowDown"));
        assert!(extension_select_handles("End"));
        assert!(!extension_select_handles("Enter"));
        assert!(extension_option_activates("Enter"));
        assert!(extension_option_activates(" "));
        assert!(!extension_option_activates("a"));
        assert_eq!(EXTENSION_OPTION_SCROLL_MARGIN, 14.0);
    }

    // ── The custom panel's lines ────────────────────────────────────────────

    #[test]
    fn a_components_frame_lines_and_borders_are_dropped() {
        let lines: Vec<String> = vec![
            "\u{250c}\u{2500}\u{2500}\u{2500}\u{2510}".into(),
            "\u{2502} hello  \u{2502}".into(),
            "\u{2514}\u{2500}\u{2500}\u{2500}\u{2518}".into(),
            "plain".into(),
        ];
        assert_eq!(
            normalize_custom_panel_lines(&lines),
            vec!["hello".to_string(), "plain".to_string()]
        );
    }

    #[test]
    fn a_border_with_a_colour_is_still_a_border() {
        let lines: Vec<String> = vec![
            "\u{1b}[90m\u{250c}\u{2500}\u{2510}\u{1b}[0m".into(),
            "\u{1b}[90m\u{2502}\u{1b}[0m hi \u{1b}[90m\u{2502}\u{1b}[0m".into(),
        ];
        let normalized = normalize_custom_panel_lines(&lines);
        assert_eq!(normalized.len(), 1);
        assert_eq!(strip_ansi(&normalized[0]).trim_end(), "hi");
    }

    #[test]
    fn a_painted_space_survives_the_trailing_trim() {
        // A bar drawn in background colour is content, not padding.
        let lines: Vec<String> = vec!["x\u{1b}[44m \u{1b}[0m".into(), "y   ".into()];
        let normalized = normalize_custom_panel_lines(&lines);
        assert_eq!(normalized[0], "x\u{1b}[44m \u{1b}[0m");
        assert_eq!(normalized[1], "y");
    }

    #[test]
    fn the_panel_summary_is_its_first_line_with_text() {
        let lines: Vec<String> = vec![
            "   ".into(),
            "\u{1b}[1mTitle\u{1b}[0m".into(),
            "body".into(),
        ];
        assert_eq!(custom_panel_summary(&lines).as_deref(), Some("Title"));
        assert_eq!(custom_panel_summary(&["  ".to_string()]), None);
        assert_eq!(custom_panel_summary(&[]), None);
        assert!(custom_panel_closes_through_card(true));
        assert!(!custom_panel_closes_through_card(false));
        assert_eq!(CUSTOM_PANEL_CANCEL_KEY, "\u{1b}");
        assert_eq!(custom_panel_width(true), "min(920px, 100%)");
        assert_eq!(custom_panel_width(false), "max-content");
        assert_eq!(CUSTOM_UI_RESIZE_DELAY_MS, 120);
    }

    #[test]
    fn visible_characters_keep_their_paint() {
        let positions = visible_char_positions("a\u{1b}[7mb\u{1b}[27mc");
        assert_eq!(positions.len(), 3);
        assert_eq!(positions[0].ch, 'a');
        assert!(!positions[0].painted);
        assert_eq!(positions[1].ch, 'b');
        assert!(positions[1].painted);
        assert_eq!(positions[2].ch, 'c');
        assert!(!positions[2].painted);
        // 38;5;n is a foreground, 48;5;n a background.
        let positions = visible_char_positions("\u{1b}[38;5;4ma\u{1b}[48;5;4mb\u{1b}[0mc");
        assert!(!positions[0].painted);
        assert!(positions[1].painted);
        assert!(!positions[2].painted);
        // An OSC title is skipped whole.
        assert_eq!(visible_char_positions("\u{1b}]0;title\u{7}x").len(), 1);
    }

    // ── The custom panel's terminal keys ────────────────────────────────────

    #[test]
    fn ctrl_and_alt_shape_a_typed_character() {
        assert_eq!(
            apply_terminal_modifiers(
                "a",
                TerminalModifiers {
                    ctrl: true,
                    alt: false
                }
            ),
            "\u{1}"
        );
        assert_eq!(
            apply_terminal_modifiers(
                "a",
                TerminalModifiers {
                    ctrl: false,
                    alt: true
                }
            ),
            "\u{1b}a"
        );
        assert_eq!(
            apply_terminal_modifiers(
                "a",
                TerminalModifiers {
                    ctrl: true,
                    alt: true
                }
            ),
            "\u{1b}\u{1}"
        );
        // No modifier, or more than one character, passes through.
        assert_eq!(
            apply_terminal_modifiers(
                "ab",
                TerminalModifiers {
                    ctrl: true,
                    alt: false
                }
            ),
            "ab"
        );
        assert_eq!(
            apply_terminal_modifiers(
                "/",
                TerminalModifiers {
                    ctrl: true,
                    alt: false
                }
            ),
            "\u{1f}"
        );
        assert_eq!(
            apply_terminal_modifiers(
                " ",
                TerminalModifiers {
                    ctrl: true,
                    alt: false
                }
            ),
            "\u{0}"
        );
    }

    #[test]
    fn an_extra_key_sends_what_a_terminal_sends() {
        let none = TerminalModifiers::default();
        assert_eq!(
            terminal_extra_key_sequence("ArrowUp", none, false),
            "\u{1b}[A"
        );
        assert_eq!(
            terminal_extra_key_sequence("ArrowUp", none, true),
            "\u{1b}OA"
        );
        assert_eq!(
            terminal_extra_key_sequence(
                "ArrowUp",
                TerminalModifiers {
                    ctrl: true,
                    alt: false
                },
                false
            ),
            "\u{1b}[1;5A"
        );
        assert_eq!(
            terminal_extra_key_sequence(
                "ArrowUp",
                TerminalModifiers {
                    ctrl: false,
                    alt: true
                },
                false
            ),
            "\u{1b}[1;3A"
        );
        assert_eq!(
            terminal_extra_key_sequence("PageUp", none, false),
            "\u{1b}[5~"
        );
        assert_eq!(
            terminal_extra_key_sequence(
                "PageDown",
                TerminalModifiers {
                    ctrl: true,
                    alt: false
                },
                false
            ),
            "\u{1b}[6;5~"
        );
        assert_eq!(terminal_extra_key_sequence("Escape", none, false), "\u{1b}");
        assert_eq!(
            terminal_extra_key_sequence(
                "Escape",
                TerminalModifiers {
                    ctrl: false,
                    alt: true
                },
                false
            ),
            "\u{1b}\u{1b}"
        );
        assert_eq!(terminal_extra_key_sequence("Tab", none, false), "\t");
        // A terminal's Enter is CR.
        assert_eq!(terminal_extra_key_sequence("Enter", none, false), "\r");
        assert_eq!(
            terminal_extra_key_sequence(
                "Enter",
                TerminalModifiers {
                    ctrl: false,
                    alt: true
                },
                false
            ),
            "\u{1b}\r"
        );
        assert_eq!(TERMINAL_EXTRA_KEY_ROWS[0][0], "Escape");
        assert_eq!(TERMINAL_EXTRA_KEY_ROWS[1][1], "ctrl");
    }

    // ── The transcript's model ──────────────────────────────────────────────

    #[test]
    fn the_scroll_button_shows_away_from_the_tail() {
        let state = TranscriptScrollState {
            scroll_top: 0.0,
            client_height: 500.0,
            scroll_height: 2000.0,
        };
        assert!(state.shows_scroll_to_latest(8.0));
        assert!(!state.at_tail(8.0));
        let tail = TranscriptScrollState {
            scroll_top: 1500.0,
            ..state.clone()
        };
        assert!(!tail.shows_scroll_to_latest(8.0));
        assert!(tail.at_tail(8.0));
        // A box that does not scroll shows nothing.
        let short = TranscriptScrollState {
            scroll_top: 0.0,
            client_height: 500.0,
            scroll_height: 400.0,
        };
        assert!(!short.shows_scroll_to_latest(8.0));
    }

    #[test]
    fn the_window_keeps_the_last_rows_visible() {
        assert_eq!(transcript_window(120, 50), 70);
        assert_eq!(transcript_window(30, 50), 0);
        assert_eq!(transcript_window(0, 50), 0);
        assert!(transcript_has_more(70, false, false));
        assert!(!transcript_has_more(0, false, false));
        assert!(transcript_has_more(0, false, true));
        assert!(!transcript_has_more(0, true, true));
        assert_eq!(transcript_visible_count(50, 120), 120);
        assert_eq!(transcript_visible_count(120, 50), 120);
        assert_eq!(transcript_reveal_count(50, 120), 240);
        assert_eq!(transcript_reveal_count(300, 120), 300);
        assert_eq!(transcript_next_page(50), 100);
        assert_eq!(VISIBLE_PAGE_SIZE, 50);
        assert_eq!(transcript_prompt_anchor_height(0.0, 100.0, 500.0), 0.0);
    }

    #[test]
    fn turn_anchors_are_read_from_the_stored_messages() {
        let messages = vec![
            user("go"),
            assistant("", Some("toolUse")),
            AgentMessage::ToolResult(ToolResultMessage {
                tool_call_id: "t1".into(),
                ..Default::default()
            }),
            assistant("done", Some("stop")),
        ];
        let anchors = display_turn_anchors(&messages, false);
        assert_eq!(anchors, vec![true, false, false, false]);
        assert!(has_turn_ref(&messages[1], false));
        assert!(!has_turn_ref(&messages[2], false));
        // The prompt and both replies; a tool result has no ref of its own.
        assert_eq!(turn_ref_count(&messages, &anchors), 3);
        assert_eq!(visible_ref_indexes(&messages, &anchors, 0).len(), 3);
        assert_eq!(
            visible_ref_indexes(&messages, &anchors, 0).get(&3),
            Some(&2)
        );
        // A folded side history starts at its boundary.
        let indexes = visible_ref_indexes(&messages, &anchors, 3);
        assert_eq!(indexes.get(&3), Some(&0));
        assert!(!indexes.contains_key(&0));
    }

    #[test]
    fn a_hidden_custom_message_opens_no_turn() {
        let messages = vec![
            user("go"),
            custom("hidden", "", Some(false)),
            assistant("done", Some("stop")),
        ];
        let anchors = display_turn_anchors(&messages, false);
        assert_eq!(anchors, vec![true, false, false]);
        assert!(is_hidden_message(&messages[1]));
        assert!(!has_turn_ref(&messages[1], false));
        // A blank prompt is hidden too.
        assert!(is_hidden_message(&user("   ")));
        assert!(!is_hidden_message(&user("real")));
        assert!(!is_hidden_message(&assistant("", Some("stop"))));
    }

    #[test]
    fn the_minimap_has_rows_for_a_loaded_or_earlier_turn() {
        assert!(minimap_has_rows(1, 0));
        assert!(minimap_has_rows(0, 3));
        assert!(!minimap_has_rows(0, 0));
        assert_eq!(visible_earlier_turn_count(true, 3), 0);
        assert_eq!(visible_earlier_turn_count(false, 3), 3);
    }

    #[test]
    fn a_fresh_session_is_empty_until_it_speaks() {
        assert!(is_empty_new(true, 0, false, false));
        assert!(!is_empty_new(false, 0, false, false));
        assert!(!is_empty_new(true, 1, false, false));
        assert!(!is_empty_new(true, 0, true, false));
        assert!(!is_empty_new(true, 0, false, true));
    }

    #[test]
    fn the_onboarding_step_takes_the_fresh_pages_composer() {
        // No model listed: the providers show instead of the composer.
        assert!(offer_providers(true, true, true, 0, false, false, false));
        assert!(!offer_providers(true, true, true, 1, false, false, false));
        assert!(!offer_providers(false, true, true, 0, false, false, false));
        assert!(!offer_providers(true, false, true, 0, false, false, false));
        assert!(!offer_providers(true, true, false, 0, false, false, false));
        assert!(offer_providers(true, true, false, 0, false, false, true));
        assert!(shows_minimap_rail(false, false));
        assert!(!shows_minimap_rail(true, false));
        assert!(!shows_minimap_rail(false, true));
    }

    #[test]
    fn the_transcript_draws_once_the_session_is_read() {
        assert!(transcript_shown(false, false, false));
        assert!(!transcript_shown(true, false, false));
        assert!(!transcript_shown(false, true, false));
        assert!(!transcript_shown(false, false, true));
    }

    #[test]
    fn the_display_messages_drop_the_folded_history() {
        let messages = vec![user("parent"), assistant("a", Some("stop")), user("side")];
        assert_eq!(display_messages(&messages, 0).len(), 3);
        let shown = display_messages(&messages, 2);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].role(), "user");
        assert!(display_messages(&messages, 9).is_empty());
    }

    #[test]
    fn the_tool_results_merge_the_active_ones_with_the_stored() {
        let mut active: std::collections::HashMap<String, ToolResultMessage> =
            std::collections::HashMap::new();
        active.insert(
            "t1".into(),
            ToolResultMessage {
                tool_call_id: "t1".into(),
                is_error: true,
                ..Default::default()
            },
        );
        let messages = vec![
            AgentMessage::ToolResult(ToolResultMessage {
                tool_call_id: "t1".into(),
                ..Default::default()
            }),
            AgentMessage::ToolResult(ToolResultMessage {
                tool_call_id: "t2".into(),
                ..Default::default()
            }),
        ];
        let map = tool_results_map(&active, &messages);
        assert_eq!(map.len(), 2);
        // A stored result replaces the active one: the file's copy is the truth.
        assert!(!map["t1"].is_error);
        assert!(map.contains_key("t2"));
    }

    #[test]
    fn a_live_tail_draws_flat() {
        assert!(is_live_tail(true, false, 4, 4, Some(0), Some(0)));
        assert!(is_live_tail(false, true, 4, 4, Some(0), Some(0)));
        assert!(!is_live_tail(false, false, 4, 4, Some(0), Some(0)));
        // Not the last segment: the turn is finished.
        assert!(!is_live_tail(true, false, 3, 4, Some(0), Some(0)));
        // Not the last anchor: a later turn owns the tail.
        assert!(!is_live_tail(true, false, 4, 4, Some(0), Some(2)));
        assert!(!is_live_tail(true, false, 4, 4, None, None));
    }

    #[test]
    fn the_last_reply_of_a_segment_shows_its_time() {
        let messages = vec![
            user("go"),
            assistant_with(vec![tool_call("t1")], Some("toolUse")),
            assistant("done", Some("stop")),
        ];
        let anchors = display_turn_anchors(&messages, false);
        assert!(!assistant_shows_timestamp(&messages, &anchors, 1, false));
        assert!(assistant_shows_timestamp(&messages, &anchors, 2, false));
        // The reply being streamed has no stored time to show.
        assert!(!assistant_shows_timestamp(&messages, &anchors, 2, true));
        assert!(!assistant_shows_timestamp(&messages, &anchors, 0, false));
        // A later turn's assistant does not silence an earlier segment's.
        let messages = vec![
            user("go"),
            assistant("one", Some("stop")),
            user("again"),
            assistant("two", Some("stop")),
        ];
        let anchors = display_turn_anchors(&messages, false);
        assert!(assistant_shows_timestamp(&messages, &anchors, 1, false));
    }

    #[test]
    fn the_last_prompt_and_anchor_mark_the_live_turn() {
        let messages = vec![
            user("first"),
            assistant("a", Some("stop")),
            user("second"),
            custom("pi-web:subagent-notification", "done", Some(true)),
        ];
        assert_eq!(last_user_index(&messages, 0), Some(2));
        assert_eq!(last_user_index(&messages, 3), None);
        let anchors = display_turn_anchors(&messages, true);
        assert_eq!(last_anchor_index(&anchors, 0), Some(3));
        // The first prompt is the last one before the boundary.
        assert_eq!(last_user_index(&messages, 0), Some(2));
    }

    #[test]
    fn a_running_command_shows_its_last_lines() {
        let output = (0..30)
            .map(|index| format!("line {index}"))
            .collect::<Vec<_>>()
            .join("\n");
        let preview = pending_bash_preview(&output);
        assert!(preview.ends_with("line 29"));
        assert!(!preview.contains("line 0\n"));
        assert_eq!(preview.lines().count(), LIVE_OUTPUT_PREVIEW_LINES);
        assert_eq!(pending_bash_preview_max_height(), "29em");
    }

    #[test]
    fn a_new_streaming_reply_remounts_the_view() {
        assert_eq!(
            streaming_reply_key(Some("anthropic"), Some("opus"), Some(1_700_000_000_000.0)),
            Some("anthropic/opus@1700000000000".to_string())
        );
        // No timestamp: no key, so the view keeps its instance.
        assert_eq!(streaming_reply_key(Some("a"), Some("b"), None), None);
    }

    #[test]
    fn a_folded_group_adds_up_its_own_cache_misses() {
        assert_eq!(folded_cache_misses(&[(false, 100, 0.5)]), None);
        let summary = folded_cache_misses(&[(true, 100, 0.5), (true, 50, 0.25)]).expect("summary");
        assert_eq!(summary.count, 2);
        assert_eq!(summary.missed_tokens, 150.0);
        assert!((summary.missed_cost - 0.75).abs() < 1e-9);
    }

    // ── The toolbar's feed ──────────────────────────────────────────────────

    #[test]
    fn the_stats_key_joins_the_scalars() {
        let stats = crate::lib::session_stats::SessionFileStats {
            user_messages: 1.0,
            assistant_messages: 2.0,
            tool_calls: 3.0,
            tool_results: 3.0,
            total_messages: 6.0,
            tokens: crate::lib::session_stats::TokenCounts {
                input: 10.0,
                output: 20.0,
                cache_read: 30.0,
                cache_write: 40.0,
                total: 100.0,
            },
            cost: 0.5,
        };
        let key = session_stats_key(&stats, "s1");
        assert!(key.starts_with("s1|||1|2|3|3|6|10|20|30|40|100|0.5|"));
        assert_eq!(context_usage_key(None, 200_000, None), "null|200000|null");
        assert_eq!(
            context_usage_key(Some(12.5), 200_000, Some(25_000)),
            "12.5|200000|25000"
        );
    }
}

/// The open top panel's strip (Agents/Branches/System/Tools/Debug),
/// fed by real shell state — no placeholder data.
fn builtin_tool_detail(name: &str) -> (&'static str, &'static [(&'static str, &'static str, &'static str, bool)], &'static [&'static str]) {
    match name {
        "read" => ("Read the contents of a file. Supports text files and images (jpg, png, gif, webp, bmp). Images are sent as attachments. For text files, output is truncated to 2000 lines or 50KB (whichever is hit first). Use offset/limit for large files. When you need the full file, continue with offset until complete.",
            &[("path","string","Path to the file to read (relative or absolute)",true),("offset","number","Line number to start reading from (1-indexed)",false),("limit","number","Maximum number of lines to read",false)],
            &["Use read to examine files instead of cat or sed."]),
        "bash" => ("Execute bash commands (ls, grep, find, etc.)",
            &[("command","string","Bash command to execute",true),("timeout","number","Timeout in seconds (optional, no default timeout)",false)],
            &["Use bash for file operations like ls, rg, find"]),
        "edit" => ("Edit a single file using exact text replacement. Every edits[].oldText must match a unique, non-overlapping region of the original file.",
            &[("path","string","Path to the file to edit (relative or absolute)",true),("edits","array","One or more targeted replacements. Each edit is matched against the original file, not incrementally.",true)],
            &["Use edit for precise changes (edits[].oldText must match exactly)","Keep edits[].oldText as short as possible while still being unique in the file."]),
        "write" => ("Write content to a file. Creates the file if it does not exist, overwrites if it does. Automatically creates parent directories.",
            &[("path","string","Path to the file to write (relative or absolute)",true),("content","string","Content to write to the file",true)],
            &["Use write only for new files or complete rewrites."]),
        "codemode" => ("Run JavaScript that calls other tools",
            &[("code","string","JavaScript code to run; tools are available as tools.<name>(args)",true)],
            &["Use codemode to batch independent tool calls, chain them, or filter large output, instead of many separate calls."]),
        "grep" => ("Search file contents for a pattern. Returns matching lines with file paths and line numbers.",
            &[("pattern","string","Search pattern (regex or literal string)",true),("path","string","Directory or file to search (default: current directory)",false),("glob","string","Filter files by glob pattern",false),("ignoreCase","boolean","Case-insensitive search (default: false)",false),("literal","boolean","Treat pattern as literal string instead of regex (default: false)",false)],
            &[]),
        "find" => ("Find files by glob pattern.",
            &[("pattern","string","Glob pattern to match files",true),("path","string","Directory to search in (default: current directory)",false),("limit","number","Maximum number of results (default: 1000)",false)],
            &[]),
        "ls" => ("List directory contents.",
            &[("path","string","Directory to list (default: current directory)",false),("limit","number","Maximum number of entries to return (default: 500)",false)],
            &[]),
        _ => ("（扩展工具，定义不在内置表里）", &[], &[]),
    }
}


/// AgentMiniStrip: one row under the toolbar while the main chat shows a
/// family member (or locked on the main agent with members): main chip,
/// member chips, lock at the right. Height 34, padding 0 8px, gap 6,
/// chips h24 radius12 padding 0 9px 11px.
fn agent_mini_strip(shell: &mut Shell, ui: &mut Ui<'_>) -> bool {
    if shell.selected_path.is_empty() { return false }
    let root = crate::lib::pi_rpc_events::family_root_path(&shell.selected_path);
    let members = crate::lib::pi_rpc_events::family_members(&root);
    if members.is_empty() { return false }
    let locked = shell.cfg.values.get("agent-strip-locked").copied().unwrap_or(0.0) > 0.5;
    let on_main = shell.selected_path == root;
    if on_main && !locked { return false }
    let chip = |ui: &mut Ui<'_>, label: &str, icon: crate::icons::WebIcon, current: bool| -> bool {
        let label: String = label.chars().take(24).collect();
        let (_, resp) = ui.row().h(24).px(9).gap(5).items_center()
            .bg(c(if current { theme::SELECTED() } else { theme::PANEL() }))
            .border(1, c(if current { theme::ACCENT() } else { theme::BORDER() }))
            .rounded(12)
            .children_with_response(|ui| {
                crate::icons::draw(ui, icon, 12.0, c(if current { theme::ACCENT() } else { theme::DIM() }));
                ui.text(&label).text_size(11).truncate()
                    .text_color(c(if current { theme::TEXT() } else { theme::MUTED() }));
            });
        crate::ui::ptr(ui, &resp);
        resp.clicked()
    };
    ui.row().w_fill().h(super::agent_mini_strip::STRIP_HEIGHT as i32).px(8)
        .gap(super::agent_mini_strip::STRIP_GAP as i32).items_center()
        .bg(c(theme::PANEL())).border_b(1, c(theme::BORDER()))
        .children(|ui| {
            let main_icon = if on_main { crate::icons::WebIcon::User } else { crate::icons::WebIcon::ChevronLeft };
            if chip(ui, "主 Agent", main_icon, on_main) && !on_main {
                shell.select_session(&root.clone());
            }
            ui.column().w(super::agent_mini_strip::DIVIDER_WIDTH as i32).h(super::agent_mini_strip::DIVIDER_HEIGHT as i32).bg(c(theme::BORDER())).children(|_| {});
            // Member chips scroll sideways (AgentMiniStrip scroller).
            let mut clicked_member: Option<String> = None;
            ui.scroll().flex_row().w_fill().h(super::agent_mini_strip::STRIP_HEIGHT as i32).gap(super::agent_mini_strip::SCROLLER_GAP as i32).items_center().children(|ui| {
                for member in &members {
                    let current = member.path == shell.selected_path;
                    let icon = if member.kind == "side" { crate::icons::WebIcon::AgentSide } else { crate::icons::WebIcon::Bot };
                    if chip(ui, &member.title.clone(), icon, current) && !current {
                        clicked_member = Some(member.path.clone());
                    }
                }
            });
            if let Some(path) = clicked_member {
                shell.select_session(&path);
            }
            ui.column().w(1).h(16).bg(c(theme::BORDER())).children(|_| {});
            let (_, lock_resp) = ui.column().w(super::dismiss_button::DISMISS_BUTTON_SIZE as i32).h(super::dismiss_button::DISMISS_BUTTON_SIZE as i32).items_center().justify_center()
                .children_with_response(|ui| {
                    crate::icons::draw(ui,
                        if locked { crate::icons::WebIcon::Lock } else { crate::icons::WebIcon::Unlock },
                        super::lock_toggle::LOCK_ICON_SIZE, c(if locked { theme::ACCENT() } else { theme::DIM() }));
                });
            crate::ui::ptr(ui, &lock_resp);
            if lock_resp.clicked() {
                shell.cfg.values.insert("agent-strip-locked", if locked { 0.0 } else { 1.0 });
            }
        });
    true
}

pub(crate) fn top_panel_strip(shell: &mut Shell, ui: &mut Ui<'_>) {
    use crate::components::app_shell::active_top_panel;
    use crate::lib::top_panel_dismiss::TopPanel;
    let Some(panel) = active_top_panel() else {
        return;
    };
        if panel == TopPanel::Debug {
            debug_panel(shell, ui);
            return;
        }
        if panel == TopPanel::Session {
            session_info_panel(shell, ui);
            return;
        }
        if panel == TopPanel::Agents {
            // AgentSessionPanel: header min-height 44, padding 7px 12px,
            // bottom border; title 12/600, right 合计 + UsageLine (clock +
            // active duration, compact tokens, cost). Main row: grid
            // 28px icon / text / 当前, padding 7px 12px, selected bg +
            // 2px accent left border, side button 36 wide border-left.
            let total_tokens = shell.stats.map(|s| s.2 + s.3 + s.4).unwrap_or(0);
            let cost = shell.stats.map(|s| s.5).unwrap_or(0.0);
            let root_path = crate::lib::pi_rpc_events::family_root_path(&shell.selected_path);
            let members_all = crate::lib::pi_rpc_events::family_members(&root_path);
            let (active_ms, title) =
                crate::lib::pi_rpc_events::session_active_ms_and_title(&root_path);
            let duration = crate::lib::session_stats_format::format_active_duration(active_ms);
            let tokens = crate::lib::session_stats_format::format_compact_count(total_tokens as f64);
            let cost_text = crate::lib::session_stats_format::format_cost_short(cost);
            let usage_line = |ui: &mut Ui<'_>| {
                ui.row().gap(10).items_center().children(|ui| {
                    if active_ms > 0.0 {
                        ui.row().gap(3).items_center().children(|ui| {
                            crate::icons::draw(ui, crate::icons::WebIcon::Clock, 11.0, c(theme::DIM()));
                            ui.text(&duration).text_size(11).text_color(c(theme::DIM()));
                        });
                    }
                    if total_tokens > 0 {
                        ui.text(&format!("{tokens} tokens")).text_size(11).text_color(c(theme::DIM()));
                    }
                    if let Some(cost_text) = &cost_text {
                        ui.text(cost_text).text_size(11).text_color(c(theme::MUTED()));
                    }
                });
            };
            ui.column().w_fill().bg(c(theme::PANEL())).border_b(1, c(theme::BORDER())).children(|ui| {
                ui.row().w_fill().h(44).px(12).gap(8).items_center()
                    .border_b(1, c(theme::BORDER()))
                    .children(|ui| {
                        ui.text("Agents").text_size(12).font_bold().text_color(c(theme::TEXT()));
                        if !members_all.is_empty() {
                            ui.text(&members_all.len().to_string()).text_size(11).text_color(c(theme::DIM()));
                        }
                        ui.spacer();
                        let (_, usage_resp) = ui.row().gap(6).items_center().children_with_response(|ui| {
                            ui.text("合计").text_size(11).text_color(c(theme::DIM()));
                            usage_line(ui);
                        });
                        if usage_resp.hovered() {
                            let (inp, out, cache, _c) = crate::lib::pi_rpc_events::file_stats(&root_path).unwrap_or_default();
                            ui.column().absolute().right(12).top(48).px(10).py(8).gap(3)
                                .bg(c(theme::PANEL())).border(1, c(theme::BORDER())).rounded(6)
                                .children(|ui| {
                                    ui.text(&format!("总活跃 {duration}")).text_size(11).text_color(c(theme::TEXT()));
                                    ui.text(&format!("输入 {inp} · 输出 {out}")).text_size(11).text_color(c(theme::DIM()));
                                    ui.text(&format!("缓存 {cache} · 总计 {total_tokens}")).text_size(11).text_color(c(theme::DIM()));
                                });
                        }
                    });
                ui.row().w_fill().bg(c(theme::SELECTED())).border_l(2, c(theme::ACCENT()))
                    .border_b(1, c(theme::BORDER()))
                    .children(|ui| {
                        ui.row().w_fill().px(12).py(7).gap(9).items_center().children(|ui| {
                            ui.column().w(28).h(28).items_center().justify_center().children(|ui| {
                                crate::icons::draw(ui, crate::icons::WebIcon::User, 17.0, c(theme::MUTED()));
                            });
                            ui.column().gap(2).children(|ui| {
                                ui.text("主 Agent").text_size(12).font_bold().text_color(c(theme::TEXT()));
                                ui.text(if title.is_empty() { &shell.model_label } else { &title })
                                    .text_size(11).truncate().text_color(c(theme::DIM()));
                                usage_line(ui);
                            });
                            ui.spacer();
                            ui.text("当前").text_size(11).text_color(c(theme::DIM()));
                        });
                        let (_, side_resp) = ui.column().w(36).border_l(1, c(theme::BORDER()))
                            .items_center().justify_center()
                            .children_with_response(|ui| {
                                crate::icons::draw(ui, crate::icons::WebIcon::MessagePlus, 17.0, c(theme::MUTED()));
                            });
                        crate::ui::ptr(ui, &side_resp);
                        if side_resp.clicked() {
                            // handleNewSideChat: fork into a side chat, open it.
                            if let Ok(path) = crate::lib::pi_rpc_events::create_side_session(&root_path.clone()) {
                                shell.open_agent_tab(&path);
                            }
                        }
                    });
                // Family members (side chats + subagents), AgentRow layout.
                // Search row when >8 members (h32 radius6), running first.
                thread_local! {
                    static AGENT_QUERY: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
                }
                if members_all.len() > 8 {
                    let mut q = AGENT_QUERY.with(|v| v.borrow().clone());
                    ui.row().w_fill().px(12).py(6).children(|ui| {
                        ui.text_input(&mut q).w_fill().placeholder("搜索 Agent…");
                    });
                    AGENT_QUERY.with(|v| *v.borrow_mut() = q);
                }
                let query = AGENT_QUERY.with(|v| v.borrow().trim().to_lowercase());
                let mut members: Vec<_> = members_all.iter()
                    .filter(|m| query.is_empty() || m.title.to_lowercase().contains(&query) || m.profile.to_lowercase().contains(&query))
                    .cloned().collect();
                members.sort_by_key(|m| if m.status == "running" { 0 } else { 1 });
                if members.is_empty() && !query.is_empty() {
                    ui.row().w_fill().py(22).justify_center().children(|ui| {
                        ui.text("没有匹配的 Agent").text_size(12).text_color(c(theme::DIM()));
                    });
                }
                thread_local! {
                    static DELETE_ARMED: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
                }
                for member in &members {
                    let selected = member.path == shell.selected_path;
                    let (m_active, _) = crate::lib::pi_rpc_events::session_active_ms_and_title(&member.path);
                    let m_tokens = crate::lib::pi_rpc_events::file_stats(&member.path)
                        .map(|f| f.0 + f.1 + f.2).unwrap_or(0);
                    let status_text = match member.status.as_str() {
                        "completed" => "已完成",
                        "failed" => "失败",
                        "aborted" => "已中止",
                        "running" => "运行中",
                        "queued" => "排队中",
                        "starting" => "启动中",
                        _ => "已中断",
                    };
                    ui.row().w_fill().border_b(1, c(theme::BORDER()))
                        .children(|ui| {
                            let (_, row_resp) = ui.row().w_fill().px(12).py(7).gap(9).items_center()
                                .children_with_response(|ui| {
                                    ui.column().w(28).h(28).items_center().justify_center().children(|ui| {
                                        let icon = if member.kind == "side" {
                                            crate::icons::WebIcon::AgentSide
                                        } else {
                                            crate::icons::WebIcon::Bot
                                        };
                                        crate::icons::draw(ui, icon, 17.0, c(theme::ACCENT()));
                                    });
                                    ui.column().gap(2).children(|ui| {
                                        ui.text(&member.title).text_size(12)
                                            .text_color(c(theme::TEXT()));
                                        let subline = if member.kind == "side" {
                                            let mins = (((std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)) - member.modified_ms) / 60000.0).max(0.0);
                                            if mins < 1.0 { "刚刚".to_string() }
                                            else if mins < 60.0 { format!("{} 分钟前", mins as i64) }
                                            else if mins < 1440.0 { format!("{} 小时前", (mins / 60.0) as i64) }
                                            else { format!("{} 天前", (mins / 1440.0) as i64) }
                                        } else {
                                            let mut parts = vec![member.profile.clone()];
                                            if !member.model.is_empty() { parts.push(member.model.clone()); }
                                            if !member.thinking.is_empty() { parts.push(member.thinking.clone()); }
                                            parts.join(" · ")
                                        };
                                        ui.text(&subline).text_size(11).truncate().text_color(c(theme::DIM()));
                                        if m_active > 0.0 || m_tokens > 0 {
                                            ui.row().gap(10).items_center().children(|ui| {
                                                if m_active > 0.0 {
                                                    ui.row().gap(3).items_center().children(|ui| {
                                                        crate::icons::draw(ui, crate::icons::WebIcon::Clock, 11.0, c(theme::DIM()));
                                                        ui.text(&crate::lib::session_stats_format::format_active_duration(m_active))
                                                            .text_size(11).text_color(c(theme::DIM()));
                                                    });
                                                }
                                                if m_tokens > 0 {
                                                    ui.text(&format!("{} tokens", crate::lib::session_stats_format::format_compact_count(m_tokens as f64)))
                                                        .text_size(11).text_color(c(theme::DIM()));
                                                }
                                            });
                                        }
                                    });
                                    ui.spacer();
                                    if member.kind == "subagent" {
                                        ui.text(status_text).text_size(11).text_color(c(theme::DIM()));
                                    } else if selected {
                                        ui.text("当前").text_size(11).text_color(c(theme::DIM()));
                                    }
                                });
                            crate::ui::ptr(ui, &row_resp);
                            if row_resp.clicked() {
                                shell.select_session(&member.path.clone());
                            }
                            let tab_shown = shell.file_tabs.iter().any(|t| t == &format!("agent:{}", member.path));
                            let (_, tab_resp) = ui.column().w(36).border_l(1, c(theme::BORDER()))
                                .items_center().justify_center()
                                .bg(c(if tab_shown { theme::SELECTED() } else { theme::PANEL() }))
                                .children_with_response(|ui| {
                                    crate::icons::draw(ui, crate::icons::WebIcon::PanelRight, 14.0,
                                        c(if tab_shown { theme::ACCENT() } else { theme::MUTED() }));
                                });
                            crate::ui::ptr(ui, &tab_resp);
                            if tab_resp.clicked() {
                                shell.toggle_agent_tab(&member.path.clone());
                            }
                            let armed = DELETE_ARMED.with(|a| a.borrow().as_str() == member.path);
                            let (_, del_resp) = ui.column().w(36).border_l(1, c(theme::BORDER()))
                                .items_center().justify_center()
                                .children_with_response(|ui| {
                                    if armed {
                                        ui.text("删除").text_size(11).text_color(c(theme::DANGER()));
                                    } else {
                                        crate::icons::draw(ui, crate::icons::WebIcon::Trash, 14.0, c(theme::MUTED()));
                                    }
                                });
                            crate::ui::ptr(ui, &del_resp);
                            if del_resp.clicked() {
                                if armed {
                                    let _ = crate::lib::pi_rpc_events::delete_family_member(&member.path);
                                    DELETE_ARMED.with(|a| a.borrow_mut().clear());
                                } else {
                                    DELETE_ARMED.with(|a| *a.borrow_mut() = member.path.clone());
                                }
                            }
                        });
                }
            });
            return;
        }
        if panel == TopPanel::Branches {
            // BranchNavigator TreeNodeView: 24px rows, 16px guide cells with
            // 1px lines at left 7, connector to a 7px dot, U/A badge,
            // +skipped, 11px label.
            let rows = crate::lib::pi_rpc_events::branch_tree_rows(&shell.selected_path);
            ui.scroll().w_fill().h(460).bg(c(theme::PANEL())).children(|ui| {
                ui.column().w_fill().px(12).pt(4).pb(8).children(|ui| {
                    if rows.is_empty() {
                        ui.text("（无分支）").text_size(12).text_color(c(theme::MUTED()));
                    }
                    for row in &rows {
                        ui.row().w_fill().h(24).items_center().children(|ui| {
                            for has_line in &row.parent_lines {
                                ui.row().w(16).h(24).children(|ui| {
                                    if *has_line {
                                        ui.column().w(1).h(24).ml(7).bg(c(theme::BORDER())).children(|_| {});
                                    }
                                });
                            }
                            // Connector: vertical (half when last) + horizontal.
                            ui.column().w(16).h(24).children(|ui| {
                                ui.row().w_fill().h(12).children(|ui| {
                                    ui.column().w(1).h(12).ml(7).bg(c(theme::BORDER())).children(|_| {});
                                    ui.column().w(8).h(1).mt(11).bg(c(theme::BORDER())).children(|_| {});
                                });
                                if !row.is_last {
                                    ui.column().w(1).h(12).ml(7).bg(c(theme::BORDER())).children(|_| {});
                                }
                            });
                            let dot = if row.active {
                                theme::ACCENT()
                            } else if row.on_path {
                                theme::MUTED()
                            } else {
                                theme::BORDER()
                            };
                            ui.column().w(7).h(7).rounded(4).bg(c(dot)).mr(6).children(|_| {});
                            if let Some(role) = &row.role {
                                let user = matches!(role, crate::components::branch_navigator::RowRole::User);
                                ui.row().px(4).h(16).items_center().rounded(3)
                                    .bg(c(if user { 0x1d2b45 } else { theme::HOVER() }))
                                    .border(1, c(if user { 0x2c4470 } else { theme::BORDER() }))
                                    .mr(5)
                                    .children(|ui| {
                                        ui.text(if user { "U" } else { "A" }).text_size(9).mono()
                                            .text_color(c(if user { theme::ACCENT() } else { theme::DIM() }));
                                    });
                            }
                            if row.skipped > 0 {
                                ui.text(&format!("+{}", row.skipped)).text_size(10).mr(5)
                                    .text_color(c(theme::DIM()));
                            }
                            ui.text(&row.label).text_size(11).truncate()
                                .text_color(c(if row.active {
                                    theme::TEXT()
                                } else if row.on_path {
                                    theme::MUTED()
                                } else {
                                    theme::DIM()
                                }));
                        });
                    }
                });
            });
            return;
        }
    if matches!(panel, TopPanel::System | TopPanel::Tools) {
        let sections = crate::lib::pi_rpc_events::system_sections_from_session_file(&shell.selected_path);
        if panel == TopPanel::System {
            let text = if matches!(super::system_prompt_panel::system_prompt_body(
                if sections.is_empty() { None } else { Some("x") }, false),
                super::system_prompt_panel::SystemPromptBody::Load) {
                "（暂无系统提示词，先打开一个会话）".to_string()
            } else {
                sections.iter().map(|(_, v)| v.trim_end()).collect::<Vec<_>>().join("\n\n")
            };
            ui.scroll().w_fill().h(460).bg(c(theme::PANEL())).children(|ui| {
                ui.column().w_fill().px(24).py(16).children(|ui| {
                    ui.text(&text).text_size(13).mono().line_height(20).text_color(c(theme::TEXT()));
                });
            });
            return;
        }
        let tools_text = sections.iter().find(|(k, _)| k == "tools").map(|(_, v)| v.clone()).unwrap_or_default();
        let mut names: Vec<String> = tools_text.lines()
            .filter_map(|l| l.trim().strip_prefix("- "))
            .filter_map(|l| l.split(':').next())
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty() && !n.contains(' '))
            .collect();
        if names.is_empty() { names = vec!["read".into(), "bash".into(), "edit".into(), "write".into()]; }
        thread_local! { static SEL_TOOL: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }
        let mut sel = SEL_TOOL.with(|v| v.borrow().clone());
        // tool_definitions_panel selected_tool_name rule.
        let entries: Vec<super::tool_definitions_panel::ToolEntry> = names.iter()
            .map(|n| super::tool_definitions_panel::ToolEntry {
                name: n.clone(), description: None, parameters: None, required: None, prompt_guidelines: None, active: true, declaration_hidden: false }).collect();
        let declared = super::tool_definitions_panel::declared_tools(Some(&entries));
        sel = super::tool_definitions_panel::selected_tool_name(
            declared.as_deref(), Some(&sel)).unwrap_or_else(|| names[0].clone());
        let mut clicked: Option<String> = None;
        ui.row().w_fill().h(460).bg(c(theme::PANEL())).children(|ui| {
            ui.column().w(300).h(460).children(|ui| {
                for name in &names {
                    let is_sel = *name == sel;
                    let (_, resp) = ui.row().w_fill().h(52).px(24).items_center()
                        .bg(c(if is_sel { theme::SELECTED() } else { theme::PANEL() }))
                        .children_with_response(|ui| {
                            ui.text(name).text_size(13).mono().text_color(c(theme::TEXT()));
                        });
                    if resp.clicked() { clicked = Some(name.clone()); }
                    if resp.hovered() { ui.set_cursor(cpui::CursorIcon::Pointer); }
                }
            });
            ui.scroll().w_fill().h(460).children(|ui| {
                ui.column().w_fill().px(28).py(18).gap(10).children(|ui| {
                    let (desc, params, guides) = builtin_tool_detail(&sel);
                    ui.text("描述").text_size(13).font_bold().text_color(c(theme::TEXT()));
                    ui.text(desc).text_size(13).line_height(20).text_color(c(theme::TEXT()));
                    ui.row().w_fill().children(|ui| {
                        ui.text("参数").text_size(13).font_bold().text_color(c(theme::TEXT()));
                        ui.spacer();
                        ui.text(&format!("{} 个参数", params.len())).text_size(12).text_color(c(theme::MUTED()));
                    });
                    for (pname, ptype, pdesc, req) in params {
                        ui.row().w_fill().gap(24).children(|ui| {
                            ui.column().w(220).gap(2).children(|ui| {
                                ui.text(pname).text_size(13).mono().text_color(c(theme::TEXT()));
                                ui.text(if *req { "必填" } else { "可选" }).text_size(11).text_color(c(theme::MUTED()));
                            });
                            ui.column().w_fill().gap(2).children(|ui| {
                                ui.text(ptype).text_size(13).mono().text_color(c(theme::TEXT()));
                                ui.text(pdesc).text_size(12).line_height(18).text_color(c(theme::MUTED()));
                            });
                        });
                    }
                    if !guides.is_empty() {
                        ui.text("提示词规则").text_size(13).font_bold().text_color(c(theme::TEXT()));
                        for g in guides {
                            ui.text(&format!("· {g}")).text_size(12).line_height(18).text_color(c(theme::MUTED()));
                        }
                    }
                });
            });
        });
        if let Some(name) = clicked { SEL_TOOL.with(|v| *v.borrow_mut() = name); }
        return;
    }
    let lines: Vec<String> = match panel {
        TopPanel::Agents => {
            if shell.models.is_empty() {
                vec!["（模型列表加载中…）".to_string()]
            } else {
                shell
                    .models
                    .iter()
                    .map(|(provider, id)| {
                        let label = format!("{provider}/{id}");
                        if label == shell.model_label {
                            format!("● {label}")
                        } else {
                            format!("○ {label}")
                        }
                    })
                    .collect()
            }
        }
        TopPanel::Branches => {
            let cwd = std::env::var("PI_CPUI_CWD").unwrap_or_else(|_| ".".to_string());
            match crate::lib::git_status::run_git_std(&cwd, &["branch", "--list"]) {
                Ok(text) if !text.trim().is_empty() => {
                    text.lines().map(str::to_string).collect()
                }
                Ok(_) => vec!["（无分支）".to_string()],
                Err(error) => vec![error],
            }
        }
        TopPanel::System => vec![
            format!("模型 {}", shell.model_label),
            format!("thinking {}", shell.thinking_level),
            match shell.stats {
                Some((percent, window, input, output, cache, _cost)) => format!(
                    "上下文 {percent:.0}% / {window} · ↑{input} ↓{output} ⟳{cache}"
                ),
                None => "统计加载中…".to_string(),
            },
        ],
        TopPanel::Tools => vec![
            "read / bash / edit / write（pi 内置工具）".to_string(),
            format!("可用模型 {} 个", shell.models.len()),
        ],
        TopPanel::Session => Vec::new(),
        TopPanel::Debug => Vec::new(),
    };
    ui.column()
        .w_fill()
        .px(16)
        .py(8)
        .gap(2)
        .bg(c(theme::PANEL()))
        .children(|ui| {
            for line in &lines {
                ui.text(line).text_size(12).text_color(c(theme::MUTED()));
            }
        });
}



/// AppShell.tsx session info popover (top panel "session"):
/// padding 12/16, 3-column grid (1.7fr / 0.55fr / 0.75fr, gap 24),
/// 12px mono; session/project grids auto|1fr|22 copy column, gap 8;
/// messages grid auto|1fr gap 4; tokens compact 2-col right-aligned gap 4.
fn session_info_panel(shell: &mut Shell, ui: &mut Ui<'_>) {
    use crate::components::app_shell::{
        cache_hit_rate, info_panel_context_usage, message_rows, project_info_rows,
        session_info_rows, token_rows, ContextUsage, SessionStatsView,
    };
    use crate::lib::lib_i18n_messages_zh_cn::message as zh;
    let t = |key: &str| -> String { zh(key).unwrap_or(key).to_string() };
    let lay = crate::lib::panel_layout::layout(ui, shell);
    let panel_w = if lay.mobile { lay.width } else { (lay.width - lay.sidebar_w as f32).max(0.0) };
    let inner = (panel_w - 32.0).max(0.0);
    let gap = 24.0_f32;
    let avail = (inner - gap * 2.0).max(0.0);
    let left_w = ((avail * 1.7 / 3.0).max(360.0)).min(avail);
    let msg_w = ((avail * 0.55 / 3.0).max(140.0));
    let tok_w = (avail - left_w - msg_w).max(190.0);
    let view = session_stats_view(shell);
    ui.column().w_fill().bg(c(theme::PANEL())).border_b(1, c(theme::BORDER()))
        .shadow(28, 10, cpui::Color::hex(0x000000).alpha(0.10))
        .px(16).py(12).children(|ui| {
        let Some(view) = view else {
            ui.text(&t("session.load")).text_size(12).text_color(c(theme::MUTED()));
            return;
        };
        // selected catalog row (project dir / branch)
        let row = shell.groups.iter().flat_map(|(_, rows)| rows.iter())
            .find(|r| r.path == shell.selected_path).cloned();
        let cwd = row.as_ref().map(|r| r.cwd.clone());
        let branch = cwd.as_deref().and_then(crate::lib::pi_rpc_events::git_branch);
        let (active_ms, _title) = crate::lib::pi_rpc_events::session_active_ms_and_title(&shell.selected_path);
        let active_text = crate::lib::session_stats_format::format_active_duration(
            if view.total_active_ms > 0.0 { view.total_active_ms } else { active_ms });
        let active = if active_text != "0s" || active_ms > 0.0 { Some(active_text) } else { None };
        let bar_usage = shell.stats.and_then(|(pct, win, _, _, _, _)| {
            if win > 0 { Some(ContextUsage { percent: Some(pct), context_window: win as i64 }) } else { None }
        });
        let usage = info_panel_context_usage(bar_usage, view.context_usage);
        let fmt_num = |n: u64| fmt_thousands(n);
        let session_rows = session_info_rows(&view, None, active.as_deref(), &|key, _| t(key));
        let project_rows = project_info_rows(cwd.as_deref(), None, branch.as_deref(), false, &|key, _| t(key));
        let msg_rows = message_rows(&view, &|key, _| t(key), &fmt_num);
        let tok_rows = token_rows(&view, usage.as_ref(), &|key, _| t(key), &fmt_num);
        let _ = cache_hit_rate(&view.tokens);

        let render_info = |ui: &mut Ui<'_>, title: &str, rows: &[crate::components::app_shell::InfoRow], w: f32| {
            let label_w = label_text_width(&rows.iter().map(|r| r.label.clone()).collect::<Vec<_>>());
            ui.column().w(w).gap(6).children(|ui| {
                ui.text(title).text_size(11).font_bold().text_color(c(theme::TEXT()));
                ui.column().w(w).gap(8).children(|ui| {
                    for r in rows {
                        let value_w = (w - label_w - 12.0 - 12.0 - 22.0).max(40.0);
                        ui.row().w(w).gap(12).items_start().children(|ui| {
                            ui.row().w(label_w).children(|ui| {
                                ui.text(&r.label).text_size(12).text_color(c(theme::DIM()));
                            });
                            ui.row().w(value_w).children(|ui| {
                                ui.text(&r.value).text_size(12).mono().text_color(c(theme::MUTED()));
                            });
                            match r.copy_field {
                                Some(field) => session_copy_button(ui, field, &r.value),
                                None => {
                                    ui.row().w(22).children(|_| {});
                                }
                            }
                        });
                    }
                });
            });
        };

        let left = |ui: &mut Ui<'_>| {
            ui.column().w(left_w).gap(20).children(|ui| {
                render_info(ui, &t("session.infoSection"), &session_rows, left_w);
                if !project_rows.is_empty() {
                    render_info(ui, &t("session.projectSection"), &project_rows, left_w);
                }
            });
        };
        let messages = |ui: &mut Ui<'_>| {
            let label_w = label_text_width(&msg_rows.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>());
            ui.column().w(msg_w).gap(6).children(|ui| {
                ui.text(&t("session.messages")).text_size(11).font_bold().text_color(c(theme::TEXT()));
                ui.column().w(msg_w).gap(4).children(|ui| {
                    for (label, value) in &msg_rows {
                        ui.row().w(msg_w).gap(12).items_center().children(|ui| {
                            ui.row().w(label_w).children(|ui| {
                                ui.text(label).text_size(12).text_color(c(theme::DIM()));
                            });
                            ui.row().w((msg_w - label_w - 12.0).max(40.0)).children(|ui| {
                                ui.text(value).text_size(12).mono().text_color(c(theme::MUTED()));
                            });
                        });
                    }
                });
            });
        };
        let tokens = |ui: &mut Ui<'_>| {
            let label_w = label_text_width(&tok_rows.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>());
            ui.column().w(tok_w).gap(6).children(|ui| {
                ui.text(&t("session.tokens")).text_size(11).font_bold().text_color(c(theme::TEXT()));
                ui.column().w(tok_w).gap(4).children(|ui| {
                    for (label, value) in &tok_rows {
                        ui.row().w(tok_w).gap(14).items_center().children(|ui| {
                            ui.row().w(label_w).children(|ui| {
                                ui.text(label).text_size(12).text_color(c(theme::DIM()));
                            });
                            ui.spacer();
                            ui.row().w((tok_w - label_w - 14.0).max(30.0)).children(|ui| {
                                ui.text(value).text_size(12).mono().text_color(c(theme::MUTED()));
                            });
                        });
                    }
                });
            });
        };
        if lay.mobile {
            ui.column().w_fill().gap(16).children(|ui| {
                left(ui);
                messages(ui);
                tokens(ui);
            });
        } else {
            ui.row().w(inner).gap(24).items_start().children(|ui| {
                left(ui);
                messages(ui);
                tokens(ui);
            });
        }
    });
}

/// Stats for the selected session: the RPC answer when it belongs to this
/// session, else computed from the session file (like the web stats route),
/// with the session's catalog title and active time filled in.
fn session_stats_view(shell: &Shell) -> Option<crate::components::app_shell::SessionStatsView> {
    let path = shell.selected_path.as_str();
    if path.is_empty() { return None; }
    let file_name = path.rsplit('/').next().unwrap_or(path);
    let uuid = file_name.rsplit('_').next().unwrap_or(file_name).trim_end_matches(".jsonl");
    let row = shell.groups.iter().flat_map(|(_, rows)| rows.iter()).find(|r| r.path == path);
    let mut view = shell.session_stats.clone()
        .filter(|v| {
            v.session_file.as_deref().map(|f| f == path).unwrap_or(false)
                || (!v.session_id.is_empty() && v.session_id == uuid)
        })
        .or_else(|| crate::lib::pi_rpc_events::session_stats_from_file(path))?;
    if view.session_file.is_none() { view.session_file = Some(path.to_string()); }
    if view.session_id.is_empty() { view.session_id = uuid.to_string(); }
    let (_, title) = crate::lib::pi_rpc_events::session_active_ms_and_title(path);
    let name = row.map(|r| r.title.clone()).filter(|s| !s.is_empty()).unwrap_or(title);
    if !name.is_empty() { view.session_name = Some(name); }
    Some(view)
}

thread_local! {
    static SESSION_COPIED: std::cell::RefCell<Option<(crate::components::app_shell::SessionCopyField, std::time::Instant)>> = const { std::cell::RefCell::new(None) };
}

fn session_copy_button(ui: &mut Ui<'_>, field: crate::components::app_shell::SessionCopyField, value: &str) {
    use crate::components::app_shell::SessionCopyField;
    let copied = SESSION_COPIED.with(|c| c.borrow().as_ref()
        .map(|(f, at)| *f == field && at.elapsed().as_secs_f32() < 1.5).unwrap_or(false));
    let (_, resp) = ui.row().w(22).h(22).rounded(4)
        .border(1, c(if copied { theme::ACCENT() } else { theme::BORDER() }))
        .items_center().justify_center().children_with_response(|ui| {
        crate::icons::draw(ui,
            if copied { crate::icons::WebIcon::Check } else { crate::icons::WebIcon::Copy },
            super::get_started::CHECK_ICON_SIZE, c(if copied { theme::ACCENT() } else { theme::DIM() }));
    });
    if resp.clicked() {
        crate::clipboard::copy_text(value.to_string());
        let _ = SessionCopyField::File;
        SESSION_COPIED.with(|c| *c.borrow_mut() = Some((field, std::time::Instant::now())));
    }
}

fn label_text_width(labels: &[String]) -> f32 {
    let mut max = 0.0_f32;
    for label in labels {
        let mut w = 0.0;
        for ch in label.chars() {
            w += if (ch as u32) >= 0x2e80 { 12.0 } else { 7.2 };
        }
        if w > max { max = w; }
    }
    max.ceil().max(20.0)
}

fn fmt_thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); }
        out.push(ch);
    }
    out
}

/// DebugPanel.tsx + app/debug-panel.css: header 8/16, body 10/16/12,
/// page column 355 then server+sessions column (margin/padding-left 20,
/// border-left). All text 11–12px: section titles 11/700, values 11 mono,
/// rows 24px, idle bar 36x3, cards 4px radius.
pub const OPEN_SESSION_NONE: fn() -> super::open_session_context::OpenSessionContext = super::open_session_context::OpenSessionContext::none;
fn debug_panel(shell: &mut Shell, ui: &mut Ui<'_>) {
    let snap = debug_snapshot();
    ui.column().w_fill().bg(c(theme::PANEL())).border_b(1, c(theme::BORDER()))
        .shadow(28, 10, cpui::Color::hex(0x000000).alpha(0.10))
        .children(|ui| {
        // ── header ──
        ui.row().w_fill().px(16).py(8).gap(12).items_center()
            .border_b(1, c(theme::BORDER())).children(|ui| {
                ui.text("调试").text_size(super::debug_panel_boundary::DEBUG_PANEL_BOUNDARY_FONT_SIZE as i32).font_bold().text_color(c(theme::TEXT()));
                ui.row().gap(6).items_center().children(|ui| {
                    ui.row().w(8).h(8).rounded(4).bg(c(theme::STATUS_OK())).children(|_| {});
                    ui.text("正常").text_size(12).text_color(c(theme::TEXT()));
                });
                ui.spacer();
                // Copy feedback resets after COPY_RESET_MS (DebugPanel.tsx).
                let copied_recently = DEBUG_COPIED_AT.lock().unwrap()
                    .map(|at| at.elapsed().as_millis()
                        < crate::components::debug_panel::COPY_RESET_MS as u128)
                    .unwrap_or(false);
                let (_, cp) = ui.row().px(8).py(2).rounded(4).border(1, c(theme::BORDER()))
                    .children_with_response(|ui| {
                        ui.text(if copied_recently { "已复制" } else { "复制 JSON" })
                            .text_size(11)
                            .text_color(c(if copied_recently { theme::SUCCESS() } else { theme::MUTED() }));
                    });
                if cp.clicked() {
                    if let Some(j) = DEBUG_JSON.lock().unwrap().clone() {
                        crate::clipboard::copy_text(j);
                        *DEBUG_COPIED_AT.lock().unwrap() =
                            Some(std::time::Instant::now());
                    }
                }
            });
        // ── body: page column | server + sessions column ──
        ui.row().w_fill().items_start().px(16).pt(10).pb(12).children(|ui| {
            // page column
            let page_w = if ui.window_size().0 <= 1239.0 { 280 } else { 355 };
            ui.column().w(page_w).gap(8).children(|ui| {
                ui.row().h(18).items_center().children(|ui| {
                    ui.text("本页面").text_size(11).font_bold().text_color(c(theme::TEXT()));
                });
                // meter: 6 slots 32x18 gap 3
                ui.row().gap(3).items_center().children(|ui| {
                    for i in 0..6 {
                        if i == 0 {
                            ui.row().w(32).h(18).rounded(3).bg(c(theme::ACCENT()))
                                .items_center().justify_center().children(|ui| {
                                ui.text("SSE").text_size(10).font_bold().mono().text_color(c(theme::BG()));
                            });
                        } else {
                            ui.row().w(32).h(18).rounded(3).border(1, c(theme::BORDER())).children(|_| {});
                        }
                    }
                });
                // measures: label 56 | 120 content | right value, gap 10
                let age_ms = snap.as_ref().map(|s| s.age_sec * 1000.0).unwrap_or(0.0);
                let conns = snap.as_ref().map(|s| s.conns).unwrap_or(0);
                // Real round-trip samples (DebugPanel.tsx Sparkline): debug poll
                // measured in debug_fetch, sidebar poll in running_poll.
                let poll_samples = DEBUG_SAMPLES.lock().unwrap().clone();
                let run_samples = crate::lib::running_poll::samples();
                let last_val = |v: &[(f64, bool)]| match v.last() {
                    Some((ms, false)) => fmt_duration(*ms),
                    _ => "—".to_string(),
                };
                debug_measure(ui, "调试轮询", None, &poll_samples, &last_val(&poll_samples), None);
                debug_measure(ui, "侧边栏轮询", None, &run_samples, &last_val(&run_samples), None);
                let stream_sub = format!("已连接 · 事件 {}", conns);
                // FreshnessCells: barFraction(ageMs, staleAfterMs); cpui has no
                // page stream, age is the debug snapshot age vs heartbeatMs.
                let heartbeat = snap.as_ref().map(|s| s.heartbeat_ms).unwrap_or(30000.0).max(1.0);
                let fresh_frac = (age_ms / heartbeat).clamp(0.0, 1.0) as f32;
                debug_measure_notched(ui, "SSE", fresh_frac, &[1.0 / 3.0, 2.0 / 3.0],
                    &format!("{}前有数据", fmt_seconds(age_ms, false)), Some((&stream_sub, true)));
                // LeaseRows: no lease holder in the native client -> debug.lease.noHolder.
                debug_measure(ui, "Lease", None, &[], "尚无", None);
            });
            // server + sessions column
            let server_w = if ui.window_size().0 <= 1239.0 { 420 } else { 560 };
            ui.column().w(server_w).ml(20).pl(20).border_l(1, c(theme::BORDER())).gap(8).children(|ui| {
                let Some(snap) = snap else {
                    ui.text("服务器数据加载中…").text_size(11).text_color(c(theme::DIM()));
                    return;
                };
                // server head
                ui.row().h(18).gap(8).items_center().children(|ui| {
                    ui.text("服务器").text_size(11).font_bold().text_color(c(theme::TEXT()));
                    ui.row().gap(4).items_center().children(|ui| {
                        crate::icons::draw(ui, crate::icons::WebIcon::System, 12.0, c(theme::DIM()));
                        ui.text(&format!("运行时长 {}", fmt_duration(snap.up_secs as f64 * 1000.0)))
                            .text_size(11).text_color(c(theme::DIM()));
                    });
                });
                // pages list head (font 10 dim, min-height 18)
                ui.row().w_fill().h(18).px(4).items_center().children(|ui| {
                    ui.text(&format!("连接的页面 {}", snap.pages.len())).text_size(10).text_color(c(theme::DIM()));
                    ui.spacer();
                    ui.text(&format!("SSE 共 {} 个", snap.sse_total)).text_size(10).text_color(c(theme::DIM()));
                });
                for pg in snap.pages.iter() {
                    // debugHolderLabel with myHolder = null (native client
                    // is not a page): holder short id, or none.
                    let current = false;
                    let mut r = ui.row().w_fill().h(22).px(4).gap(8).items_center().rounded(4);
                    if current { r = r.bg(c(theme::SELECTED())); }
                    r.children(|ui| {
                        ui.row().w(3).h(14).rounded(2)
                            .bg(c(if current { theme::ACCENT() } else { theme::BORDER() })).children(|_| {});
                        ui.row().w(30).gap(3).items_center().children(|ui| {
                            crate::icons::draw(ui, crate::icons::WebIcon::Agents, 12.0, c(theme::MUTED()));
                            crate::icons::draw(ui, crate::icons::WebIcon::Terminal, 12.0, c(theme::MUTED()));
                        });
                        ui.row().w(120).children(|ui| {
                            ui.text(&pg.client).text_size(11).truncate().text_color(c(theme::TEXT()));
                        });
                        ui.row().w(120).children(|ui| {
                            ui.text(&pg.address).text_size(11).mono().truncate().text_color(c(theme::MUTED()));
                        });
                        ui.row().w_fill().children(|ui| {
                            let holder_text = match &pg.holder {
                                Some(h) => key8(h).to_string(),
                                None => "尚无".to_string(),
                            };
                            ui.text(holder_text).text_size(11).mono().truncate()
                                .text_color(c(theme::DIM()));
                        });
                        ui.row().w(32).justify_end().children(|ui| {
                            ui.text(&pg.agent.to_string()).text_size(11).mono().text_color(c(theme::MUTED()));
                        });
                    });
                }
                // sessions below server (container query <=1239: padding-top 10)
                ui.column().w_fill().pt(2).gap(0).children(|ui| {
                    // groupDebugSessions (web): rows come from the server's
                    // sessions[] only, joined with the catalog for title/project.
                    let selected_path = shell.selected_path.clone();
                    let selected_name = selected_path.rsplit('/').next().unwrap_or("").to_string();
                    let selected_uuid = selected_name.rsplit('_').next().unwrap_or(&selected_name)
                        .trim_end_matches(".jsonl").to_string();
                    struct DbgRow<'a> {
                        title: String, modified: f64, id: String,
                        summary: &'a DbgSession, current: bool,
                    }
                    let mut groups: Vec<(String, Vec<DbgRow>)> = Vec::new();
                    let mut unlisted: Vec<DbgRow> = Vec::new();
                    for sum in snap.sessions.iter() {
                        let catalog = shell.groups.iter()
                            .flat_map(|(_, rows)| rows.iter())
                            .find(|r| key8(&r.id) == key8(&sum.id));
                        let current = !selected_path.is_empty() && (
                            catalog.map(|r| r.path == selected_path).unwrap_or(false)
                            || (!selected_uuid.is_empty() && key8(&sum.id) == key8(&selected_uuid)));
                        match catalog {
                            Some(r) => {
                                let gname = r.cwd.trim_end_matches('/').rsplit('/').next()
                                    .unwrap_or("").to_string();
                                let row = DbgRow {
                                    title: r.title.clone(), modified: r.modified_ms,
                                    id: sum.id.clone(), summary: sum, current,
                                };
                                match groups.iter_mut().find(|(n, _)| *n == gname) {
                                    Some((_, v)) => v.push(row),
                                    None => groups.push((gname, vec![row])),
                                }
                            }
                            None => unlisted.push(DbgRow {
                                title: key8(&sum.id).to_string(), modified: 0.0,
                                id: sum.id.clone(), summary: sum, current,
                            }),
                        }
                    }
                    let newest = |v: &Vec<DbgRow>| v.iter().map(|r| r.modified)
                        .fold(f64::NEG_INFINITY, f64::max);
                    groups.sort_by(|a, b| {
                        let ca = a.1.iter().any(|r| r.current);
                        let cb = b.1.iter().any(|r| r.current);
                        cb.cmp(&ca).then(newest(&b.1).partial_cmp(&newest(&a.1))
                            .unwrap_or(std::cmp::Ordering::Equal))
                    });
                    for (_, v) in groups.iter_mut() {
                        v.sort_by(|a, b| b.current.cmp(&a.current)
                            .then(b.modified.partial_cmp(&a.modified)
                                .unwrap_or(std::cmp::Ordering::Equal)));
                    }
                    unlisted.sort_by(|a, b| b.current.cmp(&a.current)
                        .then_with(|| a.id.cmp(&b.id)));
                    if !unlisted.is_empty() {
                        groups.push(("不在会话列表中".to_string(), unlisted));
                    }
                    if groups.is_empty() {
                        ui.text("无").text_size(12).text_color(c(theme::DIM()));
                    } else {
                        // list head 10 dim min-height 18
                        ui.row().w_fill().h(18).px(4).gap(6).items_center().children(|ui| {
                            ui.row().w(14).children(|_| {});
                            ui.row().w_fill().children(|ui| {
                                ui.text("会话").text_size(10).text_color(c(theme::DIM()));
                            });
                            ui.row().w(150).justify_end().children(|ui| {
                                ui.text("持有者").text_size(10).text_color(c(theme::DIM()));
                            });
                            ui.row().w(104).justify_end().children(|ui| {
                                ui.text("回收倒计时").text_size(10).text_color(c(theme::DIM()));
                            });
                        });
                        for (gname, rows) in groups.iter() {
                            ui.row().w_fill().h(22).px(4).gap(5).items_center().children(|ui| {
                                if gname != "不在会话列表中" {
                                    crate::icons::draw(ui, crate::icons::WebIcon::Folder, 12.0, c(theme::DIM()));
                                }
                                ui.text(gname).text_size(11).font_semibold().text_color(c(theme::DIM()));
                                ui.text(&rows.len().to_string()).text_size(10).mono().text_color(c(theme::DIM()));
                            });
                            for r in rows {
                                let st = r.summary;
                                let remaining = st.next_idle - snap.now;
                                let idle_frac = (remaining / st.idle_timeout.max(1.0)).clamp(0.0, 1.0) as f32;
                                let running = st.running;
                                let starts = st.starts;
                                let streams = st.event_streams;
                                let idle_text = fmt_seconds(remaining, false);
                                if r.current {
                                    // current row + detail card, bg-selected
                                    ui.column().w_fill().bg(c(theme::SELECTED())).rounded(4)
                                        .children(|ui| {
                                        ui.row().w_fill().h(24).px(4).gap(6).items_center().children(|ui| {
                                            debug_status_cell(ui, running);
                                            ui.row().w_fill().gap(4).items_center().children(|ui| {
                                                ui.text(&r.title).text_size(12).font_semibold()
                                                    .truncate().text_color(c(theme::TEXT()));
                                                if starts > 1 {
                                                    ui.text(&format!("↻{}", starts)).text_size(10).mono()
                                                        .text_color(c(theme::DIM()));
                                                }
                                            });
                                            ui.row().w(150).gap(8).items_center().justify_end().children(|ui| {
                                                // BadgeRun cap 3: tone by holder
                                                // (mine accent filled / other
                                                // muted / none dim; dropped =
                                                // warning). Native myHolder null.
                                                let detail_streams = debug_detail(&r.id)
                                                    .map(|d| d.streams).unwrap_or_default();
                                                if detail_streams.is_empty() {
                                                    for _ in 0..streams.min(3) {
                                                        crate::ui::chip(ui, "SSE", crate::ui::Tone::Muted, false);
                                                    }
                                                } else {
                                                    for (holder, dropped) in detail_streams.iter().take(crate::components::debug_panel::BADGE_CAP_SESSION) {
                                                        let tone = if *dropped > 0 { crate::ui::Tone::Warning }
                                                            else if holder.is_some() { crate::ui::Tone::Muted }
                                                            else { crate::ui::Tone::Dim };
                                                        crate::ui::chip(ui, "SSE", tone, false);
                                                    }
                                                    if detail_streams.len() > 3 {
                                                        ui.text(&format!("+{}", detail_streams.len() - 3))
                                                            .text_size(10).mono().text_color(c(theme::DIM()));
                                                    }
                                                }
                                            });
                                            ui.row().w(104).gap(4).items_center().justify_end().children(|ui| {
                                                debug_idle_bar(ui, idle_frac);
                                                ui.text(&idle_text).text_size(11).mono().text_color(c(theme::DIM()));
                                            });
                                        });
                                        ui.column().w_fill().pl(24).pr(4).pb(5).gap(4).children(|ui| {
                                            ui.text(&r.id.chars().take(8).collect::<String>())
                                                .text_size(11).mono().text_color(c(theme::DIM()));
                                            if let Some(d) = debug_detail(&r.id) {
                                                ui.text(&format!("启动 {} · 上次事件 {} {} · 上次命令 {} {}",
                                                    fmt_ago(snap.now - d.started),
                                                    d.last_event_type, fmt_ago(snap.now - d.last_event_at),
                                                    d.last_cmd_type, fmt_ago(snap.now - d.last_cmd_at)))
                                                    .text_size(11).mono().text_color(c(theme::DIM()));
                                                if !d.mcp.is_empty() {
                                                    ui.row().gap(6).items_center().children(|ui| {
                                                        ui.text("MCP").text_size(11).font_bold().text_color(c(theme::TEXT()));
                                                        ui.row().gap(10).items_center().children(|ui| {
                                                            for (name, state) in d.mcp.iter().take(4) {
                                                                ui.row().gap(4).items_center().children(|ui| {
                                                                    if state == "connected" {
                                                                        ui.row().w(8).h(8).rounded(4).bg(c(theme::STATUS_OK())).children(|_| {});
                                                                    } else {
                                                                        ui.row().w(8).h(8).rounded(4).border(1, c(theme::DIM())).children(|_| {});
                                                                    }
                                                                    ui.text(name).text_size(11).text_color(c(theme::TEXT()));
                                                                });
                                                            }
                                                        });
                                                        if d.mcp.len() > 4 {
                                                            ui.text(&format!("+{}", d.mcp.len() - 4))
                                                                .text_size(11).text_color(c(theme::DIM()));
                                                        }
                                                    });
                                                }
                                                if !d.chips.is_empty() {
                                                    ui.row().gap(4).items_center().children(|ui| {
                                                        for (label, warn) in &d.chips {
                                                            ui.row().px(6).py(1).rounded(4)
                                                                .bg(c(if *warn { 0x3a2f14 } else { theme::SELECTED() }))
                                                                .children(|ui| {
                                                                    ui.text(label).text_size(10)
                                                                        .text_color(c(if *warn { 0xf59e0b } else { theme::MUTED() }));
                                                                });
                                                        }
                                                    });
                                                }
                                                if let Some(release) = d.mcp_release {
                                                    let rel = release - snap.now;
                                                    let frac = (rel / 600000.0).clamp(0.0, 1.0) as f32;
                                                    ui.row().gap(8).items_center().children(|ui| {
                                                        debug_bar(ui, 80.0, 4.0, frac, theme::DIM());
                                                        ui.text(&format!("空闲释放：{}", fmt_countdown(rel)))
                                                            .text_size(11).mono().text_color(c(theme::MUTED()));
                                                    });
                                                }
                                            }
                                        });
                                    });
                                } else {
                                    ui.row().w_fill().h(24).px(4).gap(6).items_center().children(|ui| {
                                        debug_status_cell(ui, running);
                                        ui.row().w_fill().gap(4).items_center().children(|ui| {
                                            ui.text(&r.title).text_size(12).truncate().text_color(c(theme::TEXT()));
                                            if starts > 1 {
                                                ui.text(&format!("↻{}", starts)).text_size(10).mono()
                                                    .text_color(c(theme::DIM()));
                                            }
                                        });
                                        ui.row().w(150).gap(8).items_center().justify_end().children(|ui| {
                                            for _ in 0..streams.min(3) {
                                                crate::ui::chip(ui, "SSE", crate::ui::Tone::Muted, false);
                                            }
                                        });
                                        ui.row().w(104).gap(4).items_center().justify_end().children(|ui| {
                                            debug_idle_bar(ui, idle_frac);
                                            ui.text(&idle_text).text_size(11).mono().text_color(c(theme::DIM()));
                                        });
                                    });
                                }
                            }
                        }
                    }
                });
            });
        });
    });
}

/// One measure row of the page table: label 11/56 | 120px sparkline or bar | value 11 mono right.
fn debug_measure(ui: &mut Ui<'_>, label: &str, bar: Option<(f32, u32)>, spark: &[(f64, bool)],
    value: &str, sub: Option<(&str, bool)>) {
    ui.column().w_fill().gap(2).children(|ui| {
        ui.row().w_fill().items_center().gap(10).children(|ui| {
            ui.row().w(56).children(|ui| {
                ui.text(label).text_size(11).text_color(c(theme::DIM()));
            });
            match bar {
                Some((frac, tone)) => debug_bar(ui, 120.0, 4.0, frac, tone),
                None => {
                    // Sparkline (DebugPanel.tsx): 120x15, bars 3 wide step 4,
                    // newest right, height max(1, round(sparkHeight(ms)*14)),
                    // failed = full 14, baseline 1px border below.
                    ui.column().w(120).h(15).children(|ui| {
                        ui.row().w(120).h(14).items_end().justify_end().gap(1).children(|ui| {
                            for (ms, failed) in spark.iter() {
                                let h = if *failed { 14 } else {
                                    ((crate::components::debug_panel_state::spark_height(*ms) * 14.0).round() as i32).max(1)
                                };
                                ui.row().w(3).h(h).bg(c(if *failed { 0xef4444 } else { theme::DIM() })).children(|_| {});
                            }
                        });
                        ui.row().w(120).h(1).bg(c(theme::BORDER())).children(|_| {});
                    });
                }
            }
            ui.spacer();
            ui.text(value).text_size(11).mono().text_color(c(theme::MUTED()));
        });
        if let Some((sub_text, dot)) = sub {
            ui.row().w_fill().pl(66).items_center().gap(6).children(|ui| {
                if dot {
                    ui.row().w(8).h(8).rounded(4).bg(c(theme::STATUS_OK())).children(|_| {});
                }
                ui.row().w_fill().children(|ui| {
                    ui.text(sub_text).text_size(11).mono().truncate().text_color(c(theme::DIM()));
                });
            });
        }
    });
}

fn debug_measure_notched(ui: &mut Ui<'_>, label: &str, frac: f32, notches: &[f32],
    value: &str, sub: Option<(&str, bool)>) {
    ui.column().w_fill().gap(2).children(|ui| {
        ui.row().w_fill().items_center().gap(10).children(|ui| {
            ui.row().w(56).children(|ui| {
                ui.text(label).text_size(11).text_color(c(theme::DIM()));
            });
            debug_bar_notched(ui, 120.0, 4.0, frac, theme::DIM(), notches);
            ui.spacer();
            ui.text(value).text_size(11).mono().text_color(c(theme::MUTED()));
        });
        if let Some((sub_text, dot)) = sub {
            ui.row().w_fill().pl(66).items_center().gap(6).children(|ui| {
                if dot {
                    ui.row().w(8).h(8).rounded(4).bg(c(theme::STATUS_OK())).children(|_| {});
                }
                ui.row().w_fill().children(|ui| {
                    ui.text(sub_text).text_size(11).mono().truncate().text_color(c(theme::DIM()));
                });
            });
        }
    });
}

fn debug_bar(ui: &mut Ui<'_>, w: f32, h: f32, frac: f32, tone: u32) {
    debug_bar_notched(ui, w, h, frac, tone, &[]);
}

/// Bar with heartbeat notches (FreshnessCells: ticks at each
/// heartbeatMs multiple of staleAfterMs, capped at 12).
fn debug_bar_notched(ui: &mut Ui<'_>, w: f32, h: f32, frac: f32, tone: u32, notches: &[f32]) {
    ui.stack().w(w).h(h).children(|ui| {
        ui.row().w(w).h(h).rounded(2).bg(c(theme::BORDER())).children(|ui| {
            let fill = (w * frac.clamp(0.0, 1.0)).max(if frac > 0.0 { 1.0 } else { 0.0 });
            if fill > 0.0 {
                ui.row().w(fill).h(h).rounded(2).bg(c(tone)).children(|_| {});
            }
        });
        for at in notches {
            ui.row().absolute().left((w * at) as i32).top(0).w(1).h(h)
                .bg(c(theme::BG())).children(|_| {});
        }
    });
}

fn debug_idle_bar(ui: &mut Ui<'_>, frac: f32) {
    ui.row().w(36).h(3).rounded(2).bg(c(theme::BORDER())).children(|ui| {
        let fill = (36.0 * frac.clamp(0.0, 1.0)).max(if frac > 0.0 { 1.0 } else { 0.0 });
        if fill > 0.0 {
            ui.row().w(fill).h(3).rounded(2).bg(c(theme::DIM())).children(|_| {});
        }
    });
}

fn debug_status_cell(ui: &mut Ui<'_>, running: bool) {
    ui.row().w(14).justify_center().children(|ui| {
        if running {
            crate::icons::draw(ui, crate::icons::WebIcon::Refresh, 12.0, c(theme::ACCENT()));
        } else {
            ui.row().w(7).h(7).rounded(4).border(1, c(theme::DIM())).children(|_| {});
        }
    });
}

fn key8(id: &str) -> &str {
    let mut n = 0;
    for (i, ch) in id.char_indices() {
        if n == 8 { return &id[..i]; }
        let _ = ch;
        n += 1;
    }
    id
}

/// formatDebugDuration: "350 ms", "42秒", "8分05秒", "2小时03分", "3天4小时".
fn fmt_duration(ms: f64) -> String {
    let v = if ms.is_finite() { ms.max(0.0) } else { 0.0 };
    if v < 1000.0 { return format!("{} ms", v.floor() as i64); }
    let secs = (v / 1000.0).floor() as i64;
    if secs < 60 { return format!("{}秒", secs); }
    if v < 3_600_000.0 {
        return format!("{}分{:02}秒", (v / 60000.0) as i64, ((v % 60000.0) / 1000.0) as i64);
    }
    if v < 86_400_000.0 {
        return format!("{}小时{:02}分", (v / 3_600_000.0) as i64, ((v % 3_600_000.0) / 60000.0) as i64);
    }
    format!("{}天{}小时", (v / 86_400_000.0) as i64, ((v % 86_400_000.0) / 3_600_000.0) as i64)
}

/// formatDebugSeconds: whole seconds, <60 → "42秒", else duration.
fn fmt_seconds(ms: f64, ceil: bool) -> String {
    let v = if ms.is_finite() { ms.max(0.0) } else { 0.0 };
    let s = if ceil { (v / 1000.0).ceil() as i64 } else { (v / 1000.0).floor() as i64 };
    if s < 60 { format!("{}秒", s) } else { fmt_duration(s as f64 * 1000.0) }
}

fn fmt_ago(ms: f64) -> String {
    format!("{}前", fmt_duration(ms))
}

fn fmt_countdown(ms: f64) -> String {
    if ms > 0.0 { format!("{}后", fmt_duration(ms)) } else { "已到期".to_string() }
}

#[derive(Clone)]
struct DbgSnap {
    now: f64, age_sec: f64, up_secs: i64, sse_total: i64, conns: i64, heartbeat_ms: f64,
    pages: Vec<DbgPage>, sessions: Vec<DbgSession>,
}
#[derive(Clone)]
struct DbgPage { client: String, address: String, agent: i64, holder: Option<String> }
#[derive(Clone)]
struct DbgSession {
    id: String, state: String, running: bool, event_streams: i64,
    starts: i64, next_idle: f64, idle_timeout: f64,
}
#[derive(Clone)]
struct DbgDetail {
    started: f64, last_event_type: String, last_event_at: f64,
    last_cmd_type: String, last_cmd_at: f64, next_check: f64,
    mcp: Vec<(String, String)>, mcp_release: Option<f64>,
    chips: Vec<(String, bool)>,
    streams: Vec<(Option<String>, i64)>,
}

static DEBUG_CACHE: std::sync::Mutex<Option<(std::time::Instant, Option<DbgSnap>)>> = std::sync::Mutex::new(None);
static DEBUG_INFLIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static DEBUG_DETAIL: std::sync::Mutex<Option<(String, std::time::Instant, Option<DbgDetail>)>> = std::sync::Mutex::new(None);
static DEBUG_DETAIL_INFLIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static DEBUG_JSON: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
static DEBUG_COPIED_AT: std::sync::Mutex<Option<std::time::Instant>> =
    std::sync::Mutex::new(None);
static DEBUG_SAMPLES: std::sync::Mutex<Vec<(f64, bool)>> = std::sync::Mutex::new(Vec::new());

fn debug_snapshot() -> Option<DbgSnap> {
    let mut guard = DEBUG_CACHE.lock().unwrap();
    let stale = match guard.as_ref() {
        Some((at, _)) => at.elapsed().as_secs_f32() >= 2.0,
        None => true,
    };
    if stale && !DEBUG_INFLIGHT.swap(true, std::sync::atomic::Ordering::SeqCst) {
        std::thread::spawn(debug_fetch);
    }
    guard.as_mut().map(|(at, snap)| {
        if let Some(s) = snap.as_mut() {
            s.age_sec = at.elapsed().as_secs_f64();
        }
        snap.clone()
    }).flatten()
}

fn debug_fetch() {
    let started = std::time::Instant::now();
    let mut snap = None;
    if let Some(text) = crate::http::get_text("http://127.0.0.1:30141/api/agent/debug", 2) {
        {
            *DEBUG_JSON.lock().unwrap() = Some(text.clone());
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                let now = v["now"].as_f64().unwrap_or(0.0);
                let srv = &v["server"];
                let pages: Vec<DbgPage> = srv["pages"].as_array().map(|a| a.iter().map(|pg| DbgPage {
                    client: pg["client"].as_str().unwrap_or("?").to_string(),
                    address: pg["address"].as_str().unwrap_or("?").to_string(),
                    agent: pg["agent"].as_i64().unwrap_or(0),
                    holder: pg["holder"].as_str().map(str::to_string),
                }).collect()).unwrap_or_default();
                let sessions: Vec<DbgSession> = v["sessions"].as_array().map(|a| a.iter().map(|ss| DbgSession {
                    id: ss["sessionId"].as_str().unwrap_or("?").to_string(),
                    state: ss["state"].as_str().unwrap_or("?").to_string(),
                    running: ss["running"].as_bool().unwrap_or(false),
                    event_streams: ss["eventStreams"].as_i64().unwrap_or(0),
                    starts: ss["starts"].as_i64().unwrap_or(0),
                    next_idle: ss["nextIdleCheckAt"].as_f64().unwrap_or(0.0),
                    idle_timeout: 600000.0,
                }).collect()).unwrap_or_default();
                snap = Some(DbgSnap {
                    now,
                    age_sec: 0.0,
                    up_secs: ((now - srv["startedAt"].as_f64().unwrap_or(now)) / 1000.0) as i64,
                    sse_total: srv["sseTotal"].as_i64().unwrap_or(0),
                    conns: sessions.iter().map(|s| s.event_streams).sum(),
                    heartbeat_ms: srv["heartbeatMs"].as_f64().unwrap_or(30000.0),
                    pages,
                    sessions,
                });
            }
        }
    }
    {
        let mut v = DEBUG_SAMPLES.lock().unwrap();
        v.push((started.elapsed().as_secs_f64() * 1000.0, snap.is_none()));
        if v.len() > 30 { let excess = v.len() - 30; v.drain(..excess); }
    }
    *DEBUG_CACHE.lock().unwrap() = Some((std::time::Instant::now(), snap));
    DEBUG_INFLIGHT.store(false, std::sync::atomic::Ordering::SeqCst);
}

fn debug_detail(session_id: &str) -> Option<DbgDetail> {
    if session_id.is_empty() { return None; }
    let mut guard = DEBUG_DETAIL.lock().unwrap();
    let need = match guard.as_ref() {
        Some((id, at, _)) => id != session_id || at.elapsed().as_secs_f32() >= 2.0,
        None => true,
    };
    if need && !DEBUG_DETAIL_INFLIGHT.swap(true, std::sync::atomic::Ordering::SeqCst) {
        let id = session_id.to_string();
        std::thread::spawn(move || {
            let url = format!("http://127.0.0.1:30141/api/agent/debug?session={}", id);
            let mut detail = None;
            if let Some(bytes) = crate::http::get_bytes(&url, 2) {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                    let d = &v["session"];
                    if !d.is_null() {
                        detail = Some(DbgDetail {
                            started: d["wrapper"]["startedAt"].as_f64()
                                .or_else(|| d["lifecycle"]["lastStartedAt"].as_f64()).unwrap_or(0.0),
                            last_event_type: d["wrapper"]["lastEvent"]["type"].as_str().unwrap_or("—").to_string(),
                            last_event_at: d["wrapper"]["lastEvent"]["at"].as_f64().unwrap_or(0.0),
                            last_cmd_type: d["wrapper"]["lastCommand"]["type"].as_str().unwrap_or("—").to_string(),
                            last_cmd_at: d["wrapper"]["lastCommand"]["at"].as_f64().unwrap_or(0.0),
                            next_check: d["wrapper"]["idle"]["nextCheckAt"].as_f64().unwrap_or(0.0),
                            mcp: d["mcp"]["servers"].as_array().map(|a| a.iter().map(|s| (
                                s["name"].as_str().unwrap_or("?").to_string(),
                                s["state"].as_str().unwrap_or("?").to_string(),
                            )).collect()).unwrap_or_default(),
                            mcp_release: d["mcp"]["idleReleaseAt"].as_f64(),
                            chips: {
                                // RunChips (DebugPanel.tsx): dim + warning.
                                let run = &d["wrapper"]["run"];
                                let mut chips: Vec<(String, bool)> = Vec::new();
                                let mut push = |on: bool, label: String, warn: bool| {
                                    if on { chips.push((label, warn)); }
                                };
                                push(run["streaming"].as_bool() == Some(true), "流式输出".into(), false);
                                push(run["promptRunning"].as_bool() == Some(true), "提示词运行中".into(), false);
                                push(run["bashRunning"].as_bool() == Some(true), "! 命令".into(), false);
                                push(run["compacting"].as_bool() == Some(true), "压缩中".into(), false);
                                let q = run["queuedMessages"].as_i64().unwrap_or(0);
                                push(q > 0, format!("{q} 条排队消息"), false);
                                let t = run["runningTools"].as_i64().unwrap_or(0);
                                push(t > 0, format!("{t} 个工具运行中"), false);
                                let m = run["mutatingCommands"].as_i64().unwrap_or(0);
                                push(m > 0, format!("{m} 个修改命令"), false);
                                let pp = run["pendingPrompts"].as_i64().unwrap_or(0);
                                push(pp > 0, format!("另有 {pp} 个提示词进行中"), true);
                                push(run["retrying"].as_bool() == Some(true), "重试中".into(), true);
                                push(run["waitingForMcp"].as_bool() == Some(true), "等待 MCP".into(), true);
                                chips
                            },
                            streams: d["eventStreams"].as_array().map(|a| a.iter().map(|s| (
                                s["holder"].as_str().map(str::to_string),
                                s["droppedEvents"].as_i64().unwrap_or(0),
                            )).collect()).unwrap_or_default(),
                        });
                    }
                }
            }
            *DEBUG_DETAIL.lock().unwrap() = Some((id, std::time::Instant::now(), detail));
            DEBUG_DETAIL_INFLIGHT.store(false, std::sync::atomic::Ordering::SeqCst);
        });
    }
    guard.as_ref().filter(|(id, _, _)| id == session_id).and_then(|(_, _, d)| d.clone())
}

thread_local! {
    static EXPANDED_THINKING: std::cell::RefCell<std::collections::HashSet<String>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
}

pub fn thinking_expanded(key: &str) -> bool {
    EXPANDED_THINKING.with(|set| set.borrow().contains(key))
}

pub fn toggle_thinking(key: &str) {
    EXPANDED_THINKING.with(|set| {
        let mut set = set.borrow_mut();
        if !set.remove(key) {
            set.insert(key.to_string());
        }
    });
}
