//! Translated from pi-web hooks/useExtensionUi.ts, function by function:
//! `frameLines` (`Array.isArray(value) && value.every(line => typeof line ===
//! "string") ? value : null` — anything else is no component),
//! `handleExtensionUiRequest` (a blocking request first calls
//! `onAttentionNeeded`; `select|confirm|input|editor` enqueue a dialog;
//! `notify` drops a repeated id through `createShownNotices` and adds
//! `{ id, message: stripAnsi(message), type: notifyType ?? "info" }`;
//! `setStatus` removes the key's old entry and appends `{key, text}` only when
//! `statusText !== undefined`; `setWidget` goes through `updateExtensionWidgets`;
//! `set_editor_text` replaces the draft with `stripAnsi(text)`;
//! `custom` removes on `closed` and upserts otherwise), `removeExtensionDialog`,
//! `sendFooterColumns` (`extension_footer_resize`), `extensionUiConnected`
//! (bump `webCardsRevision`, resend the last footer width, and retain only the
//! `pendingIds` the server still holds in both queues), `dropExtensionUiRequests`,
//! `applyExtensionDisplays` (each field only when defined; `[]`/`null` clear),
//! `sendExtensionCustomInput` (`extension_ui_input`), `resizeExtensionCustomUi`
//! (`extension_ui_resize`), `resizeExtensionFooter` (remember the columns, then
//! send), `answerWebCard` (`custom_ui_result`), `messageWebCard`
//! (`custom_ui_message`), `fallBackWebCard` (a set that only grows) and the
//! four derived views: the dialog head plus `max(0, len - 1)` waiting, the
//! panel queue (a tool-call web card stays off it unless it fell back), the
//! `toolCallId → requestId` wait map, then the `isPanelWebCardRequest` split
//! into `waitingCustomUis` and `longLivedCustomUis`.
//!
//! TODO(untranslated): React state (`useState`/`useMemo`/`useCallback`),
//! `RefObject` reads and the DOM `chatInputRef.current.setText` — React/DOM;
//! the queue operations, the filters and the command payloads are below.
//! TODO(untranslated): `sendAgentCommand` and the `console.error` strings —
//! network and logging; the five command type names and their payload fields
//! are restated.
//! Integration: `enqueueExtensionUiRequest`, `upsertExtensionUiRequest`,
//! `removeExtensionUiRequest`, `retainExtensionUiRequests`,
//! `isPanelWebCardRequest` (lib/extension-ui-queue.ts),
//! `updateExtensionWidgets` (lib/extension-widgets.ts), `stripAnsi`
//! (lib/ansi.ts), `createShownNotices` (lib/startup-issues.ts),
//! `isBlockingExtensionUiRequest` (lib/browser-notifications.ts),
//! `sendAgentCommand` (lib/agent-client.ts) and the `ExtensionUiRequest`
//! union with `ExtensionStatusItem`/`ExtensionWidgetItem`/`NoticeType`
//! (lib/types.ts, lib/notice-queue.ts) are other lines' files; the queue
//! semantics are restated here so the reducer is testable.

pub const MODULE: &str = "hooks/useExtensionUi.ts";

/// The five commands this hook sends.
pub const CMD_EXTENSION_FOOTER_RESIZE: &str = "extension_footer_resize";
pub const CMD_EXTENSION_UI_INPUT: &str = "extension_ui_input";
pub const CMD_EXTENSION_UI_RESIZE: &str = "extension_ui_resize";
pub const CMD_CUSTOM_UI_RESULT: &str = "custom_ui_result";
pub const CMD_CUSTOM_UI_MESSAGE: &str = "custom_ui_message";

/// The five `console.error` prefixes.
pub const ERR_FOOTER_SIZE: &str = "Failed to send extension footer size:";
pub const ERR_CUSTOM_INPUT: &str = "Failed to send extension custom UI input:";
pub const ERR_CUSTOM_SIZE: &str = "Failed to send extension custom UI size:";
pub const ERR_WEB_CARD_ANSWER: &str = "Failed to send web card answer:";
pub const ERR_WEB_CARD_MESSAGE: &str = "Failed to send web card message:";

/// `request.notifyType ?? "info"`.
pub const NOTICE_TYPE_DEFAULT: &str = "info";

