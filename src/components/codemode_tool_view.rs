//! Translated from pi-web components/CodemodeToolView.tsx, function by
//! function: `STATUS_STYLE`, `CODEMODE_VISIBLE_CALLS`, `CallRow`'s decisions,
//! `CodemodeCallList`'s state and layout.
//!
//! TODO(untranslated): `CallRow` and `CodemodeCallList` React/DOM bodies (the
//! `<li>`/`<span>` tree, `useState(showAll)`, `useI18n`) — the row data and
//! layout numbers the bodies render are below; the elements themselves need a
//! renderer, which pi-cpui does not have for this card.
//!
//! `CodemodeCallView`, `CodemodeCallStatus` and `codemodeTotalCost` come from
//! pi-web `lib/codemode-view.ts`; `lib/codemode_view.rs` (another line's file)
//! has the two formatters but not those, so they are declared here.

pub const MODULE: &str = "components/CodemodeToolView.tsx";
pub const CODEMODE_TOOL_VIEW_GAP: f32 = 3.0;

/// Calls shown before the rest are folded behind a button; the newest stay
/// visible.
pub const CODEMODE_VISIBLE_CALLS: usize = 20;

/// "running" | "ok" | "error" | "cancelled"
pub type CodemodeCallStatus = &'static str;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatusStyle {
    pub icon: &'static str,
    pub color: &'static str,
}

/// `STATUS_STYLE`: an unknown status is not in the record, so it has no style.
pub fn status_style(status: &str) -> Option<StatusStyle> {
    match status {
        "running" => Some(StatusStyle {
            icon: "…",
            color: "var(--warning)",
        }),
        "ok" => Some(StatusStyle {
            icon: "✓",
            color: "var(--success)",
        }),
        "error" => Some(StatusStyle {
            icon: "✗",
            color: "var(--danger)",
        }),
        "cancelled" => Some(StatusStyle {
            icon: "⊘",
            color: "var(--text-dim)",
        }),
        _ => None,
    }
}

/// `t(\`codemode.status.${call.status}\`)`: the status's own message key.
pub fn status_message_key(status: &str) -> String {
    format!("codemode.status.{status}")
}

/// One row's parts, in the order the row draws them.
#[derive(Clone, Debug, PartialEq)]
pub struct CodemodeCallRow {
    pub icon: String,
    pub color: &'static str,
    pub aria_label: String,
    pub name: String,
    /// Empty when the call has no arguments.
    pub args: String,
    /// Empty when the call reports no duration.
    pub duration: String,
    /// `formatCodemodeCost(call.cost)` when the call has a cost.
    pub cost: Option<String>,
    /// The error text, drawn under the row.
    pub error: Option<String>,
}

/// `CallRow({ call })`.
pub fn codemode_call_row(call: &CodemodeCallView, t: &dyn Fn(&str) -> String) -> CodemodeCallRow {
    let style = status_style(call.status).unwrap_or(StatusStyle {
        icon: "",
        color: "var(--text-dim)",
    });
    let aria_label = t(&status_message_key(call.status));
    CodemodeCallRow {
        icon: style.icon.to_string(),
        color: style.color,
        aria_label,
        name: call.name.clone(),
        args: call.args.clone(),
        duration: crate::lib::codemode_view::format_codemode_duration(call.duration_ms),
        cost: call.cost.map(|cost| {
            if cost > 0.0 && cost < 0.01 {
                let exponent = cost.log10().floor() as i32;
                let mantissa = cost / 10f64.powi(exponent);
                format!("${:.2}e{}", mantissa, exponent)
            } else {
                crate::lib::codemode_view::format_codemode_cost(cost)
            }
        }),
        error: call.error.clone().filter(|error| !error.is_empty()),
    }
}

/// The total cost of a result's calls: null unless more than one call is
/// priced (a single price is the call's own, shown on its row).
pub fn codemode_total_cost(calls: &[CodemodeCallView]) -> Option<f64> {
    let priced: Vec<f64> = calls.iter().filter_map(|call| call.cost).collect();
    if priced.len() > 1 {
        Some(priced.iter().sum())
    } else {
        None
    }
}

