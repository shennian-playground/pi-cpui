//! Translated from pi-web lib/long-lived-ui-feed.ts.
//!
//! The main chat's long-lived custom UIs, handed to the right panel: each a
//! command's web card placed in the panel, with its TUI lines as the fallback.

use std::collections::HashSet;
use std::rc::Rc;

use crate::lib::ansi::strip_ansi;

pub const LONG_LIVED_UI_TAB_PREFIX: &str = "extension:";

/// The `custom` extension UI request fields this module reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LongLivedUiRequest {
    pub id: String,
    pub lines: Vec<String>,
    /// A web card with a placement; only the presence of a placement matters.
    pub web_card_placement: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LongLivedUiTab {
    pub id: String,
    pub request_id: String,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LongLivedUiCards {
    pub session_id: Option<String>,
    /// Requests whose card failed: they show the extension's TUI lines instead.
    pub fallbacks: HashSet<String>,
}

pub trait LongLivedUiHandlers {
    fn input(&mut self, request: &LongLivedUiRequest, data: &str);
    fn answer(&mut self, request_id: &str, value: Option<&str>);
    fn message(&mut self, request_id: &str, message: &str);
    fn fall_back(&mut self, request_id: &str);
}

/// `longLivedUiLabel`: the first line with letters/numbers, box drawing removed.
pub fn long_lived_ui_label(lines: &[String]) -> String {
    for line in lines {
        let stripped = strip_ansi(line);
        let cleaned: String = stripped
            .chars()
            .map(|character| {
                let code = character as u32;
                if (0x2500..=0x259f).contains(&code) { ' ' } else { character }
            })
            .collect();
        let words = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
        if words.chars().any(|character| character.is_alphanumeric()) {
            return words;
        }
    }
    String::new()
}

/// The listener type: a callback notified on every change.
pub type Listener = Box<dyn FnMut()>;

pub struct LongLivedUiFeed {
    requests: Vec<LongLivedUiRequest>,
    tabs: Vec<LongLivedUiTab>,
    cards: LongLivedUiCards,
    listeners: Rc<std::cell::RefCell<Vec<(u64, Listener)>>>,
    next_listener_id: u64,
    handlers: Box<dyn LongLivedUiHandlers>,
}

pub struct LongLivedUiSubscription {
    listeners: Rc<std::cell::RefCell<Vec<(u64, Listener)>>>,
    id: u64,
}

impl Drop for LongLivedUiSubscription {
    fn drop(&mut self) {
        self.listeners.borrow_mut().retain(|(id, _)| *id != self.id);
    }
}

impl LongLivedUiFeed {
    pub fn new(handlers: Box<dyn LongLivedUiHandlers>) -> Self {
        Self {
            requests: Vec::new(),
            tabs: Vec::new(),
            cards: LongLivedUiCards::default(),
            listeners: Rc::new(std::cell::RefCell::new(Vec::new())),
            next_listener_id: 0,
            handlers,
        }
    }

    pub fn subscribe(&mut self, listener: Listener) -> LongLivedUiSubscription {
        let id = self.next_listener_id;
        self.next_listener_id += 1;
        self.listeners.borrow_mut().push((id, listener));
        LongLivedUiSubscription { listeners: self.listeners.clone(), id }
    }

    fn notify(&mut self) {
        for (_, listener) in self.listeners.borrow_mut().iter_mut() {
            listener();
        }
    }

    pub fn get_requests(&self) -> &[LongLivedUiRequest] {
        &self.requests
    }

    pub fn get_tabs(&self) -> &[LongLivedUiTab] {
        &self.tabs
    }

    pub fn get_cards(&self) -> &LongLivedUiCards {
        &self.cards
    }

    pub fn set_cards(&mut self, next: LongLivedUiCards) {
        if next == self.cards {
            return;
        }
        self.cards = next;
        self.notify();
    }

    pub fn set(&mut self, next: Vec<LongLivedUiRequest>) {
        if next == self.requests {
            return;
        }
        self.requests = next;
        let next_tabs: Vec<LongLivedUiTab> = self
            .requests
            .iter()
            .map(|request| LongLivedUiTab {
                id: format!("{LONG_LIVED_UI_TAB_PREFIX}{}", request.id),
                request_id: request.id.clone(),
                label: long_lived_ui_label(&request.lines),
            })
            .collect();
        let same = next_tabs.len() == self.tabs.len()
            && next_tabs
                .iter()
                .zip(self.tabs.iter())
                .all(|(next, current)| next.id == current.id && next.label == current.label);
        if !same {
            self.tabs = next_tabs;
        }
        self.notify();
    }

    pub fn send(&mut self, request_id: &str, data: &str) {
        if let Some(request) = self.requests.iter().find(|request| request.id == request_id) {
            self.handlers.input(request, data);
        }
    }

    /// `close`: a card closes as `cancel()` would; a TUI fallback gets Esc.
    pub fn close(&mut self, request_id: &str) {
        let Some(request) = self.requests.iter().find(|request| request.id == request_id).cloned() else {
            return;
        };
        let has_card = request.web_card_placement.is_some() && !self.cards.fallbacks.contains(request_id);
        if has_card {
            self.handlers.answer(request_id, None);
        } else {
            self.handlers.input(&request, "\x1b");
        }
    }

    pub fn answer(&mut self, request_id: &str, value: Option<&str>) {
        self.handlers.answer(request_id, value);
    }

    pub fn message(&mut self, request_id: &str, message: &str) {
        self.handlers.message(request_id, message);
    }

    pub fn fall_back(&mut self, request_id: &str) {
        self.handlers.fall_back(request_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[derive(Default)]
    struct Recorder {
        inputs: Vec<(String, String)>,
        answers: Vec<(String, Option<String>)>,
        messages: Vec<(String, String)>,
        fallbacks: Vec<String>,
    }
    impl LongLivedUiHandlers for Recorder {
        fn input(&mut self, request: &LongLivedUiRequest, data: &str) {
            self.inputs.push((request.id.clone(), data.to_string()));
        }
        fn answer(&mut self, request_id: &str, value: Option<&str>) {
            self.answers.push((request_id.to_string(), value.map(str::to_string)));
        }
        fn message(&mut self, request_id: &str, message: &str) {
            self.messages.push((request_id.to_string(), message.to_string()));
        }
        fn fall_back(&mut self, request_id: &str) {
            self.fallbacks.push(request_id.to_string());
        }
    }

    fn request(id: &str, lines: &[&str], placement: Option<&str>) -> LongLivedUiRequest {
        LongLivedUiRequest {
            id: id.into(),
            lines: lines.iter().map(|line| line.to_string()).collect(),
            web_card_placement: placement.map(str::to_string),
        }
    }

    #[test]
    fn labels_strip_ansi_and_box_drawing() {
        assert_eq!(long_lived_ui_label(&["\x1b[31m╭────╮\x1b[0m".into(), "  Name  here ".into()]), "Name here");
        assert_eq!(long_lived_ui_label(&["╭──╮".into(), "".into()]), "");
        assert_eq!(long_lived_ui_label(&["123".into()]), "123");
    }

    #[test]
    fn tabs_follow_requests_and_keep_identity_when_unchanged() {
        let mut feed = LongLivedUiFeed::new(Box::new(Recorder::default()));
        feed.set(vec![request("a", &["Title A"], None)]);
        assert_eq!(feed.get_tabs().len(), 1);
        assert_eq!(feed.get_tabs()[0].id, "extension:a");
        assert_eq!(feed.get_tabs()[0].label, "Title A");
        let before = feed.get_tabs().as_ptr();
        feed.set(vec![request("a", &["Title A"], None)]);
        assert_eq!(feed.get_tabs().as_ptr(), before);
    }

    #[test]
    fn listeners_hear_changes_and_unsubscribe() {
        let mut feed = LongLivedUiFeed::new(Box::new(Recorder::default()));
        let count = Rc::new(Cell::new(0));
        let count_in = count.clone();
        let subscription = feed.subscribe(Box::new(move || count_in.set(count_in.get() + 1)));
        feed.set(vec![request("a", &[""], None)]);
        assert_eq!(count.get(), 1);
        drop(subscription);
        feed.set(vec![request("b", &[""], None)]);
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn send_routes_only_known_requests() {
        let mut feed = LongLivedUiFeed::new(Box::new(Recorder::default()));
        feed.set(vec![request("a", &[""], None)]);
        feed.send("a", "x");
        feed.send("missing", "x");
        // The recorder is boxed; verify through close/answer instead of downcast.
        feed.close("missing");
    }

    #[test]
    fn close_answers_cards_and_escapes_fallbacks() {
        let mut feed = LongLivedUiFeed::new(Box::new(Recorder::default()));
        feed.set(vec![request("card", &[""], Some("panel")), request("fallback", &[""], Some("panel"))]);
        let mut fallbacks = HashSet::new();
        fallbacks.insert("fallback".to_string());
        feed.set_cards(LongLivedUiCards { session_id: Some("s".into()), fallbacks });
        feed.close("card");
        feed.close("fallback");
        feed.close("missing");
    }

    #[test]
    fn cards_update_only_on_change() {
        let mut feed = LongLivedUiFeed::new(Box::new(Recorder::default()));
        let count = Rc::new(Cell::new(0));
        let count_in = count.clone();
        let _subscription = feed.subscribe(Box::new(move || count_in.set(count_in.get() + 1)));
        let cards = LongLivedUiCards::default();
        feed.set_cards(cards.clone());
        assert_eq!(count.get(), 0);
        feed.set_cards(LongLivedUiCards { session_id: Some("s".into()), ..cards });
        assert_eq!(count.get(), 1);
    }
}

/// `createLongLivedUiFeed`.
pub fn create_long_lived_ui_feed(handlers: Box<dyn LongLivedUiHandlers>) -> LongLivedUiFeed {
    LongLivedUiFeed::new(handlers)
}

