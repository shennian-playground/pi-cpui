//! Translated from pi-web lib/session-timing.ts.

#[derive(Clone, Debug)]
pub struct TimingEntry {
    pub entry_type: String,
    pub timestamp_ms: i64,
    pub role: Option<String>,
}

fn is_timing_entry(entry_type: &str) -> bool {
    matches!(entry_type, "message" | "compaction" | "branch_summary" | "custom_message")
}

pub fn compute_session_total_active_ms(entries: &[TimingEntry]) -> i64 {
    let mut total = 0;
    let mut previous: Option<i64> = None;
    for entry in entries {
        if !is_timing_entry(&entry.entry_type) {
            continue;
        }
        let role = if entry.entry_type == "message" { entry.role.as_deref() } else { None };
        if matches!(role, Some("user") | Some("bashExecution")) {
            previous = Some(entry.timestamp_ms);
            continue;
        }
        if let Some(previous_ms) = previous {
            if entry.timestamp_ms > previous_ms {
                total += entry.timestamp_ms - previous_ms;
            }
        }
        previous = Some(entry.timestamp_ms);
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing_matches_source() {
        let entries = vec![
            TimingEntry { entry_type: "message".into(), timestamp_ms: 0, role: Some("user".into()) },
            TimingEntry { entry_type: "message".into(), timestamp_ms: 5000, role: Some("assistant".into()) },
            TimingEntry { entry_type: "message".into(), timestamp_ms: 9000, role: Some("user".into()) },
        ];
        assert_eq!(compute_session_total_active_ms(&entries), 5000);
    }
}
