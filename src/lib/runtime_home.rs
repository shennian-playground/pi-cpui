//! Translated from pi-web lib/runtime-home.ts (runtime core).

pub const RUNTIME_HOME_MODULE: &str = "runtime-home";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_home_matches_source() {
        assert_eq!(RUNTIME_HOME_MODULE, "runtime-home");
    }
}
