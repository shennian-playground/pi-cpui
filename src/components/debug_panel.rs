//! Translated from pi-web components/DebugPanel.tsx, function by function:
//! `DebugPanel`'s clock wiring (the 1 s tick, the 2 s poll, the visibility
//! listener, the copy timer, the held view under a resting pointer),
//! `DebugPanelView`'s `now`/clock/detail/byId/titleOf/groups/issues/verdict,
//! `Glyph`, `badgeClass`, `BadgeRun`'s cap and `+n`, `ClientIcons`' split,
//! `Dot`/`Chip`/`Bar`, `Sparkline`'s bar geometry, `StatusSlot`,
//! `VerdictView`'s five words, `IssueList`, `sparkLabel`, `SampleValue`,
//! `PageColumn`, `Meter` (cells, overflow, name), `SLOT_TEXT_KEYS`,
//! `STREAM_DOTS`, `streamStateTitle`, `StreamRows`, `FreshnessCells`' notches,
//! `LeaseRows`, `ServerHead`, `PageList`, `SessionList`'s lead, `detailStatus`,
//! `SessionDetail`, `ListenerMismatch`, `DetailBadges`, `RunChips`, `RUN_TONES`,
//! `RunIcon`, `CardSubagents`, `CardMcp`, `SessionRow`'s class list and
//! `SessionRowCells`.
//!
//! TODO(untranslated): the React tree (`useState`/`useEffect`/`useRef`/
//! `useMemo`, `<svg>`/`<div>`/`<span>` elements, `Fragment`, `useId`) and the
//! DOM reads (`document.visibilityState`, `closest("[title]")`,
//! `getBoundingClientRect`, `copyText`/`navigator.clipboard`) — browser APIs;
//! the decisions, numbers and words they render are the functions below.
//! `DebugPoller`'s fetch/AbortController lives in `debug_panel_state`.

use crate::components::debug_panel_state::{
    bar_fraction, debug_holder_label, debug_holder_tone, debug_issues, debug_poll_sample,
    debug_pool_kind_counts, debug_server_clock, debug_session_title, debug_slot_title,
    debug_status_state, debug_status_state_key, debug_target_session_id, debug_verdict, format_ago,
    format_bytes, format_countdown, format_debug_duration, format_debug_seconds,
    format_seconds_countdown, freshness_tone, group_debug_sessions, holder_group_label, key_of,
    mcp_server_tone, next_lease_renewal_at, page_agent_stream_count, pool_slots, push_debug_sample,
    read_client_session, read_debug_page, running_poll_sample, short_debug_id, spark_height,
    spark_stats, this_page_first, translate_debug_code, DebugIssue, DebugIssueInput,
    DebugPageReading, DebugPollerState, DebugPool, DebugPoolSlot, DebugSample, DebugSamples,
    DebugServerClock, DebugServerReading, DebugSessionDetail, DebugSessionGroup, DebugSessionRow,
    DebugSessionSummary, DebugSnapshotResponse, DebugStatusState, DebugTitleOf, DebugTone,
    DebugVerdict, DebugVerdictKind, PollCompletion, Round, Translate, DEBUG_CLOSE_REASON_KEYS,
    DEBUG_LEASE_OUTCOME_KEYS, DEBUG_POLL_MS, DEBUG_REATTACH_REASON_KEYS, DEBUG_RUN_STATUS_KEYS,
    DEBUG_SAMPLE_COUNT, DEBUG_SOURCE_KIND_KEYS, DEBUG_STREAM_ERROR_KEYS, DEBUG_STREAM_STATE_KEYS,
    DEBUG_TICK_MS, EMPTY_DEBUG_SAMPLES, EMPTY_DEBUG_SERVER_READING, MCP_SESSION_STATE_KEYS,
};
use crate::lib::session_fork_name::session_display_title;

pub const MODULE: &str = "components/DebugPanel.tsx";

/// One width for the panel's bars and sparklines.
pub const BAR_WIDTH: f64 = 120.0;
/// The copy button says "copied" for this long.
pub const COPY_RESET_MS: u64 = 1400;
/// The panel's own poll and the sidebar's running poll, drawn newest last.
pub const SPARK_WIDTH: f64 = 120.0;
pub const SPARK_HEIGHT: f64 = 15.0;
/// A sample's bar: 4px apart, 3px wide.
pub const SPARK_STEP: f64 = 4.0;
pub const SPARK_BAR_WIDTH: f64 = 3.0;
/// A failure is a full bar.
pub const SPARK_FAILED_HEIGHT: f64 = 14.0;
/// The baseline sits one pixel below the bars.
pub const SPARK_BASELINE_Y: f64 = 14.0;
/// The client marks are 10px, the glyphs 12px.
pub const CLIENT_ICON_SIZE: f64 = 10.0;
pub const GLYPH_SIZE: f64 = 12.0;
pub const GLYPH_VIEW_BOX: [f64; 4] = [0.0, 0.0, 24.0, 24.0];
pub const GLYPH_STROKE: f64 = 2.0;
pub const CLIENT_ICON_STROKE: f64 = 2.2;
/// The badge run's caps: three streams and one provider in a session's row,
/// four file watches and four terminals in the server's head.
pub const BADGE_CAP_SESSION: usize = 3;
pub const BADGE_CAP_PROVIDER: usize = 1;
pub const BADGE_CAP_SERVER: usize = 4;
/// Wrappers still starting: at most four rings, then `+n`.
pub const STARTING_RINGS: usize = 4;
/// The freshness bar's notches stop here.
pub const MAX_NOTCHES: usize = 12;
/// The MCP release bar's width.
pub const MCP_RELEASE_BAR_WIDTH: f64 = 80.0;
/// The row's idle bar: 36px wide and 3px tall.
pub const ROW_IDLE_BAR_WIDTH: f64 = 36.0;
pub const ROW_IDLE_BAR_HEIGHT: f64 = 3.0;
/// The group head's folder icon.
pub const GROUP_FOLDER_ICON_SIZE: f64 = 11.0;
/// The client label's separator: "Chrome · macOS".
pub const CLIENT_LABEL_SEPARATOR: &str = " · ";

/// A meter slot's word for what is not an agent stream ("SSE").
pub fn slot_text_key(kind: &str) -> Option<&'static str> {
    match kind {
        "file-watch" => Some("debug.box.file"),
        "terminal" => Some("debug.box.terminal"),
        _ => None,
    }
}

/// `SLOT_TEXT_KEYS[slot.kind]`.
pub fn slot_text(kind: &str, t: Translate) -> Option<String> {
    slot_text_key(kind).map(|key| t(key, &[]))
}

/// A stream's state dot.
pub fn stream_dot(state: &str) -> (DebugTone, bool) {
    match state {
        "connected" => (DebugTone::Ok, false),
        "connecting" => (DebugTone::Warning, true),
        "retrying" => (DebugTone::Warning, false),
        "idle" => (DebugTone::Dim, true),
        _ => (DebugTone::Dim, true),
    }
}

/// A subagent run's mark tone: settled runs only.
pub fn run_tone(status: &str) -> Option<DebugTone> {
    match status {
        "completed" => Some(DebugTone::Ok),
        "failed" => Some(DebugTone::Error),
        "aborted" => Some(DebugTone::Warning),
        "interrupted" => Some(DebugTone::Warning),
        _ => None,
    }
}

/// `RunIcon`: a spinner while running or starting, a settled mark, else a ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunIcon {
    Spinner,
    Mark(DebugTone),
    Ring,
}

pub fn run_icon(status: &str) -> RunIcon {
    if status == "running" || status == "starting" {
        return RunIcon::Spinner;
    }
    match run_tone(status) {
        Some(tone) => RunIcon::Mark(tone),
        None => RunIcon::Ring,
    }
}

// ── Primitives ──

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphKind {
    Server,
    Warning,
    Error,
}

/// One badge: the tone sets its colour; filled, dashed and faint say whose it is
/// and how it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadgeItem {
    pub tone: DebugTone,
    /// This page's own: filled.
    pub filled: bool,
    /// A stream still starting, a detached shell: a dashed outline.
    pub dashed: bool,
    /// Lapsed, inactive or exited: drawn faint.
    pub faded: bool,
    pub title: String,
    /// The badge's own word when it is not the run's: a liveness provider's name.
    pub text: Option<String>,
}

impl BadgeItem {
    pub fn plain(tone: DebugTone, title: String) -> Self {
        Self {
            tone,
            filled: false,
            dashed: false,
            faded: false,
            title,
            text: None,
        }
    }
}

/// `badgeClass`: `debug-badge [extra] is-<tone> [is-filled] [is-dashed] [is-faded]`.
pub fn badge_class(item: &BadgeItem, extra: Option<&str>) -> String {
    let mut parts: Vec<&str> = vec!["debug-badge"];
    if let Some(extra) = extra {
        if !extra.is_empty() {
            parts.push(extra);
        }
    }
    let tone = format!("is-{}", tone_name(item.tone));
    parts.push(&tone);
    if item.filled {
        parts.push("is-filled");
    }
    if item.dashed {
        parts.push("is-dashed");
    }
    if item.faded {
        parts.push("is-faded");
    }
    parts.join(" ")
}

/// A tone's class suffix, as the CSS names it.
pub fn tone_name(tone: DebugTone) -> &'static str {
    match tone {
        DebugTone::Ok => "ok",
        DebugTone::Accent => "accent",
        DebugTone::Muted => "muted",
        DebugTone::Dim => "dim",
        DebugTone::Warning => "warning",
        DebugTone::Error => "error",
    }
}

/// A badge's own class inside a run: `is-name` when it carries a word.
pub fn badge_run_class(item: &BadgeItem) -> String {
    badge_class(
        item,
        if item.text.is_some() {
            Some("is-name")
        } else {
            None
        },
    )
}

/// A badge's word: its own, else the run's.
pub fn badge_text<'a>(item: &'a BadgeItem, run_text: &'a str) -> &'a str {
    item.text.as_deref().unwrap_or(run_text)
}

/// `BadgeRun`'s `+n`: how many items the cap leaves out.
pub fn badge_overflow(items: &[BadgeItem], cap: usize) -> Option<usize> {
    if items.len() > cap {
        Some(items.len() - cap)
    } else {
        None
    }
}

/// `BadgeRun`'s drawn items: the first `cap`.
pub fn badge_shown(items: &[BadgeItem], cap: usize) -> &[BadgeItem] {
    &items[..items.len().min(cap)]
}

/// `ClientIcons`: the client label split on ` · `, only the parts it has marks
/// for.
pub fn client_icon_parts(client: Option<&str>) -> Vec<&'static str> {
    const KNOWN: [&str; 11] = [
        "Chrome", "Safari", "Firefox", "Edge", "Opera", "macOS", "iOS", "Windows", "Android",
        "Linux", "ChromeOS",
    ];
    let Some(client) = client else {
        return Vec::new();
    };
    client
        .split(CLIENT_LABEL_SEPARATOR)
        .filter_map(|part| KNOWN.iter().find(|known| **known == part).copied())
        .collect()
}

/// `Sparkline`'s bars: the last `DEBUG_SAMPLE_COUNT` samples, each with its x,
/// y and height on the 120 × 15 grid.
#[derive(Clone, Debug, PartialEq)]
pub struct SparkBar {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub tone: DebugTone,
}

pub fn spark_bars(samples: &[DebugSample]) -> Vec<SparkBar> {
    let shown = &samples[samples.len().saturating_sub(DEBUG_SAMPLE_COUNT)..];
    shown
        .iter()
        .enumerate()
        .map(|(index, sample)| {
            let height = if sample.failed {
                SPARK_FAILED_HEIGHT
            } else {
                (spark_height(sample.ms) * SPARK_FAILED_HEIGHT)
                    .round()
                    .max(1.0)
            };
            SparkBar {
                x: SPARK_WIDTH - (shown.len() - index) as f64 * SPARK_STEP + 1.0,
                y: SPARK_BASELINE_Y - height,
                height,
                tone: sample.tone,
            }
        })
        .collect()
}

/// `Bar`'s fill width: `{fraction * 100}%`.
pub fn bar_fill_width(fraction: f64) -> String {
    format!("{}%", fraction * 100.0)
}

/// `Bar`'s notch positions: `{notch * 100}%` each.
pub fn bar_notch_lefts(notches: &[f64]) -> Vec<String> {
    notches
        .iter()
        .map(|notch| format!("{}%", notch * 100.0))
        .collect()
}

/// `VerdictView`'s word: one of five.
pub fn verdict_text(verdict: DebugVerdict, t: Translate) -> String {
    match verdict.kind {
        DebugVerdictKind::Reading => t("debug.reading", &[]),
        DebugVerdictKind::Hidden => t("debug.poll.hidden", &[]),
        DebugVerdictKind::Issues => t(
            "debug.health.issues",
            &[("count", &verdict.count.to_string())],
        ),
        DebugVerdictKind::Waiting => t("debug.poll.waiting", &[]),
        DebugVerdictKind::Ok => t("debug.health.ok", &[]),
    }
}

/// The verdict's tone class: `ok` reads muted.
pub fn verdict_tone_name(verdict: DebugVerdict) -> &'static str {
    if verdict.kind == DebugVerdictKind::Ok {
        "muted"
    } else {
        tone_name(verdict.tone)
    }
}

/// `VerdictView`'s mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerdictMark {
    None,
    Glyph(GlyphKind),
    Dot(DebugTone, bool),
}

pub fn verdict_mark(verdict: DebugVerdict) -> VerdictMark {
    match verdict.kind {
        DebugVerdictKind::Issues => VerdictMark::Glyph(if verdict.tone == DebugTone::Error {
            GlyphKind::Error
        } else {
            GlyphKind::Warning
        }),
        DebugVerdictKind::Ok => VerdictMark::Dot(DebugTone::Ok, false),
        DebugVerdictKind::Hidden | DebugVerdictKind::Waiting => {
            VerdictMark::Dot(DebugTone::Dim, true)
        }
        DebugVerdictKind::Reading => VerdictMark::None,
    }
}

/// An issue line's mark: its own tone.
pub fn issue_glyph(issue: &DebugIssue) -> GlyphKind {
    match issue.tone {
        DebugTone::Error => GlyphKind::Error,
        _ => GlyphKind::Warning,
    }
}

// ── A. Header and B. Issues ──

/// `sparkLabel`: the answered count, the median and the longest; `debug.notYet`
/// while nothing was answered.
pub fn spark_label(samples: &[DebugSample], t: Translate) -> String {
    let stats = spark_stats(samples);
    if stats.count == 0 {
        return t("debug.notYet", &[]);
    }
    t(
        "debug.spark.title",
        &[
            ("count", &stats.count.to_string()),
            ("median", &format_debug_duration(stats.median, t)),
            ("max", &format_debug_duration(stats.max, t)),
        ],
    )
}

/// `SampleValue`: the last sample's time, or `—` when it failed or there is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleValue {
    pub text: String,
    pub tone: DebugTone,
}

