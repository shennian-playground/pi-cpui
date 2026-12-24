//! Translated from pi-web lib/extension-ui-queue.ts, function by function.
//!
//! Blocking extension UI waits in arrival order, one entry per request id: the
//! dialogs (select / confirm / input / editor) in one queue, `ctx.ui.custom()`
//! panels in another. Several can be open at once — tools running in parallel,
//! each gated by a permission extension — and the server holds every one until it
//! is answered or closed, so a single slot would let a later request hide an
//! earlier one that then never gets a response.
//!
//! Every helper returns the queue it was given when nothing changes, so a
//! replayed request or a repeated close does not re-render. In JavaScript that is
//! array identity (`===`); here the queue is `Vec<Arc<T>>` and unchanged entries
//! keep their `Arc`, so `Arc::ptr_eq` answers the same question.

use std::collections::HashSet;
use std::sync::Arc;

/// The `webCard` a command may attach (`WebCardOnRequest`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WebCardOnRequest {
    /// `{ toolCallId: string }`: the card is a tool call's, rendered by the chat.
    ToolCall { tool_call_id: String },
    /// `{ placement: "float" | "panel"; props?: unknown }`.
    Placement { placement: String },
}

impl WebCardOnRequest {
    /// `"placement" in card`.
    pub fn placement(&self) -> Option<&str> {
        match self {
            WebCardOnRequest::ToolCall { .. } => None,
            WebCardOnRequest::Placement { placement } => Some(placement.as_str()),
        }
    }
}

/// The `extension_ui_request` event as the queue keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct ExtensionUiRequest {
    pub id: String,
    /// `select` / `confirm` / `input` / `editor` / `custom` / `notify` /
    /// `setStatus` / `setWidget` / `set_editor_text` / …
    pub method: String,
    /// `closed: true` once the server closed a custom panel.
    pub closed: Option<bool>,
    pub web_card: Option<WebCardOnRequest>,
}

impl ExtensionUiRequest {
    pub fn new(id: impl Into<String>, method: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            method: method.into(),
            closed: None,
            web_card: None,
        }
    }
}

/// `{ id: string }`: what the queue functions order and deduplicate by.
pub trait ExtensionUiId {
    fn ui_id(&self) -> &str;
}

impl ExtensionUiId for ExtensionUiRequest {
    fn ui_id(&self) -> &str {
        &self.id
    }
}

/// `isPanelWebCardRequest()`: a command's web card placed in the right panel:
/// open beside the chat, not waiting on the person.
pub fn is_panel_web_card_request(card: Option<&WebCardOnRequest>) -> bool {
    card.and_then(WebCardOnRequest::placement) == Some("panel")
}

/// `isBlockingExtensionUiRequest()`: a request whose answer gates the run.
/// Everything else (notify, setStatus, setWidget, …) only tells the UI
/// something. The TUI blocks on exactly these methods, so a host can tell a
/// session parked on a person from one that is only working. A command's web card
/// placed in the right panel is not one.
pub fn is_blocking_extension_ui_request(request: &ExtensionUiRequest) -> bool {
    match request.method.as_str() {
        "select" | "confirm" | "input" | "editor" => true,
        "custom" => request.closed != Some(true) && !is_panel_web_card_request(request.web_card.as_ref()),
        _ => false,
    }
}

/// `enqueueExtensionUiRequest()`: appends a request unless its id is already
/// waiting (SSE reconnects replay every pending request).
pub fn enqueue_extension_ui_request<T: ExtensionUiId>(
    queue: &[Arc<T>],
    request: Arc<T>,
) -> Vec<Arc<T>> {
    if queue.iter().any(|item| item.ui_id() == request.ui_id()) {
        return queue.to_vec();
    }
    let mut next = queue.to_vec();
    next.push(request);
    next
}

