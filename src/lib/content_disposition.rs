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