pub fn sample_value(samples: &[DebugSample], t: Translate) -> SampleValue {
    let Some(last) = samples.last() else {
        return SampleValue {
            text: "—".to_string(),
            tone: DebugTone::Dim,
        };
    };
    SampleValue {
        text: if last.failed {
            "—".to_string()
        } else {
            format_debug_duration(last.ms, t)
        },
        tone: last.tone,
    }
}

// ── C1. This page ──

/// `Meter`'s name: with a cap, the protocol and this page's share plus the kinds;
/// without one, the section's word, the kinds and the protocol.
pub fn meter_label(pool: &DebugPool, t: Translate) -> String {
    let kinds = debug_pool_kind_counts(pool, t);
    match pool.cap {
        Some(cap) => {
            let head = format!(
                "{} · {}/{}",
                t(
                    "debug.page.http1",
                    &[("protocol", pool.protocol.as_deref().unwrap_or(""))]
                ),
                pool.mine,
                cap
            );
            std::iter::once(head)
                .chain(kinds)
                .collect::<Vec<_>>()
                .join(" · ")
        }
        None => {
            let mut parts: Vec<String> = vec![t("debug.section.page", &[])];
            parts.extend(kinds);
            parts.push(
                pool.protocol
                    .clone()
                    .unwrap_or_else(|| t("debug.unknown", &[])),
            );
            parts.join(" · ")
        }
    }
}

/// The meter's cells: `cap` of them, empty ones included, or every slot without
/// a cap.
pub fn meter_cells(pool: &DebugPool) -> Vec<Option<DebugPoolSlot>> {
    match pool.cap {
        Some(cap) => (0..cap)
            .map(|index| pool.slots.get(index).cloned())
            .collect(),
        None => pool.slots.iter().cloned().map(Some).collect(),
    }
}

/// A slot's tone: amber while connecting, accent for the chat's own stream, else
/// muted.
pub fn slot_tone(slot: &DebugPoolSlot) -> DebugTone {
    if slot.connecting {
        DebugTone::Warning
    } else if slot.chat {
        DebugTone::Accent
    } else {
        DebugTone::Muted
    }
}

/// A slot's word: "SSE" for an agent stream, else its kind's.
pub fn slot_label(slot: &DebugPoolSlot, t: Translate) -> String {
    if slot.kind == "agent" {
        "SSE".to_string()
    } else {
        slot_text(slot.kind, t).unwrap_or_default()
    }
}

/// The meter's overflow mark: `+n`.
pub fn overflow_text(pool: &DebugPool) -> Option<String> {
    if pool.overflow > 0 {
        Some(format!("+{}", pool.overflow))
    } else {
        None
    }
}

/// `streamStateTitle`: the stream's history, one line each, only what is known.
pub fn stream_state_title(
    client: &crate::components::debug_panel_state::DebugClientSession,
    connection: &crate::components::debug_panel_state::DebugEventConnectionSnapshot,
    page: &DebugPageReading,
    t: Translate,
) -> String {
    let now = page.at;
    let ago = |at: f64| format_ago(now - at, t);
    let mut lines: Vec<String> = Vec::new();
    if let Some(value) = connection.ready_state {
        lines.push(t(
            "debug.stream.readyState",
            &[("value", &value.to_string())],
        ));
    }
    if let Some(opened_at) = connection.opened_at {
        lines.push(format!(
            "{} {}",
            t("debug.stream.opened", &[]),
            ago(opened_at)
        ));
    }
    if let Some(connected_at) = connection.connected_at {
        lines.push(format!(
            "{} {}",
            t("debug.stream.connected", &[]),
            ago(connected_at)
        ));
    }
    lines.push(format!(
        "{} {}",
        t("debug.stream.opens", &[]),
        t(
            "debug.stream.opensRetries",
            &[
                ("opens", &connection.opens.to_string()),
                ("retries", &connection.retries.to_string()),
            ]
        )
    ));
    if let Some(error) = &connection.last_error {
        let parts = join_parts(&[
            Some(translate_debug_code(
                &error.reason,
                &DEBUG_STREAM_ERROR_KEYS,
                t,
            )),
            error.message.clone(),
            Some(ago(error.at)),
        ]);
        lines.push(format!("{} {}", t("debug.stream.lastError", &[]), parts));
    }
    if let Some(close) = &connection.last_close {
        let parts = join_parts(&[
            Some(match &close.reason {
                Some(reason) => translate_debug_code(reason, &DEBUG_CLOSE_REASON_KEYS, t),
                None => "—".to_string(),
            }),
            Some(ago(close.at)),
        ]);
        lines.push(format!("{} {}", t("debug.stream.lastClose", &[]), parts));
    }
    lines.push(format!(
        "{} {}",
        t("debug.stream.wanted", &[]),
        t(
            if client.wants_stream {
                "debug.yes"
            } else {
                "debug.no"
            },
            &[]
        )
    ));
    if let Some(visibility) = &page.visibility {
        if visibility.hidden_count > 0 {
            let mut parts: Vec<Option<String>> = vec![Some(t(
                "debug.page.hiddenCount",
                &[("count", &visibility.hidden_count.to_string())],
            ))];
            if let Some(last_hidden_at) = visibility.last_hidden_at {
                parts.push(Some(t(
                    "debug.page.lastHidden",
                    &[("time", &ago(last_hidden_at))],
                )));
            }
            lines.push(join_parts(&parts));
        }
    }
    if client.released.count > 0 {
        let mut parts: Vec<Option<String>> = vec![Some(t(
            "debug.times",
            &[("count", &client.released.count.to_string())],
        ))];
        if let Some(last_at) = client.released.last_at {
            parts.push(Some(ago(last_at)));
        }
        lines.push(format!(
            "{} {}",
            t("debug.stream.released", &[]),
            join_parts(&parts)
        ));
    }
    if client.reattached.count > 0 {
        let mut parts: Vec<Option<String>> = vec![Some(t(
            "debug.times",
            &[("count", &client.reattached.count.to_string())],
        ))];
        if let Some(last_at) = client.reattached.last_at {
            parts.push(Some(ago(last_at)));
        }
        if let Some(reason) = &client.reattached.last_reason {
            let key = key_of(&DEBUG_REATTACH_REASON_KEYS, reason);
            if let Some(key) = key {
                parts.push(Some(t(key, &[])));
            }
        }
        lines.push(format!(
            "{} {}",
            t("debug.stream.reattached", &[]),
            join_parts(&parts)
        ));
    }
    lines.retain(|line| !line.is_empty());
    lines.join("\n")
}

/// `join` in the source: `joinParts`, the empty parts left out.
pub fn join_parts(parts: &[Option<String>]) -> String {
    parts
        .iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" · ")
}

/// `StreamRows`' empty cells: no chat, no connection, or a chat from before a
/// hot reload.
pub fn stream_empty_text(
    client: Option<&crate::components::debug_panel_state::DebugClientSession>,
    connection: Option<&crate::components::debug_panel_state::DebugEventConnectionSnapshot>,
    client_failed: bool,
    t: Translate,
) -> Option<String> {
    if client.is_none() {
        return Some(if client_failed {
            "—".to_string()
        } else {
            t("debug.stream.noChat", &[])
        });
    }
    if connection.is_none() {
        return Some(t("debug.stream.noConnection", &[]));
    }
    None
}

/// The stream's state line: the state's word, its event count, and its opens and
/// retries once it retried.
pub fn stream_state_line(
    connection: &crate::components::debug_panel_state::DebugEventConnectionSnapshot,
    t: Translate,
) -> String {
    let key =
        key_of(&DEBUG_STREAM_STATE_KEYS, connection.state.as_str()).unwrap_or("debug.unknown");
    let mut parts: Vec<Option<String>> = vec![
        Some(t(key, &[])),
        Some(format!(
            "{} {}",
            t("debug.stream.events", &[]),
            connection.events
        )),
    ];
    if connection.retries > 0 {
        parts.push(Some(format!(
            "{} {}",
            t("debug.stream.opens", &[]),
            t(
                "debug.stream.opensRetries",
                &[
                    ("opens", &connection.opens.to_string()),
                    ("retries", &connection.retries.to_string()),
                ]
            )
        )));
    }
    join_parts(&parts)
}

/// The chips under the stream: a release under way and the grace's countdown.
pub fn stream_chips(
    client: &crate::components::debug_panel_state::DebugClientSession,
    now: f64,
    t: Translate,
) -> Vec<String> {
    let mut chips: Vec<String> = Vec::new();
    if client.released.active {
        chips.push(t("debug.stream.close.released", &[]));
    }
    if let Some(grace_due_at) = client.grace_due_at {
        chips.push(format!(
            "{} {}",
            t("debug.stream.grace", &[]),
            format_seconds_countdown(grace_due_at - now, t)
        ));
    }
    chips
}

/// `FreshnessCells`' notches: one per heartbeat, while it is before the
/// watchdog's limit and below `MAX_NOTCHES`.
pub fn freshness_notches(heartbeat_ms: f64, stale_after_ms: f64) -> Vec<f64> {
    let mut notches: Vec<f64> = Vec::new();
    if heartbeat_ms > 0.0 {
        let mut at = heartbeat_ms;
        while at < stale_after_ms && notches.len() < MAX_NOTCHES {
            notches.push(at / stale_after_ms);
            at += heartbeat_ms;
        }
    }
    notches
}

/// The freshness bar's value cell and its tooltip.
#[derive(Clone, Debug, PartialEq)]
pub struct FreshnessCells {
    pub fraction: f64,
    pub tone: DebugTone,
    pub notches: Vec<f64>,
    pub title: String,
    pub value_text: String,
}

pub fn freshness_cells(
    connection: &crate::components::debug_panel_state::DebugEventConnectionSnapshot,
    freshness: crate::components::debug_panel_state::StreamFreshness,
    heartbeat_ms: f64,
    now: f64,
    t: Translate,
) -> FreshnessCells {
    let tone = freshness_tone(freshness.age_ms, freshness.stale_after_ms);
    let mut parts: Vec<Option<String>> = vec![Some(format!(
        "{} {}",
        t("debug.stream.lastData", &[]),
        format_ago(freshness.age_ms, t)
    ))];
    if let Some(last_heartbeat_at) = connection.last_heartbeat_at {
        parts.push(Some(t(
            "debug.stream.heartbeat",
            &[("time", &format_ago(now - last_heartbeat_at, t))],
        )));
    }
    parts.push(Some(t(
        "debug.stream.watchdogArmed",
        &[("time", &format_debug_duration(freshness.stale_after_ms, t))],
    )));
    FreshnessCells {
        fraction: bar_fraction(freshness.age_ms, freshness.stale_after_ms).unwrap_or(0.0),
        tone,
        notches: freshness_notches(heartbeat_ms, freshness.stale_after_ms),
        title: join_parts(&parts),
        value_text: t(
            "debug.stream.dataAgo",
            &[(
                "time",
                &format_debug_seconds(freshness.age_ms, t, Round::Floor),
            )],
        ),
    }
}

/// `LeaseRows`: the renewal bar, the value, the last renewal's line and the
/// counts.
#[derive(Clone, Debug, PartialEq)]
pub struct LeaseRows {
    /// None when no renewal time is known: the source draws `—`.
    pub renewal: Option<LeaseRenewal>,
    pub last_line: String,
    pub counts: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LeaseRenewal {
    pub fraction: f64,
    pub tone: DebugTone,
    pub title: String,
    /// "renews in 18s", or the renewing word once due.
    pub value_text: String,
}

/// `LeaseRows`' empty cell: no lease, or one that never asked.
pub fn lease_empty_text(
    has_lease: bool,
    requests: usize,
    client_failed: bool,
    t: Translate,
) -> Option<String> {
    if !has_lease {
        return Some(if client_failed {
            "—".to_string()
        } else {
            t("debug.stream.noChat", &[])
        });
    }
    if requests == 0 {
        return Some(t("debug.lease.noHolder", &[]));
    }
    None
}

pub fn lease_rows(page: &DebugPageReading, now: f64, t: Translate) -> Option<LeaseRows> {
    let client = page.client.as_ref()?;
    let lease = &client.lease;
    let page_id = client.page_id.clone();
    let last = lease.last.as_ref();
    let next = next_lease_renewal_at(lease.renew_started_at, lease.renew_interval_ms, now);
    // Waiting for an answer past the poll's interval: full and amber.
    let waiting = lease
        .in_flight_since
        .is_some_and(|since| now - since >= DEBUG_POLL_MS as f64);
    let tone = if waiting || last.is_some_and(|last| last.outcome == "unanswered") {
        DebugTone::Warning
    } else if last.is_some_and(|last| last.outcome == "error") {
        DebugTone::Error
    } else {
        DebugTone::Dim
    };
    let counts = t(
        "debug.lease.countsValue",
        &[
            ("requests", &lease.requests.to_string()),
            ("unanswered", &lease.unanswered.to_string()),
            ("errors", &lease.errors.to_string()),
        ],
    );
    let mut title_parts: Vec<Option<String>> = Vec::new();
    if let Some(next) = next {
        title_parts.push(Some(format!(
            "{} {}",
            t("debug.lease.next", &[]),
            format_seconds_countdown(next - now, t)
        )));
    }
    title_parts.push(Some(t(
        "debug.lease.every",
        &[("time", &format_debug_duration(lease.renew_interval_ms, t))],
    )));
    title_parts.push(Some(counts.clone()));
    if let Some(page_id) = &page_id {
        title_parts.push(Some(format!(
            "{} {}",
            t("debug.holder.thisPage", &[]),
            short_debug_id(page_id)
        )));
    }
    let title = join_parts(&title_parts);

    let renewal = next.map(|next| LeaseRenewal {
        fraction: if waiting {
            1.0
        } else {
            1.0 - bar_fraction(next - now, lease.renew_interval_ms).unwrap_or(1.0)
        },
        tone,
        title: title.clone(),
        value_text: if next - now > 0.0 {
            t(
                "debug.lease.renewsIn",
                &[("time", &format_debug_seconds(next - now, t, Round::Ceil))],
            )
        } else {
            t("debug.lease.renewing", &[])
        },
    });

    let last_line = format!(
        "{} {}",
        t("debug.lease.last", &[]),
        match last {
            Some(last) => {
                let mut parts: Vec<Option<String>> = vec![
                    Some(translate_debug_code(
                        last.outcome,
                        &DEBUG_LEASE_OUTCOME_KEYS,
                        t,
                    )),
                    Some(format_debug_duration(last.duration_ms, t)),
                ];
                if last.outcome == "error" {
                    if let Some(status) = last.http_status {
                        parts.push(Some(format!("HTTP {status}")));
                    }
                }
                parts.push(Some(t(
                    "debug.time.ago",
                    &[(
                        "time",
                        &format_debug_seconds(now - last.at, t, Round::Floor),
                    )],
                )));
                join_parts(&parts)
            }
            None => t("debug.notYet", &[]),
        }
    );
    let counts_line = if lease.unanswered > 0 || lease.errors > 0 {
        Some(counts)
    } else {
        None
    };
    Some(LeaseRows {
        renewal,
        last_line,
        counts: counts_line,
    })
}

// ── C2. Server: totals in the head ──

/// `ServerHead`'s totals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerHead {
    /// None while there is no answer yet: the head then says it waits.
    pub waiting: bool,
    pub uptime_text: String,
    pub timers_title: String,
    /// Wrappers still starting: the rings drawn and the `+n` past the fourth.
    pub starting_rings: usize,
    pub starting_overflow: Option<String>,
    pub starting_label: String,
    pub file_watch_items: Vec<BadgeItem>,
    pub file_watch_label: String,
    pub terminal_items: Vec<BadgeItem>,
    pub terminal_label: String,
}

