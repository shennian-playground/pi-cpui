//! Translated from pi-web `lib/extension-ui-host.ts`: extension UI for one session, as
//! pi's TUI shows it and pi-web renders it in the page: dialogs (select, confirm, input,
//! editor) answered over the event stream, custom UIs rendered headless and the web cards
//! that answer them (ADR 0008), widgets, statuses and notices.
//!
//! `AgentSessionWrapper` owns one, hands its `createExtensionUiContext()` to pi's extension
//! runner, and routes the page's answers and input to it; the host reaches the session only
//! through its options.
//!
//! This file keeps the host's state machine and every decision in it. The page's rendering,
//! the event stream and the pi `ExtensionContext` itself are the integration's job.
//!
//! TODO(untranslated): `createExtensionUiContext()` — it returns a pi `ExtensionUiContextLike`
//! object of closures (`ctx.ui.select`, `.notify`, `.setWidget`, `.custom`, …); there is no pi
//! extension runner here, so each method's request, default value and response parser is kept
//! (`UiMethod`, `default_dialog_value`, `parse_dialog_response`) instead of the closures.
//! TODO(untranslated): `AbortController`/`AbortSignal` — `stopExtensionUi`, the stop signal a
//! dialog is rejected with and `AbortSignal.any` are modelled by `alive`, `stopped` and
//! `stop_reason`; a caller's own signal arrives as `signal_aborted`.
//! TODO(untranslated): `setTimeout`/`clearTimeout` — the timer is modelled by
//! `dialog_timer_delay_ms` (a deadline past 2^31-1 ms is waited in steps), not armed.
//! TODO(untranslated): `randomUUID()` — ids come from `next_id`, which is a counter, not a UUID.
//! TODO(untranslated): the web card module resolution (`resolveWebCards`,
//! `resolveWebCardModule`, `rememberWebCards`) lives in `lib/web-plugins.ts`; this file keeps
//! the claim rules and the 64 KiB props/message bound.

pub const MODULE: &str = "lib/extension-ui-host.ts";

/// `setTimeout` fires after 1 ms past 2^31 - 1 ms, so a long deadline is waited in steps.
pub const MAX_TIMER_MS: u64 = (1u64 << 31) - 1;

/// A footer or header is drawn again this long after the session last moved, at most once.
pub const EXTENSION_FRAME_RENDER_DELAY_MS: u64 = 100;

/// `DEFAULT_CUSTOM_UI_COLUMNS` from `lib/custom-ui-terminal.ts`.
pub const DEFAULT_CUSTOM_UI_COLUMNS: usize = 92;
pub const MIN_CUSTOM_UI_COLUMNS: usize = 20;
pub const MAX_CUSTOM_UI_COLUMNS: usize = 140;

/// The narrowest overlay width a custom UI may ask for.
pub const MIN_CUSTOM_UI_OVERLAY_WIDTH: f64 = 40.0;

/// `WEB_CARD_MAX_MESSAGE_CHARS` from `lib/web-card-shell.ts`: the JSON a card may send or
/// receive.
pub const WEB_CARD_MAX_MESSAGE_CHARS: usize = 64 * 1024;

/// An extension's dialog on a wrapper already disposed, which no page can answer.
pub const CLOSED_SESSION_UI_ERROR: &str = "The session has closed; no dialog can be shown";

/// `ctx.ui.setTheme()`'s answer.
pub const THEME_SWITCH_ERROR: &str = "Theme switching is not supported in Pi Web extension UI yet";

pub const WIDGET_RENDER_ERROR: &str = "Extension widget render must return string[]";
pub const WIDGET_FACTORY_ERROR: &str =
    "Extension widget factory must return a component with render(width)";
pub const CUSTOM_UI_RENDER_FAILED_PREFIX: &str = "Extension custom UI render failed: ";

/// The dialog methods a page answers, and the ones that only tell the page something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiMethod {
    Select,
    Confirm,
    Input,
    Editor,
    Notify,
    SetStatus,
    SetWidget,
    SetEditorText,
    Custom,
}

impl UiMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Select => "select",
            Self::Confirm => "confirm",
            Self::Input => "input",
            Self::Editor => "editor",
            Self::Notify => "notify",
            Self::SetStatus => "setStatus",
            Self::SetWidget => "setWidget",
            Self::SetEditorText => "set_editor_text",
            Self::Custom => "custom",
        }
    }

    /// pi's program status reports these as blocked on the person.
    pub fn blocking(self) -> bool {
        matches!(
            self,
            Self::Select | Self::Confirm | Self::Input | Self::Editor | Self::Custom
        )
    }
}

/// `ExtensionUiRequest`, one variant per method.
#[derive(Clone, Debug, PartialEq)]
pub enum UiRequest {
    Select {
        id: String,
        title: String,
        options: Vec<String>,
        timeout: Option<u64>,
        expires_at: Option<u64>,
    },
    Confirm {
        id: String,
        title: String,
        message: String,
        timeout: Option<u64>,
        expires_at: Option<u64>,
    },
    Input {
        id: String,
        title: String,
        placeholder: Option<String>,
        timeout: Option<u64>,
        expires_at: Option<u64>,
    },
    Editor {
        id: String,
        title: String,
        prefill: Option<String>,
        timeout: Option<u64>,
        expires_at: Option<u64>,
    },
    Notify {
        id: String,
        message: String,
        notify_type: Option<String>,
    },
    SetStatus {
        id: String,
        status_key: String,
        status_text: Option<String>,
    },
    SetWidget {
        id: String,
        widget_key: String,
        widget_lines: Option<Vec<String>>,
        widget_placement: Option<&'static str>,
    },
    SetEditorText {
        id: String,
        text: String,
    },
    Custom {
        id: String,
        lines: Vec<String>,
        closed: bool,
        web_card: Option<WebCardOnRequest>,
    },
}

impl UiRequest {
    pub fn id(&self) -> &str {
        match self {
            Self::Select { id, .. }
            | Self::Confirm { id, .. }
            | Self::Input { id, .. }
            | Self::Editor { id, .. }
            | Self::Notify { id, .. }
            | Self::SetStatus { id, .. }
            | Self::SetWidget { id, .. }
            | Self::SetEditorText { id, .. }
            | Self::Custom { id, .. } => id,
        }
    }

    pub fn method(&self) -> UiMethod {
        match self {
            Self::Select { .. } => UiMethod::Select,
            Self::Confirm { .. } => UiMethod::Confirm,
            Self::Input { .. } => UiMethod::Input,
            Self::Editor { .. } => UiMethod::Editor,
            Self::Notify { .. } => UiMethod::Notify,
            Self::SetStatus { .. } => UiMethod::SetStatus,
            Self::SetWidget { .. } => UiMethod::SetWidget,
            Self::SetEditorText { .. } => UiMethod::SetEditorText,
            Self::Custom { .. } => UiMethod::Custom,
        }
    }

    /// The title pi's program status shows while the person answers, for the methods that
    /// have one.
    pub fn title(&self) -> Option<&str> {
        match self {
            Self::Select { title, .. }
            | Self::Confirm { title, .. }
            | Self::Input { title, .. }
            | Self::Editor { title, .. } => Some(title),
            _ => None,
        }
    }
}

/// `ExtensionUiResponse`: a value, a confirmation, or a cancellation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiResponse {
    pub id: String,
    pub value: Option<String>,
    pub confirmed: Option<bool>,
    pub cancelled: bool,
}

impl UiResponse {
    pub fn value(id: &str, value: &str) -> Self {
        Self {
            id: id.to_string(),
            value: Some(value.to_string()),
            confirmed: None,
            cancelled: false,
        }
    }

    pub fn confirmed(id: &str, confirmed: bool) -> Self {
        Self {
            id: id.to_string(),
            value: None,
            confirmed: Some(confirmed),
            cancelled: false,
        }
    }

    pub fn cancelled(id: &str) -> Self {
        Self {
            id: id.to_string(),
            value: None,
            confirmed: None,
            cancelled: true,
        }
    }
}

/// What a dialog's promise resolves to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiValue {
    Undefined,
    Bool(bool),
    String(String),
}

/// The default a dialog resolves to when it times out, is cancelled, or the session stops:
/// `undefined` for select/input/editor, `false` for confirm.
pub fn default_dialog_value(method: UiMethod) -> UiValue {
    match method {
        UiMethod::Confirm => UiValue::Bool(false),
        _ => UiValue::Undefined,
    }
}

/// The per-method response parser `createExtensionUiContext()` passes to
/// `requestExtensionUi`: a value when the response has one, else the default.
pub fn parse_dialog_response(method: UiMethod, response: &UiResponse) -> UiValue {
    match method {
        UiMethod::Confirm => UiValue::Bool(response.confirmed.unwrap_or(false)),
        UiMethod::Select | UiMethod::Input | UiMethod::Editor => match &response.value {
            Some(value) => UiValue::String(value.clone()),
            None => UiValue::Undefined,
        },
        // The telling methods have no response of their own.
        _ => UiValue::Undefined,
    }
}

/// The first line of a title or message, trimmed: pi's program status shows one line.
pub fn first_line(text: &str) -> String {
    text.split('\n').next().unwrap_or("").trim().to_string()
}

/// pi's `custom(…, { blocked })` option.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct CustomUiBlocked {
    /// `blocked.message`; `None` when the extension passed something that is not a string.
    pub message: Option<String>,
}

/// The message of pi's `custom()` option `blocked` (`{ kind, message }`), which pi's TUI
/// reports as program status while the component waits for input. `None` when the
/// extension passed none: pi then never reports that UI as blocked on the person.
pub fn custom_ui_blocked_message(blocked: Option<&CustomUiBlocked>) -> Option<String> {
    let blocked = blocked?;
    Some(blocked.message.clone().unwrap_or_default())
}

/// As pi's TUI (`opts.timeout > 0`, counted down in seconds): only a positive finite
/// number is a deadline, and a huge one (`Infinity`, `Number.MAX_SAFE_INTEGER`) waits for
/// the person.
pub fn dialog_timeout_ms(raw: Option<f64>) -> Option<u64> {
    match raw {
        Some(value) if value.is_finite() && value > 0.0 => Some(value as u64),
        _ => None,
    }
}

/// The delay to arm for a deadline at `deadline`: a deadline past `MAX_TIMER_MS` away is
/// waited in steps.
pub fn dialog_timer_delay_ms(deadline: u64, now: u64) -> u64 {
    let left = deadline.saturating_sub(now);
    if left <= MAX_TIMER_MS {
        left
    } else {
        MAX_TIMER_MS
    }
}

/// The width an overlay asked for: `Math.max(40, Math.min(MAX, Math.round(width)))`, or
/// the default when the option is not a finite number.
pub fn get_custom_ui_width(overlay_width: Option<f64>) -> usize {
    match overlay_width {
        Some(width) if width.is_finite() => {
            let rounded = width.round();
            (rounded as i64).clamp(
                MIN_CUSTOM_UI_OVERLAY_WIDTH as i64,
                MAX_CUSTOM_UI_COLUMNS as i64,
            ) as usize
        }
        _ => DEFAULT_CUSTOM_UI_COLUMNS,
    }
}

/// As pi's TUI clamps an overlay to its terminal: the asked width, at most what the page
/// holds.
pub fn custom_ui_render_width(width: usize, page_columns: Option<usize>) -> usize {
    match page_columns {
        None => width,
        Some(columns) => width.min(columns),
    }
}

#[allow(dead_code)]
fn same_lines(a: Option<&[String]>, b: Option<&[String]>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x == y),
        _ => false,
    }
}

