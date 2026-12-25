//! Translated from pi-web components/McpSignIn.tsx.
//!
//! Settings › MCP's Sign-in row for an HTTP server: whether `mcp-auth.json`
//! holds tokens for it, Sign in and Sign out, and a sign-in under way (polled
//! by the panel): what it is doing, then the sign-in page as a link with the
//! paste box always shown, since a browser on another device cannot reach the
//! loopback listener the page sends it back to; and how it ended. A server with
//! its own Authorization header does not sign in and gets no row.
//!
//! TODO(untranslated): McpSignInRow/McpSignInAuthorize/McpSignInOutcome the
//! React elements, `OAuthPastePanel` and `ConfigButton`/`ConfigDetailGridRow`
//! (components/SettingsUi.tsx), `useId`, `useRef` and the `focusIfLost` focus
//! effects. What is translated: the row's whole state machine — which lines
//! show, the buttons and their disabled/busy/described-by rules, the phase and
//! failure texts, the paste panel's props and the outcome's tone.

use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;
use crate::lib::mcp_server_display::reveal_hidden_characters;

use super::mcp_config_helpers::{McpActionFailure, McpScope, McpTestBlock};
use super::mcp_sign_in_helpers::{
    mcp_sign_in_active, mcp_sign_in_link, mcp_sign_in_outcome_key, mcp_sign_in_outcome_tone, mcp_sign_in_phase_key,
    mcp_sign_in_refusal_key, mcp_sign_in_shared, McpSignInFailure, McpSignInFlowInfo, McpSignInPhase, McpSignInRun,
    McpSignInTone,
};

/// The row's label, the header row's texts and the button labels.
pub const SIGN_IN_LABEL_KEY: &str = "mcp.detail.signIn";
pub const SIGN_IN_PROVIDER_KEY: &str = "mcp.signIn.provider";
pub const SIGN_IN_HEADER_KEY: &str = "mcp.signIn.header";
pub const SIGN_IN_SIGNED_IN_KEY: &str = "mcp.signIn.signedIn";
pub const SIGN_IN_REGISTRATION_ONLY_KEY: &str = "mcp.signIn.registrationOnly";
pub const SIGN_IN_NOT_SIGNED_IN_KEY: &str = "mcp.signIn.notSignedIn";
pub const SIGN_IN_UNKNOWN_KEY: &str = "mcp.signIn.unknown";
pub const SIGN_IN_SHARED_KEY: &str = "mcp.signIn.shared";
pub const SIGN_IN_NO_CANCEL_KEY: &str = "mcp.signIn.phase.noCancel";
pub const SIGN_IN_CONNECTING_KEY: &str = "mcp.signIn.phase.connecting";
pub const SIGN_IN_GONE_KEY: &str = "mcp.signIn.gone";
pub const SIGN_IN_REQUEST_FAILED_KEY: &str = "mcp.signIn.requestFailed";
pub const SIGN_IN_REQUEST_TIMED_OUT_KEY: &str = "mcp.signIn.requestTimedOut";
pub const SIGN_IN_CANCEL_FAILED_KEY: &str = "mcp.signIn.cancelFailed";
pub const SIGN_IN_CANCEL_TIMED_OUT_KEY: &str = "mcp.signIn.cancelTimedOut";
pub const SIGN_IN_SIGN_OUT_FAILED_KEY: &str = "mcp.signIn.signOutFailed";
pub const ACTION_TIMED_OUT_KEY: &str = "mcp.actionTimedOut";
pub const SIGN_IN_SIGNED_OUT_DONE_KEY: &str = "mcp.signIn.signedOutDone";
pub const SIGN_IN_SIGNED_OUT_NOTHING_KEY: &str = "mcp.signIn.signedOutNothing";
pub const SIGN_IN_CANCELLING_KEY: &str = "mcp.signIn.cancelling";
pub const SIGN_IN_CANCEL_KEY: &str = "mcp.signIn.cancel";
pub const SIGN_IN_STARTING_KEY: &str = "mcp.signIn.starting";
pub const SIGN_IN_BUTTON_KEY: &str = "mcp.signIn.button";
pub const SIGN_IN_SIGNING_OUT_KEY: &str = "mcp.signIn.signingOut";
pub const SIGN_IN_SIGN_OUT_KEY: &str = "mcp.signIn.signOut";
pub const SIGN_IN_REPLACES_KEY: &str = "mcp.signIn.replaces";
pub const SIGN_IN_SIGN_OUT_EXPLAIN_KEY: &str = "mcp.signIn.signOutExplain";
/// The authorize panel's texts.
pub const AUTHORIZE_MESSAGE_KEY: &str = "mcp.signIn.authorize.message";
pub const AUTHORIZE_LINK_KEY: &str = "mcp.signIn.authorize.link";
pub const AUTHORIZE_NOT_A_LINK_KEY: &str = "mcp.signIn.authorize.notALink";
pub const AUTHORIZE_REDIRECT_KEY: &str = "mcp.signIn.authorize.redirect";
pub const AUTHORIZE_WAIT_KEY: &str = "mcp.signIn.authorize.wait";
pub const PASTE_PLACEHOLDER_KEY: &str = "mcp.signIn.paste.placeholder";
pub const PASTE_LABEL_KEY: &str = "mcp.signIn.paste.label";
pub const PASTE_SUBMIT_KEY: &str = "mcp.signIn.paste.submit";
pub const PASTE_CHECKING_KEY: &str = "mcp.signIn.paste.checking";
pub const PASTE_REFUSED_KEY: &str = "mcp.signIn.paste.refused";
pub const PASTE_TIMED_OUT_KEY: &str = "mcp.signIn.paste.timedOut";
pub const TEST_ERROR_KEY: &str = "mcp.test.error";
/// The lines' classes.
pub const LINE_CLASS: &str = "mcp-config-line";
pub const DIM_LINE_CLASS: &str = "mcp-config-line is-dim";
pub const WARNING_LINE_CLASS: &str = "mcp-config-line is-warning";
pub const ERROR_LINE_CLASS: &str = "mcp-config-line is-error";
pub const LINES_CLASS: &str = "mcp-config-lines";
pub const ACTIONS_CLASS: &str = "mcp-sign-in-actions";
pub const CHIP_CLASS: &str = "mcp-config-chip";