/// `upsertExtensionUiRequest()`: replaces the request with the same id where it
/// stands, or appends it. A custom panel re-sends its whole render under its id
/// on every change, and that render must neither move the panel in the queue nor
/// be dropped as a replay.
pub fn upsert_extension_ui_request<T: ExtensionUiId>(
    queue: &[Arc<T>],
    request: Arc<T>,
) -> Vec<Arc<T>> {
    match queue.iter().position(|item| item.ui_id() == request.ui_id()) {
        None => {
            let mut next = queue.to_vec();
            next.push(request);
            next
        }
        Some(index) => {
            if Arc::ptr_eq(&queue[index], &request) {
                return queue.to_vec();
            }
            let mut next = queue.to_vec();
            next[index] = request;
            next
        }
    }
}

/// `retainExtensionUiRequests()`: keeps only the requests the server still
/// holds. A close sent while this tab's event stream was down never arrives, and
/// the stale request would otherwise stay at the head of the queue, hiding every
/// request behind it.
pub fn retain_extension_ui_requests<T: ExtensionUiId>(
    queue: &[Arc<T>],
    ids: &HashSet<String>,
) -> Vec<Arc<T>> {
    if queue.iter().all(|item| ids.contains(item.ui_id())) {
        return queue.to_vec();
    }
    queue
        .iter()
        .filter(|item| ids.contains(item.ui_id()))
        .cloned()
        .collect()
}