/// The terminal items: detached shells first (dashed), then exited ones (faint),
/// then the rest.
pub fn terminal_items(count: usize, detached: usize, exited: usize, label: &str) -> Vec<BadgeItem> {
    (0..count)
        .map(|index| {
            if index < detached {
                BadgeItem {
                    tone: DebugTone::Dim,
                    dashed: true,
                    ..BadgeItem::plain(DebugTone::Dim, label.to_string())
                }
            } else if index < detached + exited {
                BadgeItem {
                    tone: DebugTone::Muted,
                    faded: true,
                    ..BadgeItem::plain(DebugTone::Muted, label.to_string())
                }
            } else {
                BadgeItem::plain(DebugTone::Muted, label.to_string())
            }
        })
        .collect()
}

/// The wrappers line: alive, closing and starting.
pub fn wrappers_value(
    alive: usize,
    closing: usize,
    starting: usize,
    t_params: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    t_params(
        "debug.global.wrappersValue",
        &[
            ("alive", &alive.to_string()),
            ("closing", &closing.to_string()),
            ("starting", &starting.to_string()),
        ],
    )
}

pub fn server_head(
    reply: Option<&DebugSnapshotResponse>,
    clock: Option<&DebugServerClock>,
    t: Translate,
) -> ServerHead {
    let (Some(reply), Some(clock)) = (reply, clock) else {
        return ServerHead {
            waiting: true,
            uptime_text: String::new(),
            timers_title: String::new(),
            starting_rings: 0,
            starting_overflow: None,
            starting_label: String::new(),
            file_watch_items: Vec::new(),
            file_watch_label: String::new(),
            terminal_items: Vec::new(),
            terminal_label: String::new(),
        };
    };
    let global = &reply.server;
    let wrappers = wrappers_value(
        global.wrappers.alive,
        global.wrappers.closing,
        global.wrappers.starting,
        &|key, params| t(key, params),
    );
    let timers_title = format!(
        "{}: {}\n{}",
        t("debug.global.timers", &[]),
        t(
            "debug.global.timersValue",
            &[
                (
                    "idle",
                    &if global.idle_timeout_ms > 0.0 {
                        format_debug_duration(global.idle_timeout_ms, t)
                    } else {
                        t("debug.server.idleDisabled", &[])
                    },
                ),
                ("heartbeat", &format_debug_duration(global.heartbeat_ms, t)),
            ],
        ),
        wrappers
    );
    let terminals = &global.terminals;
    let mut terminal_parts: Vec<Option<String>> = vec![Some(format!(
        "{}: {}",
        t("debug.global.terminals", &[]),
        t(
            "debug.global.terminalsValue",
            &[
                ("count", &terminals.count.to_string()),
                ("listeners", &terminals.listeners.to_string()),
                ("detached", &terminals.detached.to_string()),
                ("exited", &terminals.exited.to_string()),
            ],
        )
    ))];
    if let Some(next_cleanup_at) = terminals.next_cleanup_at {
        terminal_parts.push(Some(t(
            "debug.global.cleanup",
            &[(
                "time",
                &format_countdown(clock.remaining(next_cleanup_at), t),
            )],
        )));
    }
    let terminal_label = join_parts(&terminal_parts);
    let file_watch_label = format!(
        "{}: {}",
        t("debug.global.fileWatches", &[]),
        global.file_watches
    );
    let starting = global.wrappers.starting;
    ServerHead {
        waiting: false,
        uptime_text: format!(
            "{} {}",
            t("debug.global.uptime", &[]),
            format_debug_duration(clock.age(global.started_at), t)
        ),
        timers_title,
        starting_rings: starting.min(STARTING_RINGS),
        starting_overflow: if starting > STARTING_RINGS {
            Some(format!("+{}", starting - STARTING_RINGS))
        } else {
            None
        },
        starting_label: wrappers,
        file_watch_items: (0..global.file_watches)
            .map(|_| BadgeItem::plain(DebugTone::Muted, file_watch_label.clone()))
            .collect(),
        file_watch_label,
        terminal_items: terminal_items(
            terminals.count,
            terminals.detached,
            terminals.exited,
            &terminal_label,
        ),
        terminal_label,
    }
}

// ── C2. The pages holding the server's streams ──

/// `PageList`'s rows: this page first, on the current row's tint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRow {
    pub mine: bool,
    pub client: Option<String>,
    /// The client's word: its label, else the unknown word.
    pub client_text: String,
    pub address: String,
    /// "this page", another page's short id, or the none word.
    pub holder_text: String,
    pub count: usize,
    pub title: String,
}

/// `PageList`: None while there is nothing to list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageList {
    pub rows: Vec<PageRow>,
    pub title: String,
    pub total_text: String,
}

pub fn page_list(
    reply: Option<&DebugSnapshotResponse>,
    my_holder: Option<&str>,
    t: Translate,
) -> Option<PageList> {
    let reply = reply?;
    let global = &reply.server;
    if global.sse_total == 0 && global.pages.is_empty() {
        return None;
    }
    let holders = this_page_first(&global.pages, &|page| page.holder.clone(), my_holder);
    let rows: Vec<PageRow> = holders
        .iter()
        .map(|entry| {
            let mine = entry.holder.is_some() && entry.holder.as_deref() == my_holder;
            let page = debug_holder_label(entry.holder.as_deref(), my_holder, t);
            let count = entry.agent + entry.terminal + entry.file_watch;
            let mut kinds: Vec<Option<String>> = Vec::new();
            for (count, kind) in [
                (entry.agent, "agent"),
                (entry.terminal, "terminal"),
                (entry.file_watch, "file-watch"),
            ] {
                if count > 0 {
                    let key =
                        key_of(&DEBUG_SOURCE_KIND_KEYS, kind).unwrap_or("debug.page.source.agent");
                    kinds.push(Some(format!("{} {count}", t(key, &[]))));
                }
            }
            PageRow {
                mine,
                client_text: entry
                    .client
                    .clone()
                    .unwrap_or_else(|| t("debug.pages.unknownClient", &[])),
                client: entry.client.clone(),
                address: entry.address.clone().unwrap_or_else(|| "—".to_string()),
                holder_text: if mine {
                    t("debug.holder.thisPage", &[])
                } else {
                    match &entry.holder {
                        Some(holder) => short_debug_id(holder),
                        None => t("debug.holder.none", &[]),
                    }
                },
                count,
                title: join_parts(&[
                    Some(page),
                    entry.client.clone(),
                    entry.address.clone(),
                    Some(format!("SSE {count}")),
                    Some(join_parts(&kinds)),
                ]),
            }
        })
        .collect();
    Some(PageList {
        title: format!("{} {}", t("debug.pages.title", &[]), holders.len()),
        total_text: format!(
            "SSE {}",
            t(
                "debug.global.streamTotal",
                &[("count", &global.sse_total.to_string())]
            )
        ),
        rows,
    })
}

// ── C3. Sessions on the server ──

/// `SessionList`'s lead, above the groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionLead {
    /// No chat at all.
    NoSession,
    /// An answer still about another chat.
    Waiting,
    /// A chat the server holds nothing for: its row on its own.
    Unlisted,
    /// The chat's row sits in its group, with its details under it.
    Listed,
}

pub fn session_lead(
    target_session_id: Option<&str>,
    detail: Option<&DebugSessionDetail>,
    groups: Option<&[DebugSessionGroup]>,
) -> SessionLead {
    if target_session_id.is_none() {
        return SessionLead::NoSession;
    }
    let Some(detail) = detail else {
        return SessionLead::Waiting;
    };
    let listed = groups.is_some_and(|groups| {
        groups.iter().any(|group| {
            group
                .rows
                .iter()
                .any(|row| row.current && row.id == detail.session_id)
        })
    });
    if listed {
        SessionLead::Listed
    } else {
        SessionLead::Unlisted
    }
}

/// The lead's word, when it has one.
pub fn session_lead_text(lead: &SessionLead, t: Translate) -> Option<String> {
    match lead {
        SessionLead::NoSession => Some(t("debug.server.noSession", &[])),
        SessionLead::Waiting => Some(t("debug.poll.waiting", &[])),
        _ => None,
    }
}

/// Whether the "none" line draws: no groups, and the chat's row is not already
/// shown on its own.
pub fn session_list_shows_none(lead: &SessionLead, group_count: usize) -> bool {
    group_count == 0 && *lead != SessionLead::Unlisted
}

/// `detailStatus`: the wrapper's state, else starting, else none.
pub fn detail_status(detail: &DebugSessionDetail) -> DebugStatusState {
    match &detail.wrapper {
        Some(wrapper) => {
            debug_status_state(wrapper.awaiting_input, wrapper.run.running, wrapper.state)
        }
        None => {
            if detail.starting {
                DebugStatusState::Starting
            } else {
                DebugStatusState::None
            }
        }
    }
}

/// A status slot's label: the state's word.
pub fn status_label(state: DebugStatusState, t: Translate) -> String {
    t(debug_status_state_key(state), &[])
}

/// `StatusSlot`'s shape: the awaiting dot, the running spinner, else a ring by
/// state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusSlot {
    Awaiting,
    Running,
    Ring(DebugStatusState),
}

pub fn status_slot(state: DebugStatusState) -> StatusSlot {
    match state {
        DebugStatusState::Awaiting => StatusSlot::Awaiting,
        DebugStatusState::Running => StatusSlot::Running,
        other => StatusSlot::Ring(other),
    }
}

/// `startsTitle`: the start count, when it last started and when it last closed.
pub fn starts_title(
    starts: usize,
    last_started_at: f64,
    last_closed_at: Option<f64>,
    ago: &dyn Fn(f64) -> String,
    t: Translate,
) -> String {
    join_parts(&[
        Some(t("debug.overlay.starts", &[("count", &starts.to_string())])),
        Some(t(
            "debug.server.lastStart",
            &[("time", &ago(last_started_at))],
        )),
        last_closed_at.map(|at| t("debug.server.lastClosed", &[("time", &ago(at))])),
    ])
}

/// The chat's closing chip: since when, or the closing word.
pub fn closing_text(
    wrapper: &crate::components::debug_panel_state::DebugWrapperSnapshot,
    ago: &dyn Fn(f64) -> String,
    t: Translate,
) -> Option<String> {
    if wrapper.state != crate::components::debug_panel_state::DebugSessionState::Closing {
        return None;
    }
    Some(match wrapper.closing_at {
        Some(at) => t("debug.server.closingSince", &[("time", &ago(at))]),
        None => t("debug.state.closing", &[]),
    })
}

/// `SessionDetail`'s activity line: when it started, its last event and its last
/// command — the last two only while the wrapper is live.
pub fn session_activity(
    wrapper: &crate::components::debug_panel_state::DebugWrapperSnapshot,
    ago: &dyn Fn(f64) -> String,
    t: Translate,
) -> String {
    let live = !wrapper.stale;
    let mut parts: Vec<Option<String>> = Vec::new();
    if let Some(started_at) = wrapper.started_at {
        parts.push(Some(format!(
            "{} {}",
            t("debug.server.started", &[]),
            ago(started_at)
        )));
    }
    if live {
        if let Some(last_event) = &wrapper.last_event {
            parts.push(Some(format!(
                "{} {} {}",
                t("debug.server.lastEvent", &[]),
                last_event.r#type,
                ago(last_event.at)
            )));
        }
        if let Some(last_command) = &wrapper.last_command {
            parts.push(Some(format!(
                "{} {} {}",
                t("debug.server.lastCommand", &[]),
                last_command.r#type,
                ago(last_command.at)
            )));
        }
    }
    join_parts(&parts)
}

/// `ListenerMismatch`: a live wrapper whose listeners differ from the streams the
/// server lists for it.
pub fn listener_mismatch(detail: &DebugSessionDetail, t: Translate) -> Option<String> {
    let wrapper = detail.wrapper.as_ref()?;
    let mismatch = !wrapper.stale
        && detail
            .event_streams
            .iter()
            .all(|stream| stream.connected_at.is_some())
        && wrapper.event_listeners != detail.event_streams.len();
    if !mismatch {
        return None;
    }
    Some(format!(
        "{} {}",
        t("debug.server.listeners", &[]),
        wrapper.event_listeners
    ))
}

/// `RunChips`: what the run is doing (dim) and what it waits on (amber).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunChips {
    pub dim: Vec<String>,
    pub warning: Vec<String>,
}

pub fn run_chips(
    wrapper: &crate::components::debug_panel_state::DebugWrapperSnapshot,
    t: Translate,
) -> RunChips {
    let run = &wrapper.run;
    let mut dim: Vec<String> = Vec::new();
    if run.streaming {
        dim.push(t("debug.run.streaming", &[]));
    }
    if run.prompt_running {
        dim.push(t("debug.run.prompt", &[]));
    }
    if run.bash_running {
        dim.push(t("debug.run.bash", &[]));
    }
    if run.compacting {
        dim.push(t("debug.run.compacting", &[]));
    }
    if run.queued_messages > 0 {
        dim.push(t(
            "debug.run.queued",
            &[("count", &run.queued_messages.to_string())],
        ));
    }
    if run.running_tools > 0 {
        dim.push(t(
            "debug.run.tools",
            &[("count", &run.running_tools.to_string())],
        ));
    }
    if run.mutating_commands > 0 {
        dim.push(t(
            "debug.run.mutating",
            &[("count", &run.mutating_commands.to_string())],
        ));
    }
    if let Some(replacement) = &run.replacement {
        dim.push(t("debug.run.replacement", &[("kind", replacement)]));
    }
    if wrapper.extensions == crate::components::debug_panel_state::DebugExtensions::Binding {
        dim.push(format!(
            "{} {}",
            t("debug.server.extensions", &[]),
            t("debug.server.extensions.binding", &[])
        ));
    }

    let mut warning: Vec<String> = Vec::new();
    if run.pending_prompts > 0 {
        warning.push(t(
            "debug.run.pending",
            &[("count", &run.pending_prompts.to_string())],
        ));
    }
    if run.retrying {
        warning.push(t("debug.run.retrying", &[]));
    }
    if run.waiting_for_mcp {
        warning.push(t("debug.run.waitingForMcp", &[]));
    }
    if wrapper.awaiting_input && wrapper.pending_ui_requests > 0 {
        warning.push(t(
            "debug.server.uiRequests",
            &[("count", &wrapper.pending_ui_requests.to_string())],
        ));
    }
    if wrapper.awaiting_input && wrapper.custom_uis > 0 {
        warning.push(t(
            "debug.server.customUis",
            &[("count", &wrapper.custom_uis.to_string())],
        ));
    }
    RunChips { dim, warning }
}

