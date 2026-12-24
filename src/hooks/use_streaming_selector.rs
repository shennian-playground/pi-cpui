//! Translated from pi-web hooks/useStreamingSelector.ts, function by function:
//! `useStreamingSelector(store, select)` — a `useState` initialised from
//! `select(store.getState())` and a `useLayoutEffect` keyed on `[store,
//! select]` that subscribes `update = () => setValue(select(store.getState()))`,
//! calls `update()` once right away ("a chunk may have landed between this
//! render and the subscription") and returns `store.subscribe(update)`; a plain
//! state update rather than `useSyncExternalStore` because that one renders
//! every chunk on its own while state updates let React batch the chunks that
//! land before it renders. The three exported selectors: `selectIsStreaming`
//! (`state.isStreaming`), `selectHasStreamingContent`
//! (`Boolean(state.streamingMessage?.content.length)`) and
//! `selectStreamingMessage` (`state.streamingMessage`).
//!
//! TODO(untranslated): `useState`/`useLayoutEffect` and the `store.subscribe`
//! callback plumbing — React; the batching rationale, the immediate `update()`
//! and the selector rules are below.
//! Integration: `StreamingState`/`StreamingStore` live in
//! lib/streaming-message.ts (another line); only the fields the selectors read
//! are restated.

pub const MODULE: &str = "hooks/useStreamingSelector.ts";

/// The part of `StreamingState` this module's selectors read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StreamingState {
    pub is_streaming: bool,
    pub streaming_message: Option<StreamingMessage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamingMessage {
    pub content: String,
}

/// `selectIsStreaming`.
pub fn select_is_streaming(state: &StreamingState) -> bool {
    state.is_streaming
}

/// `selectHasStreamingContent`: `Boolean(state.streamingMessage?.content.length)`
/// — a message with an empty content string is falsy.
pub fn select_has_streaming_content(state: &StreamingState) -> bool {
    state
        .streaming_message
        .as_ref()
        .map(|message| !message.content.is_empty())
        .unwrap_or(false)
}

/// `selectStreamingMessage`.
pub fn select_streaming_message(state: &StreamingState) -> Option<StreamingMessage> {
    state.streaming_message.clone()
}

/// The hook's state: the selected value, whether the subscription is live and
/// how many renders a chunk caused (with batching, one per render, not one per
/// chunk).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamingSelectorState<T> {
    pub value: T,
    pub subscribed: bool,
    pub renders: u64,
}

impl<T: Clone> StreamingSelectorState<T> {
    /// `useState(() => select(store.getState()))`.
    pub fn new(state: &StreamingState, select: impl Fn(&StreamingState) -> T) -> Self {
        Self {
            value: select(state),
            subscribed: false,
            renders: 1,
        }
    }

    /// The layout effect: subscribe, then `update()` immediately — the state
    /// may have moved between render and subscription. Returns whether the
    /// value changed (which is what makes React render again).
    pub fn subscribe(&mut self, state: &StreamingState, select: impl Fn(&StreamingState) -> T) -> bool
    where
        T: PartialEq,
    {
        self.subscribed = true;
        self.update(state, select)
    }

    /// `update()`: `setValue(select(store.getState()))` — a state update, so
    /// chunks landing before the render batch into one render.
    pub fn update(&mut self, state: &StreamingState, select: impl Fn(&StreamingState) -> T) -> bool
    where
        T: PartialEq,
    {
        let next = select(state);
        if next == self.value {
            return false;
        }
        self.value = next;
        self.renders += 1;
        true
    }

    /// The effect's cleanup: `store.subscribe(update)` returned a remover.
    pub fn unsubscribe(&mut self) {
        self.subscribed = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(streaming: bool, content: Option<&str>) -> StreamingState {
        StreamingState {
            is_streaming: streaming,
            streaming_message: content.map(|content| StreamingMessage {
                content: content.to_string(),
            }),
        }
    }

    #[test]
    fn the_selectors_match_source() {
        assert!(select_is_streaming(&state(true, None)));
        assert!(!select_is_streaming(&state(false, None)));
        assert!(select_has_streaming_content(&state(true, Some("hi"))));
        assert!(!select_has_streaming_content(&state(true, Some(""))));
        assert!(!select_has_streaming_content(&state(true, None)));
        assert_eq!(
            select_streaming_message(&state(true, Some("hi"))),
            Some(StreamingMessage {
                content: "hi".to_string()
            })
        );
        assert_eq!(select_streaming_message(&state(false, None)), None);
    }
}

#[cfg(test)]
mod use_streaming_selector_extra_tests {
    use super::*;

    #[test]
    fn subscribing_catches_a_chunk_that_landed_meanwhile() {
        let before = StreamingState::default();
        let mut hook = StreamingSelectorState::new(&before, select_is_streaming);
        assert_eq!(hook.value, false);
        assert!(!hook.subscribed);

        // A chunk landed before the subscription: the immediate update picks
        // it up.
        let after = StreamingState {
            is_streaming: true,
            streaming_message: None,
        };
        assert!(hook.subscribe(&after, select_is_streaming));
        assert!(hook.value);
        assert!(hook.subscribed);
    }

    #[test]
    fn an_unchanged_selection_does_not_render() {
        let state = StreamingState {
            is_streaming: true,
            streaming_message: Some(StreamingMessage {
                content: "a".into(),
            }),
        };
        let mut hook = StreamingSelectorState::new(&state, select_is_streaming);
        let renders = hook.renders;
        assert!(!hook.update(&state, select_is_streaming));
        assert_eq!(hook.renders, renders);
        assert!(!hook.subscribe(&state, select_is_streaming));
    }

    #[test]
    fn a_content_growth_updates_the_content_selector() {
        let empty = StreamingState {
            is_streaming: true,
            streaming_message: Some(StreamingMessage {
                content: String::new(),
            }),
        };
        let mut hook = StreamingSelectorState::new(&empty, select_has_streaming_content);
        assert!(!hook.value);
        let grew = StreamingState {
            is_streaming: true,
            streaming_message: Some(StreamingMessage {
                content: "hello".into(),
            }),
        };
        assert!(hook.update(&grew, select_has_streaming_content));
        assert!(hook.value);
        // The selector only answers whether there is content; a further chunk
        // keeps it true and renders nothing.
        let more = StreamingState {
            is_streaming: true,
            streaming_message: Some(StreamingMessage {
                content: "hello world".into(),
            }),
        };
        assert!(!hook.update(&more, select_has_streaming_content));

        // The has-content selector flips once.
        let mut fresh = StreamingSelectorState::new(&empty, select_has_streaming_content);
        assert!(fresh.update(&grew, select_has_streaming_content));
        assert!(fresh.value);
    }

    #[test]
    fn the_message_selector_tracks_the_whole_message() {
        let first = StreamingState {
            is_streaming: true,
            streaming_message: Some(StreamingMessage {
                content: "a".into(),
            }),
        };
        let mut hook = StreamingSelectorState::new(&first, select_streaming_message);
        assert!(hook.value.is_some());
        // Streaming stopped: the message clears.
        let done = StreamingState::default();
        assert!(hook.update(&done, select_streaming_message));
        assert_eq!(hook.value, None);
        // The cleanup stops listening.
        hook.unsubscribe();
        assert!(!hook.subscribed);
    }
}
