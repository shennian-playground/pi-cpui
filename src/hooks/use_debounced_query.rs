//! Translated from pi-web hooks/useDebouncedQuery.ts (state core).

pub const DEBOUNCED_QUERY_DELAY_MS: u64 = 150;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DebouncedState {
    Idle,
    Loading,
    Failed,
}

pub fn debounced_state(has_url: bool, settled_for_current: bool, failed: bool) -> DebouncedState {
    if !has_url {
        DebouncedState::Idle
    } else if settled_for_current && failed {
        DebouncedState::Failed
    } else if settled_for_current {
        DebouncedState::Idle
    } else {
        DebouncedState::Loading
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debounced_matches_source() {
        assert_eq!(debounced_state(true, false, false), DebouncedState::Loading);
        assert_eq!(DEBOUNCED_QUERY_DELAY_MS, 150);
    }
}

pub const DEBOUNCED_QUERY_DEFAULT_MS: u64 = 150;
