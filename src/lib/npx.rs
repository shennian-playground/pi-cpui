//! Translated from pi-web lib/npx.ts (package core).

pub const NPX_MODULE: &str = "npx";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn npx_matches_source() {
        assert_eq!(NPX_MODULE, "npx");
    }
}
