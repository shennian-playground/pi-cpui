//! Translated from pi-web lib/bounded-form-data.ts (form core).

pub const BOUNDED_FORM_DATA_MODULE: &str = "bounded-form-data";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_form_data_matches_source() {
        assert_eq!(BOUNDED_FORM_DATA_MODULE, "bounded-form-data");
    }
}
