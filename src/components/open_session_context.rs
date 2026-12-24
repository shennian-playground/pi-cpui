//! Translated from pi-web components/open-session-context.ts.
//!
//! `OpenSessionContext` is a React context holding a function that opens a
//! session inside this page, as picking its sidebar row does; it returns false
//! when the page cannot (the session is not listed), so the link it came from
//! is left to the browser. A link in the transcript (a quoted session's title)
//! reads it: a plain click must not reload the whole app.
//!
//! TODO(untranslated): `createContext` itself — React context and its provider
//! subscription have no Rust equivalent. The contract (the handler's signature,
//! its `null` default and what its answer means for the click) is translated.

/// `createContext<((sessionId: string) => boolean) | null>(null)`: the
/// default is no handler, which leaves every link to the browser.
#[derive(Clone, Copy, Default)]
pub struct OpenSessionContext {
    /// `null` until a provider supplies a handler.
    handler: Option<fn(&str) -> bool>,
}

impl std::fmt::Debug for OpenSessionContext {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OpenSessionContext")
            .field("handler", &self.handler.is_some())
            .finish()
    }
}

impl PartialEq for OpenSessionContext {
    fn eq(&self, other: &Self) -> bool {
        self.handler.map(|handler| handler as usize) == other.handler.map(|handler| handler as usize)
    }
}

impl OpenSessionContext {
    /// The context's default value: `null`.
    pub fn none() -> Self {
        OpenSessionContext { handler: None }
    }

    pub fn with_handler(handler: fn(&str) -> bool) -> Self {
        OpenSessionContext { handler: Some(handler) }
    }

    /// Whether a provider supplied a handler at all.
    pub fn is_supplied(&self) -> bool {
        self.handler.is_some()
    }

    /// Ask the page to open `session_id`; `false` when there is no handler or
    /// the page does not list the session.
    pub fn open(&self, session_id: &str) -> bool {
        match self.handler {
            Some(handler) => handler(session_id),
            None => false,
        }
    }

    /// What a link's click does: `preventDefault()` only when the page took the
    /// click, so an unlisted session still reloads through the browser.
    pub fn click_decision(&self, session_id: &str) -> OpenSessionClick {
        let opened = self.open(session_id);
        OpenSessionClick { opened, prevent_default: opened }
    }
}

/// The result of a click on an in-app session link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenSessionClick {
    /// The page opened the session.
    pub opened: bool,
    /// The click stays in the page: no navigation.
    pub prevent_default: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opens_known(session_id: &str) -> bool {
        session_id == "known"
    }

    #[test]
    fn open_session_context_matches_source() {
        let context = OpenSessionContext::none();
        assert!(!context.is_supplied());
        assert!(!context.open("known"));
        assert_eq!(context, OpenSessionContext::default());
        assert_eq!(context, OpenSessionContext::none());
    }

    #[test]
    fn supplied_handler_decides_the_click() {
        let context = OpenSessionContext::with_handler(opens_known);
        assert!(context.is_supplied());
        assert!(context.open("known"));
        assert!(!context.open("unknown"));
        let taken = context.click_decision("known");
        assert!(taken.opened && taken.prevent_default);
        let left = context.click_decision("unknown");
        assert!(!left.opened && !left.prevent_default);
    }
}