/// `removeExtensionUiRequest()`: removes exactly the request with this id —
/// answered, cancelled, expired, or closed by Stop.
pub fn remove_extension_ui_request<T: ExtensionUiId>(queue: &[Arc<T>], id: &str) -> Vec<Arc<T>> {
    if !queue.iter().any(|item| item.ui_id() == id) {
        return queue.to_vec();
    }
    queue
        .iter()
        .filter(|item| item.ui_id() != id)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn confirm(id: &str) -> Arc<ExtensionUiRequest> {
        Arc::new(ExtensionUiRequest::new(id, "confirm"))
    }

    fn custom(id: &str, closed: bool) -> Arc<ExtensionUiRequest> {
        let mut request = ExtensionUiRequest::new(id, "custom");
        request.closed = if closed { Some(true) } else { None };
        Arc::new(request)
    }

    fn ids(queue: &[Arc<ExtensionUiRequest>]) -> Vec<String> {
        queue.iter().map(|request| request.id.clone()).collect()
    }

    #[test]
    fn only_the_methods_a_person_has_to_answer_count_as_blocking() {
        for method in ["select", "confirm", "input", "editor"] {
            let request = ExtensionUiRequest::new(method, method);
            assert!(is_blocking_extension_ui_request(&request), "{}", method);
        }
        assert!(is_blocking_extension_ui_request(&custom("open-panel", false)));

        for method in ["notify", "setStatus", "setWidget", "set_editor_text"] {
            let request = ExtensionUiRequest::new("x", method);
            assert!(!is_blocking_extension_ui_request(&request), "{}", method);
        }
        // A custom panel that has closed is no longer waiting on a person.
        assert!(!is_blocking_extension_ui_request(&custom("closed-panel", true)));
    }

    #[test]
    fn a_panel_placed_web_card_is_not_blocking() {
        let mut request = ExtensionUiRequest::new("card", "custom");
        request.web_card = Some(WebCardOnRequest::Placement {
            placement: "panel".into(),
        });
        assert!(is_panel_web_card_request(request.web_card.as_ref()));
        assert!(!is_blocking_extension_ui_request(&request));

        let mut floating = ExtensionUiRequest::new("card", "custom");
        floating.web_card = Some(WebCardOnRequest::Placement {
            placement: "float".into(),
        });
        assert!(!is_panel_web_card_request(floating.web_card.as_ref()));
        assert!(is_blocking_extension_ui_request(&floating));

        let mut tool_call = ExtensionUiRequest::new("card", "custom");
        tool_call.web_card = Some(WebCardOnRequest::ToolCall {
            tool_call_id: "t1".into(),
        });
        assert!(!is_panel_web_card_request(tool_call.web_card.as_ref()));
        assert!(is_blocking_extension_ui_request(&tool_call));
    }

    #[test]
    fn keeps_concurrent_requests_in_arrival_order() {
        let mut queue = Vec::new();
        queue = enqueue_extension_ui_request(&queue, confirm("a"));
        queue = enqueue_extension_ui_request(&queue, confirm("b"));
        queue = enqueue_extension_ui_request(&queue, confirm("c"));
        assert_eq!(ids(&queue), ["a", "b", "c"]);
    }

    #[test]
    fn answering_the_head_shows_the_next_and_closing_removes_only_that_id() {
        let queue = vec![confirm("a"), confirm("b"), confirm("c")];
        let after_answer = remove_extension_ui_request(&queue, "a");
        assert_eq!(ids(&after_answer), ["b", "c"]);
        let after_close = remove_extension_ui_request(&after_answer, "c");
        assert_eq!(ids(&after_close), ["b"]);
        assert_eq!(ids(&queue), ["a", "b", "c"], "the previous queue is not mutated");
    }

    #[test]
    fn a_replay_of_a_queued_dialog_neither_duplicates_nor_reorders_it() {
        let queue = vec![confirm("a"), confirm("b")];
        let replayed = enqueue_extension_ui_request(
            &enqueue_extension_ui_request(&queue, confirm("a")),
            confirm("b"),
        );
        assert_eq!(ids(&replayed), ["a", "b"]);
        assert!(Arc::ptr_eq(&replayed[0], &queue[0]));
        assert!(Arc::ptr_eq(&replayed[1], &queue[1]));
    }

    #[test]
    fn closing_an_id_that_is_not_queued_leaves_the_queue_untouched() {
        let queue = vec![confirm("a")];
        let untouched = remove_extension_ui_request(&queue, "missing");
        assert!(Arc::ptr_eq(&untouched[0], &queue[0]));
        assert!(remove_extension_ui_request(&remove_extension_ui_request(&queue, "a"), "a").is_empty());
    }

    #[test]
    fn stop_clears_every_queued_request_through_its_own_close_event() {
        let mut queue = vec![confirm("a"), confirm("b"), confirm("c")];
        for id in ["a", "b", "c"] {
            queue = remove_extension_ui_request(&queue, id);
        }
        assert!(queue.is_empty());
    }

    #[test]
    fn a_custom_panels_re_render_replaces_it_in_place() {
        let mut queue = Vec::new();
        queue = upsert_extension_ui_request(&queue, custom("a", false));
        queue = upsert_extension_ui_request(&queue, custom("b", false));
        queue = upsert_extension_ui_request(&queue, custom("b", false));
        queue = upsert_extension_ui_request(&queue, custom("a", false));
        assert_eq!(ids(&queue), ["a", "b"]);
        assert_eq!(remove_extension_ui_request(&queue, "a"), vec![queue[1].clone()]);
    }

    #[test]
    fn upserting_the_entry_already_queued_keeps_its_identity() {
        let request = custom("a", false);
        let queue = vec![request.clone()];
        let unchanged = upsert_extension_ui_request(&queue, request.clone());
        assert!(Arc::ptr_eq(&unchanged[0], &queue[0]));
        // A fresh render is a new entry, as `queue[index] === request` is false there.
        let fresh = upsert_extension_ui_request(&queue, custom("a", false));
        assert!(!Arc::ptr_eq(&fresh[0], &queue[0]));
    }

    #[test]
    fn a_reconnect_drops_requests_the_server_closed_keeping_the_rest_in_place() {
        let stale = confirm("a");
        let waiting = confirm("b");
        let queue = vec![stale, waiting.clone(), custom("c", false)];
        let server: HashSet<String> = ["b", "c", "d"].iter().map(|id| id.to_string()).collect();
        let reconciled = retain_extension_ui_requests(&queue, &server);
        assert_eq!(ids(&reconciled), ["b", "c"]);
        assert!(Arc::ptr_eq(&reconciled[0], &waiting), "a survivor keeps its typed input");

        let same: HashSet<String> = ["b", "c"].iter().map(|id| id.to_string()).collect();
        let again = retain_extension_ui_requests(&reconciled, &same);
        assert!(Arc::ptr_eq(&again[0], &reconciled[0]));
        assert!(retain_extension_ui_requests(&queue, &HashSet::new()).is_empty());
    }
}
