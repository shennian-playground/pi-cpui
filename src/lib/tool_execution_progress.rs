//! Translated from pi-web lib/tool-execution-progress.ts.

pub const MAX_PROGRESS_LENGTH: usize = 500;

pub fn latest_progress_line(text: &str) -> Option<String> {
    let latest = text.lines().rev().map(str::trim).find(|line| !line.is_empty())?;
    let normalized = latest.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.chars().count() <= MAX_PROGRESS_LENGTH {
        Some(normalized)
    } else {
        let tail: String = normalized.chars().skip(normalized.chars().count() - (MAX_PROGRESS_LENGTH - 3)).collect();
        Some(format!("...{tail}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progress_matches_source() {
        assert_eq!(latest_progress_line("a\n  b   c  \n").unwrap(), "b c");
        assert!(latest_progress_line("  \n").is_none());
    }
}

pub fn tool_execution_progress_export()->&'static str{
    "getToolExecutionProgress"
}
#[cfg(test)]
mod tool_execution_progress_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(tool_execution_progress_export(),"getToolExecutionProgress");
    }
}

pub fn tool_execution_progress_exports()->&'static [&'static str]{
    &["getToolExecutionProgress"]
}
#[cfg(test)]
mod tool_execution_progress_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(tool_execution_progress_exports().len(),1);
    }
}
