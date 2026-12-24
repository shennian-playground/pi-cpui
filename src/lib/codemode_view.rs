//! Translated from pi-web lib/codemode-view.ts.
//!
//! Display helpers for pi's `codemode` tool, whose calls carry a JavaScript
//! script and whose results list the tool calls the script made. The source
//! reads `unknown` defensively with `isRecord`; Rust input is modelled by the
//! structs below, so "not a record" is `None` and wrong-typed fields are
//! `None`/defaulted exactly as the source does.

pub const CODEMODE_TOOL_NAME: &str = "codemode";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodemodeCallStatus {
    Running,
    Ok,
    Error,
    Cancelled,
}

impl CodemodeCallStatus {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "running" => Some(Self::Running),
            "ok" => Some(Self::Ok),
            "error" => Some(Self::Error),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodemodeCallView {
    pub id: String,
    pub name: String,
    /// Compact JSON of the arguments, already truncated by the SDK.
    pub args: String,
    pub status: CodemodeCallStatus,
    pub duration_ms: Option<f64>,
    pub error: Option<String>,
    /// Cost in USD of a `models.*` call.
    pub cost: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct CodemodeCalls {
    pub calls: Vec<CodemodeCallView>,
    /// Earlier calls a progress snapshot left out.
    pub omitted: u64,
}

/// The raw shape read from a codemode result's details.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CodemodeDetailsInput {
    pub calls: Option<Vec<CodemodeCallInput>>,
    pub omitted_calls: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct CodemodeCallInput {
    pub id: Option<String>,
    pub name: Option<String>,
    pub args: Option<String>,
    pub status: Option<String>,
    pub duration_ms: Option<f64>,
    pub error: Option<String>,
    pub cost: Option<f64>,
}

/// `isRecord(input) && typeof input.code === "string"`: `Some(code)`.
pub fn codemode_script(input: Option<&CodemodeInput>) -> Option<String> {
    input.and_then(|input| input.code.clone())
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct CodemodeInput {
    pub code: Option<String>,
}

fn finite_number(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

/// `toCall(value)`: null without a string name; defaults id/args to "" and
/// status to ok; drops an empty error, a non-positive cost and absent durations.
pub fn to_call(value: &CodemodeCallInput) -> Option<CodemodeCallView> {
    let name = value.name.clone()?;
    let status = value
        .status
        .as_deref()
        .and_then(CodemodeCallStatus::parse)
        .unwrap_or(CodemodeCallStatus::Ok);
    let duration_ms = finite_number(value.duration_ms);
    let cost = finite_number(value.cost);
    Some(CodemodeCallView {
        id: value.id.clone().unwrap_or_default(),
        name,
        args: value.args.clone().unwrap_or_default(),
        status,
        duration_ms,
        error: value.error.clone().filter(|error| !error.is_empty()),
        cost: cost.filter(|cost| *cost > 0.0),
    })
}

/// `codemodeCalls(details)`: nested calls from a result or progress snapshot.
pub fn codemode_calls(details: Option<&CodemodeDetailsInput>) -> CodemodeCalls {
    let Some(details) = details else {
        return CodemodeCalls::default();
    };
    let Some(raw_calls) = details.calls.as_ref() else {
        return CodemodeCalls::default();
    };
    let calls = raw_calls.iter().filter_map(to_call).collect();
    let omitted = finite_number(details.omitted_calls)
        .filter(|omitted| *omitted > 0.0)
        .map(|omitted| omitted.floor() as u64)
        .unwrap_or(0);
    CodemodeCalls { calls, omitted }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentPart {
    pub kind: String,
    pub text: Option<String>,
}

/// `SCRIPT_HEADER = /^Script (completed|failed)\nWall time ([\d.]+) seconds\nOutput:\n$/`.
fn has_script_header(text: &str) -> bool {
    let rest = match text.strip_prefix("Script completed\n") {
        Some(rest) => rest,
        None => match text.strip_prefix("Script failed\n") {
            Some(rest) => rest,
            None => return false,
        },
    };
    let Some(rest) = rest.strip_prefix("Wall time ") else {
        return false;
    };
    let Some(seconds_end) = rest.find(" seconds\nOutput:\n") else {
        return false;
    };
    let seconds = &rest[..seconds_end];
    let tail = &rest[seconds_end + " seconds\nOutput:\n".len()..];
    !seconds.is_empty()
        && seconds.bytes().all(|byte| byte.is_ascii_digit() || byte == b'.')
        && tail.is_empty()
}

/// `stripCodemodeHeader`: drop a recognised first text part, keep the rest.
/// Rejected input (invalid `// @options:`) has no header and is kept whole.
pub fn strip_codemode_header(content: &[ContentPart]) -> Vec<ContentPart> {
    let Some(first) = content.first() else {
        return Vec::new();
    };
    let strip = first.kind == "text"
        && first.text.as_deref().map(has_script_header).unwrap_or(false);
    if strip {
        content[1..].to_vec()
    } else {
        content.to_vec()
    }
}

/// `formatCodemodeDuration`: empty for undefined, `<n>ms` below one second,
/// one decimal second otherwise.
pub fn format_codemode_duration(ms: Option<f64>) -> String {
    let Some(ms) = ms else {
        return String::new();
    };
    if ms < 1000.0 {
        format!("{}ms", ms.round())
    } else {
        format!("{:.1}s", ms / 1000.0)
    }
}

/// `formatCodemodeCost`: cents for >= $0.01, two significant digits otherwise.
pub fn format_codemode_cost(cost: f64) -> String {
    if cost >= 0.01 {
        format!("${cost:.2}")
    } else {
        format!("${}", to_precision_2(cost))
    }
}

/// JS `Number.prototype.toPrecision(2)` for the sub-cent values this formats.
fn to_precision_2(value: f64) -> String {
    if value == 0.0 {
        return "0.0".to_string();
    }
    let magnitude = value.abs().log10().floor() as i32;
    let exponent = magnitude - 1;
    if !(-6..21).contains(&exponent) {
        // JS switches to exponential notation outside this range.
        let mantissa = value / 10f64.powi(exponent);
        return format!("{mantissa:.1}e{}{:02}", if exponent < 0 { "-" } else { "+" }, exponent.abs());
    }
    let decimals = (-exponent).max(0) as usize;
    let text = format!("{value:.decimals$}");
    // toPrecision keeps a trailing zero ("0.0010"); the fixed format does too.
    text
}

/// `codemodeTotalCost`: only when more than one call reported a cost.
pub fn codemode_total_cost(calls: &[CodemodeCallView]) -> Option<f64> {
    let priced: Vec<&CodemodeCallView> = calls.iter().filter(|call| call.cost.is_some()).collect();
    if calls.len() > 2 && priced.len() > 1 {
        Some(priced.iter().map(|call| call.cost.unwrap_or(0.0)).sum())
    } else {
        None
    }
}

/// `codemodeScriptPreview`: the first non-blank line that is not `// @options:`.
pub fn codemode_script_preview(code: &str) -> String {
    for line in code.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let trimmed = line.trim();
        if !trimmed.is_empty() && !trimmed.starts_with("// @options:") {
            return trimmed.to_string();
        }
    }
    String::new()
}

pub const PROGRESS_ARGS_LENGTH: usize = 120;

/// `getCodemodeProgress`: the newest still-running call, else the newest call.
/// Arguments longer than 120 units are cut to `117...`.
pub fn get_codemode_progress(partial_result: Option<&CodemodeDetailsInput>) -> Option<String> {
    let details = partial_result?;
    let CodemodeCalls { calls, .. } = codemode_calls(Some(details));
    let call = calls
        .iter()
        .rev()
        .find(|candidate| candidate.status == CodemodeCallStatus::Running)
        .or_else(|| calls.last())?;
    let mut args = call.args.clone();
    if args.chars().count() > PROGRESS_ARGS_LENGTH {
        // Rust chars are whole scalars, so a surrogate pair is never split.
        args = format!("{}...", args.chars().take(PROGRESS_ARGS_LENGTH - 3).collect::<String>());
    }
    if args.is_empty() {
        Some(call.name.clone())
    } else {
        Some(format!("{} {}", call.name, args))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(name: &str, status: Option<&str>, args: &str, cost: Option<f64>) -> CodemodeCallInput {
        CodemodeCallInput {
            id: Some("id".into()),
            name: Some(name.into()),
            args: Some(args.into()),
            status: status.map(str::to_string),
            duration_ms: None,
            error: None,
            cost,
        }
    }

    #[test]
    fn script_requires_a_code_string() {
        assert_eq!(codemode_script(None), None);
        assert_eq!(codemode_script(Some(&CodemodeInput { code: None })), None);
        assert_eq!(codemode_script(Some(&CodemodeInput { code: Some("x".into()) })).as_deref(), Some("x"));
    }

    #[test]
    fn to_call_defaults_and_drops_empty_fields() {
        let view = to_call(&CodemodeCallInput {
            name: Some("read".into()),
            status: Some("bogus".into()),
            error: Some(String::new()),
            cost: Some(0.0),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(view.status, CodemodeCallStatus::Ok);
        assert_eq!(view.id, "");
        assert_eq!(view.args, "");
        assert_eq!(view.error, None);
        assert_eq!(view.cost, None);
        assert_eq!(view.duration_ms, None);
    }

    #[test]
    fn to_call_requires_a_name() {
        assert_eq!(to_call(&CodemodeCallInput::default()), None);
    }

    #[test]
    fn to_call_keeps_known_statuses_and_positive_values() {
        for (raw, expected) in [
            ("running", CodemodeCallStatus::Running),
            ("ok", CodemodeCallStatus::Ok),
            ("error", CodemodeCallStatus::Error),
            ("cancelled", CodemodeCallStatus::Cancelled),
        ] {
            assert_eq!(to_call(&call("x", Some(raw), "", None)).unwrap().status, expected);
        }
        let view = to_call(&CodemodeCallInput {
            name: Some("x".into()),
            duration_ms: Some(12.5),
            cost: Some(0.001),
            error: Some("boom".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(view.duration_ms, Some(12.5));
        assert_eq!(view.cost, Some(0.001));
        assert_eq!(view.error.as_deref(), Some("boom"));
    }

    #[test]
    fn calls_skip_invalid_entries_and_floor_omitted() {
        let details = CodemodeDetailsInput {
            calls: Some(vec![call("a", None, "", None), CodemodeCallInput::default()]),
            omitted_calls: Some(3.9),
        };
        let calls = codemode_calls(Some(&details));
        assert_eq!(calls.calls.len(), 1);
        assert_eq!(calls.omitted, 3);
    }

    #[test]
    fn missing_details_yield_empty_calls() {
        assert_eq!(codemode_calls(None), CodemodeCalls::default());
        assert_eq!(codemode_calls(Some(&CodemodeDetailsInput::default())), CodemodeCalls::default());
    }

    #[test]
    fn script_header_is_recognised_only_in_full() {
        assert!(has_script_header("Script completed\nWall time 0.1 seconds\nOutput:\n"));
        assert!(has_script_header("Script failed\nWall time 12. seconds\nOutput:\n"));
        assert!(!has_script_header("Script failed\nWall time 12. seconds\nOutput:\nmore"));
        assert!(!has_script_header("Script done\nWall time 1 seconds\nOutput:\n"));
        assert!(!has_script_header("Script completed\nWall time s seconds\nOutput:\n"));
        assert!(!has_script_header("Script completed\nWall time 1 seconds\nOutput:"));
    }

    #[test]
    fn strip_header_keeps_the_remaining_parts() {
        let content = vec![
            ContentPart { kind: "text".into(), text: Some("Script completed\nWall time 1.0 seconds\nOutput:\n".into()) },
            ContentPart { kind: "text".into(), text: Some("result".into()) },
        ];
        assert_eq!(strip_codemode_header(&content), vec![content[1].clone()]);
        let no_header = vec![ContentPart { kind: "text".into(), text: Some("plain".into()) }];
        assert_eq!(strip_codemode_header(&no_header), no_header);
        let non_text = vec![ContentPart { kind: "image".into(), text: None }];
        assert_eq!(strip_codemode_header(&non_text), non_text);
    }

    #[test]
    fn duration_formatting_matches_source() {
        assert_eq!(format_codemode_duration(None), "");
        assert_eq!(format_codemode_duration(Some(0.0)), "0ms");
        assert_eq!(format_codemode_duration(Some(999.4)), "999ms");
        assert_eq!(format_codemode_duration(Some(1000.0)), "1.0s");
        assert_eq!(format_codemode_duration(Some(1234.0)), "1.2s");
        assert_eq!(format_codemode_duration(Some(12_345.0)), "12.3s");
    }

    #[test]
    fn cost_formatting_uses_cents_or_two_significant_digits() {
        assert_eq!(format_codemode_cost(1.234), "$1.23");
        assert_eq!(format_codemode_cost(0.01), "$0.01");
        assert_eq!(format_codemode_cost(0.009), "$0.0090");
        assert_eq!(format_codemode_cost(0.0012), "$0.0012");
        assert_eq!(format_codemode_cost(0.0), "$0.0");
    }

    #[test]
    fn total_cost_needs_two_priced_calls() {
        let calls = vec![
            to_call(&call("a", None, "", Some(0.01))).unwrap(),
            to_call(&call("b", None, "", Some(0.02))).unwrap(),
            to_call(&call("c", None, "", None)).unwrap(),
        ];
        assert_eq!(codemode_total_cost(&calls), Some(0.03));
        assert_eq!(codemode_total_cost(&calls[..2]), None);
        assert_eq!(codemode_total_cost(&[]), None);
    }

    #[test]
    fn preview_skips_blank_and_options_lines() {
        assert_eq!(codemode_script_preview("\n  // @options: {}\n  const x = 1;\n"), "const x = 1;");
        assert_eq!(codemode_script_preview("\r\n\t// @options: x\r\n  go();"), "go();");
        assert_eq!(codemode_script_preview("\n\n"), "");
    }

    #[test]
    fn progress_prefers_newest_running_call() {
        let details = CodemodeDetailsInput {
            calls: Some(vec![
                call("old", Some("error"), "x", None),
                call("long", Some("running"), "y".repeat(200).as_str(), None),
                call("last", Some("ok"), "z", None),
            ]),
            omitted_calls: None,
        };
        let progress = get_codemode_progress(Some(&details)).unwrap();
        assert!(progress.starts_with("long "));
        assert_eq!(progress.chars().count(), "long ".chars().count() + 120);
        assert!(progress.ends_with("..."));
    }

    #[test]
    fn progress_falls_back_to_the_newest_call_or_name_only() {
        let details = CodemodeDetailsInput {
            calls: Some(vec![call("a", Some("ok"), "a1", None), call("b", Some("error"), "", None)]),
            omitted_calls: None,
        };
        assert_eq!(get_codemode_progress(Some(&details)).as_deref(), Some("b"));
        assert_eq!(get_codemode_progress(None), None);
        assert_eq!(get_codemode_progress(Some(&CodemodeDetailsInput::default())), None);
    }
}