/// Where a card sits: floating over the chat, or in a right-panel tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebCardPlacement {
    Float,
    Panel,
}

impl WebCardPlacement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Float => "float",
            Self::Panel => "panel",
        }
    }
}

/// `WebCardOnRequest`: what the page learns of a request's card.
#[derive(Clone, Debug, PartialEq)]
pub enum WebCardOnRequest {
    ToolCall {
        tool_call_id: String,
    },
    Card {
        placement: WebCardPlacement,
        props: Option<String>,
    },
}

/// `WebCardClaim` from `lib/web-plugins.ts`, as it arrives from inside a custom factory.
#[derive(Clone, Debug, PartialEq)]
pub enum WebCardClaim {
    ToolCall {
        tool_call_id: String,
    },
    Command {
        entry: String,
        placement: WebCardPlacement,
        /// The `props()` the claim handed over.
        props_json: Option<String>,
        on_message: bool,
    },
}

/// The claim of a custom request, once the host has accepted it.
#[derive(Clone, Debug, PartialEq)]
pub enum CustomUiClaim {
    ToolCall {
        tool_call_id: String,
    },
    Card {
        card: WebCardModuleRef,
        placement: WebCardPlacement,
        on_message: bool,
        /// The last props sent, as JSON: a render whose props failed keeps showing these.
        props_json: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebCardModuleRef {
    pub root: String,
    pub entry: String,
}

/// A component a custom request draws with.
pub trait CustomUiComponent {
    fn render(&mut self, width: usize) -> Result<Vec<String>, String>;

    fn handle_input(&mut self, _data: &str) -> Result<(), String> {
        Ok(())
    }

    fn dispose(&mut self) {}
}

/// A widget's component.
pub trait WidgetComponent {
    fn render(&mut self, width: usize) -> Result<Vec<String>, String>;

    fn dispose(&mut self) {}
}

/// The factory's outcome for a custom UI: it threw, or returned a component (or nothing).
pub type CustomUiOutcome = Result<Option<Box<dyn CustomUiComponent>>, String>;

/// The factory's outcome for a widget.
pub type WidgetOutcome = Result<Option<Box<dyn WidgetComponent>>, String>;

/// `setWidget`'s content argument.
pub enum WidgetContent {
    /// `undefined`: the widget goes.
    Clear,
    /// A `string[]`.
    Lines(Vec<String>),
    /// A factory's result.
    Factory(WidgetOutcome),
    /// Neither, which the host ignores.
    Invalid,
}

/// An open custom UI.
pub struct ActiveCustomUi {
    pub component: Box<dyn CustomUiComponent>,
    /// The width the extension asked for, or the default.
    pub width: usize,
    /// The columns the page's panel holds, once it said: the component renders to the
    /// narrower.
    pub page_columns: Option<usize>,
    pub settled: bool,
    /// Its card stays in a right-panel tab: the session is idle beside it, and Stop leaves it.
    pub in_panel: bool,
    /// pi's `custom(…, { blocked })`: the extension says it waits on the person, and for what.
    pub blocked_message: Option<String>,
}

/// One `setWidget(factory)` widget.
pub struct ActiveExtensionWidget {
    pub key: String,
    pub component: Box<dyn WidgetComponent>,
    pub placement: &'static str,
    pub generation: u64,
    pub clear_emitted: bool,
    pub rendered: bool,
}

/// What the host reports to the session's streams.
#[derive(Clone, Debug, PartialEq)]
pub enum HostEvent {
    Request(UiRequest),
    Closed {
        id: String,
    },
    Footer {
        lines: Option<Vec<String>>,
    },
    Header {
        lines: Option<Vec<String>>,
    },
    Error {
        extension_path: String,
        event: &'static str,
        error: String,
    },
    EditorPaste {
        text: String,
    },
    /// A footer or header component asked to be drawn again (`tui.requestRender()`).
    RequestRender,
    /// A panel card's command prompt is handed back.
    ReleaseCommandScope,
    /// `ctx.ui.custom()` settled with this value.
    CustomResolved {
        id: String,
        value: CustomUiValue,
    },
    /// A card's `send(message)`: the integration hands it to the claim's `onMessage`.
    WebCardMessage {
        id: String,
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostError {
    Closed,
    Stopped(String),
}

/// What the host needs of its session; the integration supplies it.
pub struct ExtensionUiHostOptions {
    pub session_id: String,
    pub cwd: String,
    pub alive: bool,
    /// How many providers the session can pick a model from, as a footer's `footerData`
    /// reports it.
    pub available_provider_count: Option<usize>,
    /// Remember this session's cards for its folder (a normal session's, not a subagent's).
    pub remember_web_cards: bool,
}

impl Default for ExtensionUiHostOptions {
    fn default() -> Self {
        Self {
            session_id: String::new(),
            cwd: String::new(),
            alive: true,
            available_provider_count: None,
            remember_web_cards: false,
        }
    }
}

pub struct ExtensionUiHost {
    options: ExtensionUiHostOptions,
    pub pending_ui_responses: Vec<(String, UiMethod)>,
    pub pending_ui_requests: Vec<(String, UiRequest)>,
    pub active_custom_uis: Vec<(String, ActiveCustomUi)>,
    /// The custom request whose factory runs right now: a claim emitted from it is for
    /// that request.
    claiming_custom_ui_id: Option<String>,
    /// Custom requests a web card answers (ADR 0008), by request id.
    claimed_custom_uis: Vec<(String, CustomUiClaim)>,
    stopped: bool,
    stop_reason: Option<String>,
    pub extension_statuses: Vec<(String, String)>,
    extension_widgets: Vec<crate::lib::extension_widgets::ExtensionWidgetItem>,
    active_extension_widgets: Vec<ActiveExtensionWidget>,
    extension_widget_generations: Vec<(String, u64)>,
    extension_widgets_resetting: bool,
    footer_slot: crate::lib::extension_frame::ExtensionFrameSlot,
    header_slot: crate::lib::extension_frame::ExtensionFrameSlot,
    frame_render_scheduled: bool,
    git_branch_source_started: bool,
    branch_source_load: crate::lib::extension_frame::GitBranchSourceLoad,
    branch_change_callbacks: usize,
    frames_disposed: bool,
    frames_resetting: bool,
    ids: u64,
    /// `rememberWebCards` failures are logged, not thrown.
    pub card_remember_errors: Vec<String>,
}

impl ExtensionUiHost {
    pub fn new(options: ExtensionUiHostOptions) -> Self {
        Self {
            options,
            pending_ui_responses: Vec::new(),
            pending_ui_requests: Vec::new(),
            active_custom_uis: Vec::new(),
            claiming_custom_ui_id: None,
            claimed_custom_uis: Vec::new(),
            stopped: false,
            stop_reason: None,
            extension_statuses: Vec::new(),
            extension_widgets: Vec::new(),
            active_extension_widgets: Vec::new(),
            extension_widget_generations: Vec::new(),
            extension_widgets_resetting: false,
            footer_slot: crate::lib::extension_frame::ExtensionFrameSlot::new("footer"),
            header_slot: crate::lib::extension_frame::ExtensionFrameSlot::new("header"),
            frame_render_scheduled: false,
            git_branch_source_started: false,
            branch_source_load: crate::lib::extension_frame::GitBranchSourceLoad::Pending,
            branch_change_callbacks: 0,
            frames_disposed: false,
            frames_resetting: false,
            ids: 0,
            card_remember_errors: Vec::new(),
        }
    }

    pub fn options(&self) -> &ExtensionUiHostOptions {
        &self.options
    }

    pub fn set_alive(&mut self, alive: bool) {
        self.options.alive = alive;
    }

    pub fn is_alive(&self) -> bool {
        self.options.alive
    }

    pub fn stopped(&self) -> bool {
        self.stopped
    }

    pub fn stop_reason(&self) -> Option<&str> {
        self.stop_reason.as_deref()
    }

    /// `randomUUID()`: a counter, so two requests of one session never share an id.
    fn next_id(&mut self) -> String {
        self.ids += 1;
        format!("ui-{}", self.ids)
    }

    /// Every open extension dialog and custom overlay gets the answer a closed one gets.
    pub fn cancel_extension_ui(&mut self) -> Vec<HostEvent> {
        let mut events = Vec::new();
        let pending: Vec<String> = self
            .pending_ui_responses
            .iter()
            .map(|(id, _)| id.clone())
            .collect();
        for id in pending {
            self.cancel_pending(&id);
            events.push(HostEvent::Closed { id });
        }
        let custom: Vec<String> = self
            .active_custom_uis
            .iter()
            .map(|(id, _)| id.clone())
            .collect();
        for id in custom {
            events.extend(self.close_custom_ui(&id, CustomUiValue::Undefined));
        }
        events
    }

    /// What an open request waits on the person for, as pi's program status reports it: a
    /// dialog's title, a custom UI's `blocked.message`, each cut to its first line.
    pub fn blocked_message(&self, request: &UiRequest) -> Option<String> {
        if request.method() != UiMethod::Custom {
            return request.title().map(first_line);
        }
        let id = request.id();
        let custom = self.active_custom_uis.iter().find(|(key, _)| key == id)?;
        custom.1.blocked_message.as_deref().map(first_line)
    }

    /// The page's answer to a dialog: the value its promise resolves to, if it is still
    /// pending.
    pub fn resolve_extension_ui_response(&mut self, response: &UiResponse) -> Option<UiValue> {
        let method = self
            .pending_ui_responses
            .iter()
            .find(|(id, _)| *id == response.id)
            .map(|(_, method)| *method)?;
        let value = parse_dialog_response(method, response);
        self.pending_ui_responses
            .retain(|(id, _)| *id != response.id);
        self.pending_ui_requests
            .retain(|(id, _)| *id != response.id);
        Some(value)
    }

    pub fn get_extension_statuses(&self) -> Vec<(String, String)> {
        self.extension_statuses.clone()
    }

    pub fn get_extension_widgets(&self) -> Vec<crate::lib::extension_widgets::ExtensionWidgetItem> {
        self.extension_widgets.clone()
    }

    pub fn get_extension_footer(&self) -> Option<Vec<String>> {
        self.footer_slot.get_lines().map(|lines| lines.to_vec())
    }

    pub fn get_extension_header(&self) -> Option<Vec<String>> {
        self.header_slot.get_lines().map(|lines| lines.to_vec())
    }

    fn slot_effects_to_events(
        frame: &'static str,
        effects: Vec<crate::lib::extension_frame::FrameEffect>,
    ) -> Vec<HostEvent> {
        let mut events = Vec::new();
        for effect in effects {
            match effect {
                crate::lib::extension_frame::FrameEffect::Lines(lines) => {
                    if frame == "footer" {
                        events.push(HostEvent::Footer { lines });
                    } else {
                        events.push(HostEvent::Header { lines });
                    }
                }
                crate::lib::extension_frame::FrameEffect::Error {
                    extension_path,
                    event,
                    error,
                } => {
                    events.push(HostEvent::Error {
                        extension_path,
                        event,
                        error,
                    });
                }
                crate::lib::extension_frame::FrameEffect::RequestRender => {
                    events.push(HostEvent::RequestRender);
                }
            }
        }
        events
    }

    /// `setFooter`/`setHeader`: a component torn down by a reload must not set another as
    /// it goes, as with widgets.
    pub fn set_footer(&mut self, outcome: Option<FrameOutcome>) -> Vec<HostEvent> {
        self.set_extension_frame("footer", outcome)
    }

    pub fn set_header(&mut self, outcome: Option<FrameOutcome>) -> Vec<HostEvent> {
        self.set_extension_frame("header", outcome)
    }

    fn set_extension_frame(
        &mut self,
        frame: &'static str,
        outcome: Option<FrameOutcome>,
    ) -> Vec<HostEvent> {
        if !self.options.alive || self.frames_disposed || self.frames_resetting {
            return Vec::new();
        }
        let effects = if frame == "footer" {
            self.footer_slot.set(outcome)
        } else {
            self.header_slot.set(outcome)
        };
        Self::slot_effects_to_events(frame, effects)
    }

    /// The footer and header as a page that just opened its stream must show them. Both,
    /// always, `None` for none: the page may hold one this wrapper never had, or one
    /// removed while it was away.
    pub fn extension_frame_events(&self) -> [HostEvent; 2] {
        [
            HostEvent::Footer {
                lines: self.get_extension_footer(),
            },
            HostEvent::Header {
                lines: self.get_extension_header(),
            },
        ]
    }

    /// pi's TUI draws its whole screen whenever anything changes; here they are drawn again
    /// shortly after each session event, and the page hears only of changed lines.
    pub fn schedule_extension_frame_render(&mut self) -> bool {
        if self.frame_render_scheduled || self.frames_disposed {
            return false;
        }
        if !self.footer_slot.active() && !self.header_slot.active() {
            return false;
        }
        self.frame_render_scheduled = true;
        true
    }

    /// The timer fired: draw both frames again.
    pub fn run_extension_frame_render(&mut self) -> Vec<HostEvent> {
        self.frame_render_scheduled = false;
        if !self.options.alive || self.frames_disposed {
            return Vec::new();
        }
        let mut events = Self::slot_effects_to_events("footer", self.footer_slot.render());
        events.extend(Self::slot_effects_to_events(
            "header",
            self.header_slot.render(),
        ));
        events
    }

    /// The page's footer holds `columns` terminal cells: the footer renders again to fit,
    /// as pi's does when its terminal is resized. The header keeps 92.
    pub fn resize_extension_footer(&mut self, columns: Option<f64>) -> Vec<HostEvent> {
        let Some(columns) = columns else {
            return Vec::new();
        };
        if self.frames_disposed {
            return Vec::new();
        }
        Self::slot_effects_to_events("footer", self.footer_slot.resize(columns))
    }

    /// A reload: the extensions start over and set their footer and header again.
    pub fn reset_extension_frames(&mut self) -> Vec<HostEvent> {
        self.frames_resetting = true;
        let mut events = Self::slot_effects_to_events("footer", self.footer_slot.set(None));
        events.extend(Self::slot_effects_to_events(
            "header",
            self.header_slot.set(None),
        ));
        self.branch_change_callbacks = 0;
        self.frames_resetting = false;
        events
    }

    /// The session is closing: nothing is drawn again and no page is told.
    pub fn dispose_extension_frames(&mut self) {
        self.frames_disposed = true;
        self.frame_render_scheduled = false;
        self.footer_slot.dispose();
        self.header_slot.dispose();
        self.branch_change_callbacks = 0;
    }

    /// The statuses are the live map: a custom footer is where they show, since it replaces
    /// the footer that printed them.
    pub fn footer_data(&mut self) -> FooterDataSnapshot {
        self.start_git_branch_source();
        FooterDataSnapshot {
            statuses: self.extension_statuses.clone(),
            provider_count: self.options.available_provider_count.unwrap_or(0),
            branch: None,
        }
    }

    /// Started with the first footer, before its factory runs, so the branch reads at once.
    pub fn start_git_branch_source(&mut self) {
        if self.git_branch_source_started {
            return;
        }
        self.git_branch_source_started = true;
        if self.branch_source_load.ready() {
            return;
        }
        // Only a wrapper made outside `startRpcSession()` gets here: its first footer is
        // drawn without a branch, and hears of it like a change once the SDK's class is read.
    }

    /// `prepareGitBranchSource()` finished: attach, and report the branch as changed.
    pub fn git_branch_source_loaded(
        &mut self,
        load: crate::lib::extension_frame::GitBranchSourceLoad,
    ) {
        self.branch_source_load = load;
        if load.can_create() && !self.frames_disposed {
            self.git_branch_changed();
        }
    }

    /// Every footer's listener hears of the branch, and the frames are drawn again.
    pub fn git_branch_changed(&mut self) -> usize {
        let callbacks = self.branch_change_callbacks;
        self.schedule_extension_frame_render();
        callbacks
    }

    pub fn on_branch_change(&mut self) {
        self.branch_change_callbacks += 1;
    }

    pub fn off_branch_change(&mut self) {
        self.branch_change_callbacks = self.branch_change_callbacks.saturating_sub(1);
    }
}

// ---------------------------------------------------------------------------
// Widgets
// ---------------------------------------------------------------------------

impl ExtensionUiHost {
    fn widget_generation(&self, key: &str) -> u64 {
        self.extension_widget_generations
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, generation)| *generation)
            .unwrap_or(0)
    }

    fn next_extension_widget_generation(&mut self, key: &str) -> u64 {
        let generation = self.widget_generation(key) + 1;
        match self
            .extension_widget_generations
            .iter_mut()
            .find(|(name, _)| name == key)
        {
            Some((_, current)) => *current = generation,
            None => self
                .extension_widget_generations
                .push((key.to_string(), generation)),
        }
        generation
    }

    fn widget_request(
        &mut self,
        key: &str,
        lines: Option<Vec<String>>,
        placement: Option<&'static str>,
    ) -> HostEvent {
        let id = self.next_id();
        HostEvent::Request(UiRequest::SetWidget {
            id,
            widget_key: key.to_string(),
            widget_lines: lines,
            widget_placement: placement,
        })
    }

    /// `clearExtensionWidget()`: the widget and its component go, and the page is told.
    fn clear_extension_widget(&mut self, key: &str, emit_clear: bool) -> (u64, Vec<HostEvent>) {
        let generation = self.next_extension_widget_generation(key);
        let mut events = Vec::new();
        let active = self
            .active_extension_widgets
            .iter()
            .position(|widget| widget.key == key)
            .map(|at| self.active_extension_widgets.remove(at));
        self.extension_widgets.retain(|widget| widget.key != key);
        if let Some(mut active) = active {
            active.component.dispose();
        }
        if self.widget_generation(key) != generation {
            return (generation, events);
        }
        if emit_clear {
            events.push(self.widget_request(key, None, None));
        }
        (generation, events)
    }

    pub fn clear_extension_widgets(&mut self, emit_clear: bool) -> Vec<HostEvent> {
        let mut keys: Vec<String> = self
            .extension_widgets
            .iter()
            .map(|widget| widget.key.clone())
            .collect();
        for widget in &self.active_extension_widgets {
            if !keys.contains(&widget.key) {
                keys.push(widget.key.clone());
            }
        }
        let mut events = Vec::new();
        for key in keys {
            events.extend(self.clear_extension_widget(&key, emit_clear).1);
        }
        events
    }

    /// A reload: the widgets start over, and the next `session_start` repopulates the plain
    /// ones.
    pub fn reset_extension_widgets_for_reload(&mut self) -> Vec<HostEvent> {
        self.extension_widgets_resetting = true;
        let mut events = Vec::new();
        let keys: Vec<String> = self
            .active_extension_widgets
            .iter()
            .map(|widget| widget.key.clone())
            .collect();
        for key in keys {
            events.extend(self.clear_extension_widget(&key, true).1);
        }
        self.extension_widgets.clear();
        self.extension_widgets_resetting = false;
        events
    }

    fn widget_error(&mut self, key: &str, error: String) -> HostEvent {
        HostEvent::Error {
            extension_path: format!("extension-widget:{key}"),
            event: "setWidget",
            error,
        }
    }

    /// `failExtensionWidget()`: the component goes, the page is told to clear the widget it
    /// still shows, and the failure is reported.
    fn fail_extension_widget(
        &mut self,
        key: &str,
        generation: u64,
        error: String,
        clear_emitted: bool,
        component: Option<Box<dyn WidgetComponent>>,
    ) -> Vec<HostEvent> {
        let mut events = Vec::new();
        if self.widget_generation(key) != generation {
            if let Some(mut component) = component {
                component.dispose();
            }
            return events;
        }
        let mut should_emit_clear = !clear_emitted;
        let active = self
            .active_extension_widgets
            .iter()
            .position(|widget| widget.key == key)
            .map(|at| self.active_extension_widgets.remove(at));
        match active {
            Some(mut active) if active.generation == generation => {
                should_emit_clear = active.rendered || !active.clear_emitted;
                active.component.dispose();
            }
            _ => {
                if let Some(mut component) = component {
                    component.dispose();
                }
            }
        }
        if self.widget_generation(key) != generation {
            events.push(self.widget_error(key, error));
            return events;
        }
        self.extension_widgets.retain(|widget| widget.key != key);
        if should_emit_clear {
            events.push(self.widget_request(key, None, None));
        }
        events.push(self.widget_error(key, error));
        events
    }

    /// `renderExtensionWidget()`: renders at pi's default width and reports the lines.
    pub fn render_extension_widget(&mut self, key: &str) -> Vec<HostEvent> {
        let Some(index) = self
            .active_extension_widgets
            .iter()
            .position(|widget| widget.key == key)
        else {
            return Vec::new();
        };
        let generation = self.active_extension_widgets[index].generation;
        if self.widget_generation(key) != generation {
            return Vec::new();
        }
        let placement = self.active_extension_widgets[index].placement;
        let clear_emitted = self.active_extension_widgets[index].clear_emitted;
        let rendered = self.active_extension_widgets[index]
            .component
            .render(DEFAULT_CUSTOM_UI_COLUMNS);
        let lines = match rendered {
            Ok(lines) => lines,
            Err(error) => {
                return self.fail_extension_widget(key, generation, error, clear_emitted, None)
            }
        };
        if self.widget_generation(key) != generation {
            return Vec::new();
        }
        self.extension_widgets.retain(|widget| widget.key != key);
        self.extension_widgets
            .push(crate::lib::extension_widgets::ExtensionWidgetItem {
                key: key.to_string(),
                lines: lines.clone(),
                placement: if placement == "belowEditor" {
                    crate::lib::extension_widgets::WidgetPlacement::BelowEditor
                } else {
                    crate::lib::extension_widgets::WidgetPlacement::AboveEditor
                },
            });
        if let Some(active) = self
            .active_extension_widgets
            .iter_mut()
            .find(|widget| widget.key == key)
        {
            active.rendered = true;
        }
        vec![self.widget_request(key, Some(lines), Some(placement))]
    }

    fn set_extension_widget_factory(
        &mut self,
        key: &str,
        outcome: WidgetOutcome,
        placement: Option<crate::lib::extension_widgets::WidgetPlacement>,
    ) -> Vec<HostEvent> {
        let had_previous = self
            .extension_widgets
            .iter()
            .any(|widget| widget.key == key)
            || self
                .active_extension_widgets
                .iter()
                .any(|widget| widget.key == key);
        let (generation, mut events) = self.clear_extension_widget(key, had_previous);
        if self.widget_generation(key) != generation {
            return events;
        }
        match outcome {
            Err(error) => {
                events.extend(self.fail_extension_widget(
                    key,
                    generation,
                    error,
                    had_previous,
                    None,
                ));
                events
            }
            Ok(None) => {
                events.extend(self.fail_extension_widget(
                    key,
                    generation,
                    WIDGET_FACTORY_ERROR.to_string(),
                    had_previous,
                    None,
                ));
                events
            }
            Ok(Some(component)) => {
                let placement = placement
                    .unwrap_or(crate::lib::extension_widgets::WidgetPlacement::AboveEditor)
                    .as_str();
                self.active_extension_widgets.push(ActiveExtensionWidget {
                    key: key.to_string(),
                    component,
                    placement,
                    generation,
                    clear_emitted: had_previous,
                    rendered: false,
                });
                events.extend(self.render_extension_widget(key));
                events
            }
        }
    }

    /// `ctx.ui.setWidget(key, content, options)`: a factory, a `string[]`, or `undefined`.
    pub fn set_extension_widget(
        &mut self,
        key: &str,
        content: WidgetContent,
        placement: Option<crate::lib::extension_widgets::WidgetPlacement>,
    ) -> Vec<HostEvent> {
        if !self.options.alive || self.extension_widgets_resetting {
            return Vec::new();
        }
        match content {
            WidgetContent::Factory(outcome) => {
                self.set_extension_widget_factory(key, outcome, placement)
            }
            WidgetContent::Invalid => Vec::new(),
            WidgetContent::Clear => self.clear_extension_widget(key, true).1,
            WidgetContent::Lines(lines) => {
                let had_active = self
                    .active_extension_widgets
                    .iter()
                    .any(|widget| widget.key == key);
                let (generation, mut events) = if had_active {
                    self.clear_extension_widget(key, true)
                } else {
                    (self.next_extension_widget_generation(key), Vec::new())
                };
                if self.widget_generation(key) != generation {
                    return events;
                }
                self.extension_widgets.retain(|widget| widget.key != key);
                self.extension_widgets
                    .push(crate::lib::extension_widgets::ExtensionWidgetItem {
                        key: key.to_string(),
                        lines: lines.clone(),
                        placement: placement
                            .unwrap_or(crate::lib::extension_widgets::WidgetPlacement::AboveEditor),
                    });
                events.push(self.widget_request(key, Some(lines), placement.map(|p| p.as_str())));
                events
            }
        }
    }
}

/// What pi's TUI hands a footer besides `tui` and `theme`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FooterDataSnapshot {
    pub branch: Option<String>,
    pub statuses: Vec<(String, String)>,
    pub provider_count: usize,
}

/// `CustomUiValue`: what `ctx.ui.custom()` resolves to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CustomUiValue {
    Undefined,
    Value(String),
}

