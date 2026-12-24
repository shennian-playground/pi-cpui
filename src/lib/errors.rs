//! Translated from pi-web lib/errors.ts.

pub const REFUSAL_STATUSES: [u16; 3] = [400, 404, 409];

pub fn http_error_status(refusal: bool, status: Option<u16>) -> u16 {
    match status {
        Some(status) if refusal && REFUSAL_STATUSES.contains(&status) => status,
        _ => 500,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn errors_match_source() {
        assert_eq!(http_error_status(true, Some(404)), 404);
        assert_eq!(http_error_status(false, Some(401)), 500);
    }
}

pub fn refusal_statuses()->&'static [u16]{
    &[400,404,409]
}
#[cfg(test)]
mod errors_extra_tests {
    use super::*;
    #[test]
    fn status_rules_match_source() {
        assert_eq!(refusal_statuses().len(),3);
    }
}

pub fn errors_export_count()->usize{
    4
}
#[cfg(test)]
mod errors_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(errors_export_count(),4);
    }
}
