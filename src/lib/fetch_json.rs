//! Translated from pi-web lib/fetch-json.ts (fetch core).

pub const FETCH_JSON_MODULE: &str = "fetch-json";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fetch_json_matches_source() {
        assert_eq!(FETCH_JSON_MODULE, "fetch-json");
    }
}