/// The custom-request options the host reads: the overlay width and pi's `blocked`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CustomUiOptions {
    pub overlay_width: Option<f64>,
    pub blocked: Option<CustomUiBlocked>,
}

/// A footer or header factory's outcome: it threw, or returned the component.
pub type FrameOutcome =
    Result<Option<Box<dyn crate::lib::extension_frame::FrameComponent>>, String>;

// ---------------------------------------------------------------------------
// Custom UIs and the web cards that answer them (ADR 0008)
// ---------------------------------------------------------------------------

impl ExtensionUiHost {
    /// The start of `ctx.ui.custom()`: the id the factory's claim belongs to. `None` when
    /// the session cannot show it (closed, or Stop already rejected it).
    pub fn begin_custom_ui(&mut self) -> Result<String, HostError> {
        if !self.options.alive {
            return Err(HostError::Closed);
        }
        if self.stopped {
            return Err(HostError::Stopped(
                self.stop_reason.clone().unwrap_or_default(),
            ));
        }
        let id = self.next_id();
        self.claiming_custom_ui_id = Some(id.clone());
        Ok(id)
    }

    /// The factory ran: the component mounts, or the request settles without one.
    pub fn finish_custom_ui(
        &mut self,
        id: &str,
        outcome: CustomUiOutcome,
        options: &CustomUiOptions,
        command_scope_present: bool,
    ) -> Vec<HostEvent> {
        self.claiming_custom_ui_id = None;
        let mut events = Vec::new();
        let component = match outcome {
            Ok(Some(component)) => component,
            Err(error) => {
                events.push(HostEvent::Error {
                    extension_path: format!("custom-ui:{id}"),
                    event: "custom_ui",
                    error,
                });
                events.push(HostEvent::CustomResolved {
                    id: id.to_string(),
                    value: CustomUiValue::Undefined,
                });
                return events;
            }
            Ok(None) => {
                events.push(HostEvent::CustomResolved {
                    id: id.to_string(),
                    value: CustomUiValue::Undefined,
                });
                return events;
            }
        };
        // A command's card placed in the panel stays open beside the chat: the command's
        // prompt is handed back, and Stop, which stops a run, leaves it.
        let in_panel = matches!(
            self.claimed_custom_uis
                .iter()
                .find(|(key, _)| key == id)
                .map(|(_, claim)| claim),
            Some(CustomUiClaim::Card {
                placement: WebCardPlacement::Panel,
                ..
            })
        );
        self.active_custom_uis.push((
            id.to_string(),
            ActiveCustomUi {
                component,
                width: get_custom_ui_width(options.overlay_width),
                page_columns: None,
                settled: false,
                in_panel,
                blocked_message: custom_ui_blocked_message(options.blocked.as_ref()),
            },
        ));
        events.extend(self.emit_custom_ui_render(id));
        if in_panel && command_scope_present {
            events.push(HostEvent::ReleaseCommandScope);
        }
        events
    }