/// `McpServerInfo`, the fields the row reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSignInServer {
    pub scope: McpScope,
    pub name: String,
    /// An HTTP server that signs in through OAuth.
    pub uses_oauth: bool,
    /// A pi provider's token is sent as its Authorization header.
    pub auth_provider: Option<String>,
    pub header_names: Vec<String>,
    /// Whether `mcp-auth.json` holds anything for the URL (`undefined` in a
    /// listing that predates the field).
    pub oauth_state_stored: Option<bool>,
    /// Whether it is signed in; `None` when `mcp-auth.json` cannot be read.
    pub signed_in: Option<bool>,
}

impl McpSignInServer {
    pub fn new(scope: McpScope, name: &str, uses_oauth: bool) -> Self {
        McpSignInServer {
            scope,
            name: name.to_string(),
            uses_oauth,
            auth_provider: None,
            header_names: Vec::new(),
            oauth_state_stored: None,
            signed_in: None,
        }
    }
}

/// Why a sign-in request or Sign out failed, in sign-in words where the reason
/// has them.
pub fn sign_in_failure_text(failure: &McpActionFailure, timed_out_key: &str) -> String {
    if failure.timed_out {
        return message(timed_out_key).unwrap_or(timed_out_key).to_string();
    }
    if let Some(reason) = &failure.reason {
        if let Some(key) = mcp_sign_in_refusal_key(reason) {
            return message(key).unwrap_or(key).to_string();
        }
        if reason != "internal" {
            let key = format!("mcp.reason.{reason}");
            return message(&key).unwrap_or(&failure.error).to_string();
        }
    }
    failure.error.clone()
}

/// What the row draws at all: nothing for a server whose own Authorization
/// header signs it in, the header row's one line otherwise, and the full row
/// for an OAuth server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpSignInRowKind {
    Hidden,
    Header { label: String, text: String },
    Full,
}

pub fn mcp_sign_in_row_kind(server: &McpSignInServer) -> McpSignInRowKind {
    if server.uses_oauth {
        return McpSignInRowKind::Full;
    }
    // Its own Authorization header, which the Headers row lists, is how it
    // signs in: nothing to add.
    if server.auth_provider.is_none() && server.header_names.iter().any(|header| header.to_lowercase() == "authorization") {
        return McpSignInRowKind::Hidden;
    }
    let label = message(SIGN_IN_LABEL_KEY).unwrap_or(SIGN_IN_LABEL_KEY).to_string();
    let text = match &server.auth_provider {
        Some(provider) => {
            let template = message(SIGN_IN_PROVIDER_KEY).unwrap_or(SIGN_IN_PROVIDER_KEY);
            interpolate_message(template, &[("provider", &reveal_hidden_characters(provider))])
        }
        None => message(SIGN_IN_HEADER_KEY).unwrap_or(SIGN_IN_HEADER_KEY).to_string(),
    };
    McpSignInRowKind::Header { label, text }
}

/// The first line: whether tokens are stored.
pub fn signed_in_text(server: &McpSignInServer) -> String {
    let key = match server.signed_in {
        Some(true) => SIGN_IN_SIGNED_IN_KEY,
        Some(false) => {
            if server.oauth_state_stored == Some(true) {
                SIGN_IN_REGISTRATION_ONLY_KEY
            } else {
                SIGN_IN_NOT_SIGNED_IN_KEY
            }
        }
        None => SIGN_IN_UNKNOWN_KEY,
    };
    message(key).unwrap_or(key).to_string()
}

/// `offersSignOut = (oauthStateStored ?? signedIn) !== false`: signing out of a
/// URL nothing is stored for does nothing; unknown still offers it. What is
/// stored counts, not only tokens.
pub fn offers_sign_out(server: &McpSignInServer) -> bool {
    server.oauth_state_stored.or(server.signed_in) != Some(false)
}

/// One line of the row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSignInLine {
    pub class: &'static str,
    /// `status`, `alert`, or nothing.
    pub role: Option<&'static str>,
    pub text: String,
    /// The id an `aria-describedby` names, when the line explains a button.
    pub described_by: Option<String>,
}

fn line(class: &'static str, role: Option<&'static str>, text: String) -> McpSignInLine {
    McpSignInLine { class, role, text, described_by: None }
}

/// One of the row's two buttons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSignInButton {
    /// "sign-in", "cancel" or "sign-out".
    pub id: &'static str,
    pub label: String,
    pub primary: bool,
    pub small: bool,
    pub disabled: bool,
    pub busy: bool,
    /// The ids of the lines that explain why it cannot be used.
    pub described_by: Option<String>,
}

/// The row's whole view: its lines, its buttons and the authorize panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSignInRowView {
    pub label: String,
    /// The label's tone: `plain` for the OAuth row.
    pub tone: Option<&'static str>,
    pub lines: Vec<McpSignInLine>,
    pub buttons: Vec<McpSignInButton>,
    /// The authorize panel, while the flow waits for the browser.
    pub authorize: Option<McpSignInAuthorize>,
}

impl McpSignInRowView {
    pub fn line_texts(&self) -> Vec<&str> {
        self.lines.iter().map(|line| line.text.as_str()).collect()
    }

    pub fn button(&self, id: &str) -> Option<&McpSignInButton> {
        self.buttons.iter().find(|button| button.id == id)
    }
}

/// The props the row is given.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct McpSignInRowProps {
    pub run: Option<McpSignInRun>,
    /// Why Sign in cannot be used.
    pub block: Option<McpTestBlock>,
    /// Why Sign out cannot be used.
    pub sign_out_block: Option<McpTestBlock>,
    /// The id of a notice above the list that already says `block`.
    pub block_said_by: Option<String>,
    pub sign_out_block_said_by: Option<String>,
    /// A change of the panel is on its way; Sign out is one.
    pub controls_busy: bool,
    pub signing_out: bool,
    /// The element ids `useId` would give the block lines.
    pub block_id: String,
    pub sign_out_block_id: String,
    pub no_cancel_id: String,
}