/// `DetailBadges`' two runs: this page's streams first and filled, then the
/// liveness providers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailBadges {
    pub streams: Vec<BadgeItem>,
    pub streams_label: String,
    pub providers: Vec<BadgeItem>,
    pub providers_label: String,
}

pub fn detail_badges(
    detail: &DebugSessionDetail,
    clock: &DebugServerClock,
    my_holder: Option<&str>,
    t: Translate,
) -> DetailBadges {
    let ago = |at: f64| format_ago(clock.age(at), t);
    // Oldest first, this page's first among them.
    let mut ordered = detail.event_streams.clone();
    ordered.sort_by(|a, b| {
        a.opened_at
            .partial_cmp(&b.opened_at)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let streams = this_page_first(&ordered, &|stream| stream.holder.clone(), my_holder);
    let stream_items: Vec<BadgeItem> = streams
        .iter()
        .map(|stream| {
            let starting = stream.connected_at.is_none();
            BadgeItem {
                tone: if starting || stream.dropped_events > 0 {
                    DebugTone::Warning
                } else {
                    debug_holder_tone(stream.holder.as_deref(), my_holder)
                },
                filled: stream.holder.is_some() && stream.holder.as_deref() == my_holder,
                dashed: starting,
                faded: false,
                title: join_parts(&[
                    Some(debug_holder_label(stream.holder.as_deref(), my_holder, t)),
                    stream.client.clone(),
                    stream.address.clone(),
                    Some(match stream.connected_at {
                        Some(at) => t("debug.server.streamConnected", &[("time", &ago(at))]),
                        None => t("debug.server.streamStarting", &[]),
                    }),
                    stream
                        .last_write_at
                        .map(|at| t("debug.server.lastWrite", &[("time", &ago(at))])),
                    (stream.dropped_events > 0).then(|| {
                        t(
                            "debug.server.dropped",
                            &[("count", &stream.dropped_events.to_string())],
                        )
                    }),
                    (stream.queued_bytes > 0).then(|| {
                        t(
                            "debug.server.queued",
                            &[("size", &format_bytes(stream.queued_bytes as f64))],
                        )
                    }),
                ]),
                text: None,
            }
        })
        .collect();
    let holders: Vec<Option<&str>> = streams
        .iter()
        .map(|stream| stream.holder.as_deref())
        .collect();
    let provider_items: Vec<BadgeItem> = match &detail.providers {
        // Names unknown (server code from before a reload): one dim badge.
        None => vec![BadgeItem::plain(
            DebugTone::Dim,
            t("debug.server.providersUnknown", &[]),
        )],
        Some(providers) => providers
            .iter()
            .map(|provider| {
                use crate::components::debug_panel_state::LivenessActive;
                let (tone, faded, state_key) = match provider.active {
                    LivenessActive::Error => {
                        (DebugTone::Error, false, "debug.server.providerError")
                    }
                    LivenessActive::Bool(true) => {
                        (DebugTone::Muted, false, "debug.server.providerActive")
                    }
                    LivenessActive::Bool(false) => {
                        (DebugTone::Dim, true, "debug.server.providerInactive")
                    }
                };
                BadgeItem {
                    tone,
                    filled: false,
                    dashed: false,
                    faded,
                    title: join_parts(&[
                        Some(provider.name.clone()),
                        Some(t(state_key, &[])),
                        provider.by_file.then(|| t("debug.server.byFile", &[])),
                    ]),
                    text: Some(provider.name.clone()),
                }
            })
            .collect(),
    };
    DetailBadges {
        streams_label: holder_group_label("SSE", &holders, my_holder, t),
        streams: stream_items,
        providers_label: format!(
            "{}: {}",
            t("debug.server.providers", &[]),
            match &detail.providers {
                None => t("debug.server.providersUnknown", &[]),
                Some(providers) => providers.len().to_string(),
            }
        ),
        providers: provider_items,
    }
}

/// `CardSubagents`: None when nothing is going on and nothing is remembered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentsCard {
    pub active: bool,
    pub active_word: String,
    pub runs: Vec<SubagentRunLine>,
    pub notifications: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentRunLine {
    pub icon: RunIcon,
    pub name: String,
    pub line: String,
    pub abort_requested: bool,
    pub mcp_waiting: bool,
}

pub fn subagents_card(
    detail: &DebugSessionDetail,
    clock: &DebugServerClock,
    title_of: DebugTitleOf,
    t: Translate,
) -> Option<SubagentsCard> {
    let subagents = &detail.subagents;
    if !subagents.active && subagents.runs.is_empty() && subagents.notifications.is_empty() {
        return None;
    }
    let ago = |at: f64| format_ago(clock.age(at), t);
    let runs: Vec<SubagentRunLine> = subagents
        .runs
        .iter()
        .map(|run| SubagentRunLine {
            icon: run_icon(&run.status),
            name: title_of(&run.session_id)
                .or_else(|| run.profile.clone())
                .unwrap_or_else(|| short_debug_id(&run.session_id)),
            line: join_parts(&[
                Some(translate_debug_code(&run.status, &DEBUG_RUN_STATUS_KEYS, t)),
                run.background.then(|| t("debug.server.background", &[])),
                run.resumed.then(|| t("debug.server.resumed", &[])),
                run.dispatched_at.map(ago),
            ]),
            abort_requested: run.abort_requested,
            mcp_waiting: run.mcp_waiting,
        })
        .collect();
    let notifications: Vec<String> = subagents
        .notifications
        .iter()
        .map(|notification| {
            join_parts(&[
                Some(t(
                    "debug.server.notifying",
                    &[("parent", &short_debug_id(&notification.parent_session_id))],
                )),
                notification.since.map(ago),
            ])
        })
        .collect();
    Some(SubagentsCard {
        active: subagents.active,
        active_word: t("debug.server.subagentsActive", &[]),
        runs,
        notifications,
    })
}

/// `CardMcp`'s pills and release bar.
#[derive(Clone, Debug, PartialEq)]
pub struct McpCard {
    pub active: bool,
    pub pills: Vec<McpPill>,
    pub problems: Option<String>,
    pub disposed: bool,
    pub release: Option<McpRelease>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpPill {
    pub tone: DebugTone,
    pub filled: bool,
    pub name: String,
    pub released: bool,
    /// The state's word when it is not connected, or the error's on a connected
    /// one.
    pub state_word: Option<String>,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct McpRelease {
    pub fraction: f64,
    pub text: String,
}

pub fn mcp_card(
    detail: &DebugSessionDetail,
    clock: &DebugServerClock,
    t: Translate,
) -> Option<McpCard> {
    let mcp = detail.mcp.as_ref()?;
    if mcp.servers.is_empty() && mcp.problems == 0 {
        return None;
    }
    let release = match mcp.idle_release_at {
        Some(at) if mcp.idle_ms > 0.0 => {
            let remaining = clock.remaining(at);
            Some(McpRelease {
                fraction: bar_fraction(remaining, mcp.idle_ms).unwrap_or(0.0),
                text: t(
                    "debug.server.mcpRelease",
                    &[("time", &format_countdown(remaining, t))],
                ),
            })
        }
        _ => None,
    };
    let pills: Vec<McpPill> = mcp
        .servers
        .iter()
        .map(|server| {
            let mark = mcp_server_tone(server);
            let state_word = translate_debug_code(&server.state, &MCP_SESSION_STATE_KEYS, t);
            let label = join_parts(&[
                Some(format!("{} ({})", server.name, server.scope)),
                Some(state_word.clone()),
                server.released.then(|| t("debug.server.mcpReleased", &[])),
                server.has_error.then(|| t("debug.server.mcpError", &[])),
            ]);
            // Any state but connected also in words, and an error on a connected
            // one: the dot's colour alone is a hue.
            let word = if server.state != "connected" {
                Some(state_word)
            } else if server.has_error {
                Some(t("debug.server.mcpError", &[]))
            } else {
                None
            };
            McpPill {
                tone: mark.tone,
                filled: mark.filled,
                name: server.name.clone(),
                released: server.released,
                state_word: word,
                label,
            }
        })
        .collect();
    Some(McpCard {
        active: mcp.active,
        pills,
        problems: (mcp.problems > 0).then(|| {
            t(
                "debug.server.mcpProblems",
                &[("count", &mcp.problems.to_string())],
            )
        }),
        disposed: mcp.disposed,
        release,
    })
}

/// `SessionRow`'s class list: subagents, the current row, one with details, a
/// placeholder.
pub fn session_row_class(depth: u8, current: bool, has_detail: bool, placeholder: bool) -> String {
    let mut parts: Vec<&str> = vec!["debug-row"];
    if depth == 1 {
        parts.push("is-sub");
    }
    if current {
        parts.push("is-current");
    }
    if has_detail {
        parts.push("has-detail");
    }
    if placeholder {
        parts.push("is-placeholder");
    }
    parts.join(" ")
}

/// `SessionRow`'s tooltip: the current word, then the summary's title or the
/// name.
pub fn session_row_title(row: &DebugSessionRow, remaining: Option<f64>, t: Translate) -> String {
    let name = match &row.info {
        Some(info) => session_row_name(&info.id, info.name.as_deref(), &info.first_message),
        None => short_debug_id(&row.id),
    };
    join_parts(&[
        row.current.then(|| t("debug.sessions.current", &[])),
        Some(match &row.summary {
            Some(summary) => debug_session_title(summary, remaining, t),
            None => name,
        }),
    ])
}

/// `sessionRowTitle` (components/SessionTree.tsx): the name, else the display
/// title cut to `ROW_TITLE_MAX` code points.
pub const ROW_TITLE_MAX: usize = 50;

pub fn session_row_name(id: &str, name: Option<&str>, first_message: &str) -> String {
    if let Some(name) = name.filter(|name| !name.is_empty()) {
        return name.to_string();
    }
    // `sessionDisplayTitle`: the first message with an SDK skill expansion shown
    // as the `/skill:name` command, else the id's first 12 characters.
    let title = match crate::lib::slash_display::skill_expansion_to_command(first_message) {
        Some(command) => command,
        None => session_display_title(id, name, first_message),
    };
    title.chars().take(ROW_TITLE_MAX).collect()
}

/// `SessionRowCells`' badges: this page's streams filled, the rest outlined.
pub fn session_row_badges(
    summary: &DebugSessionSummary,
    mine: usize,
    t: Translate,
) -> (Vec<BadgeItem>, String, Vec<BadgeItem>, String) {
    let streams_label = t(
        "debug.overlay.streams",
        &[("count", &summary.event_streams.to_string())],
    );
    let ours = summary.event_streams.min(mine);
    let streams: Vec<BadgeItem> = (0..summary.event_streams)
        .map(|index| {
            if index < ours {
                BadgeItem {
                    tone: DebugTone::Accent,
                    filled: true,
                    ..BadgeItem::plain(DebugTone::Accent, streams_label.clone())
                }
            } else {
                BadgeItem::plain(DebugTone::Muted, streams_label.clone())
            }
        })
        .collect();
    // The summary holds no holders and no provider names: outlined, and the
    // generic word.
    let providers_label = t(
        "debug.overlay.providers",
        &[("count", &summary.providers.to_string())],
    );
    let providers: Vec<BadgeItem> = (0..summary.providers)
        .map(|_| BadgeItem::plain(DebugTone::Muted, providers_label.clone()))
        .collect();
    (streams, streams_label, providers, providers_label)
}

/// `SessionRowCells`' idle cell.
#[derive(Clone, Debug, PartialEq)]
pub struct IdleCell {
    /// Whether anything draws at all.
    pub shown: bool,
    pub bar: Option<f64>,
    pub tone: DebugTone,
    /// Closing after Stop: the stop square, at every width.
    pub forced: bool,
    pub forced_label: Option<String>,
    pub text: String,
}

pub fn idle_cell(
    summary: &DebugSessionSummary,
    remaining: Option<f64>,
    idle_timeout_ms: f64,
    t: Translate,
) -> IdleCell {
    let shown = remaining.is_some() && (idle_timeout_ms > 0.0 || summary.forced_by_stop);
    let tone = if summary.forced_by_stop {
        DebugTone::Warning
    } else {
        DebugTone::Dim
    };
    let forced_label = remaining.map(|remaining| {
        t(
            "debug.overlay.closesIn",
            &[("time", &format_debug_seconds(remaining, t, Round::Floor))],
        )
    });
    IdleCell {
        shown,
        bar: match remaining {
            Some(remaining) if idle_timeout_ms > 0.0 => {
                Some(bar_fraction(remaining, idle_timeout_ms).unwrap_or(0.0))
            }
            _ => None,
        },
        tone,
        forced: summary.forced_by_stop && shown,
        forced_label,
        text: match remaining {
            Some(remaining) => format_debug_seconds(remaining, t, Round::Floor),
            None => String::new(),
        },
    }
}

// ── The panel's clocks ──

/// What the view shows: the live readings, or those held while the mouse rests
/// on a tooltip so the title under it does not change each second.
#[derive(Clone, Debug)]
pub struct HeldView {
    pub page: Option<DebugPageReading>,
    pub server: DebugServerReading,
    pub samples: DebugSamples,
}

impl HeldView {
    pub fn new(
        page: Option<DebugPageReading>,
        server: DebugServerReading,
        samples: DebugSamples,
    ) -> Self {
        Self {
            page,
            server,
            samples,
        }
    }
}

/// `DebugPanelView`'s readings: the page's own clock is `page.at`, else when the
/// answer arrived.
pub fn view_now(page: Option<&DebugPageReading>, server: &DebugServerReading) -> f64 {
    page.map(|page| page.at)
        .or(server.received_at)
        .unwrap_or(0.0)
}

/// The server's clock, or None before an answer.
pub fn view_clock(
    page: Option<&DebugPageReading>,
    server: &DebugServerReading,
) -> Option<DebugServerClock> {
    let reply = server.reply.as_ref()?;
    let received_at = server.received_at?;
    Some(debug_server_clock(
        reply.now,
        received_at,
        view_now(page, server),
    ))
}

/// The answer's session detail, only while it is the one the panel shows: the
/// poll drops the others, but one may still be on screen for a second after the
/// chat moved on.
pub fn view_detail<'a>(
    reply: Option<&'a DebugSnapshotResponse>,
    target_session_id: Option<&str>,
) -> Option<&'a DebugSessionDetail> {
    let session = reply?.session.as_ref()?;
    if Some(session.session_id.as_str()) == target_session_id {
        Some(session)
    } else {
        None
    }
}

/// `titleOf`: a session's row title, None when the catalog does not hold it.
pub fn view_title_of<'a>(
    sessions: &'a [crate::components::debug_panel_state::DebugSessionInfo],
) -> impl Fn(&str) -> Option<String> + 'a {
    move |id: &str| {
        sessions
            .iter()
            .find(|info| info.id == id)
            .map(|info| session_row_name(&info.id, info.name.as_deref(), &info.first_message))
    }
}

