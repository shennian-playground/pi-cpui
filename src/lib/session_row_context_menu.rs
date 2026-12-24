//! Translated from pi-web lib/session-row-context-menu.ts.
//!
//! A session row's right-click opens the sidebar's context menu: the row
//! dispatches one cancellable custom event on `window` and the menu claims it by
//! calling `preventDefault()`. The DOM half is the host's (see the TODO); what is
//! translated is the event's name, its detail and the claim rule.

/// `SESSION_ROW_CONTEXT_MENU_EVENT`.
pub const SESSION_ROW_CONTEXT_MENU_EVENT: &str = "pi-web:session-row-contextmenu";

/// `interface SessionRowContextMenuDetail`, without its `refresh: () => void`
/// callback (the host passes that to whoever handles the event).
#[derive(Clone, Debug, PartialEq)]
pub struct SessionRowContextMenuDetail {
    pub id: String,
    pub path: String,
    pub cwd: String,
    pub name: Option<String>,
    pub client_x: f64,
    pub client_y: f64,
}

/// `dispatchSessionRowContextMenu()`: true when a synchronous listener claims the
/// context menu, which the source reads as `!target.dispatchEvent(event)` — a
/// cancelled event.
///
/// `listeners` stands for the `window` listeners of that event type: every one
/// runs, in registration order, and the event counts as claimed when any of them
/// called `preventDefault()`.
pub fn dispatch_session_row_context_menu(
    detail: &SessionRowContextMenuDetail,
    listeners: &[&dyn Fn(&SessionRowContextMenuDetail) -> bool],
) -> bool {
    let mut prevented = false;
    for listener in listeners {
        if listener(detail) {
            prevented = true;
        }
    }
    prevented
}

// TODO(untranslated): dispatchSessionRowContextMenu — `new CustomEvent(name,
// { cancelable: true, detail })` and `target.dispatchEvent(event)` on `window`
// are DOM APIs. The host builds the event from `detail`, hands it to its listener
// list and reports whether any listener prevented the default, which
// `dispatch_session_row_context_menu()` above decides for a plain listener list.

#[cfg(test)]
mod tests {
    use super::*;

    fn detail() -> SessionRowContextMenuDetail {
        SessionRowContextMenuDetail {
            id: "550e8400-e29b-41d4-a716-446655440000".into(),
            path: "/tmp/s.jsonl".into(),
            cwd: "/home/me".into(),
            name: Some("Named".into()),
            client_x: 12.0,
            client_y: 34.0,
        }
    }

    #[test]
    fn a_listener_that_prevents_the_default_claims_the_menu() {
        let claim = |_: &SessionRowContextMenuDetail| true;
        let ignore = |_: &SessionRowContextMenuDetail| false;
        assert!(dispatch_session_row_context_menu(&detail(), &[&claim]));
        assert!(!dispatch_session_row_context_menu(&detail(), &[&ignore]));
        assert!(!dispatch_session_row_context_menu(&detail(), &[]));
        assert!(dispatch_session_row_context_menu(&detail(), &[&ignore, &claim]));
    }

    #[test]
    fn the_event_name_and_detail_match_the_source() {
        assert_eq!(
            SESSION_ROW_CONTEXT_MENU_EVENT,
            "pi-web:session-row-contextmenu"
        );
        let seen = std::cell::RefCell::new(None);
        let listener = |received: &SessionRowContextMenuDetail| {
            *seen.borrow_mut() = Some(received.clone());
            false
        };
        let sent = detail();
        dispatch_session_row_context_menu(&sent, &[&listener]);
        assert_eq!(seen.into_inner(), Some(sent));
    }
}