impl McpSignInRowProps {
    pub fn new() -> Self {
        McpSignInRowProps {
            block_id: "mcp-sign-in-block".to_string(),
            sign_out_block_id: "mcp-sign-out-block".to_string(),
            no_cancel_id: "mcp-sign-in-no-cancel".to_string(),
            ..Default::default()
        }
    }
}

/// `signInDisabled = starting || signingOut || block !== undefined`.
pub fn mcp_sign_in_disabled(starting: bool, signing_out: bool, blocked: bool) -> bool {
    starting || signing_out || blocked
}

/// `signOutDisabled = controlsBusy || starting || signOutBlock !== undefined`.
pub fn mcp_sign_out_disabled(controls_busy: bool, starting: bool, blocked: bool) -> bool {
    controls_busy || starting || blocked
}

/// The authorize panel's props.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSignInAuthorize {
    pub message: String,
    /// The sign-in page as a link, when it is an http(s) address.
    pub link: Option<String>,
    /// The address as text, when it is not a link.
    pub not_a_link: Option<String>,
    pub placeholder: String,
    pub input_label: String,
    pub submit_label: String,
    pub checking: bool,
    pub disabled: bool,
    /// `plainEnterSubmits={false}`: the key rules are OAuthPastePanel's.
    pub plain_enter_submits: bool,
    /// The refused paste's line, and the authorization server's own words.
    pub paste_error: Option<McpSignInLine>,
    /// "After you approve, the browser is sent to …".
    pub redirect: Option<McpSignInLine>,
    /// "Pi Web waits up to 5 minutes…".
    pub wait: McpSignInLine,
}