/// The panel's issues, or none without a page reading.
pub fn view_issues(
    page: Option<&DebugPageReading>,
    server: &DebugServerReading,
    detail: Option<&DebugSessionDetail>,
    t: Translate,
    title_of: DebugTitleOf,
) -> Vec<DebugIssue> {
    match page {
        None => Vec::new(),
        Some(page) => debug_issues(DebugIssueInput {
            page,
            server,
            detail,
            t,
            title_of: Some(title_of),
        }),
    }
}

/// The header's one word: OK, the number of issues, or why there is nothing to
/// judge yet.
pub fn view_verdict(
    page: Option<&DebugPageReading>,
    server: &DebugServerReading,
    issues: &[DebugIssue],
) -> DebugVerdict {
    debug_verdict(page, server, issues)
}

/// The groups the session list draws, or None without an answer.
pub fn view_groups(
    reply: Option<&DebugSnapshotResponse>,
    by_id: &dyn Fn(&str) -> Option<crate::components::debug_panel_state::DebugSessionInfo>,
    target_session_id: Option<&str>,
) -> Option<Vec<DebugSessionGroup>> {
    reply.map(|reply| group_debug_sessions(&reply.sessions, by_id, target_session_id))
}

/// `handleCopy`'s payload: `JSON.stringify({ client: page, server: server.reply },
/// null, 2)` — the two parts as their own JSON texts, two-space indented.
pub fn copy_payload(page_json: &str, reply_json: &str) -> String {
    format!("{{\n  \"client\": {page_json},\n  \"server\": {reply_json}\n}}")
}

/// The copy button's word: copied or copy.
pub fn copy_button_key(copied: bool) -> &'static str {
    if copied {
        "debug.copied"
    } else {
        "debug.copyJson"
    }
}

/// The panel's tick: a hidden page reads nothing, as the poll pauses too.
pub fn tick_reads(page_visible: bool) -> bool {
    page_visible
}

/// The held view's rule: a mouse moving between titled targets holds the view as
/// it is now; leaving the panel lets go.
#[derive(Clone, Debug, PartialEq)]
pub struct HeldPointer {
    /// The titled element the pointer rests on, by the source's `closest`.
    held_on: Option<String>,
}

impl Default for HeldPointer {
    fn default() -> Self {
        Self { held_on: None }
    }
}

impl HeldPointer {
    /// `pointerover`: Some(true) to hold the view, Some(false) to release it,
    /// None when the titled target did not change.
    pub fn pointer_over(&mut self, target: Option<String>, pointer_is_mouse: bool) -> Option<bool> {
        if !pointer_is_mouse {
            return None;
        }
        if target == self.held_on {
            return None;
        }
        self.held_on = target.clone();
        Some(target.is_some())
    }

    /// `pointerleave`: always lets go.
    pub fn pointer_leave(&mut self) -> Option<bool> {
        self.held_on = None;
        Some(false)
    }

    pub fn held_on(&self) -> Option<&str> {
        self.held_on.as_deref()
    }
}

/// The panel's two timers and the poll's cadence.
pub const PANEL_TIMERS: [(u64, &str); 2] = [(DEBUG_TICK_MS, "tick"), (DEBUG_POLL_MS, "poll")];

/// `useEffect`'s `[readerRef]`: the poller is rebuilt only when the reader's ref
/// object changes.
pub fn poller_rebuilt(new_reader: usize, old_reader: Option<usize>) -> bool {
    old_reader != Some(new_reader)
}

/// The session-change effect: a session picked in the sidebar asks at once.
pub fn session_change_requests(asked: Option<Option<String>>, session_id: Option<&str>) -> bool {
    asked != Some(session_id.map(|id| id.to_string()))
}

/// The poller's disposal order: disposed first, so an answer still on its way
/// never reaches the state.
pub fn dispose_order() -> [&'static str; 4] {
    ["disposed", "poll", "timers", "copy-timer"]
}

/// A request the panel would start: kept as a named shape for the integration
/// step that wires `fetch`.
#[derive(Clone, Debug, PartialEq)]
pub struct PollCompletionRequest {
    pub session_id: Option<String>,
    pub started_at: f64,
}

impl From<crate::components::debug_panel_state::DebugPollRequest> for PollCompletionRequest {
    fn from(request: crate::components::debug_panel_state::DebugPollRequest) -> Self {
        Self {
            session_id: request.session_id,
            started_at: request.started_at,
        }
    }
}

/// The poller's `finish` with the request it answers.
pub fn finish_poll(
    poller: &mut DebugPollerState,
    request: &crate::components::debug_panel_state::DebugPollRequest,
    current_session: Option<&str>,
    completion: PollCompletion,
    at: f64,
) -> Option<DebugServerReading> {
    poller.finish(request, current_session, completion, at)
}

/// The reading's poll sample, pushed onto the sparkline's list.
pub fn push_poll_sample(samples: &mut DebugSamples, reading: &DebugServerReading) {
    if let Some(sample) = debug_poll_sample(reading) {
        samples.poll = push_debug_sample(&samples.poll, sample, DEBUG_SAMPLE_COUNT);
    }
}

/// The running poll's sample, pushed only when it is a new one.
pub fn push_running_sample(
    samples: &mut DebugSamples,
    page: &DebugPageReading,
    last_running_at: &mut Option<f64>,
) {
    let last = page
        .running_poll
        .as_ref()
        .and_then(|poll| poll.last.as_ref());
    let Some(last) = last else { return };
    if Some(last.at) == *last_running_at {
        return;
    }
    *last_running_at = Some(last.at);
    if let Some(sample) = running_poll_sample(Some(last)) {
        samples.running = push_debug_sample(&samples.running, sample, DEBUG_SAMPLE_COUNT);
    }
}

/// The page a tick reads, from the chat's reader and the poller's in-flight time.
#[allow(clippy::too_many_arguments)]
pub fn read_page_at_tick(
    client: Option<crate::components::debug_panel_state::DebugClientSession>,
    client_failed: bool,
    poll_in_flight_since: Option<f64>,
    sources: Option<Vec<crate::components::debug_panel_state::DebugTrackedEventSource>>,
    visibility: Option<crate::components::debug_panel_state::DebugPageVisibility>,
    protocol: Option<String>,
    running_poll: Option<crate::components::debug_panel_state::DebugRunningPoll>,
    now: f64,
) -> DebugPageReading {
    read_debug_page(
        client,
        client_failed,
        poll_in_flight_since,
        sources,
        visibility,
        protocol,
        running_poll,
        now,
    )
}

/// The chat's snapshot read, with the failure flag the source tracks.
pub fn read_chat(
    reader: Option<
        &dyn Fn()
            -> Result<Option<crate::components::debug_panel_state::DebugClientSession>, String>,
    >,
) -> (
    Option<crate::components::debug_panel_state::DebugClientSession>,
    bool,
) {
    read_client_session(reader)
}

/// The target session the poller asks about.
pub fn target_session(
    client: Option<&crate::components::debug_panel_state::DebugClientSession>,
    selected_session_id: Option<&str>,
) -> Option<String> {
    debug_target_session_id(client, selected_session_id)
}

/// The meter's page sources for a chat session.
pub fn page_sources_mine(
    sources: &[crate::components::debug_panel_state::DebugTrackedEventSource],
    protocol: Option<&str>,
    chat_session_id: Option<&str>,
) -> DebugPool {
    pool_slots(sources, protocol, chat_session_id)
}

/// A page source's agent stream count, for a session's row.
pub fn row_streams_mine(
    sources: &[crate::components::debug_panel_state::DebugTrackedEventSource],
    session_id: &str,
) -> usize {
    page_agent_stream_count(sources, session_id)
}

/// The panel's initial reading and samples, before anything is read.
pub fn initial_readings() -> (DebugServerReading, DebugSamples) {
    (EMPTY_DEBUG_SERVER_READING, EMPTY_DEBUG_SAMPLES)
}