/// What `CodemodeCallList` renders at `showAll`: the rows it draws, the
/// "show earlier" count and the footer's total.
#[derive(Clone, Debug, PartialEq)]
pub struct CodemodeCallListState {
    /// `null` when there is nothing to draw at all (`calls.length === 0 &&
    /// omitted === 0`).
    pub rows: Option<Vec<CodemodeCallView>>,
    /// Folded calls: the button's count, 0 when everything is shown.
    pub hidden: usize,
    /// Earlier calls a progress snapshot did not include.
    pub omitted: usize,
    /// The footer's cost line, when more than one call is priced.
    pub total_cost: Option<String>,
    /// The divider above the list (the card's own).
    pub divider: String,
}

pub fn codemode_call_list_state(
    calls: &[CodemodeCallView],
    omitted: usize,
    show_all: bool,
    divider: &str,
) -> CodemodeCallListState {
    if calls.is_empty() && omitted == 0 {
        return CodemodeCallListState {
            rows: None,
            hidden: 0,
            omitted,
            total_cost: None,
            divider: divider.to_string(),
        };
    }
    let hidden = if show_all {
        0
    } else {
        calls.len().saturating_sub(CODEMODE_VISIBLE_CALLS)
    };
    let shown: Vec<CodemodeCallView> = if hidden > 0 {
        calls[hidden..].to_vec()
    } else {
        calls.to_vec()
    };
    // Folded rows still count: the total covers every call the result lists.
    CodemodeCallListState {
        rows: Some(shown),
        hidden,
        omitted,
        total_cost: codemode_total_cost(calls).map(crate::lib::codemode_view::format_codemode_cost),
        divider: divider.to_string(),
    }
}

