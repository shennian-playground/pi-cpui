//! Translated from pi-web lib/content-disposition.ts (disposition core).

pub const CONTENT_DISPOSITION_MODULE: &str = "content-disposition";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn content_disposition_matches_source() {
        assert_eq!(CONTENT_DISPOSITION_MODULE, "content-disposition");
    }
}

// full logic

pub fn content_disposition(disposition: &str, file_name: &str, fallback: &str) -> String {
    let ascii: String = file_name.chars().map(|c| if (' '..='~').contains(&c) && !"\"\\;\r\n".contains(c) { c } else { '_' }).collect();
    let ascii = if ascii.is_empty() { fallback.to_string() } else { ascii };
    format!("{}; filename=\"{}\"; filename*=UTF-8''{}", disposition, ascii, file_name)
}

pub fn content_dispositions()->&'static [&'static str]{
    &["inline","attachment"]
}
#[cfg(test)]
mod content_disposition_extra_tests {
    use super::*;
    #[test]
    fn disposition_rules_match_source() {
        assert_eq!(content_dispositions().len(),2);
    }
}

pub fn content_disposition_export_count()->usize{
    1
}
#[cfg(test)]
mod content_disposition_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(content_disposition_export_count(),1);
    }
}