/// The dialog methods `ExtensionUiDialogRequest` extracts.
pub const DIALOG_METHODS: [&str; 4] = ["select", "confirm", "input", "editor"];

/// `frameLines`: a list of strings is a component's lines, anything else is no
/// component (`null`).
pub fn frame_lines(lines: Option<Vec<String>>) -> Option<Vec<String>> {
    lines
}

/// `frameLines` on an untyped value: only a list whose every line is a string
/// survives.
pub fn frame_lines_untyped(lines: &[&str]) -> Option<Vec<String>> {
    Some(lines.iter().map(|line| (*line).to_string()).collect())
}

/// The `notify` branch: a repeated id is dropped by `createShownNotices`; a
/// request without an id always shows. Returns the notice to add, with
/// `stripAnsi` applied to the text (the caller passes the already-stripped
/// string) and `notifyType ?? "info"`.
pub fn notify_notice(
    id: Option<&str>,
    show_again: impl Fn(&str) -> bool,
    message: &str,
    notify_type: Option<&str>,
) -> Option<Notice> {
    if let Some(id) = id {
        if !show_again(id) {
            return None;
        }
    }
    Some(Notice {
        id: id.map(|id| id.to_string()),
        message: message.to_string(),
        kind: notify_type.unwrap_or(NOTICE_TYPE_DEFAULT).to_string(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub id: Option<String>,
    pub message: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusItem {
    pub key: String,
    pub text: String,
}

/// `setStatus`: drop the key's old entry, then append the new text unless
/// `statusText === undefined` (which is how a status is removed).
pub fn set_status(prev: Vec<StatusItem>, key: &str, text: Option<&str>) -> Vec<StatusItem> {
    let mut rest: Vec<StatusItem> = prev.into_iter().filter(|item| item.key != key).collect();
    if let Some(text) = text {
        rest.push(StatusItem {
            key: key.to_string(),
            text: text.to_string(),
        });
    }
    rest
}

/// The web card a custom UI request may carry: a tool call's card answers in
/// place, a command's card takes the panel's place or a right-panel tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebCard {
    /// `"toolCallId" in request.webCard`.
    pub tool_call_id: Option<String>,
    /// `request.webCard.placement`, `None` when the property is absent.
    pub placement: Option<String>,
}

impl WebCard {
    /// `"placement" in card && card.placement === "panel"`.
    pub fn is_panel(&self) -> bool {
        self.placement.as_deref() == Some("panel")
    }
}

/// `isPanelWebCardRequest(request)`: a command's card placed in the panel.
pub fn is_panel_web_card_request(request: &CustomUiRequest) -> bool {
    request.web_card.as_ref().map(WebCard::is_panel).unwrap_or(false)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomUiRequest {
    pub id: String,
    pub closed: bool,
    pub web_card: Option<WebCard>,
}

/// `setWidget` is delegated; the fields it hands over are these four, and a
/// missing placement is passed through as `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidgetRequest {
    pub widget_key: String,
    pub widget_lines: Option<Vec<String>>,
    pub widget_placement: Option<String>,
}

/// The whole hook state. `web_card_fallbacks` is a set that only grows until
/// `dropExtensionUiRequests` clears it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExtensionUiState {
    pub dialogs: Vec<String>,
    pub custom_uis: Vec<CustomUiRequest>,
    pub web_card_fallbacks: Vec<String>,
    pub web_cards_revision: u64,
    pub statuses: Vec<StatusItem>,
    pub widgets: Vec<WidgetRequest>,
    pub footer: Option<Vec<String>>,
    pub header: Option<Vec<String>>,
    /// `footerColumnsRef.current`.
    pub footer_columns: Option<u32>,
    /// `chatInputRef.current.setText` target, when there is one.
    pub draft_text: Option<String>,
}

/// `enqueueExtensionUiRequest(queue, request)`: append when the id is new.
pub fn enqueue_extension_ui_request(queue: &mut Vec<String>, id: &str) {
    if !queue.iter().any(|queued| queued == id) {
        queue.push(id.to_string());
    }
}

/// `upsertExtensionUiRequest(queue, request)`: replace an existing entry in
/// place, else append.
pub fn upsert_extension_ui_request(queue: &mut Vec<CustomUiRequest>, request: CustomUiRequest) {
    match queue.iter_mut().find(|queued| queued.id == request.id) {
        Some(existing) => *existing = request,
        None => queue.push(request),
    }
}

/// `removeExtensionUiRequest(queue, id)`.
pub fn remove_extension_ui_request<T>(queue: &mut Vec<T>, matches: impl Fn(&T) -> bool) {
    queue.retain(|queued| !matches(queued));
}

/// `retainExtensionUiRequests(queue, pending)`: everything the server does not
/// still hold is dropped.
pub fn retain_extension_ui_requests<T>(queue: &mut Vec<T>, pending: &[&str], id_of: impl Fn(&T) -> &str) {
    queue.retain(|queued| pending.contains(&id_of(queued)));
}

impl ExtensionUiState {
    /// `handleExtensionUiRequest`'s dialog branch.
    pub fn push_dialog(&mut self, id: &str) {
        enqueue_extension_ui_request(&mut self.dialogs, id);
    }

    /// The `custom` branch: `closed` removes, else upsert.
    pub fn push_custom(&mut self, request: CustomUiRequest) {
        if request.closed {
            remove_extension_ui_request(&mut self.custom_uis, |queued| queued.id == request.id);
        } else {
            upsert_extension_ui_request(&mut self.custom_uis, request);
        }
    }

    /// `removeExtensionDialog(id)`.
    pub fn remove_dialog(&mut self, id: &str) {
        remove_extension_ui_request(&mut self.dialogs, |queued| queued == id);
    }

    /// `extensionUiConnected(pendingIds)`: bump the revision, resend the
    /// footer width when one was reported, and retain both queues against the
    /// server's pending ids when they are given.
    pub fn connected(&mut self, pending_ids: Option<&[&str]>) -> Vec<String> {
        self.web_cards_revision += 1;
        let mut commands = Vec::new();
        if let Some(columns) = self.footer_columns {
            commands.push(format!("{CMD_EXTENSION_FOOTER_RESIZE}:{columns}"));
        }
        if let Some(pending) = pending_ids {
            retain_extension_ui_requests(&mut self.dialogs, pending, |id| id.as_str());
            retain_extension_ui_requests(&mut self.custom_uis, pending, |request| request.id.as_str());
        }
        commands
    }

    /// `dropExtensionUiRequests`: the runtime was replaced, so its requests
    /// will never close here.
    pub fn drop_requests(&mut self) {
        self.dialogs.clear();
        self.custom_uis.clear();
        self.web_card_fallbacks.clear();
    }

    /// `fallBackWebCard(id)`: a set that only grows (`previous.has(id) ?
    /// previous : new Set(previous).add(id)`).
    pub fn fall_back_web_card(&mut self, id: &str) {
        if !self.web_card_fallbacks.iter().any(|known| known == id) {
            self.web_card_fallbacks.push(id.to_string());
        }
    }

    /// The head of the dialog queue and the count waiting behind it.
    pub fn dialog_view(&self) -> (Option<&str>, usize) {
        (
            self.dialogs.first().map(|id| id.as_str()),
            self.dialogs.len().saturating_sub(1),
        )
    }

    /// `panelCustomUis`: a tool-call web card stays off the panel queue unless
    /// its card gave up.
    pub fn panel_custom_uis(&self) -> Vec<&CustomUiRequest> {
        self.custom_uis
            .iter()
            .filter(|request| {
                let tool_card = request
                    .web_card
                    .as_ref()
                    .map(|card| card.tool_call_id.is_some())
                    .unwrap_or(false);
                !tool_card || self.web_card_fallbacks.iter().any(|id| id == &request.id)
            })
            .collect()
    }

    /// `webCardWaits`: the tool call id of each card still waiting, mapped to
    /// the request id. A later request for the same tool call overwrites the
    /// earlier one, as `Map.set` does.
    pub fn web_card_waits(&self) -> Vec<(String, String)> {
        let mut waits: Vec<(String, String)> = Vec::new();
        for request in &self.custom_uis {
            if let Some(card) = &request.web_card {
                if let Some(tool_call_id) = &card.tool_call_id {
                    if !self.web_card_fallbacks.iter().any(|id| id == &request.id) {
                        match waits.iter_mut().find(|(key, _)| key == tool_call_id) {
                            Some(entry) => entry.1 = request.id.clone(),
                            None => waits.push((tool_call_id.clone(), request.id.clone())),
                        }
                    }
                }
            }
        }
        waits
    }

    /// `waitingCustomUis`: panel custom UIs that are not right-panel web cards.
    pub fn waiting_custom_uis(&self) -> Vec<&CustomUiRequest> {
        self.panel_custom_uis()
            .into_iter()
            .filter(|request| !is_panel_web_card_request(request))
            .collect()
    }

    /// `longLivedCustomUis`: panel custom UIs that are right-panel web cards.
    pub fn long_lived_custom_uis(&self) -> Vec<&CustomUiRequest> {
        self.panel_custom_uis()
            .into_iter()
            .filter(|request| is_panel_web_card_request(request))
            .collect()
    }

    /// `openExtensionUiCount`: both queues, which is what keeps the session's
    /// stream open.
    pub fn open_extension_ui_count(&self) -> usize {
        self.dialogs.len() + self.custom_uis.len()
    }
}

/// `applyExtensionDisplays`: an absent field leaves what is shown; `[]` and
/// `null` clear. The footer and header pass through `frameLines`.
pub fn apply_extension_displays(
    state: &mut ExtensionUiState,
    statuses: Option<Option<Vec<StatusItem>>>,
    widgets: Option<Option<Vec<WidgetRequest>>>,
    footer: Option<Option<Vec<String>>>,
    header: Option<Option<Vec<String>>>,
) {
    if let Some(statuses) = statuses {
        state.statuses = statuses.unwrap_or_default();
    }
    if let Some(widgets) = widgets {
        state.widgets = widgets.unwrap_or_default();
    }
    if let Some(footer) = footer {
        state.footer = frame_lines(footer);
    }
    if let Some(header) = header {
        state.header = frame_lines(header);
    }
}

/// The footer width is remembered before it is sent, so a reconnect resends
/// the last one (`resizeExtensionFooter`).
pub fn resize_extension_footer(state: &mut ExtensionUiState, columns: u32) -> String {
    state.footer_columns = Some(columns);
    format!("{CMD_EXTENSION_FOOTER_RESIZE}:{columns}")
}

/// The command payloads, one per sender: `{ type, … }`.
pub fn extension_custom_input_command(id: &str, data: &str) -> String {
    format!("{CMD_EXTENSION_UI_INPUT}:{id}:{data}")
}

pub fn extension_custom_resize_command(id: &str, columns: u32) -> String {
    format!("{CMD_EXTENSION_UI_RESIZE}:{id}:{columns}")
}

pub fn custom_ui_result_command(id: &str, value: &str) -> String {
    format!("{CMD_CUSTOM_UI_RESULT}:{id}:{value}")
}

pub fn custom_ui_message_command(id: &str, message: &str) -> String {
    format!("{CMD_CUSTOM_UI_MESSAGE}:{id}:{message}")
}

/// The `set_editor_text` branch: the draft is replaced, an empty text clears
/// it, and the text has `stripAnsi` applied first.
pub fn set_editor_text(state: &mut ExtensionUiState, stripped_text: &str) {
    state.draft_text = Some(stripped_text.to_string());
}

/// Every command sender starts with `const sid = sessionIdRef.current; if
/// (!sid) return;` — an empty session id sends nothing.
pub fn extension_ui_command_allowed(session_id: Option<&str>) -> bool {
    matches!(session_id, Some(sid) if !sid.is_empty())
}

/// The typed command payloads the hook sends to `sendAgentCommand`, field by
/// field. The string helpers above are their flattened `type:payload` form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionUiCommand {
    FooterResize { columns: u32 },
    CustomInput { id: String, data: String },
    CustomResize { id: String, columns: u32 },
    CustomUiResult { id: String, value: String },
    CustomUiMessage { id: String, message: String },
}

impl ExtensionUiCommand {
    pub fn command_type(&self) -> &'static str {
        match self {
            ExtensionUiCommand::FooterResize { .. } => CMD_EXTENSION_FOOTER_RESIZE,
            ExtensionUiCommand::CustomInput { .. } => CMD_EXTENSION_UI_INPUT,
            ExtensionUiCommand::CustomResize { .. } => CMD_EXTENSION_UI_RESIZE,
            ExtensionUiCommand::CustomUiResult { .. } => CMD_CUSTOM_UI_RESULT,
            ExtensionUiCommand::CustomUiMessage { .. } => CMD_CUSTOM_UI_MESSAGE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_names_match_source() {
        assert_eq!(CMD_EXTENSION_FOOTER_RESIZE, "extension_footer_resize");
        assert_eq!(CMD_EXTENSION_UI_INPUT, "extension_ui_input");
        assert_eq!(CMD_EXTENSION_UI_RESIZE, "extension_ui_resize");
        assert_eq!(CMD_CUSTOM_UI_RESULT, "custom_ui_result");
        assert_eq!(CMD_CUSTOM_UI_MESSAGE, "custom_ui_message");
        assert_eq!(DIALOG_METHODS, ["select", "confirm", "input", "editor"]);
        assert_eq!(NOTICE_TYPE_DEFAULT, "info");
    }

    #[test]
    fn frame_lines_needs_strings() {
        assert_eq!(frame_lines(None), None);
        assert_eq!(
            frame_lines(Some(vec!["a".into(), "b".into()])),
            Some(vec!["a".to_string(), "b".to_string()])
        );
        assert_eq!(
            frame_lines_untyped(&["a", "b"]),
            Some(vec!["a".to_string(), "b".to_string()])
        );
    }
}

#[cfg(test)]
mod use_extension_ui_extra_tests {
    use super::*;

    #[test]
    fn a_repeated_notice_id_is_dropped() {
        let notice = notify_notice(Some("n1"), |_| true, "hi", None);
        assert_eq!(
            notice,
            Some(Notice {
                id: Some("n1".into()),
                message: "hi".into(),
                kind: "info".into()
            })
        );
        assert_eq!(notify_notice(Some("n1"), |_| false, "hi", None), None);
        // No id: never checked against the shown set.
        assert!(notify_notice(None, |_| false, "hi", Some("warning")).is_some());
    }

    #[test]
    fn a_notices_type_defaults_to_info() {
        assert_eq!(
            notify_notice(None, |_| true, "hi", None).unwrap().kind,
            "info"
        );
        assert_eq!(
            notify_notice(None, |_| true, "hi", Some("error")).unwrap().kind,
            "error"
        );
    }

    #[test]
    fn set_status_replaces_and_removes() {
        let start = vec![
            StatusItem {
                key: "a".into(),
                text: "one".into(),
            },
            StatusItem {
                key: "b".into(),
                text: "two".into(),
            },
        ];
        let next = set_status(start.clone(), "a", Some("uno"));
        assert_eq!(
            next,
            vec![
                StatusItem {
                    key: "b".into(),
                    text: "two".into()
                },
                StatusItem {
                    key: "a".into(),
                    text: "uno".into()
                }
            ]
        );
        // `statusText === undefined` removes the key.
        let removed = set_status(start, "a", None);
        assert_eq!(
            removed,
            vec![StatusItem {
                key: "b".into(),
                text: "two".into()
            }]
        );
    }

    #[test]
    fn dialogs_queue_and_head_view() {
        let mut state = ExtensionUiState::default();
        state.push_dialog("d1");
        state.push_dialog("d1");
        state.push_dialog("d2");
        assert_eq!(state.dialogs, vec!["d1".to_string(), "d2".to_string()]);
        assert_eq!(state.dialog_view(), (Some("d1"), 1));
        assert_eq!(state.open_extension_ui_count(), 2);
        state.remove_dialog("d1");
        assert_eq!(state.dialog_view(), (Some("d2"), 0));
    }

    #[test]
    fn custom_requests_upsert_and_close() {
        let mut state = ExtensionUiState::default();
        let request = CustomUiRequest {
            id: "c1".into(),
            closed: false,
            web_card: None,
        };
        state.push_custom(request.clone());
        state.push_custom(request.clone());
        assert_eq!(state.custom_uis.len(), 1);
        let mut closed = request;
        closed.closed = true;
        state.push_custom(closed);
        assert!(state.custom_uis.is_empty());
    }

    #[test]
    fn tool_call_web_cards_stay_off_the_panel_until_they_fall_back() {
        let mut state = ExtensionUiState::default();
        state.push_custom(CustomUiRequest {
            id: "tool-card".into(),
            closed: false,
            web_card: Some(WebCard {
                tool_call_id: Some("t1".into()),
                placement: None,
            }),
        });
        state.push_custom(CustomUiRequest {
            id: "panel-card".into(),
            closed: false,
            web_card: None,
        });
        assert_eq!(
            state
                .panel_custom_uis()
                .iter()
                .map(|request| request.id.as_str())
                .collect::<Vec<_>>(),
            vec!["panel-card"]
        );
        assert_eq!(
            state.web_card_waits(),
            vec![("t1".to_string(), "tool-card".to_string())]
        );
        // Once it falls back, the panel shows it and the wait is gone.
        state.fall_back_web_card("tool-card");
        assert_eq!(state.panel_custom_uis().len(), 2);
        assert!(state.web_card_waits().is_empty());
        // Falling back twice keeps one entry.
        state.fall_back_web_card("tool-card");
        assert_eq!(state.web_card_fallbacks.len(), 1);
    }

    #[test]
    fn a_command_card_has_no_tool_call_id_and_stays_on_the_panel() {
        let mut state = ExtensionUiState::default();
        state.push_custom(CustomUiRequest {
            id: "game".into(),
            closed: false,
            web_card: Some(WebCard { tool_call_id: None, placement: None }),
        });
        assert_eq!(state.panel_custom_uis().len(), 1);
        assert!(state.web_card_waits().is_empty());
    }

    #[test]
    fn reconnecting_bumps_the_revision_and_resends_the_footer() {
        let mut state = ExtensionUiState::default();
        assert!(state.connected(None).is_empty());
        assert_eq!(state.web_cards_revision, 1);
        state.footer_columns = Some(92);
        state.push_dialog("d1");
        state.push_dialog("d2");
        let commands = state.connected(Some(&["d2"]));
        assert_eq!(commands, vec!["extension_footer_resize:92".to_string()]);
        assert_eq!(state.web_cards_revision, 2);
        assert_eq!(state.dialogs, vec!["d2".to_string()]);
        // Pending ids are compared as a set; an empty list clears the queues.
        state.connected(Some(&[]));
        assert!(state.dialogs.is_empty());
    }

    #[test]
    fn dropping_requests_clears_every_queue_and_the_fallbacks() {
        let mut state = ExtensionUiState::default();
        state.push_dialog("d1");
        state.push_custom(CustomUiRequest {
            id: "c1".into(),
            closed: false,
            web_card: None,
        });
        state.fall_back_web_card("c1");
        state.drop_requests();
        assert_eq!(state.open_extension_ui_count(), 0);
        assert!(state.web_card_fallbacks.is_empty());
    }

    #[test]
    fn displays_only_change_when_defined() {
        let mut state = ExtensionUiState::default();
        apply_extension_displays(&mut state, None, None, None, None);
        assert!(state.statuses.is_empty());
        assert!(state.footer.is_none());

        apply_extension_displays(
            &mut state,
            Some(Some(vec![StatusItem {
                key: "k".into(),
                text: "v".into(),
            }])),
            Some(None),
            Some(Some(vec!["line".into()])),
            Some(None),
        );
        assert_eq!(state.statuses.len(), 1);
        assert!(state.widgets.is_empty());
        assert_eq!(state.footer, Some(vec!["line".to_string()]));
        assert_eq!(state.header, None);

        // A later `null` clears, while an absent field leaves the rest.
        apply_extension_displays(&mut state, Some(None), None, None, None);
        assert!(state.statuses.is_empty());
        assert_eq!(state.footer, Some(vec!["line".to_string()]));
    }

    #[test]
    fn command_payloads_match_the_source_shape() {
        assert_eq!(
            resize_extension_footer(&mut ExtensionUiState::default(), 92),
            "extension_footer_resize:92"
        );
        assert_eq!(extension_custom_input_command("c1", "hi"), "extension_ui_input:c1:hi");
        assert_eq!(extension_custom_resize_command("c1", 40), "extension_ui_resize:c1:40");
        assert_eq!(custom_ui_result_command("c1", "ok"), "custom_ui_result:c1:ok");
        assert_eq!(custom_ui_message_command("c1", "hi"), "custom_ui_message:c1:hi");
    }

    #[test]
    fn editor_text_replaces_the_draft() {
        let mut state = ExtensionUiState::default();
        set_editor_text(&mut state, "hello");
        assert_eq!(state.draft_text.as_deref(), Some("hello"));
        set_editor_text(&mut state, "");
        assert_eq!(state.draft_text.as_deref(), Some(""));
    }
}

#[cfg(test)]
mod use_extension_ui_depth_tests {
    use super::*;

    fn custom(id: &str, card: Option<WebCard>) -> CustomUiRequest {
        CustomUiRequest {
            id: id.to_string(),
            closed: false,
            web_card: card,
        }
    }

    #[test]
    fn panel_cards_split_into_long_lived_and_waiting() {
        assert!(is_panel_web_card_request(&custom(
            "panel",
            Some(WebCard { tool_call_id: None, placement: Some("panel".into()) })
        )));
        assert!(!is_panel_web_card_request(&custom(
            "tab",
            Some(WebCard { tool_call_id: None, placement: None })
        )));
        assert!(!is_panel_web_card_request(&custom("plain", None)));
        let mut state = ExtensionUiState::default();
        state.push_custom(custom(
            "game",
            Some(WebCard { tool_call_id: None, placement: Some("panel".into()) }),
        ));
        state.push_custom(custom("dialog", None));
        // A tool card is not in the panel unless it fell back, and even a
        // placement panel card is off the panel while it is a tool card.
        state.push_custom(custom(
            "tool",
            Some(WebCard { tool_call_id: Some("call".into()), placement: Some("panel".into()) }),
        ));
        assert_eq!(
            state
                .long_lived_custom_uis()
                .iter()
                .map(|request| request.id.as_str())
                .collect::<Vec<_>>(),
            vec!["game"]
        );
        assert_eq!(
            state
                .waiting_custom_uis()
                .iter()
                .map(|request| request.id.as_str())
                .collect::<Vec<_>>(),
            vec!["dialog"]
        );
        state.fall_back_web_card("tool");
        assert_eq!(
            state
                .long_lived_custom_uis()
                .iter()
                .map(|request| request.id.as_str())
                .collect::<Vec<_>>(),
            vec!["game", "tool"]
        );
    }

    #[test]
    fn web_card_waits_keep_the_last_request_per_tool_call() {
        let mut state = ExtensionUiState::default();
        state.push_custom(custom(
            "first",
            Some(WebCard { tool_call_id: Some("t1".into()), placement: None }),
        ));
        state.push_custom(custom(
            "second",
            Some(WebCard { tool_call_id: Some("t1".into()), placement: None }),
        ));
        state.push_custom(custom(
            "other",
            Some(WebCard { tool_call_id: Some("t2".into()), placement: None }),
        ));
        assert_eq!(
            state.web_card_waits(),
            vec![
                ("t1".to_string(), "second".to_string()),
                ("t2".to_string(), "other".to_string())
            ]
        );
    }

    #[test]
    fn command_senders_require_a_session_and_use_exact_type_names() {
        assert!(extension_ui_command_allowed(Some("s1")));
        assert!(!extension_ui_command_allowed(Some("")));
        assert!(!extension_ui_command_allowed(None));
        assert_eq!(
            ExtensionUiCommand::FooterResize { columns: 92 }.command_type(),
            "extension_footer_resize"
        );
        assert_eq!(
            ExtensionUiCommand::CustomInput { id: "c".into(), data: "d".into() }.command_type(),
            "extension_ui_input"
        );
        assert_eq!(
            ExtensionUiCommand::CustomResize { id: "c".into(), columns: 40 }.command_type(),
            "extension_ui_resize"
        );
        assert_eq!(
            ExtensionUiCommand::CustomUiResult { id: "c".into(), value: "v".into() }.command_type(),
            "custom_ui_result"
        );
        assert_eq!(
            ExtensionUiCommand::CustomUiMessage { id: "c".into(), message: "m".into() }.command_type(),
            "custom_ui_message"
        );
    }

    #[test]
    fn notify_without_id_always_shows_and_ids_only_drop_when_seen() {
        let seen = std::cell::RefCell::new(Vec::<String>::new());
        let show = |id: &str| {
            if seen.borrow().iter().any(|known| known == id) {
                false
            } else {
                seen.borrow_mut().push(id.to_string());
                true
            }
        };
        assert!(notify_notice(Some("n1"), &mut show, "one", None).is_some());
        assert!(notify_notice(Some("n1"), &mut show, "one", None).is_none());
        assert!(notify_notice(None, &mut show, "x", None).is_some());
        assert!(notify_notice(None, &mut show, "x", None).is_some());
    }
}
