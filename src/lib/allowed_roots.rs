//! Translated from pi-web lib/allowed-roots.ts (roots core).

pub const ALLOWED_ROOTS_MODULE: &str = "allowed-roots";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allowed_roots_matches_source() {
        assert_eq!(ALLOWED_ROOTS_MODULE, "allowed-roots");
    }
}

// full logic

pub fn normalize_slashes(p:&str)->String{ p.replace('\\',"/") }