/// A slot's title, for the meter's cells.
pub fn slot_title(
    slot: &DebugPoolSlot,
    now: f64,
    t: Translate,
    title_of: Option<DebugTitleOf>,
) -> String {
    debug_slot_title(slot, now, t, title_of)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::debug_panel_state::{
        DebugClientSession, DebugEventConnectionSnapshot, DebugEventStream, DebugExtensions,
        DebugLeaseLast, DebugLivenessProvider, DebugMcpHost, DebugMcpServer,
        DebugParentNotification, DebugRunningPollLast, DebugSessionState, DebugStreamState,
        DebugSubagentRun, DebugSubagents, DebugWrapperIdle, DebugWrapperRun, DebugWrapperSnapshot,
        LivenessActive,
    };

    fn en(key: &str) -> String {
        crate::lib::lib_i18n_messages_en::message(key)
            .map(|text| text.to_string())
            .unwrap_or_else(|| key.to_string())
    }

    fn en_params(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

    fn t(key: &str, params: &[(&str, &str)]) -> String {
        en_params(key, params)
    }

    fn badge(tone: DebugTone) -> BadgeItem {
        BadgeItem::plain(tone, "why".into())
    }

    #[test]
    fn module_and_numbers_match_source() {
        assert_eq!(MODULE, "components/DebugPanel.tsx");
        assert_eq!(BAR_WIDTH, 120.0);
        assert_eq!(COPY_RESET_MS, 1400);
        assert_eq!(SPARK_WIDTH, 120.0);
        assert_eq!(SPARK_HEIGHT, 15.0);
        assert_eq!(SPARK_STEP, 4.0);
        assert_eq!(SPARK_BAR_WIDTH, 3.0);
        assert_eq!(SPARK_FAILED_HEIGHT, 14.0);
        assert_eq!(SPARK_BASELINE_Y, 14.0);
        assert_eq!(CLIENT_ICON_SIZE, 10.0);
        assert_eq!(GLYPH_SIZE, 12.0);
        assert_eq!(GLYPH_STROKE, 2.0);
        assert_eq!(CLIENT_ICON_STROKE, 2.2);
        assert_eq!(BADGE_CAP_SESSION, 3);
        assert_eq!(BADGE_CAP_PROVIDER, 1);
        assert_eq!(BADGE_CAP_SERVER, 4);
        assert_eq!(STARTING_RINGS, 4);
        assert_eq!(MAX_NOTCHES, 12);
        assert_eq!(MCP_RELEASE_BAR_WIDTH, 80.0);
        assert_eq!(ROW_IDLE_BAR_WIDTH, 36.0);
        assert_eq!(ROW_IDLE_BAR_HEIGHT, 3.0);
        assert_eq!(GROUP_FOLDER_ICON_SIZE, 11.0);
        assert_eq!(ROW_TITLE_MAX, 50);
        assert_eq!(PANEL_TIMERS, [(1000, "tick"), (2000, "poll")]);
    }

    #[test]
    fn badge_classes_match_source() {
        assert_eq!(
            badge_class(&badge(DebugTone::Ok), None),
            "debug-badge is-ok"
        );
        assert_eq!(
            badge_class(&badge(DebugTone::Warning), Some("debug-slot")),
            "debug-badge debug-slot is-warning"
        );
        let item = BadgeItem {
            tone: DebugTone::Accent,
            filled: true,
            dashed: true,
            faded: true,
            title: "why".into(),
            text: Some("Chrome".into()),
        };
        assert_eq!(
            badge_class(&item, None),
            "debug-badge is-accent is-filled is-dashed is-faded"
        );
        assert_eq!(
            badge_run_class(&item),
            "debug-badge is-name is-accent is-filled is-dashed is-faded"
        );
        assert_eq!(badge_text(&item, "SSE"), "Chrome");
        assert_eq!(badge_text(&badge(DebugTone::Dim), "SSE"), "SSE");
        // An empty extra is left out.
        assert_eq!(
            badge_class(&badge(DebugTone::Dim), Some("")),
            "debug-badge is-dim"
        );
        for tone in [
            DebugTone::Ok,
            DebugTone::Accent,
            DebugTone::Muted,
            DebugTone::Dim,
            DebugTone::Warning,
            DebugTone::Error,
        ] {
            assert!(!tone_name(tone).is_empty());
        }
    }

    #[test]
    fn a_badge_run_caps_its_items() {
        let items: Vec<BadgeItem> = (0..5).map(|_| badge(DebugTone::Muted)).collect();
        assert_eq!(badge_shown(&items, 3).len(), 3);
        assert_eq!(badge_overflow(&items, 3), Some(2));
        assert_eq!(badge_overflow(&items, 5), None);
        assert_eq!(badge_overflow(&items, 9), None);
        assert_eq!(badge_shown(&items, 9).len(), 5);
        assert_eq!(badge_shown(&[], 3).len(), 0);
    }

    #[test]
    fn client_marks_are_known_parts_only() {
        assert_eq!(
            client_icon_parts(Some("Chrome · macOS")),
            vec!["Chrome", "macOS"]
        );
        // An unknown part draws nothing.
        assert_eq!(client_icon_parts(Some("Chrome · BeOS")), vec!["Chrome"]);
        assert!(client_icon_parts(Some("BeOS")).is_empty());
        assert!(client_icon_parts(None).is_empty());
        assert_eq!(client_icon_parts(Some("Windows")), vec!["Windows"]);
    }

    #[test]
    fn the_sparkline_bars_match_source() {
        let samples: Vec<DebugSample> = vec![
            DebugSample {
                ms: 20.0,
                tone: DebugTone::Dim,
                failed: false,
            },
            DebugSample {
                ms: 0.0,
                tone: DebugTone::Error,
                failed: true,
            },
        ];
        let bars = spark_bars(&samples);
        assert_eq!(bars.len(), 2);
        // x = 120 - (2 - 0) * 4 + 1 = 113.
        assert_eq!(bars[0].x, 113.0);
        assert_eq!(bars[1].x, 117.0);
        // A failure is a full bar.
        assert_eq!(bars[1].height, 14.0);
        assert_eq!(bars[1].y, 0.0);
        // A short answer is at least one pixel tall.
        assert!(bars[0].height >= 1.0);
        assert_eq!(bars[0].y, 14.0 - bars[0].height);
        // Only the last DEBUG_SAMPLE_COUNT samples are drawn.
        let many: Vec<DebugSample> = (0..40)
            .map(|_| DebugSample {
                ms: 20.0,
                tone: DebugTone::Dim,
                failed: false,
            })
            .collect();
        assert_eq!(spark_bars(&many).len(), DEBUG_SAMPLE_COUNT);
        assert!(spark_bars(&[]).is_empty());
    }

    #[test]
    fn bar_widths_are_percentages() {
        assert_eq!(bar_fill_width(0.5), "50%");
        assert_eq!(bar_fill_width(1.0), "100%");
        assert_eq!(bar_notch_lefts(&[0.25, 0.5]), vec!["25%", "50%"]);
    }

    #[test]
    fn the_verdict_reads_five_ways() {
        let verdict = |kind, tone| DebugVerdict {
            kind,
            tone,
            count: 2,
        };
        assert_eq!(
            verdict_text(verdict(DebugVerdictKind::Reading, DebugTone::Dim), &t),
            en("debug.reading")
        );
        assert_eq!(
            verdict_text(verdict(DebugVerdictKind::Hidden, DebugTone::Dim), &t),
            en("debug.poll.hidden")
        );
        assert_eq!(
            verdict_text(verdict(DebugVerdictKind::Issues, DebugTone::Warning), &t),
            en_params("debug.health.issues", &[("count", "2")])
        );
        assert_eq!(
            verdict_text(verdict(DebugVerdictKind::Waiting, DebugTone::Dim), &t),
            en("debug.poll.waiting")
        );
        assert_eq!(
            verdict_text(verdict(DebugVerdictKind::Ok, DebugTone::Ok), &t),
            en("debug.health.ok")
        );
        // OK reads muted, the rest their tone.
        assert_eq!(
            verdict_tone_name(verdict(DebugVerdictKind::Ok, DebugTone::Ok)),
            "muted"
        );
        assert_eq!(
            verdict_tone_name(verdict(DebugVerdictKind::Issues, DebugTone::Error)),
            "error"
        );
        assert_eq!(
            verdict_mark(verdict(DebugVerdictKind::Issues, DebugTone::Error)),
            VerdictMark::Glyph(GlyphKind::Error)
        );
        assert_eq!(
            verdict_mark(verdict(DebugVerdictKind::Issues, DebugTone::Warning)),
            VerdictMark::Glyph(GlyphKind::Warning)
        );
        assert_eq!(
            verdict_mark(verdict(DebugVerdictKind::Ok, DebugTone::Ok)),
            VerdictMark::Dot(DebugTone::Ok, false)
        );
        assert_eq!(
            verdict_mark(verdict(DebugVerdictKind::Waiting, DebugTone::Dim)),
            VerdictMark::Dot(DebugTone::Dim, true)
        );
        assert_eq!(
            verdict_mark(verdict(DebugVerdictKind::Reading, DebugTone::Dim)),
            VerdictMark::None
        );
    }

    #[test]
    fn the_spark_label_counts_answered_samples() {
        assert_eq!(spark_label(&[], &t), en("debug.notYet"));
        let samples = vec![
            DebugSample {
                ms: 20.0,
                tone: DebugTone::Dim,
                failed: false,
            },
            DebugSample {
                ms: 0.0,
                tone: DebugTone::Error,
                failed: true,
            },
            DebugSample {
                ms: 40.0,
                tone: DebugTone::Dim,
                failed: false,
            },
        ];
        let stats = spark_stats(&samples);
        assert_eq!(
            spark_label(&samples, &t),
            en_params(
                "debug.spark.title",
                &[
                    ("count", "2"),
                    ("median", &format_debug_duration(stats.median, &t)),
                    ("max", &format_debug_duration(stats.max, &t)),
                ]
            )
        );
        // The value cell shows the last answered sample, or —.
        let value = sample_value(&samples, &t);
        assert_eq!(value.text, format_debug_duration(40.0, &t));
        assert_eq!(sample_value(&[], &t).text, "—");
        let failed = sample_value(&samples[1..2], &t);
        assert_eq!(failed.text, "—");
        assert_eq!(failed.tone, DebugTone::Error);
    }

    fn make_pool(protocol: Option<&str>, slots: Vec<DebugPoolSlot>, overflow: usize) -> DebugPool {
        let mine = slots.len() + overflow;
        DebugPool {
            protocol: protocol.map(|p| p.to_string()),
            cap: protocol
                .map(|p| if p == "http/1.1" { 6 } else { 0 })
                .filter(|cap| *cap > 0),
            slots,
            mine,
            overflow,
            kinds: vec![("agent", mine)],
            tone: DebugTone::Dim,
        }
    }

    fn make_slot(id: usize, kind: &'static str, chat: bool, connecting: bool) -> DebugPoolSlot {
        DebugPoolSlot {
            id,
            kind,
            label: None,
            chat,
            connecting,
            opens: 1,
            errors: 0,
            created_at: 0.0,
        }
    }

    #[test]
    fn the_meter_names_its_cap() {
        let pool = make_pool(
            Some("http/1.1"),
            vec![make_slot(0, "agent", true, false)],
            0,
        );
        let label = meter_label(&pool, &t);
        assert!(label.starts_with(&en_params("debug.page.http1", &[("protocol", "http/1.1")])));
        assert!(label.contains("1/6"));
        // Without a cap the section's word leads.
        let pool = make_pool(None, vec![make_slot(0, "terminal", false, false)], 0);
        let label = meter_label(&pool, &t);
        assert!(label.starts_with(&en("debug.section.page")));
        // Cells: one per cap slot, empty ones included.
        let pool = make_pool(
            Some("http/1.1"),
            vec![make_slot(0, "agent", true, false)],
            2,
        );
        let cells = meter_cells(&pool);
        assert_eq!(cells.len(), 6);
        assert!(cells[0].is_some());
        assert!(cells[1].is_none());
        // Overflow reads +n.
        assert_eq!(overflow_text(&pool), Some("+2".into()));
        let pool = make_pool(
            Some("http/1.1"),
            vec![make_slot(0, "agent", true, false)],
            0,
        );
        assert_eq!(overflow_text(&pool), None);
        // A slot's tone and word.
        assert_eq!(
            slot_tone(&make_slot(0, "agent", true, false)),
            DebugTone::Accent
        );
        assert_eq!(
            slot_tone(&make_slot(0, "agent", false, true)),
            DebugTone::Warning
        );
        assert_eq!(
            slot_tone(&make_slot(0, "terminal", false, false)),
            DebugTone::Muted
        );
        assert_eq!(slot_label(&make_slot(0, "agent", false, false), &t), "SSE");
        assert_eq!(
            slot_label(&make_slot(0, "terminal", false, false), &t),
            en("debug.box.terminal")
        );
    }

    fn connection() -> DebugEventConnectionSnapshot {
        DebugEventConnectionSnapshot {
            session_id: Some("s1".into()),
            state: DebugStreamState::Connected,
            ready_state: Some(1),
            opened_at: Some(0.0),
            connected_at: Some(0.0),
            last_seen_at: Some(0.0),
            last_heartbeat_at: Some(0.0),
            events: 4,
            opens: 1,
            retries: 0,
            retry_due_at: None,
            watchdog_armed: true,
            stale_after_ms: Some(30_000.0),
            last_error: None,
            last_close: None,
        }
    }

    fn client() -> DebugClientSession {
        DebugClientSession {
            page_id: Some("abcdefghij".into()),
            session_id: Some("s1".into()),
            selected_session_id: Some("s1".into()),
            mounted: true,
            wants_stream: true,
            connection: Some(connection()),
            released: crate::components::debug_panel_state::DebugClientRelease {
                active: false,
                count: 0,
                last_at: None,
            },
            reattached: crate::components::debug_panel_state::DebugClientReattach {
                count: 0,
                last_at: None,
                last_reason: None,
            },
            hidden_release_due_at: None,
            hidden_grace_ms: 0.0,
            grace_due_at: None,
            run: crate::components::debug_panel_state::DebugClientRun {
                agent_running: false,
                bash_running: false,
                compacting: false,
                dialogs: 0,
            },
            lease: crate::components::debug_panel_state::DebugClientLease {
                renew_interval_ms: 10_000.0,
                renew_started_at: Some(0.0),
                in_flight_since: None,
                requests: 3,
                unanswered: 0,
                errors: 0,
                last: None,
            },
        }
    }

    fn page(client: Option<DebugClientSession>) -> DebugPageReading {
        DebugPageReading {
            at: 5000.0,
            client,
            client_failed: false,
            sources: Vec::new(),
            visibility: None,
            protocol: Some("http/1.1".into()),
            running_poll: None,
            poll_in_flight_since: None,
        }
    }

    #[test]
    fn a_stream_line_lists_what_is_known() {
        let page = page(Some(client()));
        let client = page.client.clone().unwrap();
        let line = stream_state_line(&client.connection.clone().unwrap(), &t);
        assert!(line.starts_with(&en("debug.stream.state.connected")));
        assert!(line.contains(&format!("{} 4", en("debug.stream.events"))));
        // No opens line while it never retried.
        assert!(!line.contains(&en("debug.stream.opens")));

        let mut retrying = client.connection.clone().unwrap();
        retrying.retries = 2;
        let line = stream_state_line(&retrying, &t);
        assert!(line.contains(&en_params(
            "debug.stream.opensRetries",
            &[("opens", "1"), ("retries", "2")]
        )));

        // The title lists the state, the opens and the wanted flag.
        let title = stream_state_title(&client, &retrying, &page, &t);
        assert!(title.contains(&en_params("debug.stream.readyState", &[("value", "1")])));
        assert!(title.contains(&en_params(
            "debug.stream.opensRetries",
            &[("opens", "1"), ("retries", "2")]
        )));
        assert!(title.ends_with(&format!(
            "{} {}",
            en("debug.stream.wanted"),
            en("debug.yes")
        )));
        assert!(!title.is_empty());
    }

    #[test]
    fn an_empty_stream_says_why() {
        let page = page(None);
        assert_eq!(
            stream_empty_text(None, None, false, &t),
            Some(en("debug.stream.noChat"))
        );
        assert_eq!(
            stream_empty_text(None, None, true, &t),
            Some("—".to_string())
        );
        let client = client();
        assert_eq!(
            stream_empty_text(Some(&client), None, false, &t),
            Some(en("debug.stream.noConnection"))
        );
        assert_eq!(
            stream_empty_text(Some(&client), client.connection.as_ref(), false, &t),
            None
        );
        assert!(page.client.is_none());
    }

    #[test]
    fn the_stream_dots_match_source() {
        assert_eq!(stream_dot("connected"), (DebugTone::Ok, false));
        assert_eq!(stream_dot("connecting"), (DebugTone::Warning, true));
        assert_eq!(stream_dot("retrying"), (DebugTone::Warning, false));
        assert_eq!(stream_dot("idle"), (DebugTone::Dim, true));
        assert_eq!(stream_dot("something new"), (DebugTone::Dim, true));
    }

    #[test]
    fn the_stream_chips_are_release_and_grace() {
        let mut client = client();
        assert!(stream_chips(&client, 5000.0, &t).is_empty());
        client.released.active = true;
        client.grace_due_at = Some(9000.0);
        let chips = stream_chips(&client, 5000.0, &t);
        assert_eq!(chips.len(), 2);
        assert_eq!(chips[0], en("debug.stream.close.released"));
        assert!(chips[1].starts_with(&en("debug.stream.grace")));
    }

    #[test]
    fn the_notches_follow_the_heartbeat() {
        // 1 s heartbeats under a 30 s watchdog: notches at 1/30, 2/30, …
        let notches = freshness_notches(1000.0, 30_000.0);
        assert_eq!(notches.len(), 12);
        assert!((notches[0] - 1.0 / 30.0).abs() < 1e-9);
        // No heartbeat: no notches.
        assert!(freshness_notches(0.0, 30_000.0).is_empty());
        // A heartbeat past the limit: none either.
        assert!(freshness_notches(40_000.0, 30_000.0).is_empty());
        let cells = freshness_cells(
            &connection(),
            crate::components::debug_panel_state::StreamFreshness {
                age_ms: 20_000.0,
                stale_after_ms: 30_000.0,
            },
            1000.0,
            20_000.0,
            &t,
        );
        // Half the watchdog: amber.
        assert_eq!(cells.tone, DebugTone::Warning);
        assert!((cells.fraction - 2.0 / 3.0).abs() < 1e-9);
        assert!(cells.title.contains(&en("debug.stream.lastData")));
        assert_eq!(
            cells.value_text,
            en_params(
                "debug.stream.dataAgo",
                &[("time", &format_debug_seconds(20_000.0, &t, Round::Floor))]
            )
        );
    }

    #[test]
    fn the_lease_rows_follow_the_source() {
        // No lease at all: the empty cell.
        let mut no_lease = client();
        no_lease.lease.requests = 0;
        let reading = page(Some(no_lease));
        assert_eq!(
            lease_empty_text(true, 0, false, &t),
            Some(en("debug.lease.noHolder"))
        );
        assert_eq!(
            lease_empty_text(false, 0, false, &t),
            Some(en("debug.stream.noChat"))
        );
        assert_eq!(lease_empty_text(false, 0, true, &t), Some("—".to_string()));
        assert!(lease_rows(&reading, 5000.0, &t).is_some());

        // Renewal at 10 s: 5 s in, half the bar left.
        let reading = page(Some(client()));
        let rows = lease_rows(&reading, 5000.0, &t).unwrap();
        let renewal = rows.renewal.unwrap();
        assert!((renewal.fraction - 0.5).abs() < 1e-9);
        assert_eq!(renewal.tone, DebugTone::Dim);
        assert_eq!(
            renewal.value_text,
            en_params(
                "debug.lease.renewsIn",
                &[("time", &format_debug_seconds(5000.0, &t, Round::Ceil))]
            )
        );
        assert_eq!(
            rows.last_line,
            format!("{} {}", en("debug.lease.last"), en("debug.notYet"))
        );
        assert_eq!(rows.counts, None);

        // An error renewal: red, with its status.
        let mut erroring = client();
        erroring.lease.last = Some(DebugLeaseLast {
            at: 0.0,
            duration_ms: 200.0,
            outcome: "error",
            http_status: Some(502),
            reply: None,
        });
        erroring.lease.errors = 1;
        let rows = lease_rows(&page(Some(erroring)), 5000.0, &t).unwrap();
        assert_eq!(rows.renewal.unwrap().tone, DebugTone::Error);
        assert!(rows.last_line.contains("HTTP 502"));
        assert!(rows.counts.is_some());

        // An answer still on its way past the poll's interval: full and amber.
        let mut waiting = client();
        waiting.lease.in_flight_since = Some(0.0);
        let rows = lease_rows(&page(Some(waiting)), 5000.0, &t).unwrap();
        let renewal = rows.renewal.unwrap();
        assert_eq!(renewal.fraction, 1.0);
        assert_eq!(renewal.tone, DebugTone::Warning);
    }

    #[test]
    fn the_server_head_counts_everything() {
        let global = crate::components::debug_panel_state::DebugServerGlobal {
            started_at: 0.0,
            idle_timeout_ms: 0.0,
            heartbeat_ms: 15_000.0,
            wrappers: crate::components::debug_panel_state::DebugWrapperCounts {
                alive: 2,
                closing: 0,
                starting: 6,
            },
            event_streams: crate::components::debug_panel_state::DebugServerEventStreams {
                total: 0,
            },
            sse_total: 3,
            pages: Vec::new(),
            file_watches: 2,
            terminals: crate::components::debug_panel_state::DebugServerTerminals {
                count: 3,
                listeners: 1,
                detached: 1,
                exited: 1,
                next_cleanup_at: None,
            },
        };
        let reply = DebugSnapshotResponse {
            now: 1000.0,
            server: global.clone(),
            sessions: Vec::new(),
            session: None,
        };
        let clock = debug_server_clock(1000.0, 0.0, 0.0);
        let head = server_head(Some(&reply), Some(&clock), &t);
        assert!(!head.waiting);
        assert!(head.uptime_text.starts_with(&en("debug.global.uptime")));
        // The idle timer is disabled at zero.
        assert!(head.timers_title.contains(&en("debug.server.idleDisabled")));
        assert!(head.timers_title.contains(&en_params(
            "debug.global.wrappersValue",
            &[("alive", "2"), ("closing", "0"), ("starting", "6")]
        )));
        // Six starting: four rings and +2.
        assert_eq!(head.starting_rings, 4);
        assert_eq!(head.starting_overflow, Some("+2".into()));
        assert_eq!(head.file_watch_items.len(), 2);
        // Detached first (dashed), then exited (faint), then the rest.
        assert!(head.terminal_items[0].dashed);
        assert!(head.terminal_items[1].faded);
        assert!(!head.terminal_items[2].dashed && !head.terminal_items[2].faded);

        // No answer: the head waits.
        let waiting = server_head(None, None, &t);
        assert!(waiting.waiting);
    }

    #[test]
    fn the_page_list_puts_this_page_first() {
        let pages = vec![
            crate::components::debug_panel_state::DebugServerPage {
                holder: Some("other".into()),
                address: Some("10.0.0.2".into()),
                client: Some("Firefox · Linux".into()),
                agent: 1,
                terminal: 1,
                file_watch: 0,
            },
            crate::components::debug_panel_state::DebugServerPage {
                holder: Some("mine".into()),
                address: None,
                client: None,
                agent: 2,
                terminal: 0,
                file_watch: 1,
            },
        ];
        let reply = DebugSnapshotResponse {
            now: 0.0,
            server: crate::components::debug_panel_state::DebugServerGlobal {
                started_at: 0.0,
                idle_timeout_ms: 0.0,
                heartbeat_ms: 0.0,
                wrappers: crate::components::debug_panel_state::DebugWrapperCounts {
                    alive: 0,
                    closing: 0,
                    starting: 0,
                },
                event_streams: crate::components::debug_panel_state::DebugServerEventStreams {
                    total: 4,
                },
                sse_total: 4,
                pages,
                file_watches: 0,
                terminals: crate::components::debug_panel_state::DebugServerTerminals {
                    count: 0,
                    listeners: 0,
                    detached: 0,
                    exited: 0,
                    next_cleanup_at: None,
                },
            },
            sessions: Vec::new(),
            session: None,
        };
        let list = page_list(Some(&reply), Some("mine"), &t).unwrap();
        assert_eq!(list.rows.len(), 2);
        assert!(list.rows[0].mine);
        assert_eq!(list.rows[0].holder_text, en("debug.holder.thisPage"));
        assert_eq!(list.rows[0].count, 3);
        assert_eq!(list.rows[0].address, "—");
        assert_eq!(list.rows[0].client_text, en("debug.pages.unknownClient"));
        assert!(!list.rows[1].mine);
        assert_eq!(list.rows[1].holder_text, short_debug_id("other"));
        assert_eq!(list.rows[1].count, 2);
        assert!(list.title.starts_with(&en("debug.pages.title")));
        assert!(list
            .total_text
            .contains(&en_params("debug.global.streamTotal", &[("count", "4")])));
        // Nothing to list.
        assert!(page_list(None, None, &t).is_none());
    }

    fn detail() -> DebugSessionDetail {
        DebugSessionDetail {
            session_id: "s1".into(),
            wrapper: Some(wrapper()),
            lifecycle: None,
            starting: false,
            providers: Some(vec![DebugLivenessProvider {
                name: "anthropic".into(),
                active: LivenessActive::Bool(true),
                by_file: false,
            }]),
            event_streams: vec![DebugEventStream {
                holder: Some("mine".into()),
                address: None,
                client: None,
                opened_at: 0.0,
                connected_at: Some(0.0),
                last_write_at: None,
                dropped_events: 0,
                queued_bytes: 0,
            }],
            subagents: DebugSubagents {
                active: false,
                runs: Vec::new(),
                notifications: Vec::new(),
            },
            mcp: None,
        }
    }

    fn wrapper() -> DebugWrapperSnapshot {
        DebugWrapperSnapshot {
            session_id: "s1".into(),
            state: DebugSessionState::Alive,
            stale: false,
            subagent: false,
            chat_only: false,
            created_at: None,
            started_at: Some(0.0),
            closing_at: None,
            extensions: DebugExtensions::None,
            run: DebugWrapperRun {
                running: true,
                streaming: true,
                prompt_running: false,
                pending_prompts: 1,
                bash_running: false,
                compacting: false,
                retrying: false,
                queued_messages: 0,
                waiting_for_mcp: false,
                running_tools: 2,
                mutating_commands: 0,
                replacement: None,
            },
            idle: DebugWrapperIdle {
                timeout_ms: 0.0,
                next_check_at: None,
                last_reset_at: None,
                forced_by_stop: false,
            },
            awaiting_input: false,
            pending_ui_requests: 0,
            custom_uis: 0,
            event_listeners: 1,
            last_event: None,
            last_command: None,
        }
    }

    #[test]
    fn the_session_lead_follows_the_source() {
        let groups = vec![DebugSessionGroup {
            key: "k".into(),
            name: None,
            rows: vec![DebugSessionRow {
                id: "s1".into(),
                depth: 0,
                info: None,
                summary: None,
                current: true,
                placeholder: false,
            }],
        }];
        let detail = detail();
        assert_eq!(
            session_lead(None, Some(&detail), Some(&groups)),
            SessionLead::NoSession
        );
        assert_eq!(
            session_lead(Some("s1"), None, Some(&groups)),
            SessionLead::Waiting
        );
        assert_eq!(
            session_lead(Some("s1"), Some(&detail), Some(&groups)),
            SessionLead::Listed
        );
        assert_eq!(
            session_lead(Some("s1"), Some(&detail), Some(&[])),
            SessionLead::Unlisted
        );
        assert_eq!(
            session_lead_text(&SessionLead::NoSession, &t),
            Some(en("debug.server.noSession"))
        );
        assert_eq!(session_lead_text(&SessionLead::Unlisted, &t), None);
        // The none line only when no group holds the chat.
        assert!(session_list_shows_none(&SessionLead::NoSession, 0));
        assert!(!session_list_shows_none(&SessionLead::Unlisted, 0));
        assert!(!session_list_shows_none(&SessionLead::Listed, 1));
    }

    #[test]
    fn the_detail_reads_the_wrapper() {
        let detail = detail();
        assert_eq!(detail_status(&detail), DebugStatusState::Running);
        assert_eq!(
            status_label(DebugStatusState::Running, &t),
            en("debug.overlay.running")
        );
        assert_eq!(
            status_slot(DebugStatusState::Awaiting),
            StatusSlot::Awaiting
        );
        assert_eq!(status_slot(DebugStatusState::Running), StatusSlot::Running);
        assert_eq!(
            status_slot(DebugStatusState::Alive),
            StatusSlot::Ring(DebugStatusState::Alive)
        );

        // A session still starting, and one with no wrapper at all.
        let mut starting = detail.clone();
        starting.wrapper = None;
        starting.starting = true;
        assert_eq!(detail_status(&starting), DebugStatusState::Starting);
        starting.starting = false;
        assert_eq!(detail_status(&starting), DebugStatusState::None);

        // The activity line: started, its last event and command only while live.
        let ago = |at: f64| format!("{}s", at as i64);
        let mut live = wrapper();
        live.last_event = Some(crate::components::debug_panel_state::DebugStamp {
            r#type: "turn_start".into(),
            at: 1000.0,
        });
        let activity = session_activity(&live, &ago, &t);
        assert!(activity.contains(&en("debug.server.started")));
        assert!(activity.contains("turn_start"));
        live.stale = true;
        let activity = session_activity(&live, &ago, &t);
        assert!(!activity.contains("turn_start"));

        // The closing chip.
        assert_eq!(closing_text(&wrapper(), &ago, &t), None);
        let mut closing = wrapper();
        closing.state = DebugSessionState::Closing;
        assert_eq!(
            closing_text(&closing, &ago, &t),
            Some(en("debug.state.closing"))
        );
        closing.closing_at = Some(3000.0);
        assert_eq!(
            closing_text(&closing, &ago, &t),
            Some(en_params("debug.server.closingSince", &[("time", "3000s")]))
        );
    }

    #[test]
    fn a_listener_mismatch_shows_once() {
        let detail = detail();
        assert_eq!(listener_mismatch(&detail, &t), None);
        let mut mismatched = detail.clone();
        mismatched.wrapper.as_mut().unwrap().event_listeners = 3;
        assert_eq!(
            listener_mismatch(&mismatched, &t),
            Some(format!("{} 3", en("debug.server.listeners")))
        );
        // A stale wrapper or a stream still starting: no mismatch.
        let mut stale = mismatched.clone();
        stale.wrapper.as_mut().unwrap().stale = true;
        assert_eq!(listener_mismatch(&stale, &t), None);
        let mut starting = mismatched.clone();
        starting.event_streams[0].connected_at = None;
        assert_eq!(listener_mismatch(&starting, &t), None);
    }

    #[test]
    fn the_run_chips_split_dim_and_warning() {
        let chips = run_chips(&wrapper(), &t);
        assert!(chips.dim.contains(&en("debug.run.streaming")));
        assert!(chips
            .dim
            .contains(&en_params("debug.run.tools", &[("count", "2")])));
        assert!(chips
            .warning
            .contains(&en_params("debug.run.pending", &[("count", "1")])));
        // Nothing running: nothing at all.
        let mut idle = wrapper();
        idle.run.running = false;
        idle.run.streaming = false;
        idle.run.running_tools = 0;
        idle.run.pending_prompts = 0;
        let chips = run_chips(&idle, &t);
        assert!(chips.dim.is_empty());
        assert!(chips.warning.is_empty());
    }

    #[test]
    fn a_run_icon_follows_the_status() {
        assert_eq!(run_icon("running"), RunIcon::Spinner);
        assert_eq!(run_icon("starting"), RunIcon::Spinner);
        assert_eq!(run_icon("completed"), RunIcon::Mark(DebugTone::Ok));
        assert_eq!(run_icon("failed"), RunIcon::Mark(DebugTone::Error));
        assert_eq!(run_icon("aborted"), RunIcon::Mark(DebugTone::Warning));
        assert_eq!(run_icon("interrupted"), RunIcon::Mark(DebugTone::Warning));
        assert_eq!(run_icon("queued"), RunIcon::Ring);
    }

    #[test]
    fn the_detail_badges_carry_the_holders() {
        let clock = debug_server_clock(1000.0, 0.0, 0.0);
        let detail = detail();
        let badges = detail_badges(&detail, &clock, Some("mine"), &t);
        assert_eq!(badges.streams.len(), 1);
        assert!(badges.streams[0].filled);
        assert_eq!(badges.streams[0].tone, DebugTone::Accent);
        assert!(badges.streams_label.starts_with("SSE: 1"));
        assert_eq!(badges.providers.len(), 1);
        assert_eq!(badges.providers[0].text.as_deref(), Some("anthropic"));
        assert!(badges
            .providers_label
            .starts_with(&en("debug.server.providers")));
        // Unknown provider names: one dim badge with the generic word.
        let mut unknown = detail.clone();
        unknown.providers = None;
        let badges = detail_badges(&unknown, &clock, None, &t);
        assert_eq!(badges.providers.len(), 1);
        assert_eq!(badges.providers[0].tone, DebugTone::Dim);
        assert!(badges
            .providers_label
            .ends_with(&en("debug.server.providersUnknown")));
        // A stream still connecting is dashed and amber.
        let mut starting = detail.clone();
        starting.event_streams[0].connected_at = None;
        let badges = detail_badges(&starting, &clock, Some("mine"), &t);
        assert!(badges.streams[0].dashed);
        assert_eq!(badges.streams[0].tone, DebugTone::Warning);
    }

    #[test]
    fn the_subagents_card_lists_runs_and_notifications() {
        let clock = debug_server_clock(1000.0, 0.0, 0.0);
        let title_of = |_id: &str| -> Option<String> { None };
        let mut detail = detail();
        // Nothing going on: no card.
        assert!(subagents_card(&detail, &clock, &title_of, &t).is_none());
        detail.subagents = DebugSubagents {
            active: true,
            runs: vec![DebugSubagentRun {
                session_id: "abcdefghijk".into(),
                parent_session_id: "s1".into(),
                status: "running".into(),
                profile: Some("researcher".into()),
                background: true,
                resumed: false,
                dispatched_at: Some(0.0),
                abort_requested: true,
                mcp_waiting: false,
            }],
            notifications: vec![DebugParentNotification {
                session_id: "n".into(),
                parent_session_id: "abcdefghijk".into(),
                since: Some(0.0),
            }],
        };
        let card = subagents_card(&detail, &clock, &title_of, &t).unwrap();
        assert!(card.active);
        assert_eq!(card.runs.len(), 1);
        assert_eq!(card.runs[0].icon, RunIcon::Spinner);
        // The title is unknown, so the profile names the row.
        assert_eq!(card.runs[0].name, "researcher");
        assert!(card.runs[0].line.contains(&en("debug.server.background")));
        assert!(card.runs[0].abort_requested);
        assert_eq!(card.notifications.len(), 1);
        assert!(card.notifications[0].contains(&en_params(
            "debug.server.notifying",
            &[("parent", &short_debug_id("abcdefghijk"))]
        )));
    }

    #[test]
    fn the_mcp_card_lists_its_pills() {
        let clock = debug_server_clock(1000.0, 0.0, 0.0);
        let mut detail = detail();
        assert!(mcp_card(&detail, &clock, &t).is_none());
        detail.mcp = Some(DebugMcpHost {
            active: true,
            disposed: false,
            run_active: false,
            idle_ms: 60_000.0,
            idle_release_at: Some(30_000.0),
            servers: vec![DebugMcpServer {
                name: "github".into(),
                scope: "global".into(),
                state: "connected".into(),
                has_error: false,
                released: false,
            }],
            problems: 1,
        });
        let card = mcp_card(&detail, &clock, &t).unwrap();
        assert!(card.active);
        assert_eq!(card.pills.len(), 1);
        assert_eq!(card.pills[0].name, "github");
        assert_eq!(card.pills[0].state_word, None);
        assert_eq!(card.pills[0].tone, DebugTone::Ok);
        assert!(card.pills[0].label.contains("github (global)"));
        assert!(card.problems.unwrap().contains("1"));
        // The release bar: the time left of the idle window, filled by it.
        let release = card.release.unwrap();
        let remaining = clock.remaining(30_000.0);
        assert!((release.fraction - remaining / 60_000.0).abs() < 1e-9);
        assert_eq!(
            release.text,
            en_params(
                "debug.server.mcpRelease",
                &[("time", &format_countdown(remaining, &t))]
            )
        );
        // A connecting server shows its state word.
        let mut connecting = detail.clone();
        connecting.mcp.as_mut().unwrap().servers[0].state = "connecting".into();
        let card = mcp_card(&connecting, &clock, &t).unwrap();
        assert_eq!(
            card.pills[0].state_word,
            Some(translate_debug_code(
                "connecting",
                &MCP_SESSION_STATE_KEYS,
                &t
            ))
        );
        assert!(!card.pills[0].filled);
    }

    #[test]
    fn a_session_row_lists_its_classes() {
        assert_eq!(session_row_class(0, false, false, false), "debug-row");
        assert_eq!(
            session_row_class(1, true, true, true),
            "debug-row is-sub is-current has-detail is-placeholder"
        );
        // A row's title: the current word and the summary's title.
        let summary = DebugSessionSummary {
            session_id: "s1".into(),
            state: DebugSessionState::Alive,
            running: true,
            awaiting_input: false,
            subagent: false,
            event_streams: 1,
            providers: 0,
            next_idle_check_at: None,
            forced_by_stop: false,
            starts: 1,
        };
        let row = DebugSessionRow {
            id: "s1".into(),
            depth: 0,
            info: None,
            summary: Some(summary),
            current: true,
            placeholder: false,
        };
        let title = session_row_title(&row, None, &t);
        assert!(title.starts_with(&en("debug.sessions.current")));
        // A placeholder names the short id.
        let placeholder = DebugSessionRow {
            summary: None,
            current: false,
            ..row.clone()
        };
        assert_eq!(
            session_row_title(&placeholder, None, &t),
            short_debug_id("s1")
        );
    }

    #[test]
    fn a_row_name_is_cut_at_fifty_code_points() {
        let long = "x".repeat(80);
        assert_eq!(session_row_name("id", Some("Named"), "first"), "Named");
        assert_eq!(
            session_row_name("id", None, &long).chars().count(),
            ROW_TITLE_MAX
        );
        assert_eq!(session_row_name("abcdefghijklmn", None, ""), "abcdefghijkl");
        // An empty name falls through to the display title.
        assert_eq!(session_row_name("id", Some(""), "first"), "first");
    }

    #[test]
    fn the_row_badges_fill_this_pages_streams() {
        let summary = DebugSessionSummary {
            session_id: "s1".into(),
            state: DebugSessionState::Alive,
            running: false,
            awaiting_input: false,
            subagent: false,
            event_streams: 3,
            providers: 2,
            next_idle_check_at: None,
            forced_by_stop: false,
            starts: 1,
        };
        let (streams, streams_label, providers, providers_label) =
            session_row_badges(&summary, 2, &t);
        assert_eq!(streams.len(), 3);
        assert!(streams[0].filled && streams[1].filled);
        assert!(!streams[2].filled);
        assert_eq!(streams[0].tone, DebugTone::Accent);
        assert_eq!(streams[2].tone, DebugTone::Muted);
        assert_eq!(
            streams_label,
            en_params("debug.overlay.streams", &[("count", "3")])
        );
        assert_eq!(providers.len(), 2);
        assert_eq!(
            providers_label,
            en_params("debug.overlay.providers", &[("count", "2")])
        );
        // More of ours than the summary lists: never more filled than the count.
        let (streams, ..) = session_row_badges(&summary, 9, &t);
        assert!(streams.iter().all(|item| item.filled));
    }

    #[test]
    fn the_idle_cell_follows_the_countdown() {
        let summary = DebugSessionSummary {
            session_id: "s1".into(),
            state: DebugSessionState::Alive,
            running: false,
            awaiting_input: false,
            subagent: false,
            event_streams: 0,
            providers: 0,
            next_idle_check_at: None,
            forced_by_stop: false,
            starts: 1,
        };
        // Nothing due: nothing drawn.
        let cell = idle_cell(&summary, None, 60_000.0, &t);
        assert!(!cell.shown);
        assert_eq!(cell.text, "");
        // 30 s of a 60 s window: half the bar.
        let cell = idle_cell(&summary, Some(30_000.0), 60_000.0, &t);
        assert!(cell.shown);
        assert!((cell.bar.unwrap() - 0.5).abs() < 1e-9);
        assert_eq!(cell.tone, DebugTone::Dim);
        assert_eq!(cell.text, format_debug_seconds(30_000.0, &t, Round::Floor));
        // Forced by Stop: amber and the stop square, even with no timeout.
        let mut forced = summary.clone();
        forced.forced_by_stop = true;
        let cell = idle_cell(&forced, Some(5000.0), 0.0, &t);
        assert!(cell.shown);
        assert_eq!(cell.bar, None);
        assert_eq!(cell.tone, DebugTone::Warning);
        assert!(cell.forced);
        assert_eq!(
            cell.forced_label,
            Some(en_params(
                "debug.overlay.closesIn",
                &[("time", &format_debug_seconds(5000.0, &t, Round::Floor))]
            ))
        );
    }

    #[test]
    fn the_view_reads_its_clock_from_the_page() {
        let page = page(None);
        let server = EMPTY_DEBUG_SERVER_READING;
        assert_eq!(view_now(Some(&page), &server), 5000.0);
        assert_eq!(view_now(None, &server), 0.0);
        // No answer: no clock.
        assert!(view_clock(Some(&page), &server).is_none());
        let reading = DebugServerReading {
            session_id: Some("s1".into()),
            reply: Some(DebugSnapshotResponse {
                now: 1000.0,
                server: crate::components::debug_panel_state::DebugServerGlobal {
                    started_at: 0.0,
                    idle_timeout_ms: 0.0,
                    heartbeat_ms: 0.0,
                    wrappers: crate::components::debug_panel_state::DebugWrapperCounts {
                        alive: 0,
                        closing: 0,
                        starting: 0,
                    },
                    event_streams: crate::components::debug_panel_state::DebugServerEventStreams {
                        total: 0,
                    },
                    sse_total: 0,
                    pages: Vec::new(),
                    file_watches: 0,
                    terminals: crate::components::debug_panel_state::DebugServerTerminals {
                        count: 0,
                        listeners: 0,
                        detached: 0,
                        exited: 0,
                        next_cleanup_at: None,
                    },
                },
                sessions: Vec::new(),
                session: Some(detail()),
            }),
            received_at: Some(0.0),
            round_trip_ms: Some(50.0),
            failure: None,
            requests: 1,
            failures: 0,
            consecutive_failures: 0,
        };
        let clock = view_clock(Some(&page), &reading).unwrap();
        // `since` is the page's clock minus the arrival: `remaining(at)` is
        // `at - serverNow - since`, so 6000 - 1000 - 5000.
        assert!((clock.remaining(6000.0)).abs() < 1e-9);
        // `age(serverNow)` is exactly the time the browser counted: 5000.
        assert!((clock.age(1000.0) - 5000.0).abs() < 1e-9);
        // The detail is only shown for the target session.
        let reply = reading.reply.as_ref().unwrap();
        assert!(view_detail(Some(reply), Some("s1")).is_some());
        assert!(view_detail(Some(reply), Some("s2")).is_none());
        assert!(view_detail(None, Some("s1")).is_none());
    }

    #[test]
    fn the_copy_button_and_payload_match_source() {
        assert_eq!(copy_button_key(true), "debug.copied");
        assert_eq!(copy_button_key(false), "debug.copyJson");
        let payload = copy_payload("{\"a\":1}", "null");
        assert_eq!(
            payload,
            "{\n  \"client\": {\"a\":1},\n  \"server\": null\n}"
        );
        assert!(tick_reads(true));
        assert!(!tick_reads(false));
    }

    #[test]
    fn the_held_view_follows_the_pointer() {
        let mut held = HeldPointer::default();
        // A titled target holds the view.
        assert_eq!(held.pointer_over(Some("t1".into()), true), Some(true));
        assert_eq!(held.held_on(), Some("t1"));
        // The same target again changes nothing.
        assert_eq!(held.pointer_over(Some("t1".into()), true), None);
        // Another titled target keeps holding.
        assert_eq!(held.pointer_over(Some("t2".into()), true), Some(true));
        // Moving onto an untitled target releases it.
        assert_eq!(held.pointer_over(None, true), Some(false));
        assert_eq!(held.held_on(), None);
        // A touch never holds.
        assert_eq!(held.pointer_over(Some("t1".into()), false), None);
        // Leaving the panel lets go.
        held.pointer_over(Some("t1".into()), true);
        assert_eq!(held.pointer_leave(), Some(false));
        assert_eq!(held.held_on(), None);
    }

    #[test]
    fn the_panel_rebuilds_and_disposes_in_order() {
        assert!(poller_rebuilt(1, None));
        assert!(!poller_rebuilt(1, Some(1)));
        assert!(poller_rebuilt(2, Some(1)));
        assert!(session_change_requests(None, Some("s1")));
        assert!(!session_change_requests(
            Some(Some("s1".into())),
            Some("s1")
        ));
        assert!(session_change_requests(Some(Some("s1".into())), None));
        assert_eq!(
            dispose_order(),
            ["disposed", "poll", "timers", "copy-timer"]
        );
        let (server, samples) = initial_readings();
        assert_eq!(server.received_at, None);
        assert!(samples.poll.is_empty() && samples.running.is_empty());
    }

    #[test]
    fn samples_are_pushed_one_per_poll() {
        let mut samples = DebugSamples::default();
        let reading = DebugServerReading {
            round_trip_ms: Some(40.0),
            ..EMPTY_DEBUG_SERVER_READING
        };
        push_poll_sample(&mut samples, &reading);
        assert_eq!(samples.poll.len(), 1);
        assert_eq!(samples.poll[0].ms, 40.0);
        // No round trip and no failure: no sample.
        let empty = EMPTY_DEBUG_SERVER_READING;
        push_poll_sample(&mut samples, &empty);
        assert_eq!(samples.poll.len(), 1);

        // The running poll: one sample per new record.
        let mut page = page(None);
        page.running_poll = Some(crate::components::debug_panel_state::DebugRunningPoll {
            count: 2,
            failures: 0,
            last: Some(DebugRunningPollLast {
                at: 100.0,
                duration_ms: 30.0,
                outcome: "ok",
                http_status: None,
            }),
        });
        let mut last_running_at = None;
        push_running_sample(&mut samples, &page, &mut last_running_at);
        assert_eq!(samples.running.len(), 1);
        assert_eq!(last_running_at, Some(100.0));
        // The same record again: no second sample.
        push_running_sample(&mut samples, &page, &mut last_running_at);
        assert_eq!(samples.running.len(), 1);
    }

    #[test]
    fn every_key_the_panel_draws_exists() {
        for key in [
            "debug.reading",
            "debug.poll.hidden",
            "debug.health.issues",
            "debug.poll.waiting",
            "debug.health.ok",
            "debug.title",
            "debug.readOnly",
            "debug.panelLabel",
            "debug.copyTitle",
            "debug.copied",
            "debug.copyJson",
            "debug.notYet",
            "debug.spark.title",
            "debug.section.page",
            "debug.page.debugPoll",
            "debug.page.runningPoll",
            "debug.page.http1",
            "debug.unknown",
            "debug.box.file",
            "debug.box.terminal",
            "debug.box.provider",
            "debug.stream.noChat",
            "debug.stream.noConnection",
            "debug.stream.events",
            "debug.stream.opens",
            "debug.stream.opensRetries",
            "debug.stream.close.released",
            "debug.stream.grace",
            "debug.stream.lastData",
            "debug.stream.heartbeat",
            "debug.stream.watchdogArmed",
            "debug.stream.dataAgo",
            "debug.stream.readyState",
            "debug.stream.opened",
            "debug.stream.connected",
            "debug.stream.lastError",
            "debug.stream.lastClose",
            "debug.stream.wanted",
            "debug.stream.released",
            "debug.stream.reattached",
            "debug.yes",
            "debug.no",
            "debug.page.hiddenCount",
            "debug.page.lastHidden",
            "debug.times",
            "debug.section.stream",
            "debug.section.lease",
            "debug.lease.noHolder",
            "debug.lease.countsValue",
            "debug.lease.next",
            "debug.lease.every",
            "debug.lease.renewsIn",
            "debug.lease.renewing",
            "debug.lease.last",
            "debug.holder.thisPage",
            "debug.holder.otherPage",
            "debug.holder.none",
            "debug.time.ago",
            "debug.section.server",
            "debug.global.wrappersValue",
            "debug.global.timers",
            "debug.global.timersValue",
            "debug.server.idleDisabled",
            "debug.global.uptime",
            "debug.global.terminals",
            "debug.global.terminalsValue",
            "debug.global.cleanup",
            "debug.global.fileWatches",
            "debug.pages.title",
            "debug.global.streamTotal",
            "debug.pages.unknownClient",
            "debug.server.noSession",
            "debug.none",
            "debug.sessions.head.session",
            "debug.sessions.head.holders",
            "debug.server.idle",
            "debug.sessions.unlisted",
            "debug.sessions.current",
            "debug.overlay.streams",
            "debug.overlay.providers",
            "debug.overlay.closesIn",
            "debug.server.starting",
            "debug.server.noWrapper",
            "debug.server.closingSince",
            "debug.server.chatOnly",
            "debug.server.subagent",
            "debug.server.stale",
            "debug.server.started",
            "debug.server.lastEvent",
            "debug.server.lastCommand",
            "debug.server.listeners",
            "debug.server.streamConnected",
            "debug.server.streamStarting",
            "debug.server.lastWrite",
            "debug.server.dropped",
            "debug.server.queued",
            "debug.server.providers",
            "debug.server.providersUnknown",
            "debug.server.providerError",
            "debug.server.providerActive",
            "debug.server.providerInactive",
            "debug.server.byFile",
            "debug.server.subagents",
            "debug.server.subagentsActive",
            "debug.server.background",
            "debug.server.resumed",
            "debug.server.abortRequested",
            "debug.server.notifying",
            "debug.server.mcpReleased",
            "debug.server.mcpError",
            "debug.server.mcpProblems",
            "debug.server.mcpDisposed",
            "debug.server.mcpRelease",
            "debug.server.idleTimeout",
            "debug.server.idleReset",
            "debug.server.idleForced",
            "debug.server.idleHint",
            "debug.server.lastStart",
            "debug.server.lastClosed",
            "debug.overlay.starts",
            "debug.run.streaming",
            "debug.run.prompt",
            "debug.run.bash",
            "debug.run.compacting",
            "debug.run.queued",
            "debug.run.tools",
            "debug.run.mutating",
            "debug.run.replacement",
            "debug.run.pending",
            "debug.run.retrying",
            "debug.run.waitingForMcp",
            "debug.server.uiRequests",
            "debug.server.customUis",
            "debug.server.extensions",
            "debug.server.extensions.binding",
            "debug.overlay.running",
            "debug.overlay.awaiting",
            "debug.state.alive",
            "debug.state.closing",
            "debug.state.none",
        ] {
            assert!(
                crate::lib::lib_i18n_messages_en::message(key).is_some(),
                "missing {key}"
            );
        }
    }
}