/// Resolve the row.
pub fn mcp_sign_in_row_view(server: &McpSignInServer, props: &McpSignInRowProps) -> Option<McpSignInRowView> {
    if !server.uses_oauth {
        return None;
    }
    let run = props.run.as_ref();
    let flow = run.and_then(|run| run.flow.as_ref());
    let starting = run.map(|run| run.starting).unwrap_or(false);
    // Another entry of the same URL started the flow this one joined: what it
    // found is that entry's.
    let shared = flow
        .map(|flow| mcp_sign_in_shared(flow.scope, &flow.name, server.scope, &server.name))
        .unwrap_or(false);
    let active = mcp_sign_in_active(run);
    let offers_sign_out = offers_sign_out(server);
    // A sign-out on its way cancels the URL's sign-in when it arrives, so Sign
    // in waits for it.
    let sign_in_disabled = mcp_sign_in_disabled(starting, props.signing_out, props.block.is_some());
    let sign_out_disabled = mcp_sign_out_disabled(props.controls_busy, starting, props.sign_out_block.is_some());
    // The authorization server has answered: a code exchange or a reconnect is
    // on its way.
    let cancel_locked = flow.map(|flow| flow.phase == McpSignInPhase::Finishing).unwrap_or(false);

    let mut lines = vec![line(LINE_CLASS, None, signed_in_text(server))];

    if let Some(flow) = flow.filter(|_| active) {
        if shared {
            let template = message(SIGN_IN_SHARED_KEY).unwrap_or(SIGN_IN_SHARED_KEY);
            let name = reveal_hidden_characters(&flow.name);
            lines.push(line(
                DIM_LINE_CLASS,
                None,
                interpolate_message(template, &[("name", name.as_str())]),
            ));
        }
        // While the flow waits for the browser its panel says what to do; the
        // other phases are one line.
        if flow.phase != McpSignInPhase::Authorize {
            let key = mcp_sign_in_phase_key(flow.phase).unwrap_or(SIGN_IN_CONNECTING_KEY);
            lines.push(line(LINE_CLASS, Some("status"), message(key).unwrap_or(key).to_string()));
        }
        if cancel_locked {
            let mut line = line(
                DIM_LINE_CLASS,
                None,
                message(SIGN_IN_NO_CANCEL_KEY).unwrap_or(SIGN_IN_NO_CANCEL_KEY).to_string(),
            );
            line.described_by = Some(props.no_cancel_id.clone());
            lines.push(line);
        }
    }
    if let Some(flow) = flow.filter(|_| !active && !run.map(|run| run.gone).unwrap_or(false)) {
        lines.extend(outcome_lines(flow, shared));
    }
    if run.map(|run| run.gone).unwrap_or(false) {
        lines.push(line(
            WARNING_LINE_CLASS,
            Some("alert"),
            message(SIGN_IN_GONE_KEY).unwrap_or(SIGN_IN_GONE_KEY).to_string(),
        ));
    }
    if let Some(error) = run.and_then(|run| run.error.as_ref()) {
        let text = format!(
            "{} {}",
            message(SIGN_IN_REQUEST_FAILED_KEY).unwrap_or(SIGN_IN_REQUEST_FAILED_KEY),
            sign_in_failure_text(error, SIGN_IN_REQUEST_TIMED_OUT_KEY)
        );
        lines.push(line(ERROR_LINE_CLASS, Some("alert"), text));
    }
    // Only while the flow runs: once it ended, how it ended is the answer.
    if active {
        if let Some(error) = run.and_then(|run| run.cancel_error.as_ref()) {
            let text = format!(
                "{} {}",
                message(SIGN_IN_CANCEL_FAILED_KEY).unwrap_or(SIGN_IN_CANCEL_FAILED_KEY),
                sign_in_failure_text(error, SIGN_IN_CANCEL_TIMED_OUT_KEY)
            );
            lines.push(line(ERROR_LINE_CLASS, Some("alert"), text));
        }
    }
    if let Some(error) = run.and_then(|run| run.sign_out_error.as_ref()) {
        let text = format!(
            "{} {}",
            message(SIGN_IN_SIGN_OUT_FAILED_KEY).unwrap_or(SIGN_IN_SIGN_OUT_FAILED_KEY),
            sign_in_failure_text(error, ACTION_TIMED_OUT_KEY)
        );
        lines.push(line(ERROR_LINE_CLASS, Some("alert"), text));
    }
    if let Some(removed) = run.and_then(|run| run.signed_out) {
        let key = if removed { SIGN_IN_SIGNED_OUT_DONE_KEY } else { SIGN_IN_SIGNED_OUT_NOTHING_KEY };
        lines.push(line(LINE_CLASS, Some("status"), message(key).unwrap_or(key).to_string()));
    }
    if let Some(block) = props.block {
        if props.block_said_by.is_none() {
            let mut line = line(
                DIM_LINE_CLASS,
                None,
                message(block.message_key()).unwrap_or(block.message_key()).to_string(),
            );
            line.described_by = Some(props.block_id.clone());
            lines.push(line);
        }
    }
    if props.block.is_none() && offers_sign_out && !active {
        if let Some(sign_out_block) = props.sign_out_block {
            if props.sign_out_block_said_by.is_none() {
                let mut line = line(
                    DIM_LINE_CLASS,
                    None,
                    message(sign_out_block.message_key()).unwrap_or(sign_out_block.message_key()).to_string(),
                );
                line.described_by = Some(props.sign_out_block_id.clone());
                lines.push(line);
            }
        }
    }

    let mut buttons = Vec::new();
    if active && flow.is_some() {
        let cancelling = run.map(|run| run.cancelling).unwrap_or(false);
        buttons.push(McpSignInButton {
            id: "cancel",
            label: message(if cancelling { SIGN_IN_CANCELLING_KEY } else { SIGN_IN_CANCEL_KEY })
                .unwrap_or(SIGN_IN_CANCEL_KEY)
                .to_string(),
            primary: false,
            small: true,
            disabled: cancelling || cancel_locked,
            busy: cancelling,
            described_by: if cancel_locked { Some(props.no_cancel_id.clone()) } else { None },
        });
    } else {
        buttons.push(McpSignInButton {
            id: "sign-in",
            label: message(if starting { SIGN_IN_STARTING_KEY } else { SIGN_IN_BUTTON_KEY })
                .unwrap_or(SIGN_IN_BUTTON_KEY)
                .to_string(),
            primary: true,
            small: true,
            disabled: sign_in_disabled,
            busy: starting,
            described_by: props
                .block
                .map(|_| props.block_said_by.clone().unwrap_or_else(|| props.block_id.clone())),
        });
    }
    if offers_sign_out && !active {
        buttons.push(McpSignInButton {
            id: "sign-out",
            label: message(if props.signing_out { SIGN_IN_SIGNING_OUT_KEY } else { SIGN_IN_SIGN_OUT_KEY })
                .unwrap_or(SIGN_IN_SIGN_OUT_KEY)
                .to_string(),
            primary: false,
            small: true,
            disabled: sign_out_disabled,
            busy: props.signing_out,
            described_by: props.sign_out_block.map(|_| {
                if props.block.is_some() {
                    props.block_said_by.clone().unwrap_or_else(|| props.block_id.clone())
                } else {
                    props.sign_out_block_said_by.clone().unwrap_or_else(|| props.sign_out_block_id.clone())
                }
            }),
        });
    }

    // Only while something is stored for the URL: with nothing stored there is
    // nothing to replace.
    if props.block.is_none() && !active && offers_sign_out {
        lines.push(line(
            DIM_LINE_CLASS,
            None,
            message(SIGN_IN_REPLACES_KEY).unwrap_or(SIGN_IN_REPLACES_KEY).to_string(),
        ));
    }
    if offers_sign_out && props.sign_out_block.is_none() && !active {
        lines.push(line(
            DIM_LINE_CLASS,
            None,
            message(SIGN_IN_SIGN_OUT_EXPLAIN_KEY).unwrap_or(SIGN_IN_SIGN_OUT_EXPLAIN_KEY).to_string(),
        ));
    }

    let authorize = flow
        .filter(|flow| active && flow.phase == McpSignInPhase::Authorize)
        .map(|flow| authorize_panel(flow, run));

    Some(McpSignInRowView {
        label: message(SIGN_IN_LABEL_KEY).unwrap_or(SIGN_IN_LABEL_KEY).to_string(),
        tone: Some("plain"),
        lines,
        buttons,
        authorize,
    })
}

/// How the panel's last sign-in ended, and for a failure the SDK's words.
pub fn outcome_lines(flow: &McpSignInFlowInfo, shared: bool) -> Vec<McpSignInLine> {
    let mut lines = Vec::new();
    let key = if flow.phase == McpSignInPhase::Failed && flow.failure.is_none() {
        "mcp.signIn.failed.sign-in-failed"
    } else {
        let Some(key) = mcp_sign_in_outcome_key(flow, shared) else {
            return lines;
        };
        key
    };
    let tone = mcp_sign_in_outcome_tone(flow, shared);
    let class = match tone {
        McpSignInTone::Error => LINE_CLASS,
        McpSignInTone::Warning => WARNING_LINE_CLASS,
        _ => LINE_CLASS,
    };
    let template = message(key).unwrap_or(key);
    let name = reveal_hidden_characters(&flow.name);
    lines.push(line(
        class,
        Some("status"),
        interpolate_message(template, &[("name", name.as_str())]),
    ));
    if let Some(error) = &flow.error {
        lines.push(line(
            ERROR_LINE_CLASS,
            None,
            format!(
                "{} {}",
                message(TEST_ERROR_KEY).unwrap_or(TEST_ERROR_KEY),
                reveal_hidden_characters(error)
            ),
        ));
    }
    lines
}