    fn custom_ui(&self, id: &str) -> Option<&ActiveCustomUi> {
        self.active_custom_uis
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, custom)| custom)
    }

    /// `emitCustomUiRender()`: the component's lines, plus the card answering the request.
    /// A claimed request still renders: its lines are the page's fallback when the card
    /// fails.
    pub fn emit_custom_ui_render(&mut self, id: &str) -> Vec<HostEvent> {
        let Some(index) = self.active_custom_uis.iter().position(|(key, _)| key == id) else {
            return Vec::new();
        };
        let custom = &self.active_custom_uis[index].1;
        let width = custom_ui_render_width(custom.width, custom.page_columns);
        let lines = match self.active_custom_uis[index].1.component.render(width) {
            Ok(lines) => lines,
            Err(error) => vec![format!("{CUSTOM_UI_RENDER_FAILED_PREFIX}{error}")],
        };
        let web_card = self
            .claimed_custom_uis
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, claim)| self.web_card_for_request(claim.clone()));
        let request = UiRequest::Custom {
            id: id.to_string(),
            lines,
            closed: false,
            web_card,
        };
        self.pending_ui_requests.retain(|(key, _)| key != id);
        self.pending_ui_requests
            .push((id.to_string(), request.clone()));
        vec![HostEvent::Request(request)]
    }

    /// What the page learns of a request's card: the tool call it belongs to, or a command
    /// card's placement and the JSON its `props()` returned.
    fn web_card_for_request(&self, claim: CustomUiClaim) -> WebCardOnRequest {
        match claim {
            CustomUiClaim::ToolCall { tool_call_id } => WebCardOnRequest::ToolCall { tool_call_id },
            CustomUiClaim::Card {
                placement,
                props_json,
                ..
            } => WebCardOnRequest::Card {
                placement,
                props: props_json,
            },
        }
    }

    /// `pi-web/v1/claim-ui` from inside a custom factory: the request being opened is
    /// answered by a card. pi's bus delivers synchronously, so the factory pi-web is
    /// calling right now is the one that sent it.
    ///
    /// A tool call's claim is honoured if that call's tool has a card here (`tool_has_card`);
    /// a command's names its module, read from that command's extension folder
    /// (`command_module`), so it is honoured only inside a command handler of this session.
    pub fn claim_custom_ui_for_web_card(
        &mut self,
        claim: WebCardClaim,
        tool_has_card: Option<bool>,
        command_module: Option<WebCardModuleRef>,
    ) -> bool {
        let Some(id) = self.claiming_custom_ui_id.clone() else {
            return false;
        };
        match claim {
            WebCardClaim::ToolCall { tool_call_id } => {
                if tool_has_card != Some(true) {
                    return false;
                }
                self.claimed_custom_uis.retain(|(key, _)| *key != id);
                self.claimed_custom_uis
                    .push((id, CustomUiClaim::ToolCall { tool_call_id }));
                true
            }
            WebCardClaim::Command {
                placement,
                props_json,
                on_message,
                ..
            } => {
                let Some(card) = command_module else {
                    return false;
                };
                // Props that are not JSON within 64 KiB leave the card with the last ones it
                // had.
                let props_json = props_json.filter(|json| json.len() <= WEB_CARD_MAX_MESSAGE_CHARS);
                self.claimed_custom_uis.retain(|(key, _)| *key != id);
                self.claimed_custom_uis.push((
                    id,
                    CustomUiClaim::Card {
                        card,
                        placement,
                        on_message,
                        props_json,
                    },
                ));
                true
            }
        }
    }

    /// The module of the card a command's open custom request named, for the page to load.
    pub fn get_custom_ui_card_module(&self, id: &str) -> Option<WebCardModuleRef> {
        match self
            .claimed_custom_uis
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, claim)| claim)
        {
            Some(CustomUiClaim::Card { card, .. }) if self.custom_ui(id).is_some() => {
                Some(card.clone())
            }
            _ => None,
        }
    }

    /// A command card's `send(message)`: the extension's `onMessage` gets it, as its
    /// component's `handleInput` gets a key, and the card is drawn again from its props.
    ///
    /// TODO(untranslated): `claim.onMessage(JSON.parse(json))` — the call is reported as
    /// `WebCardMessage` for the integration to make; a failure comes back through
    /// `web_card_message_error`.
    pub fn send_web_card_message(
        &mut self,
        id: &str,
        message_json: Option<String>,
    ) -> Vec<HostEvent> {
        let claim = self
            .claimed_custom_uis
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, claim)| claim.clone());
        let Some(CustomUiClaim::Card {
            on_message: true, ..
        }) = claim
        else {
            return Vec::new();
        };
        let Some(json) = message_json else {
            return Vec::new();
        };
        if json.len() > WEB_CARD_MAX_MESSAGE_CHARS || self.custom_ui(id).is_none() {
            return Vec::new();
        }
        let mut events = vec![HostEvent::WebCardMessage {
            id: id.to_string(),
            message: json,
        }];
        events.extend(self.emit_custom_ui_render(id));
        events
    }

    /// The `onMessage` failure `sendWebCardMessage` reports.
    pub fn web_card_message_error(&mut self, id: &str, error: String) -> HostEvent {
        HostEvent::Error {
            extension_path: format!("custom-ui:{id}"),
            event: "web_card_message",
            error,
        }
    }

    /// A card's `done(value)`: only a claimed request that is still open takes it.
    pub fn settle_claimed_custom_ui(&mut self, id: &str, value: CustomUiValue) -> Vec<HostEvent> {
        if !self.claimed_custom_uis.iter().any(|(key, _)| key == id) || self.custom_ui(id).is_none()
        {
            return Vec::new();
        }
        self.close_custom_ui(id, value)
    }

    pub fn close_custom_ui(&mut self, id: &str, value: CustomUiValue) -> Vec<HostEvent> {
        let Some(index) = self.active_custom_uis.iter().position(|(key, _)| key == id) else {
            return Vec::new();
        };
        if self.active_custom_uis[index].1.settled {
            return Vec::new();
        }
        self.active_custom_uis[index].1.settled = true;
        let mut custom = self.active_custom_uis.remove(index).1;
        self.pending_ui_requests.retain(|(key, _)| key != id);
        self.claimed_custom_uis.retain(|(key, _)| key != id);
        custom.component.dispose();
        vec![
            HostEvent::Request(UiRequest::Custom {
                id: id.to_string(),
                lines: Vec::new(),
                closed: true,
                web_card: None,
            }),
            HostEvent::CustomResolved {
                id: id.to_string(),
                value,
            },
        ]
    }

    /// A key from the page: the component handles it, and is drawn again if it is still open.
    pub fn handle_extension_ui_input(&mut self, id: &str, data: &str) -> Vec<HostEvent> {
        let Some(index) = self.active_custom_uis.iter().position(|(key, _)| key == id) else {
            return Vec::new();
        };
        match self.active_custom_uis[index].1.component.handle_input(data) {
            Ok(()) => {
                if self.custom_ui(id).is_some() {
                    self.emit_custom_ui_render(id)
                } else {
                    Vec::new()
                }
            }
            Err(error) => {
                let mut events = self.close_custom_ui(id, CustomUiValue::Undefined);
                events.push(HostEvent::Error {
                    extension_path: format!("custom-ui:{id}"),
                    event: "custom_ui_input",
                    error,
                });
                events
            }
        }
    }

    /// The page's panel holds `columns` terminal cells: an open custom UI renders again to
    /// fit, as pi's TUI renders again when its terminal is resized.
    pub fn resize_custom_ui(&mut self, id: &str, columns: Option<f64>) -> Vec<HostEvent> {
        let Some(columns) = columns.filter(|columns| columns.is_finite()) else {
            return Vec::new();
        };
        let Some(index) = self.active_custom_uis.iter().position(|(key, _)| key == id) else {
            return Vec::new();
        };
        if self.active_custom_uis[index].1.settled {
            return Vec::new();
        }
        let page_columns = (columns.floor() as i64)
            .clamp(MIN_CUSTOM_UI_COLUMNS as i64, MAX_CUSTOM_UI_COLUMNS as i64)
            as usize;
        let custom = &mut self.active_custom_uis[index].1;
        if custom.page_columns == Some(page_columns) {
            return Vec::new();
        }
        let before = custom_ui_render_width(custom.width, custom.page_columns);
        custom.page_columns = Some(page_columns);
        if custom_ui_render_width(custom.width, custom.page_columns) != before {
            return self.emit_custom_ui_render(id);
        }
        Vec::new()
    }

    /// `rememberCwdWebCards()`: the session's cards are kept for its folder. The listing is
    /// the integration's (`resolveWebCards`); a failure is logged, not thrown.
    pub fn remember_cwd_web_cards(&mut self, listing: Result<usize, String>) -> Option<String> {
        if !self.options.remember_web_cards || !self.options.alive {
            return None;
        }
        match listing {
            Ok(_) => None,
            Err(error) => {
                let line = format!(
                    "[pi-web] session {}: could not list web cards: {error}",
                    self.options.session_id
                );
                self.card_remember_errors.push(line.clone());
                Some(line)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Dialogs
// ---------------------------------------------------------------------------

impl ExtensionUiHost {
    /// `requestExtensionUi()`: registers the request and reports it. `Ok((None, []))` is
    /// the caller's own signal, already aborted: pi resolves the default at once.
    pub fn request_extension_ui(
        &mut self,
        request: UiRequest,
        timeout: Option<f64>,
        signal_aborted: bool,
        now: u64,
    ) -> Result<(Option<String>, Vec<HostEvent>), HostError> {
        if signal_aborted {
            return Ok((None, Vec::new()));
        }
        if !self.options.alive {
            return Err(HostError::Closed);
        }
        if self.stopped {
            return Err(HostError::Stopped(
                self.stop_reason.clone().unwrap_or_default(),
            ));
        }
        let method = request.method();
        let timeout_ms = dialog_timeout_ms(timeout);
        let deadline = now + timeout_ms.unwrap_or(0);
        let id = self.next_id();
        let request = with_dialog_timing(request, timeout_ms, deadline);
        self.pending_ui_requests.push((id.clone(), request.clone()));
        self.pending_ui_responses.push((id.clone(), method));
        Ok((Some(id), vec![HostEvent::Request(request)]))
    }

    /// The deadline's delay to arm, for the request `id`.
    pub fn dialog_delay(&self, deadline: u64, now: u64) -> u64 {
        dialog_timer_delay_ms(deadline, now)
    }

    fn cancel_pending(&mut self, id: &str) {
        self.pending_ui_requests.retain(|(key, _)| key != id);
        self.pending_ui_responses.retain(|(key, _)| key != id);
    }

    /// The timeout fired, or the answer was cancelled: the dialog resolves its default.
    pub fn settle_pending(&mut self, id: &str) -> Option<UiValue> {
        let method = self
            .pending_ui_responses
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, method)| *method)?;
        self.cancel_pending(id);
        Some(default_dialog_value(method))
    }

    /// Stop: every dialog shown under the current signal is rejected with `reason`.
    pub fn stop_extension_ui(&mut self, reason: &str) {
        self.stopped = true;
        self.stop_reason = Some(reason.to_string());
    }

    /// The Stop signal extension dialogs answer to, renewed when an earlier Stop left it
    /// aborted (Stop rejects every dialog shown under it). Returns whether it was renewed.
    pub fn renew_extension_ui_stop(&mut self) -> bool {
        if self.stopped {
            self.stopped = false;
            self.stop_reason = None;
            return true;
        }
        false
    }
}

/// Adds `timeout`/`expiresAt` to a request, as `requestExtensionUi` spreads them in.
pub fn with_dialog_timing(request: UiRequest, timeout: Option<u64>, expires_at: u64) -> UiRequest {
    match request {
        UiRequest::Select {
            id, title, options, ..
        } => UiRequest::Select {
            id,
            title,
            options,
            timeout,
            expires_at: timeout.map(|_| expires_at),
        },
        UiRequest::Confirm {
            id, title, message, ..
        } => UiRequest::Confirm {
            id,
            title,
            message,
            timeout,
            expires_at: timeout.map(|_| expires_at),
        },
        UiRequest::Input {
            id,
            title,
            placeholder,
            ..
        } => UiRequest::Input {
            id,
            title,
            placeholder,
            timeout,
            expires_at: timeout.map(|_| expires_at),
        },
        UiRequest::Editor {
            id, title, prefill, ..
        } => UiRequest::Editor {
            id,
            title,
            prefill,
            timeout,
            expires_at: timeout.map(|_| expires_at),
        },
        other => other,
    }
}

// ---------------------------------------------------------------------------
// The telling methods of `createExtensionUiContext()`
// ---------------------------------------------------------------------------

impl ExtensionUiHost {
    pub fn notify(&mut self, message: &str, notify_type: Option<&str>) -> HostEvent {
        let id = self.next_id();
        HostEvent::Request(UiRequest::Notify {
            id,
            message: message.to_string(),
            notify_type: notify_type.map(|value| value.to_string()),
        })
    }

    /// `ctx.ui.setStatus(key, text)`: `undefined` removes the status.
    pub fn set_status(&mut self, key: &str, text: Option<String>) -> Vec<HostEvent> {
        match &text {
            None => self.extension_statuses.retain(|(name, _)| name != key),
            Some(text) => match self
                .extension_statuses
                .iter_mut()
                .find(|(name, _)| name == key)
            {
                Some((_, current)) => *current = text.clone(),
                None => self
                    .extension_statuses
                    .push((key.to_string(), text.clone())),
            },
        }
        let id = self.next_id();
        let events = vec![HostEvent::Request(UiRequest::SetStatus {
            id,
            status_key: key.to_string(),
            status_text: text,
        })];
        // A custom footer prints the statuses, so it is drawn again.
        self.schedule_extension_frame_render();
        events
    }

    pub fn set_editor_text(&mut self, text: &str) -> HostEvent {
        let id = self.next_id();
        HostEvent::Request(UiRequest::SetEditorText {
            id,
            text: text.to_string(),
        })
    }

    /// pi's RPC mode has no paste and sends `set_editor_text`; its TUI inserts at the caret.
    /// The page is the TUI's editor here, so it gets an event of its own.
    pub fn paste_to_editor(&self, text: &str) -> HostEvent {
        HostEvent::EditorPaste {
            text: text.to_string(),
        }
    }

    /// `ctx.ui.setTheme()`.
    pub fn set_theme(&self) -> Result<(), &'static str> {
        Err(THEME_SWITCH_ERROR)
    }

    /// The methods that do nothing here, as documented in the source.
    pub const NO_OPS: [&'static str; 12] = [
        "setWorkingMessage",
        "setWorkingVisible",
        "setWorkingIndicator",
        "setHiddenThinkingLabel",
        "setTitle",
        "addAutocompleteProvider",
        "setEditorComponent",
        "setToolsExpanded",
        "onTerminalInput",
        "getAllThemes",
        "getTheme",
        "getEditorText",
    ];
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::extension_frame::FrameComponent;
    use crate::lib::extension_widgets::{ExtensionWidgetItem, WidgetPlacement};

    struct TestCustom {
        lines: Vec<String>,
        render_error: Option<String>,
        input_error: Option<String>,
        inputs: Vec<String>,
        disposed: usize,
    }

    impl TestCustom {
        fn new(lines: &[&str]) -> Self {
            Self {
                lines: lines.iter().map(|line| line.to_string()).collect(),
                render_error: None,
                input_error: None,
                inputs: Vec::new(),
                disposed: 0,
            }
        }
    }

    impl CustomUiComponent for TestCustom {
        fn render(&mut self, _width: usize) -> Result<Vec<String>, String> {
            match &self.render_error {
                Some(error) => Err(error.clone()),
                None => Ok(self.lines.clone()),
            }
        }

        fn handle_input(&mut self, data: &str) -> Result<(), String> {
            self.inputs.push(data.to_string());
            match &self.input_error {
                Some(error) => Err(error.clone()),
                None => Ok(()),
            }
        }

        fn dispose(&mut self) {
            self.disposed += 1;
        }
    }

    struct TestWidget {
        lines: Vec<String>,
        render_error: Option<String>,
        disposed: usize,
    }

    impl TestWidget {
        fn new(lines: &[&str]) -> Self {
            Self {
                lines: lines.iter().map(|line| line.to_string()).collect(),
                render_error: None,
                disposed: 0,
            }
        }
    }

    impl WidgetComponent for TestWidget {
        fn render(&mut self, _width: usize) -> Result<Vec<String>, String> {
            match &self.render_error {
                Some(error) => Err(error.clone()),
                None => Ok(self.lines.clone()),
            }
        }

        fn dispose(&mut self) {
            self.disposed += 1;
        }
    }

    struct TestFrame {
        lines: Vec<String>,
    }

    impl FrameComponent for TestFrame {
        fn render(&mut self, _width: usize) -> Result<Vec<String>, String> {
            Ok(self.lines.clone())
        }
    }

    fn host() -> ExtensionUiHost {
        ExtensionUiHost::new(ExtensionUiHostOptions {
            session_id: "s1".to_string(),
            cwd: "/repo".to_string(),
            alive: true,
            available_provider_count: Some(3),
            remember_web_cards: true,
        })
    }

    fn select_request() -> UiRequest {
        UiRequest::Select {
            id: String::new(),
            title: "Pick a model".to_string(),
            options: vec!["a".to_string(), "b".to_string()],
            timeout: None,
            expires_at: None,
        }
    }

    fn custom_component() -> CustomUiOutcome {
        Ok(Some(Box::new(TestCustom::new(&["one", "two"]))))
    }

    #[test]
    fn the_limits_match_the_source() {
        assert_eq!(MAX_TIMER_MS, 2_147_483_647);
        assert_eq!(EXTENSION_FRAME_RENDER_DELAY_MS, 100);
        assert_eq!(DEFAULT_CUSTOM_UI_COLUMNS, 92);
        assert_eq!(MIN_CUSTOM_UI_COLUMNS, 20);
        assert_eq!(MAX_CUSTOM_UI_COLUMNS, 140);
        assert_eq!(WEB_CARD_MAX_MESSAGE_CHARS, 65_536);
        assert_eq!(
            CLOSED_SESSION_UI_ERROR,
            "The session has closed; no dialog can be shown"
        );
        assert_eq!(
            THEME_SWITCH_ERROR,
            "Theme switching is not supported in Pi Web extension UI yet"
        );
        assert_eq!(UiMethod::Custom.as_str(), "custom");
        assert!(UiMethod::Editor.blocking());
        assert!(!UiMethod::SetWidget.blocking());
        assert_eq!(WebCardPlacement::Panel.as_str(), "panel");
    }

    #[test]
    fn a_program_status_shows_one_trimmed_line() {
        assert_eq!(first_line("a\nb"), "a");
        assert_eq!(first_line("  a  \n b"), "a");
        assert_eq!(first_line(""), "");
        assert_eq!(first_line("only"), "only");
    }

    #[test]
    fn the_blocked_message_is_the_title_or_the_custom_ui_option() {
        let mut host = host();
        let request = select_request();
        let (_, _) = host
            .request_extension_ui(request.clone(), None, false, 0)
            .unwrap();
        let mut titled = request.clone();
        if let UiRequest::Select { title, .. } = &mut titled {
            *title = "Ask\nsecond".to_string();
        }
        assert_eq!(host.blocked_message(&titled), Some("Ask".to_string()));

        let id = host.begin_custom_ui().unwrap();
        host.finish_custom_ui(
            &id,
            custom_component(),
            &CustomUiOptions {
                overlay_width: None,
                blocked: Some(CustomUiBlocked {
                    message: Some("Waiting for you\nplease".to_string()),
                }),
            },
            false,
        );
        let custom = UiRequest::Custom {
            id: id.clone(),
            lines: Vec::new(),
            closed: false,
            web_card: None,
        };
        assert_eq!(
            host.blocked_message(&custom),
            Some("Waiting for you".to_string())
        );
        // A custom UI the extension did not mark `blocked` is never reported.
        let unmarked = host.begin_custom_ui().unwrap();
        host.finish_custom_ui(
            &unmarked,
            custom_component(),
            &CustomUiOptions::default(),
            false,
        );
        let unmarked_request = UiRequest::Custom {
            id: unmarked,
            lines: Vec::new(),
            closed: false,
            web_card: None,
        };
        assert_eq!(host.blocked_message(&unmarked_request), None);
        assert!(id.starts_with("ui-"));
    }

    #[test]
    fn the_blocked_option_reads_its_message() {
        assert_eq!(custom_ui_blocked_message(None), None);
        assert_eq!(
            custom_ui_blocked_message(Some(&CustomUiBlocked { message: None })),
            Some(String::new())
        );
        assert_eq!(
            custom_ui_blocked_message(Some(&CustomUiBlocked {
                message: Some("go on".to_string())
            })),
            Some("go on".to_string())
        );
    }

    #[test]
    fn only_a_positive_finite_timeout_is_a_deadline() {
        assert_eq!(dialog_timeout_ms(None), None);
        assert_eq!(dialog_timeout_ms(Some(0.0)), None);
        assert_eq!(dialog_timeout_ms(Some(-5.0)), None);
        assert_eq!(dialog_timeout_ms(Some(f64::INFINITY)), None);
        assert_eq!(dialog_timeout_ms(Some(f64::NAN)), None);
        assert_eq!(dialog_timeout_ms(Some(1.5)), Some(1));
        assert_eq!(dialog_timeout_ms(Some(5_000.0)), Some(5_000));
    }

    #[test]
    fn a_long_deadline_is_waited_in_steps() {
        assert_eq!(dialog_timer_delay_ms(1_000, 400), 600);
        assert_eq!(dialog_timer_delay_ms(400, 1_000), 0);
        assert_eq!(dialog_timer_delay_ms(MAX_TIMER_MS + 10, 0), MAX_TIMER_MS);
        assert_eq!(dialog_timer_delay_ms(MAX_TIMER_MS, 0), MAX_TIMER_MS);
    }

    #[test]
    fn the_overlay_width_is_clamped_to_the_terminal() {
        assert_eq!(get_custom_ui_width(None), 92);
        assert_eq!(get_custom_ui_width(Some(f64::NAN)), 92);
        assert_eq!(get_custom_ui_width(Some(10.0)), 40);
        assert_eq!(get_custom_ui_width(Some(200.0)), 140);
        assert_eq!(get_custom_ui_width(Some(120.4)), 120);
        assert_eq!(get_custom_ui_width(Some(120.6)), 121);
        assert_eq!(custom_ui_render_width(100, None), 100);
        assert_eq!(custom_ui_render_width(100, Some(60)), 60);
        assert_eq!(custom_ui_render_width(100, Some(140)), 100);
    }

    #[test]
    fn each_dialog_has_its_own_default_and_parser() {
        assert_eq!(
            default_dialog_value(UiMethod::Confirm),
            UiValue::Bool(false)
        );
        assert_eq!(default_dialog_value(UiMethod::Select), UiValue::Undefined);
        assert_eq!(default_dialog_value(UiMethod::Input), UiValue::Undefined);
        assert_eq!(default_dialog_value(UiMethod::Editor), UiValue::Undefined);
        assert_eq!(
            parse_dialog_response(UiMethod::Select, &UiResponse::value("id", "a")),
            UiValue::String("a".to_string())
        );
        assert_eq!(
            parse_dialog_response(UiMethod::Input, &UiResponse::cancelled("id")),
            UiValue::Undefined
        );
        assert_eq!(
            parse_dialog_response(UiMethod::Confirm, &UiResponse::confirmed("id", true)),
            UiValue::Bool(true)
        );
        assert_eq!(
            parse_dialog_response(UiMethod::Confirm, &UiResponse::cancelled("id")),
            UiValue::Bool(false)
        );
    }

    #[test]
    fn a_dialog_is_reported_with_its_deadline_and_resolved_once() {
        let mut host = host();
        let (id, events) = host
            .request_extension_ui(select_request(), Some(5_000.0), false, 1_000)
            .unwrap();
        let id = id.unwrap();
        assert_eq!(events.len(), 1);
        match &events[0] {
            HostEvent::Request(UiRequest::Select {
                timeout,
                expires_at,
                title,
                ..
            }) => {
                assert_eq!(*timeout, Some(5_000));
                assert_eq!(*expires_at, Some(6_000));
                assert_eq!(title, "Pick a model");
            }
            other => panic!("unexpected event {other:?}"),
        }
        assert_eq!(host.pending_ui_responses.len(), 1);
        assert_eq!(
            host.resolve_extension_ui_response(&UiResponse::value(&id, "b")),
            Some(UiValue::String("b".to_string()))
        );
        assert!(host.pending_ui_responses.is_empty());
        assert!(host.pending_ui_requests.is_empty());
        // A second answer finds nothing pending.
        assert_eq!(
            host.resolve_extension_ui_response(&UiResponse::value(&id, "a")),
            None
        );
    }

    #[test]
    fn a_cancelled_or_timed_out_dialog_takes_its_default() {
        let mut host = host();
        let (id, _) = host
            .request_extension_ui(
                UiRequest::Confirm {
                    id: String::new(),
                    title: "Fork?".to_string(),
                    message: "Fork anyway?".to_string(),
                    timeout: None,
                    expires_at: None,
                },
                None,
                false,
                0,
            )
            .unwrap();
        let id = id.unwrap();
        assert_eq!(host.settle_pending(&id), Some(UiValue::Bool(false)));
        assert!(host.pending_ui_responses.is_empty());
        assert_eq!(host.settle_pending(&id), None);
    }

    #[test]
    fn a_closed_or_stopped_session_refuses_a_dialog() {
        let mut host = host();
        host.set_alive(false);
        assert_eq!(
            host.request_extension_ui(select_request(), None, false, 0),
            Err(HostError::Closed)
        );
        host.set_alive(true);
        host.stop_extension_ui("the user pressed Stop");
        assert_eq!(
            host.request_extension_ui(select_request(), None, false, 0),
            Err(HostError::Stopped("the user pressed Stop".to_string()))
        );
        assert_eq!(
            host.request_extension_ui(select_request(), None, true, 0),
            Ok((None, Vec::new())),
            "a caller's own aborted signal resolves the default at once"
        );
        assert!(host.renew_extension_ui_stop());
        assert!(!host.renew_extension_ui_stop());
        assert!(host
            .request_extension_ui(select_request(), None, false, 0)
            .is_ok());
    }

    #[test]
    fn statuses_are_replaced_in_place_and_removed_with_no_text() {
        let mut host = host();
        host.set_status("build", Some("running".to_string()));
        host.set_status("tokens", Some("12k".to_string()));
        host.set_status("build", Some("done".to_string()));
        assert_eq!(
            host.get_extension_statuses(),
            vec![
                ("build".to_string(), "done".to_string()),
                ("tokens".to_string(), "12k".to_string())
            ]
        );
        host.set_status("build", None);
        assert_eq!(host.get_extension_statuses().len(), 1);
        match host.notify("hi", Some("warning")) {
            HostEvent::Request(request) => assert_eq!(request.method(), UiMethod::Notify),
            other => panic!("unexpected event {other:?}"),
        }
        assert_eq!(host.set_theme(), Err(THEME_SWITCH_ERROR));
        assert_eq!(
            host.paste_to_editor("text"),
            HostEvent::EditorPaste {
                text: "text".to_string()
            }
        );
    }

    #[test]
    fn plain_widget_lines_are_stored_and_reported() {
        let mut host = host();
        let events =
            host.set_extension_widget("build", WidgetContent::Lines(vec!["one".to_string()]), None);
        assert_eq!(
            host.get_extension_widgets(),
            vec![ExtensionWidgetItem {
                key: "build".to_string(),
                lines: vec!["one".to_string()],
                placement: WidgetPlacement::AboveEditor,
            }]
        );
        match &events[0] {
            HostEvent::Request(UiRequest::SetWidget {
                widget_key,
                widget_lines,
                widget_placement,
                ..
            }) => {
                assert_eq!(widget_key, "build");
                assert_eq!(widget_lines, &Some(vec!["one".to_string()]));
                assert_eq!(*widget_placement, None);
            }
            other => panic!("unexpected event {other:?}"),
        }
        let events = host.set_extension_widget(
            "build",
            WidgetContent::Lines(vec!["two".to_string()]),
            Some(WidgetPlacement::BelowEditor),
        );
        assert_eq!(
            host.get_extension_widgets()[0].placement,
            WidgetPlacement::BelowEditor
        );
        match &events[0] {
            HostEvent::Request(UiRequest::SetWidget {
                widget_placement, ..
            }) => assert_eq!(*widget_placement, Some("belowEditor")),
            other => panic!("unexpected event {other:?}"),
        }
    }

    #[test]
    fn a_widget_factory_renders_at_the_default_width() {
        let mut host = host();
        let events = host.set_extension_widget(
            "w",
            WidgetContent::Factory(Ok(Some(Box::new(TestWidget::new(&["factory"]))))),
            None,
        );
        assert_eq!(
            host.get_extension_widgets()[0].lines,
            vec!["factory".to_string()]
        );
        match &events[0] {
            HostEvent::Request(UiRequest::SetWidget {
                widget_lines,
                widget_placement,
                ..
            }) => {
                assert_eq!(widget_lines, &Some(vec!["factory".to_string()]));
                assert_eq!(*widget_placement, Some("aboveEditor"));
            }
            other => panic!("unexpected event {other:?}"),
        }
    }

    #[test]
    fn a_widget_factory_that_throws_reports_the_error() {
        let mut host = host();
        let events =
            host.set_extension_widget("w", WidgetContent::Factory(Err("boom".to_string())), None);
        // A widget that was never shown is still cleared, as `failExtensionWidget` does.
        assert_eq!(events.len(), 2);
        assert!(matches!(
            &events[0],
            HostEvent::Request(UiRequest::SetWidget {
                widget_lines: None,
                ..
            })
        ));
        assert_eq!(
            events[1],
            HostEvent::Error {
                extension_path: "extension-widget:w".to_string(),
                event: "setWidget",
                error: "boom".to_string(),
            }
        );
        assert!(host.get_extension_widgets().is_empty());
    }

    #[test]
    fn a_widget_that_renders_bad_lines_is_cleared_and_reported() {
        let mut host = host();
        let mut widget = TestWidget::new(&["x"]);
        widget.render_error = Some(WIDGET_RENDER_ERROR.to_string());
        let events = host.set_extension_widget(
            "w",
            WidgetContent::Factory(Ok(Some(Box::new(widget)))),
            None,
        );
        assert_eq!(events.len(), 2);
        match &events[0] {
            HostEvent::Request(UiRequest::SetWidget { widget_lines, .. }) => {
                assert_eq!(*widget_lines, None)
            }
            other => panic!("unexpected event {other:?}"),
        }
        assert!(host.get_extension_widgets().is_empty());
        assert_eq!(
            events[1],
            HostEvent::Error {
                extension_path: "extension-widget:w".to_string(),
                event: "setWidget",
                error: WIDGET_RENDER_ERROR.to_string(),
            }
        );
    }

    #[test]
    fn a_widget_without_content_is_cleared() {
        let mut host = host();
        host.set_extension_widget("w", WidgetContent::Lines(vec!["x".to_string()]), None);
        let events = host.set_extension_widget("w", WidgetContent::Clear, None);
        assert!(host.get_extension_widgets().is_empty());
        match &events[0] {
            HostEvent::Request(UiRequest::SetWidget { widget_lines, .. }) => {
                assert_eq!(*widget_lines, None)
            }
            other => panic!("unexpected event {other:?}"),
        }
        assert!(host
            .set_extension_widget("w", WidgetContent::Invalid, None)
            .is_empty());
    }

    #[test]
    fn clearing_every_widget_can_stay_silent() {
        let mut host = host();
        host.set_extension_widget("a", WidgetContent::Lines(vec!["x".to_string()]), None);
        host.set_extension_widget("b", WidgetContent::Lines(vec!["y".to_string()]), None);
        let events = host.clear_extension_widgets(false);
        assert!(events.is_empty());
        assert!(host.get_extension_widgets().is_empty());
        host.set_extension_widget("c", WidgetContent::Lines(vec!["z".to_string()]), None);
        assert_eq!(host.clear_extension_widgets(true).len(), 1);
    }

    #[test]
    fn a_reload_resets_the_widgets() {
        let mut host = host();
        host.set_extension_widget(
            "f",
            WidgetContent::Factory(Ok(Some(Box::new(TestWidget::new(&["x"]))))),
            None,
        );
        let events = host.reset_extension_widgets_for_reload();
        assert_eq!(events.len(), 1);
        assert!(host.get_extension_widgets().is_empty());
    }

    #[test]
    fn a_custom_ui_mounts_and_reports_its_lines() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        let events =
            host.finish_custom_ui(&id, custom_component(), &CustomUiOptions::default(), false);
        assert_eq!(events.len(), 1);
        match &events[0] {
            HostEvent::Request(UiRequest::Custom {
                id: event_id,
                lines,
                closed,
                web_card,
            }) => {
                assert_eq!(event_id, &id);
                assert_eq!(lines, &vec!["one".to_string(), "two".to_string()]);
                assert!(!closed);
                assert_eq!(*web_card, None);
            }
            other => panic!("unexpected event {other:?}"),
        }
        assert_eq!(host.active_custom_uis.len(), 1);
        assert_eq!(host.pending_ui_requests.len(), 1);
    }

    #[test]
    fn a_custom_ui_without_a_component_settles_at_once() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        assert_eq!(
            host.finish_custom_ui(&id, Ok(None), &CustomUiOptions::default(), false),
            vec![HostEvent::CustomResolved {
                id: id.clone(),
                value: CustomUiValue::Undefined,
            }]
        );
        let id = host.begin_custom_ui().unwrap();
        assert_eq!(
            host.finish_custom_ui(
                &id,
                Err("boom".to_string()),
                &CustomUiOptions::default(),
                false
            ),
            vec![
                HostEvent::Error {
                    extension_path: format!("custom-ui:{id}"),
                    event: "custom_ui",
                    error: "boom".to_string(),
                },
                HostEvent::CustomResolved {
                    id: id.clone(),
                    value: CustomUiValue::Undefined,
                },
            ]
        );
        assert!(host.active_custom_uis.is_empty());
    }

    #[test]
    fn a_custom_ui_render_failure_falls_back_to_its_message() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        let mut component = TestCustom::new(&["x"]);
        component.render_error = Some("bad tree".to_string());
        let events = host.finish_custom_ui(
            &id,
            Ok(Some(Box::new(component))),
            &CustomUiOptions::default(),
            false,
        );
        match &events[0] {
            HostEvent::Request(UiRequest::Custom { lines, .. }) => assert_eq!(
                lines,
                &vec!["Extension custom UI render failed: bad tree".to_string()]
            ),
            other => panic!("unexpected event {other:?}"),
        }
    }

    #[test]
    fn a_tool_card_claims_the_request_it_was_opened_for() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        assert!(host.claim_custom_ui_for_web_card(
            WebCardClaim::ToolCall {
                tool_call_id: "call-1".to_string()
            },
            Some(true),
            None,
        ));
        let events =
            host.finish_custom_ui(&id, custom_component(), &CustomUiOptions::default(), false);
        match &events[0] {
            HostEvent::Request(UiRequest::Custom { web_card, .. }) => assert_eq!(
                web_card,
                &Some(WebCardOnRequest::ToolCall {
                    tool_call_id: "call-1".to_string()
                })
            ),
            other => panic!("unexpected event {other:?}"),
        }
    }

    #[test]
    fn a_claim_is_ignored_without_a_card_or_a_command() {
        let mut host = host();
        let _id = host.begin_custom_ui().unwrap();
        assert!(!host.claim_custom_ui_for_web_card(
            WebCardClaim::ToolCall {
                tool_call_id: "call-1".to_string()
            },
            Some(false),
            None,
        ));
        assert!(!host.claim_custom_ui_for_web_card(
            WebCardClaim::Command {
                entry: "card.js".to_string(),
                placement: WebCardPlacement::Float,
                props_json: None,
                on_message: false,
            },
            None,
            None,
        ));
        // No factory is running, so a claim belongs to no request.
        host.finish_custom_ui(&_id, Ok(None), &CustomUiOptions::default(), false);
        assert!(!host.claim_custom_ui_for_web_card(
            WebCardClaim::ToolCall {
                tool_call_id: "call-1".to_string()
            },
            Some(true),
            None,
        ));
    }

    #[test]
    fn a_panel_card_hands_the_command_prompt_back() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        assert!(host.claim_custom_ui_for_web_card(
            WebCardClaim::Command {
                entry: "card.js".to_string(),
                placement: WebCardPlacement::Panel,
                props_json: Some("{\"a\":1}".to_string()),
                on_message: true,
            },
            None,
            Some(WebCardModuleRef {
                root: "/ext".to_string(),
                entry: "/ext/card.js".to_string(),
            }),
        ));
        let events =
            host.finish_custom_ui(&id, custom_component(), &CustomUiOptions::default(), true);
        assert_eq!(events.last(), Some(&HostEvent::ReleaseCommandScope));
        assert_eq!(
            host.get_custom_ui_card_module(&id),
            Some(WebCardModuleRef {
                root: "/ext".to_string(),
                entry: "/ext/card.js".to_string(),
            })
        );
        assert!(host.active_custom_uis[0].1.in_panel);
        match &events[0] {
            HostEvent::Request(UiRequest::Custom { web_card, .. }) => assert_eq!(
                web_card,
                &Some(WebCardOnRequest::Card {
                    placement: WebCardPlacement::Panel,
                    props: Some("{\"a\":1}".to_string())
                })
            ),
            other => panic!("unexpected event {other:?}"),
        }
    }

    #[test]
    fn oversized_card_props_are_dropped() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        host.claim_custom_ui_for_web_card(
            WebCardClaim::Command {
                entry: "card.js".to_string(),
                placement: WebCardPlacement::Float,
                props_json: Some("x".repeat(WEB_CARD_MAX_MESSAGE_CHARS + 1)),
                on_message: false,
            },
            None,
            Some(WebCardModuleRef {
                root: "/ext".to_string(),
                entry: "/ext/card.js".to_string(),
            }),
        );
        let events =
            host.finish_custom_ui(&id, custom_component(), &CustomUiOptions::default(), false);
        match &events[0] {
            HostEvent::Request(UiRequest::Custom { web_card, .. }) => assert_eq!(
                web_card,
                &Some(WebCardOnRequest::Card {
                    placement: WebCardPlacement::Float,
                    props: None
                })
            ),
            other => panic!("unexpected event {other:?}"),
        }
    }

    #[test]
    fn a_card_message_reaches_the_page_within_its_bound() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        host.claim_custom_ui_for_web_card(
            WebCardClaim::Command {
                entry: "card.js".to_string(),
                placement: WebCardPlacement::Float,
                props_json: None,
                on_message: true,
            },
            None,
            Some(WebCardModuleRef {
                root: "/ext".to_string(),
                entry: "/ext/card.js".to_string(),
            }),
        );
        host.finish_custom_ui(&id, custom_component(), &CustomUiOptions::default(), false);
        let events = host.send_web_card_message(&id, Some("{\"b\":2}".to_string()));
        assert_eq!(
            events[0],
            HostEvent::WebCardMessage {
                id: id.clone(),
                message: "{\"b\":2}".to_string(),
            }
        );
        assert_eq!(events.len(), 2, "the card is drawn again");
        assert!(host
            .send_web_card_message(&id, Some("x".repeat(WEB_CARD_MAX_MESSAGE_CHARS + 1)))
            .is_empty());
        assert!(host.send_web_card_message(&id, None).is_empty());
    }

    #[test]
    fn a_card_can_settle_only_a_claimed_open_request() {
        let mut host = host();
        let unclaimed = host.begin_custom_ui().unwrap();
        host.finish_custom_ui(
            &unclaimed,
            custom_component(),
            &CustomUiOptions::default(),
            false,
        );
        assert!(host
            .settle_claimed_custom_ui(&unclaimed, CustomUiValue::Value("done".to_string()))
            .is_empty());

        let id = host.begin_custom_ui().unwrap();
        assert!(host.claim_custom_ui_for_web_card(
            WebCardClaim::ToolCall {
                tool_call_id: "call-1".to_string(),
            },
            Some(true),
            None,
        ));
        host.finish_custom_ui(&id, custom_component(), &CustomUiOptions::default(), false);
        let events = host.settle_claimed_custom_ui(&id, CustomUiValue::Value("done".to_string()));
        assert_eq!(
            events.last(),
            Some(&HostEvent::CustomResolved {
                id: id.clone(),
                value: CustomUiValue::Value("done".to_string())
            })
        );
        assert!(
            !host.active_custom_uis.iter().any(|(key, _)| key == &id),
            "the claimed card is settled and gone; the unclaimed one stays open"
        );
    }

    #[test]
    fn closing_a_custom_ui_reports_it_closed_and_settles_it() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        host.finish_custom_ui(&id, custom_component(), &CustomUiOptions::default(), false);
        let events = host.close_custom_ui(&id, CustomUiValue::Undefined);
        match &events[0] {
            HostEvent::Request(UiRequest::Custom { closed, lines, .. }) => {
                assert!(closed);
                assert!(lines.is_empty());
            }
            other => panic!("unexpected event {other:?}"),
        }
        assert!(host.pending_ui_requests.is_empty());
        assert!(host
            .close_custom_ui(&id, CustomUiValue::Undefined)
            .is_empty());
    }

    #[test]
    fn an_input_key_redraws_and_a_failing_one_closes() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        host.finish_custom_ui(&id, custom_component(), &CustomUiOptions::default(), false);
        let events = host.handle_extension_ui_input(&id, "a");
        assert_eq!(
            events.len(),
            1,
            "the same lines are published again as a render"
        );
        match &events[0] {
            HostEvent::Request(UiRequest::Custom { lines, closed, .. }) => {
                assert!(!closed);
                assert_eq!(lines.len(), 2);
            }
            other => panic!("unexpected event {other:?}"),
        }

        let id = host.begin_custom_ui().unwrap();
        let mut component = TestCustom::new(&["x"]);
        component.input_error = Some("nope".to_string());
        host.finish_custom_ui(
            &id,
            Ok(Some(Box::new(component))),
            &CustomUiOptions::default(),
            false,
        );
        let events = host.handle_extension_ui_input(&id, "a");
        assert_eq!(events.len(), 3);
        assert!(matches!(&events[1], HostEvent::CustomResolved { .. }));
        assert_eq!(
            events[2],
            HostEvent::Error {
                extension_path: format!("custom-ui:{id}"),
                event: "custom_ui_input",
                error: "nope".to_string(),
            }
        );
        assert!(
            !host.active_custom_uis.iter().any(|(key, _)| key == &id),
            "a failing input closes the custom UI"
        );
    }

    #[test]
    fn resizing_the_panel_renders_the_narrower_width() {
        let mut host = host();
        let id = host.begin_custom_ui().unwrap();
        host.finish_custom_ui(
            &id,
            custom_component(),
            &CustomUiOptions {
                overlay_width: Some(100.0),
                blocked: None,
            },
            false,
        );
        assert_eq!(host.active_custom_uis[0].1.width, 100);
        assert!(host.resize_custom_ui(&id, None).is_empty());
        assert!(host.resize_custom_ui(&id, Some(f64::NAN)).is_empty());
        assert!(
            host.resize_custom_ui(&id, Some(100.0)).is_empty(),
            "the width did not change"
        );
        let events = host.resize_custom_ui(&id, Some(60.0));
        assert_eq!(events.len(), 1);
        assert_eq!(host.active_custom_uis[0].1.page_columns, Some(60));
        let events = host.resize_custom_ui(&id, Some(5.0));
        assert_eq!(
            events.len(),
            1,
            "5 columns clamps to the minimum, which is narrower"
        );
        assert_eq!(host.active_custom_uis[0].1.page_columns, Some(20));
        assert!(host.resize_custom_ui("nope", Some(60.0)).is_empty());
    }

    #[test]
    fn cancelling_every_dialog_and_overlay_reports_them() {
        let mut host = host();
        host.request_extension_ui(select_request(), None, false, 0)
            .unwrap();
        let id = host.begin_custom_ui().unwrap();
        host.finish_custom_ui(&id, custom_component(), &CustomUiOptions::default(), false);
        let events = host.cancel_extension_ui();
        assert_eq!(
            events.len(),
            3,
            "the dialog closes, the custom UI is closed and then settled"
        );
        assert!(matches!(&events[0], HostEvent::Closed { .. }));
        assert!(matches!(
            &events[1],
            HostEvent::Request(UiRequest::Custom { closed: true, .. })
        ));
        assert!(host.pending_ui_responses.is_empty());
        assert!(host.active_custom_uis.is_empty());
    }

    #[test]
    fn a_footer_is_drawn_again_only_after_it_moved() {
        let mut host = host();
        assert!(!host.schedule_extension_frame_render());
        let events = host.set_footer(Some(Ok(Some(Box::new(TestFrame {
            lines: vec!["branch: main".to_string()],
        })))));
        assert_eq!(
            events,
            vec![HostEvent::Footer {
                lines: Some(vec!["branch: main".to_string()])
            }]
        );
        assert!(host.schedule_extension_frame_render());
        assert!(
            !host.schedule_extension_frame_render(),
            "one timer at a time"
        );
        assert!(
            host.run_extension_frame_render().is_empty(),
            "the lines did not change"
        );
        let data = host.footer_data();
        assert_eq!(data.provider_count, 3);
        assert_eq!(data.statuses, Vec::new());
        assert!(host.git_branch_source_started);
        host.on_branch_change();
        assert_eq!(host.git_branch_changed(), 1);
        host.git_branch_source_loaded(crate::lib::extension_frame::GitBranchSourceLoad::Failed);
        assert_eq!(
            host.extension_frame_events()[1],
            HostEvent::Header { lines: None }
        );
    }

    #[test]
    fn a_frame_is_not_set_while_the_session_is_gone() {
        let mut host = host();
        host.set_alive(false);
        assert!(host
            .set_header(Some(Ok(Some(Box::new(TestFrame {
                lines: vec!["h".to_string()]
            })))))
            .is_empty());
        host.set_alive(true);
        let events = host.set_header(Some(Ok(Some(Box::new(TestFrame {
            lines: vec!["h".to_string()],
        })))));
        assert_eq!(
            events,
            vec![HostEvent::Header {
                lines: Some(vec!["h".to_string()])
            }]
        );
        assert_eq!(host.get_extension_header(), Some(vec!["h".to_string()]));
    }

    #[test]
    fn the_footer_resizes_and_the_frames_dispose() {
        let mut host = host();
        host.set_footer(Some(Ok(Some(Box::new(TestFrame {
            lines: vec!["f".to_string()],
        })))));
        assert!(host.resize_extension_footer(None).is_empty());
        assert!(host.resize_extension_footer(Some(120.0)).is_empty());
        host.dispose_extension_frames();
        assert!(host.resize_extension_footer(Some(150.0)).is_empty());
        assert!(!host.schedule_extension_frame_render());
        assert!(host.run_extension_frame_render().is_empty());
        assert_eq!(host.get_extension_footer(), None);
    }

    #[test]
    fn a_reload_resets_both_frames() {
        let mut host = host();
        host.set_footer(Some(Ok(Some(Box::new(TestFrame {
            lines: vec!["f".to_string()],
        })))));
        let events = host.reset_extension_frames();
        assert_eq!(events.len(), 1);
        assert!(matches!(&events[0], HostEvent::Footer { lines: None }));
        assert_eq!(host.get_extension_footer(), None);
    }

    #[test]
    fn a_frame_factory_error_is_reported_as_an_extension_error() {
        let mut host = host();
        let events = host.set_footer(Some(Err("no component".to_string())));
        assert_eq!(
            events,
            vec![HostEvent::Error {
                extension_path: "extension-ui:setFooter".to_string(),
                event: "setFooter",
                error: "no component".to_string(),
            }]
        );
    }

    #[test]
    fn remembering_cards_failures_are_logged_not_thrown() {
        let mut host = host();
        assert_eq!(host.remember_cwd_web_cards(Ok(2)), None);
        let line = host.remember_cwd_web_cards(Err("denied".to_string()));
        assert_eq!(
            line,
            Some("[pi-web] session s1: could not list web cards: denied".to_string())
        );
        host.set_alive(false);
        assert_eq!(host.remember_cwd_web_cards(Err("denied".to_string())), None);
        assert_eq!(host.card_remember_errors.len(), 1);
        assert_eq!(ExtensionUiHost::NO_OPS.len(), 12);
    }
}


