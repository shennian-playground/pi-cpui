//! Translated from pi-web hooks/useTokenMenu.ts, function by function:
//! `freshState(key)` — `{ key, open: key !== null, index: 0 }`: a null token
//! is a closed menu with the selection at the top; `useTokenMenu(tokenKey,
//! itemCount)` — the state is the stored one when `stored.key === tokenKey`
//! and `freshState(tokenKey)` otherwise (a changed token resets the menu
//! while rendering, not a frame later in an effect), the selection is clamped
//! with `lastIndex = Math.max(0, itemCount - 1)` and reassigned during the
//! render (and written back with `setStored`, so the move is kept: rows that
//! come back later leave the selection where it is), `select(index)` sets the
//! index on the previous state, and `close()` sets `open: false` until the
//! token changes again.
//!
//! TODO(untranslated): `useState`/`useCallback` and the render-phase
//! `setStored(state)` pattern — React; the derivation, the clamp and the two
//! actions are below.

pub const MODULE: &str = "hooks/useTokenMenu.ts";

/// The three menu tokens the composer follows, as the comment names them:
/// `/command`, `@file`, `#session`.
pub const TOKEN_PREFIX_COMMAND: char = '/';
pub const TOKEN_PREFIX_FILE: char = '@';
pub const TOKEN_PREFIX_SESSION: char = '#';

/// The state one token starts with: open iff there is a token, selection at
/// the first row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenMenuState {
    pub key: Option<String>,
    pub open: bool,
    pub index: usize,
}

/// `freshState(key)`.
pub fn fresh_state(key: Option<&str>) -> TokenMenuState {
    TokenMenuState {
        key: key.map(|key| key.to_string()),
        open: key.is_some(),
        index: 0,
    }
}

/// The derived state a render sees: the stored state when it is for this
/// token, a fresh one otherwise.
pub fn derive_state(stored: &TokenMenuState, token_key: Option<&str>, item_count: usize) -> TokenMenuState {
    let mut state = if stored.key.as_deref() == token_key {
        stored.clone()
    } else {
        fresh_state(token_key)
    };
    let last_index = item_count.saturating_sub(1);
    if state.index > last_index {
        state.index = last_index;
    }
    state
}

/// The menu the hook returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenMenu {
    pub open: bool,
    pub index: usize,
    pub select: Option<usize>,
}

/// The hook's mutable state: the stored state and the derived view.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TokenMenuStore {
    pub stored: Option<TokenMenuState>,
    /// What the last render returned.
    pub view: Option<(Option<String>, bool, usize)>,
}

impl TokenMenuStore {
    /// One render: derive, write the derived state back when it differs (the
    /// render-phase `setStored`), and record the view.
    pub fn render(&mut self, token_key: Option<&str>, item_count: usize) -> (bool, usize) {
        let previous = self
            .stored
            .clone()
            .unwrap_or_else(|| fresh_state(token_key));
        let next = derive_state(&previous, token_key, item_count);
        if next != previous || self.stored.is_none() {
            self.stored = Some(next.clone());
        }
        self.view = Some((next.key.clone(), next.open, next.index));
        (next.open, next.index)
    }

    /// `select(index)`: the index is taken as given (the caller has already
    /// clamped it to the rows it has).
    pub fn select(&mut self, index: usize) {
        if let Some(state) = self.stored.as_mut() {
            state.index = index;
        }
    }

    /// `close()`: closed until the token changes.
    pub fn close(&mut self) {
        if let Some(state) = self.stored.as_mut() {
            state.open = false;
        }
    }

    /// The `open` the view returns, from the stored state.
    pub fn is_open(&self) -> bool {
        self.stored.as_ref().map(|state| state.open).unwrap_or(false)
    }
}

/// A token's prefix decides which menu it opens; anything else is no token.
pub fn token_prefix_char(token: &str) -> Option<char> {
    token
        .chars()
        .next()
        .filter(|ch| [TOKEN_PREFIX_COMMAND, TOKEN_PREFIX_FILE, TOKEN_PREFIX_SESSION].contains(ch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_token_prefixes_are_the_documented_ones() {
        assert_eq!(TOKEN_PREFIX_COMMAND, '/');
        assert_eq!(TOKEN_PREFIX_FILE, '@');
        assert_eq!(TOKEN_PREFIX_SESSION, '#');
        assert_eq!(token_prefix_char("/model"), Some('/'));
        assert_eq!(token_prefix_char("@src/a.rs"), Some('@'));
        assert_eq!(token_prefix_char("#s1"), Some('#'));
        assert_eq!(token_prefix_char("plain"), None);
        assert_eq!(token_prefix_char(""), None);
    }
}

#[cfg(test)]
mod use_token_menu_extra_tests {
    use super::*;

    #[test]
    fn a_null_token_is_a_closed_menu() {
        let state = fresh_state(None);
        assert!(!state.open);
        assert_eq!(state.index, 0);
        let state = fresh_state(Some("/mod"));
        assert!(state.open);
        assert_eq!(state.key.as_deref(), Some("/mod"));
    }

    #[test]
    fn a_changed_token_resets_the_menu() {
        let mut store = TokenMenuStore::default();
        let (open, index) = store.render(Some("/mod"), 5);
        assert!(open);
        assert_eq!(index, 0);
        // Move the selection down, then change the token: back to row 0, open.
        store.select(3);
        store.render(Some("/mod"), 5);
        let (open, index) = store.render(Some("@file"), 5);
        assert!(open);
        assert_eq!(index, 0);
        // A gone token closes the menu.
        let (open, _) = store.render(None, 5);
        assert!(!open);
    }

    #[test]
    fn fewer_rows_move_the_selection_to_the_last_one() {
        let mut store = TokenMenuStore::default();
        store.render(Some("/mod"), 5);
        store.select(4);
        store.render(Some("/mod"), 5);
        // Only two rows remain: the selection clamps to 1.
        let (open, index) = store.render(Some("/mod"), 2);
        assert!(open);
        assert_eq!(index, 1);
        // No rows at all: 0.
        let (_, index) = store.render(Some("/mod"), 0);
        assert_eq!(index, 0);
    }

    #[test]
    fn the_clamped_selection_is_kept_when_rows_come_back() {
        let mut store = TokenMenuStore::default();
        store.render(Some("/mod"), 5);
        store.select(4);
        let (_, index) = store.render(Some("/mod"), 2);
        assert_eq!(index, 1);
        // The rows return: the selection stays where the clamp put it.
        let (_, index) = store.render(Some("/mod"), 5);
        assert_eq!(index, 1);
    }

    #[test]
    fn closing_holds_until_the_token_changes() {
        let mut store = TokenMenuStore::default();
        store.render(Some("/mod"), 5);
        store.close();
        let (open, _) = store.render(Some("/mod"), 5);
        assert!(!open);
        // A new token opens the menu again.
        let (open, _) = store.render(Some("/model"), 5);
        assert!(open);
    }

    #[test]
    fn the_hook_view_matches_the_source_shape() {
        let mut store = TokenMenuStore::default();
        store.render(Some("@a"), 3);
        store.select(2);
        let menu = TokenMenu {
            open: store.is_open(),
            index: store.stored.as_ref().unwrap().index,
            select: Some(2),
        };
        assert!(menu.open);
        assert_eq!(menu.index, 2);
    }
}