/// The page to open and the box for the address the browser lands on, never
/// focused by itself (a phone's keyboard would cover the link).
pub fn authorize_panel(flow: &McpSignInFlowInfo, run: Option<&McpSignInRun>) -> McpSignInAuthorize {
    let pasting = run.map(|run| run.pasting).unwrap_or(false);
    let link = mcp_sign_in_link(flow.authorization_url.as_deref());
    let text = |key: &str| message(key).unwrap_or(key).to_string();
    let paste_error = run.and_then(|run| run.paste_error.as_ref()).map(|error| {
        let mut text = format!(
            "{} {}",
            message(PASTE_REFUSED_KEY).unwrap_or(PASTE_REFUSED_KEY),
            sign_in_failure_text(error, PASTE_TIMED_OUT_KEY)
        );
        // The authorization server's own words: what the pasted address
        // carried as its error.
        if error.reason.as_deref() == Some("redirect-denied") && !error.error.is_empty() {
            text.push(' ');
            text.push_str(&reveal_hidden_characters(&error.error));
        }
        line(ERROR_LINE_CLASS, Some("alert"), text)
    });
    McpSignInAuthorize {
        message: text(AUTHORIZE_MESSAGE_KEY),
        link,
        not_a_link: if flow.authorization_url.is_some() && mcp_sign_in_link(flow.authorization_url.as_deref()).is_none() {
            Some(reveal_hidden_characters(flow.authorization_url.as_deref().unwrap_or("")))
        } else {
            None
        },
        placeholder: text(PASTE_PLACEHOLDER_KEY),
        input_label: text(PASTE_LABEL_KEY),
        submit_label: text(if pasting { PASTE_CHECKING_KEY } else { PASTE_SUBMIT_KEY }),
        checking: pasting,
        disabled: pasting,
        plain_enter_submits: false,
        paste_error,
        redirect: flow.redirect_url.as_ref().map(|url| {
            let template = message(AUTHORIZE_REDIRECT_KEY).unwrap_or(AUTHORIZE_REDIRECT_KEY);
            let url = reveal_hidden_characters(url);
            line(
                DIM_LINE_CLASS,
                None,
                interpolate_message(template, &[("url", url.as_str())]),
            )
        }),
        wait: line(DIM_LINE_CLASS, None, text(AUTHORIZE_WAIT_KEY)),
    }
}

/// The link's text and target: the sign-in page as it is, or nothing.
pub fn authorize_link_text(panel: &McpSignInAuthorize) -> Option<String> {
    panel.link.as_ref().map(|link| reveal_hidden_characters(link))
}

/// The authorize panel's heading line, as the row puts it: the message, then
/// the link (or the address as text) and the wait.
pub fn authorize_hint(panel: &McpSignInAuthorize) -> String {
    match (&panel.link, &panel.not_a_link) {
        (Some(link), _) => format!(
            "{} {}",
            message(AUTHORIZE_LINK_KEY).unwrap_or(AUTHORIZE_LINK_KEY),
            reveal_hidden_characters(link)
        ),
        (None, Some(address)) => format!(
            "{} {}",
            message(AUTHORIZE_NOT_A_LINK_KEY).unwrap_or(AUTHORIZE_NOT_A_LINK_KEY),
            address
        ),
        (None, None) => message(AUTHORIZE_NOT_A_LINK_KEY).unwrap_or(AUTHORIZE_NOT_A_LINK_KEY).to_string(),
    }
}

/// The failure reason a row's `aria-describedby` cannot cover: a refusal's own
/// words for an unknown reason.
pub fn failure_reason_key(reason: &str) -> Option<&'static str> {
    mcp_sign_in_refusal_key(reason)
}

/// The phase's own key, if it has one.
pub fn phase_key(phase: McpSignInPhase) -> Option<&'static str> {
    mcp_sign_in_phase_key(phase)
}