#[cfg(test)]
mod extension_ui_host_depth_tests {
    use super::*;

    #[test]
    fn a_dialog_timeout_needs_a_positive_finite_number() {
        assert_eq!(dialog_timeout_ms(None), None);
        assert_eq!(dialog_timeout_ms(Some(0.0)), None);
        assert_eq!(dialog_timeout_ms(Some(-5.0)), None);
        assert_eq!(dialog_timeout_ms(Some(f64::INFINITY)), None);
        assert_eq!(dialog_timeout_ms(Some(f64::NAN)), None);
        assert_eq!(dialog_timeout_ms(Some(12.9)), Some(12));
    }

    #[test]
    fn a_long_timer_is_armed_in_steps() {
        assert_eq!(dialog_timer_delay_ms(100, 100), 0);
        assert_eq!(dialog_timer_delay_ms(1_000, 500), 500);
        assert_eq!(
            dialog_timer_delay_ms(MAX_TIMER_MS + 10_000, 0),
            MAX_TIMER_MS
        );
        assert_eq!(
            dialog_timer_delay_ms(u64::MAX, 0),
            MAX_TIMER_MS
        );
    }

    #[test]
    fn each_dialog_method_parses_its_own_answer_type() {
        let confirmed = UiResponse::confirmed("id", true);
        let cancelled = UiResponse::cancelled("id");
        assert_eq!(
            parse_dialog_response(UiMethod::Confirm, &confirmed),
            UiValue::Bool(true)
        );
        assert_eq!(
            parse_dialog_response(UiMethod::Confirm, &cancelled),
            UiValue::Bool(false)
        );
        let value = UiResponse::value("id", "chosen");
        assert_eq!(
            parse_dialog_response(UiMethod::Select, &value),
            UiValue::String("chosen".to_string())
        );
        assert_eq!(
            parse_dialog_response(UiMethod::Input, &cancelled),
            UiValue::Undefined
        );
        assert_eq!(
            parse_dialog_response(UiMethod::Notify, &value),
            UiValue::Undefined
        );
        assert_eq!(default_dialog_value(UiMethod::Confirm), UiValue::Bool(false));
        assert_eq!(default_dialog_value(UiMethod::Editor), UiValue::Undefined);
    }

