//! Translated from pi-web hooks/useStoredChoice.ts (state core).

#[derive(Clone, Debug)]
pub struct StoredChoice<T> {
    pub key: String,
    pub value: T,
    pub fallback: T,
}

impl<T: Clone> StoredChoice<T> {
    pub fn new(key: &str, fallback: T) -> Self {
        Self { key: key.to_string(), value: fallback.clone(), fallback }
    }

    pub fn set(&mut self, next: T) {
        self.value = next;
    }

    pub fn reset(&mut self) {
        self.value = self.fallback.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stored_choice_matches_source() {
        let mut choice = StoredChoice::new("k", "below");
        choice.set("tab");
        assert_eq!(choice.value, "tab");
        choice.reset();
        assert_eq!(choice.value, "below");
    }
}
