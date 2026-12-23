//! Translated from pi-web lib/compaction-summary.ts.

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedCompactionSummary {
    pub body: String,
    pub read_files: Vec<String>,
    pub modified_files: Vec<String>,
}

pub fn parse_compaction_summary(summary: &str) -> ParsedCompactionSummary {
    let mut read_files = Vec::new();
    let mut modified_files = Vec::new();
    let mut body_end = summary.len();
    for section in ["read-files", "modified-files"] {
        let open = format!("<{section}>");
        let close = format!("</{section}>");
        if let Some(start) = summary.rfind(&open) {
            if let Some(end_rel) = summary[start..].find(&close) {
                let content = &summary[start + open.len()..start + end_rel];
                let files: Vec<String> = content
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(str::to_string)
                    .collect();
                if section == "read-files" {
                    read_files = files;
                } else {
                    modified_files = files;
                }
                body_end = body_end.min(start);
            }
        }
    }
    ParsedCompactionSummary {
        body: summary[..body_end].trim().to_string(),
        read_files,
        modified_files,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compaction_matches_source() {
        let parsed = parse_compaction_summary("body\n\n<read-files>\na.rs\n</read-files>");
        assert_eq!(parsed.body, "body");
        assert_eq!(parsed.read_files, vec!["a.rs"]);
    }
}