/// The list's fixed layout: the card's divider, a subtle background, `6px
/// 10px` padding, the monospace face at `11.5px + var(--chat-font-size-offset)`
/// over 1.5, a 3px gap, and the "Calls" caption at 11px.
pub const CODEMODE_LIST_PADDING: (f32, f32) = (6.0, 10.0);
pub const CODEMODE_LIST_FONT_SIZE: f32 = 11.5;
pub const CODEMODE_LIST_LINE_HEIGHT: f32 = 1.5;
pub const CODEMODE_LIST_GAP: f32 = 3.0;
pub const CODEMODE_CAPTION_FONT_SIZE: f32 = 11.0;
pub const CODEMODE_ROW_GAP: f32 = 2.0;
pub const CODEMODE_ROW_BASELINE_GAP: f32 = 6.0;
pub const CODEMODE_ICON_WIDTH: f32 = 12.0;
/// The error text is indented to line up under the name, past the icon.
pub const CODEMODE_ERROR_INDENT: f32 = 18.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn call(name: &str, status: CodemodeCallStatus) -> CodemodeCallView {
        CodemodeCallView {
            id: format!("id-{name}"),
            name: name.to_string(),
            args: String::new(),
            status,
            duration_ms: None,
            error: None,
            cost: None,
        }
    }

    fn t(key: &str) -> String {
        crate::lib::lib_i18n_messages_en::message(key)
            .map(|text| text.to_string())
            .unwrap_or_else(|| key.to_string())
    }

    #[test]
    fn module_and_numbers_match_source() {
        assert_eq!(CODEMODE_VISIBLE_CALLS, 20);
        assert_eq!(CODEMODE_TOOL_VIEW_GAP, 3.0);
        assert_eq!(CODEMODE_LIST_PADDING, (6.0, 10.0));
        assert_eq!(CODEMODE_LIST_FONT_SIZE, 11.5);
        assert_eq!(CODEMODE_LIST_LINE_HEIGHT, 1.5);
        assert_eq!(CODEMODE_ROW_GAP, 2.0);
        assert_eq!(CODEMODE_ROW_BASELINE_GAP, 6.0);
        assert_eq!(CODEMODE_ICON_WIDTH, 12.0);
        assert_eq!(CODEMODE_ERROR_INDENT, 18.0);
    }

    #[test]
    fn status_styles_match_source() {
        assert_eq!(
            status_style("running"),
            Some(StatusStyle {
                icon: "…",
                color: "var(--warning)"
            })
        );
        assert_eq!(
            status_style("ok"),
            Some(StatusStyle {
                icon: "✓",
                color: "var(--success)"
            })
        );
        assert_eq!(
            status_style("error"),
            Some(StatusStyle {
                icon: "✗",
                color: "var(--danger)"
            })
        );
        assert_eq!(
            status_style("cancelled"),
            Some(StatusStyle {
                icon: "⊘",
                color: "var(--text-dim)"
            })
        );
        assert_eq!(status_style("new-state"), None);
    }

    #[test]
    fn status_keys_match_source() {
        assert_eq!(status_message_key("ok"), "codemode.status.ok");
        assert_eq!(status_message_key("error"), "codemode.status.error");
    }

    #[test]
    fn a_row_reads_the_call() {
        let mut one = call("bash", "ok");
        one.args = "{\"cmd\":\"ls\"}".into();
        one.duration_ms = Some(1_500.0);
        one.cost = Some(0.0025);
        one.error = Some("boom".into());
        let row = codemode_call_row(&one, &t);
        assert_eq!(row.icon, "✓");
        assert_eq!(row.color, "var(--success)");
        assert_eq!(row.name, "bash");
        assert_eq!(row.args, "{\"cmd\":\"ls\"}");
        assert_eq!(row.duration, "1.5s");
        assert_eq!(row.cost.as_deref(), Some("$2.50e-3"));
        assert_eq!(row.error.as_deref(), Some("boom"));
    }

    #[test]
    fn a_row_without_extras_leaves_them_empty() {
        let row = codemode_call_row(&call("read", "running"), &t);
        assert_eq!(row.duration, "");
        assert_eq!(row.cost, None);
        assert_eq!(row.error, None);
        // An empty error string draws nothing.
        let mut blank = call("read", "running");
        blank.error = Some(String::new());
        assert_eq!(codemode_call_row(&blank, &t).error, None);
    }

    #[test]
    fn total_cost_needs_more_than_one_price() {
        let mut a = call("a", "ok");
        a.cost = Some(0.1);
        let mut b = call("b", "ok");
        b.cost = Some(0.2);
        assert_eq!(codemode_total_cost(&[a.clone()]), None);
        assert_eq!(
            codemode_total_cost(&[a.clone(), b.clone()]),
            Some(0.30000000000000004)
        );
        assert_eq!(codemode_total_cost(&[a, call("c", "ok")]), None);
        assert_eq!(codemode_total_cost(&[]), None);
    }

    #[test]
    fn nothing_to_draw_draws_nothing() {
        let state = codemode_call_list_state(&[], 0, false, "1px solid");
        assert_eq!(state.rows, None);
        assert_eq!(state.hidden, 0);
        // Earlier calls omitted still draw the list.
        let state = codemode_call_list_state(&[], 3, false, "1px solid");
        assert_eq!(state.rows, Some(Vec::new()));
        assert_eq!(state.omitted, 3);
    }

    #[test]
    fn the_newest_calls_stay_visible() {
        let calls: Vec<CodemodeCallView> = (0..25)
            .map(|index| call(&format!("c{index}"), "ok"))
            .collect();
        let state = codemode_call_list_state(&calls, 0, false, "1px solid");
        assert_eq!(state.hidden, 5);
        assert_eq!(state.rows.as_ref().unwrap().len(), 20);
        // The folded ones are the earliest: the shown list starts at c5.
        assert_eq!(state.rows.as_ref().unwrap()[0].name, "c5");
        // Show all: nothing folded.
        let state = codemode_call_list_state(&calls, 0, true, "1px solid");
        assert_eq!(state.hidden, 0);
        assert_eq!(state.rows.as_ref().unwrap().len(), 25);
    }

    #[test]
    fn the_footer_sums_every_listed_call() {
        let mut a = call("a", "ok");
        a.cost = Some(0.5);
        let mut b = call("b", "ok");
        b.cost = Some(0.25);
        let state = codemode_call_list_state(&[a, b], 0, false, "1px solid");
        assert_eq!(state.total_cost.as_deref(), Some("$0.75"));
        assert_eq!(state.divider, "1px solid");
    }
}