    #[test]
    fn custom_ui_dimensions_follow_the_source_bounds() {
        assert_eq!(get_custom_ui_width(None), 92);
        assert_eq!(get_custom_ui_width(Some(f64::NAN)), 92);
        assert_eq!(get_custom_ui_width(Some(39.4)), 40);
        assert_eq!(get_custom_ui_width(Some(39.5)), 40);
        assert_eq!(get_custom_ui_width(Some(80.6)), 81);
        assert_eq!(get_custom_ui_width(Some(500.0)), 140);
        assert_eq!(custom_ui_render_width(100, None), 100);
        assert_eq!(custom_ui_render_width(100, Some(72)), 72);
    }

    #[test]
    fn a_blocked_message_is_present_only_when_requested() {
        assert_eq!(custom_ui_blocked_message(None), None);
        assert_eq!(
            custom_ui_blocked_message(Some(&CustomUiBlocked::default())),
            Some(String::new())
        );
        assert_eq!(
            custom_ui_blocked_message(Some(&CustomUiBlocked {
                message: Some("waiting".to_string()),
            })),
            Some("waiting".to_string())
        );
        assert_eq!(first_line("  one  \ntwo"), "one");
        assert_eq!(first_line(""), "");
        assert_eq!(WEB_CARD_MAX_MESSAGE_CHARS, 64 * 1024);
    }
}
