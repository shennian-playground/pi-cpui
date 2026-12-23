//! Translated from pi-web hooks/useTokenMenu.ts (state core).

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenMenuState {
    pub key: Option<String>,
    pub open: bool,
    pub index: usize,
}

impl TokenMenuState {
    pub fn fresh(key: Option<String>) -> Self {
        let open = key.is_some();
        Self { key, open, index: 0 }
    }

    pub fn clamp(&mut self, item_count: usize) {
        let last = item_count.saturating_sub(1);
        if self.index > last {
            self.index = last;
        }
    }

    pub fn close(&mut self) {
        self.open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn token_menu_matches_source() {
        let mut state = TokenMenuState::fresh(Some("/x".into()));
        assert!(state.open);
        state.index = 9;
        state.clamp(3);
        assert_eq!(state.index, 2);
    }
}