/// The failure's own key, if it has one.
pub fn failure_key(failure: McpSignInFailure) -> &'static str {
    failure.message_key()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::lib_i18n_messages_en::message;

    fn flow(phase: McpSignInPhase) -> McpSignInFlowInfo {
        McpSignInFlowInfo {
            scope: McpScope::Global,
            name: "github".to_string(),
            flow_id: "flow-1".to_string(),
            config_key: "mcpServers.github".to_string(),
            phase,
            authorization_url: Some("https://github.com/login/oauth/authorize?client_id=abc".to_string()),
            redirect_url: Some("http://127.0.0.1:43117/callback".to_string()),
            expires_in_ms: 300_000,
            already_signed_in: false,
            refreshed: false,
            result: None,
            failure: None,
            error: None,
        }
    }

    fn oauth_server(signed_in: Option<bool>) -> McpSignInServer {
        McpSignInServer { signed_in, ..McpSignInServer::new(McpScope::Global, "github", true) }
    }

    #[test]
    fn mcp_sign_in_matches_source() {
        assert_eq!(message(SIGN_IN_LABEL_KEY), Some("Sign-in"));
        assert_eq!(message(SIGN_IN_HEADER_KEY), Some("Authorization header"));
        assert_eq!(message(SIGN_IN_SIGNED_IN_KEY), Some("Signed in."));
        assert_eq!(message(SIGN_IN_NOT_SIGNED_IN_KEY), Some("Not signed in."));
        assert_eq!(message(SIGN_IN_BUTTON_KEY), Some("Sign in"));
        assert_eq!(message(SIGN_IN_STARTING_KEY), Some("Starting…"));
        assert_eq!(message(SIGN_IN_CANCEL_KEY), Some("Cancel sign-in"));
        assert_eq!(message(SIGN_IN_CANCELLING_KEY), Some("Cancelling…"));
        assert_eq!(message(SIGN_IN_SIGN_OUT_KEY), Some("Sign out"));
        assert_eq!(message(SIGN_IN_SIGNING_OUT_KEY), Some("Signing out…"));
        assert_eq!(message(SIGN_IN_GONE_KEY).unwrap().len() > 0, true);
        assert_eq!(message(TEST_ERROR_KEY), Some("Error:"));
        assert_eq!(message(PASTE_SUBMIT_KEY), Some("Continue"));
        assert_eq!(message(PASTE_CHECKING_KEY), Some("Checking…"));
    }

    #[test]
    fn a_header_server_gets_no_row() {
        let mut server = McpSignInServer::new(McpScope::Global, "api", false);
        server.header_names = vec!["Authorization".to_string()];
        assert_eq!(mcp_sign_in_row_kind(&server), McpSignInRowKind::Hidden);
        assert!(mcp_sign_in_row_view(&server, &McpSignInRowProps::new()).is_none());

        // With a provider, or another header only, the row says how it signs in.
        let mut provider = server.clone();
        provider.auth_provider = Some("anthropic".to_string());
        let kind = mcp_sign_in_row_kind(&provider);
        assert!(matches!(kind, McpSignInRowKind::Header { .. }));
        if let McpSignInRowKind::Header { label, text } = kind {
            assert_eq!(label, "Sign-in");
            assert_eq!(text, "Sends the token of the pi provider anthropic: sign in to it under Settings › Models.");
        }
        let mut other = server.clone();
        other.header_names = vec!["X-Api-Key".to_string()];
        assert_eq!(
            mcp_sign_in_row_kind(&other),
            McpSignInRowKind::Header { label: "Sign-in".into(), text: "Authorization header".into() }
        );
        assert_eq!(mcp_sign_in_row_kind(&oauth_server(Some(true))), McpSignInRowKind::Full);
    }

    #[test]
    fn disabled_rules_match_source() {
        assert!(mcp_sign_in_disabled(false, true, false));
        assert!(!mcp_sign_in_disabled(false, false, false));
        assert!(mcp_sign_in_disabled(false, false, true));
        assert!(mcp_sign_out_disabled(true, false, false));
        assert!(mcp_sign_out_disabled(false, true, false));
        assert!(mcp_sign_out_disabled(false, false, true));
        assert!(!mcp_sign_out_disabled(false, false, false));
    }

    #[test]
    fn the_first_line_and_sign_out_offer() {
        assert_eq!(signed_in_text(&oauth_server(Some(true))), "Signed in.");
        assert_eq!(signed_in_text(&oauth_server(Some(false))), "Not signed in.");
        assert_eq!(signed_in_text(&oauth_server(None)), "Unknown: mcp-auth.json cannot be read.");
        let mut registration = oauth_server(Some(false));
        registration.oauth_state_stored = Some(true);
        assert_eq!(
            signed_in_text(&registration),
            "Not signed in, but a client registration or an unfinished sign-in is stored for this server."
        );

        assert!(offers_sign_out(&oauth_server(Some(true))));
        assert!(offers_sign_out(&oauth_server(None)));
        assert!(!offers_sign_out(&oauth_server(Some(false))));
        // A registration alone still offers Sign out.
        assert!(offers_sign_out(&registration));
    }

    #[test]
    fn an_idle_signed_in_row() {
        let server = oauth_server(Some(true));
        let view = mcp_sign_in_row_view(&server, &McpSignInRowProps::new()).unwrap();
        assert_eq!(view.label, "Sign-in");
        assert_eq!(view.tone, Some("plain"));
        assert_eq!(view.lines[0].text, "Signed in.");
        // Nothing is running: the two explanations follow.
        let texts = view.line_texts();
        assert_eq!(texts.len(), 3);
        assert_eq!(texts[1], "Signing in may replace what is stored for this server.");
        assert!(texts[2].starts_with("Sign out deletes what is stored for this server"));
        assert!(view.authorize.is_none());

        let sign_in = view.button("sign-in").unwrap();
        assert_eq!(sign_in.label, "Sign in");
        assert!(sign_in.primary && sign_in.small);
        assert!(!sign_in.disabled);
        assert_eq!(sign_in.described_by, None);
        let sign_out = view.button("sign-out").unwrap();
        assert_eq!(sign_out.label, "Sign out");
        assert!(!sign_out.primary);
        assert_eq!(view.button("cancel"), None);

        // Nothing stored: no Sign out, no explanations.
        let mut nothing = oauth_server(Some(false));
        nothing.oauth_state_stored = Some(false);
        let view = mcp_sign_in_row_view(&nothing, &McpSignInRowProps::new()).unwrap();
        assert_eq!(view.lines.len(), 1);
        assert_eq!(view.button("sign-out"), None);
        assert_eq!(view.button("sign-in").unwrap().label, "Sign in");
    }

    #[test]
    fn a_block_explains_the_sign_in_button() {
        let server = oauth_server(Some(true));
        let props = McpSignInRowProps { block: Some(McpTestBlock::McpOff), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let block_line = view.lines.iter().find(|line| line.described_by.as_deref() == Some("mcp-sign-in-block")).unwrap();
        assert_eq!(block_line.text, message(McpTestBlock::McpOff.message_key()).unwrap());
        let sign_in = view.button("sign-in").unwrap();
        assert!(sign_in.disabled);
        assert_eq!(sign_in.described_by.as_deref(), Some("mcp-sign-in-block"));
        // The explanations are gone while it is blocked.
        assert!(view.line_texts().iter().all(|text| !text.contains("Signing in may replace")));

        // A notice above the list already says it: the line does not repeat it.
        let props = McpSignInRowProps {
            block: Some(McpTestBlock::McpOff),
            block_said_by: Some("mcp-notice-1".to_string()),
            ..McpSignInRowProps::new()
        };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        assert!(!view.lines.iter().any(|line| line.described_by.as_deref() == Some("mcp-sign-in-block")));
        assert_eq!(view.button("sign-in").unwrap().described_by.as_deref(), Some("mcp-notice-1"));

        // Sign out's own block explains it, and falls back to the block line.
        let props = McpSignInRowProps {
            block: Some(McpTestBlock::ProjectUntrusted),
            sign_out_block: Some(McpTestBlock::ProjectUntrusted),
            ..McpSignInRowProps::new()
        };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let sign_out = view.button("sign-out").unwrap();
        assert!(sign_out.disabled);
        assert_eq!(sign_out.described_by.as_deref(), Some("mcp-sign-in-block"));
        let props = McpSignInRowProps { sign_out_block: Some(McpTestBlock::Invalid), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        assert_eq!(view.button("sign-out").unwrap().described_by.as_deref(), Some("mcp-sign-out-block"));
        let sign_out_line = view.lines.iter().find(|line| line.described_by.as_deref() == Some("mcp-sign-out-block")).unwrap();
        assert_eq!(sign_out_line.class, DIM_LINE_CLASS);
    }

    #[test]
    fn a_running_sign_in_offers_cancel_instead() {
        let server = oauth_server(Some(false));
        let run = McpSignInRun { flow: Some(flow(McpSignInPhase::Starting)), ..McpSignInRun::default() };
        let props = McpSignInRowProps { run: Some(run), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let texts = view.line_texts();
        assert!(texts.iter().any(|text| text.contains("Preparing the sign-in")));
        assert_eq!(view.button("sign-in"), None);
        let cancel = view.button("cancel").unwrap();
        assert_eq!(cancel.label, "Cancel sign-in");
        assert!(!cancel.disabled);
        // Sign out is not offered while a sign-in runs.
        assert_eq!(view.button("sign-out"), None);
        assert!(view.authorize.is_none());

        // Starting is busy, and Sign in waits for a sign-out on its way.
        let run = McpSignInRun { starting: true, ..McpSignInRun::default() };
        let props = McpSignInRowProps { run: Some(run), signing_out: true, ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let sign_in = view.button("sign-in").unwrap();
        assert_eq!(sign_in.label, "Starting…");
        assert!(sign_in.busy);
        assert!(sign_in.disabled);
    }

    #[test]
    fn authorize_shows_the_page_and_the_paste_box() {
        let server = oauth_server(Some(false));
        let run = McpSignInRun { flow: Some(flow(McpSignInPhase::Authorize)), ..McpSignInRun::default() };
        let props = McpSignInRowProps { run: Some(run), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let authorize = view.authorize.as_ref().unwrap();
        assert!(authorize.message.starts_with("Open the sign-in page and approve access."));
        assert_eq!(authorize.link.as_deref(), Some("https://github.com/login/oauth/authorize?client_id=abc"));
        assert_eq!(authorize.not_a_link, None);
        assert_eq!(authorize.input_label, "Address the browser landed on");
        assert_eq!(authorize.placeholder, "http://127.0.0.1:…/callback?code=…");
        assert_eq!(authorize.submit_label, "Continue");
        assert!(!authorize.checking && !authorize.disabled);
        assert!(!authorize.plain_enter_submits);
        assert_eq!(
            authorize.redirect.as_ref().unwrap().text,
            "After you approve, the browser is sent to http://127.0.0.1:43117/callback, which only the computer running Pi Web can open."
        );
        assert_eq!(authorize.wait.text, "Pi Web waits up to 5 minutes from the start of the sign-in.");
        assert!(authorize_hint(authorize).starts_with("Sign-in page: https://github.com/login/oauth/authorize"));

        // A paste is checked: the box waits, and a refused one says why.
        let mut flow = flow(McpSignInPhase::Authorize);
        flow.authorization_url = Some("javascript:alert(1)".to_string());
        let run = McpSignInRun {
            flow: Some(flow),
            pasting: true,
            paste_error: Some(McpActionFailure {
                error: "redirect_uri is not registered".to_string(),
                reason: Some("redirect-denied".to_string()),
                timed_out: false,
                ..McpActionFailure::default()
            }),
            ..McpSignInRun::default()
        };
        let props = McpSignInRowProps { run: Some(run), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let authorize = view.authorize.as_ref().unwrap();
        assert_eq!(authorize.link, None);
        assert_eq!(authorize.not_a_link.as_deref(), Some("javascript:alert(1)"));
        assert_eq!(authorize.submit_label, "Checking…");
        assert!(authorize.checking && authorize.disabled);
        let paste_error = authorize.paste_error.as_ref().unwrap();
        assert_eq!(paste_error.role, Some("alert"));
        assert!(paste_error.text.starts_with("That address does not finish this sign-in:"));
        assert!(paste_error.text.contains("redirect_uri is not registered"));
        assert!(authorize_hint(authorize).starts_with("The server's sign-in page is not a web address"));
    }

    #[test]
    fn a_locked_cancel_and_the_finishing_phase() {
        let server = oauth_server(Some(false));
        let run = McpSignInRun { flow: Some(flow(McpSignInPhase::Finishing)), ..McpSignInRun::default() };
        let props = McpSignInRowProps { run: Some(run), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let cancel = view.button("cancel").unwrap();
        assert!(cancel.disabled);
        assert_eq!(cancel.described_by.as_deref(), Some("mcp-sign-in-no-cancel"));
        let no_cancel = view.lines.iter().find(|line| line.described_by.as_deref() == Some("mcp-sign-in-no-cancel")).unwrap();
        assert_eq!(no_cancel.text, "The authorization server has answered, so this step can no longer be cancelled.");
        assert_eq!(view.lines[1].role, Some("status"));
    }

    #[test]
    fn failures_and_how_it_ended() {
        let server = oauth_server(Some(false));
        // A request that timed out: the sign-in may still have started.
        let run = McpSignInRun {
            error: Some(McpActionFailure { timed_out: true, ..McpActionFailure::default() }),
            ..McpSignInRun::default()
        };
        let props = McpSignInRowProps { run: Some(run), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let line = view.lines.iter().find(|line| line.class == ERROR_LINE_CLASS).unwrap();
        assert_eq!(
            line.text,
            format!("Could not sign in: {}", message(SIGN_IN_REQUEST_TIMED_OUT_KEY).unwrap())
        );
        assert_eq!(line.role, Some("alert"));

        // A sign-in that ended: its outcome, and the SDK's words.
        let mut ended_flow = flow(McpSignInPhase::Failed);
        ended_flow.error = Some("invalid_grant: expired".to_string());
        let run = McpSignInRun { flow: Some(ended_flow), ..McpSignInRun::default() };
        let props = McpSignInRowProps { run: Some(run), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let status = view.lines.iter().find(|line| line.role == Some("status")).unwrap();
        assert_eq!(status.text, "The sign-in failed.");
        let error = view.lines.iter().find(|line| line.class == ERROR_LINE_CLASS).unwrap();
        assert_eq!(error.text, "Error: invalid_grant: expired");

        // Gone: the panel no longer knows the flow.
        let run = McpSignInRun { gone: true, flow: Some(flow(McpSignInPhase::Authorize)), ..McpSignInRun::default() };
        let props = McpSignInRowProps { run: Some(run), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&server, &props).unwrap();
        let gone = view.lines.iter().find(|line| line.class == WARNING_LINE_CLASS).unwrap();
        assert!(gone.text.starts_with("Pi Web no longer knows this sign-in"));
        assert_eq!(view.button("sign-in").unwrap().label, "Sign in");

        // Signed out: what it removed.
        let run = McpSignInRun { signed_out: Some(true), ..McpSignInRun::default() };
        let props = McpSignInRowProps { run: Some(run), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&oauth_server(Some(false)), &props).unwrap();
        assert_eq!(view.lines[1].text, "Signed out: the tokens stored for this server were deleted.");
        let run = McpSignInRun { signed_out: Some(false), ..McpSignInRun::default() };
        let props = McpSignInRowProps { run: Some(run), ..McpSignInRowProps::new() };
        let view = mcp_sign_in_row_view(&oauth_server(Some(false)), &props).unwrap();
        assert_eq!(view.lines[1].text, "Nothing was stored for this server, so there was nothing to sign out of.");
    }

    #[test]
    fn failure_texts_prefer_sign_in_words() {
        let timed_out = McpActionFailure { timed_out: true, ..McpActionFailure::default() };
        assert_eq!(sign_in_failure_text(&timed_out, SIGN_IN_REQUEST_TIMED_OUT_KEY), message(SIGN_IN_REQUEST_TIMED_OUT_KEY).unwrap());
        let refused = McpActionFailure {
            reason: Some("invalid-request".to_string()),
            error: "bad".to_string(),
            ..McpActionFailure::default()
        };
        assert_eq!(
            sign_in_failure_text(&refused, SIGN_IN_REQUEST_TIMED_OUT_KEY),
            "Pi Web refused the request because it does not name a server it can sign in to."
        );
        // `internal` keeps the SDK's words.
        let internal = McpActionFailure { reason: Some("internal".to_string()), error: "boom".to_string(), ..McpActionFailure::default() };
        assert_eq!(sign_in_failure_text(&internal, SIGN_IN_REQUEST_TIMED_OUT_KEY), "boom");
        // Another reason is the shared `mcp.reason.*` table.
        let other = McpActionFailure { reason: Some("file".to_string()), error: "raw".to_string(), ..McpActionFailure::default() };
        assert!(sign_in_failure_text(&other, SIGN_IN_REQUEST_TIMED_OUT_KEY).starts_with("Pi Web cannot read this entry"));
        // No reason at all: the error as it is.
        let bare = McpActionFailure { error: "network down".to_string(), ..McpActionFailure::default() };
        assert_eq!(sign_in_failure_text(&bare, SIGN_IN_REQUEST_TIMED_OUT_KEY), "network down");
        assert_eq!(failure_reason_key("file"), Some("mcp.signIn.refused.file"));
        assert_eq!(phase_key(McpSignInPhase::Authorize), None);
        assert_eq!(phase_key(McpSignInPhase::Starting), Some("mcp.signIn.phase.starting"));
        assert_eq!(failure_key(McpSignInFailure::ConnectFailed), "mcp.signIn.failed.connect-failed");
    }
}

#[cfg(test)]
mod mcp_sign_in_comp_depth_tests {
    use super::*;

    #[test]
    fn buttons_disable_for_starting_signing_out_and_blocks() {
        assert!(!mcp_sign_in_disabled(false, false, false));
        assert!(mcp_sign_in_disabled(true, false, false));
        assert!(mcp_sign_in_disabled(false, true, false));
        assert!(mcp_sign_in_disabled(false, false, true));
        assert!(!mcp_sign_out_disabled(false, false, false));
        assert!(mcp_sign_out_disabled(true, false, false));
        assert!(mcp_sign_out_disabled(false, true, false));
        assert!(mcp_sign_out_disabled(false, false, true));
    }

    #[test]
    fn phase_and_failure_keys_cover_every_variant() {
        assert_eq!(phase_key(McpSignInPhase::Connecting), Some("mcp.signIn.phase.connecting"));
        assert_eq!(phase_key(McpSignInPhase::Starting), Some("mcp.signIn.phase.starting"));
        assert_eq!(phase_key(McpSignInPhase::Authorize), None);
        assert_eq!(phase_key(McpSignInPhase::Finishing), Some("mcp.signIn.phase.finishing"));
        assert_eq!(phase_key(McpSignInPhase::Done), None);
        assert_eq!(phase_key(McpSignInPhase::Failed), None);
        assert_eq!(phase_key(McpSignInPhase::Cancelled), None);
        assert_eq!(phase_key(McpSignInPhase::Expired), None);
        assert_eq!(failure_key(McpSignInFailure::ConnectFailed), "mcp.signIn.failed.connect-failed");
        assert_eq!(failure_key(McpSignInFailure::QueueTimedOut), "mcp.signIn.failed.queue-timed-out");
        assert_eq!(failure_key(McpSignInFailure::SignInFailed), "mcp.signIn.failed.sign-in-failed");
        assert_eq!(failure_key(McpSignInFailure::Internal), "mcp.signIn.failed.internal");
        assert_eq!(failure_reason_key("server-invalid"), Some("mcp.signIn.blocked.invalid"));
        assert_eq!(failure_reason_key("not-a-reason"), None);
    }
}
