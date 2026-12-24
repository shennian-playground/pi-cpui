//! Translated from pi-web components/AgentSessionPanel.tsx, function by
//! function: `fetchAgentUsage` (batched by `MAX_SESSION_STATS_IDS`),
//! `useAgentUsage`'s polling state machine, `usageTooltip`, `hasUsage`,
//! `sessionTitle`, `subagentTitle`, `AgentKindIcon`'s shapes, `statusColor`,
//! `StatusIcon`'s shapes, `AgentRow`'s decisions (status, primary/secondary
//! text, the row's heights and colours), `RowSideButton`'s classes, and
//! `AgentSessionPanel`'s sorting, filtering, running count, family usage total
//! and search reset.
//!
//! TODO(untranslated): the React tree (`useState`/`useMemo`, `<svg>` icon
//! bodies, `DeleteConfirm`, `TrashIcon`, the `<div role="listbox">` layout) and
//! `fetch`/`AbortController`/`setInterval` — the browser APIs; their decisions
//! are `AgentUsagePoll` below. `Intl.RelativeTimeFormat` is a browser API too:
//! `format_relative_time` translates its rules for the languages pi ships.
//!
//! `SessionInfo` (lib/types.ts), `SessionUsageSummary` (lib/session-stats.ts)
//! and three `lib/session-family.ts` functions (`sideChatTitle`,
//! `canDeleteFamilyMember`, `countRunningSubagents`) live in other lines'
//! files; the shapes and the three functions are translated here, and
//! integration should move them to their owners.

use crate::lib::session_stats::MAX_SESSION_STATS_IDS;
use crate::lib::session_stats_format::{
    format_active_duration, format_compact_count, format_cost_short,
};

pub const MODULE: &str = "components/AgentSessionPanel.tsx";

pub const STATS_POLL_MS: u64 = 3000;

/// pi-web `lib/session-family.ts` `SIDE_SESSION_NAME`: a side chat's name
/// before it is titled.
pub const SIDE_SESSION_NAME: &str = "Side chat";

/// pi-web `lib/types.ts` `SubagentSessionStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentSessionStatus {
    Starting,
    Queued,
    Running,
    Completed,
    Failed,
    Aborted,
    Interrupted,
}

impl SubagentSessionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Aborted => "aborted",
            Self::Interrupted => "interrupted",
        }
    }
}

/// `SessionInfo["relation"]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionRelation {
    Fork,
    Subagent {
        parent_session_id: String,
        profile: String,
        description: String,
        status: SubagentSessionStatus,
    },
    Side {
        parent_session_id: String,
    },
}

/// The part of pi-web `SessionInfo` (lib/types.ts) these rows read.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SessionInfo {
    pub id: String,
    pub name: Option<String>,
    pub first_message: String,
    pub modified: String,
    pub created: String,
    pub relation: Option<SessionRelation>,
}

impl SessionInfo {
    pub fn is_side(&self) -> bool {
        matches!(self.relation, Some(SessionRelation::Side { .. }))
    }

    pub fn is_subagent(&self) -> bool {
        matches!(self.relation, Some(SessionRelation::Subagent { .. }))
    }

    pub fn subagent_relation(&self) -> Option<(&str, &str, SubagentSessionStatus)> {
        match &self.relation {
            Some(SessionRelation::Subagent {
                profile,
                description,
                status,
                ..
            }) => Some((profile, description, *status)),
            _ => None,
        }
    }
}

/// pi-web `lib/session-stats.ts` `SessionUsageSummary`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SessionTokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub total: u64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct SessionUsageSummary {
    pub tokens: SessionTokens,
    pub cost: f64,
    pub tool_calls: u64,
    pub total_active_ms: f64,
    pub model: Option<(String, String)>,
    pub thinking_level: Option<String>,
}

// ── lib/session-family.ts (another line's file) ──

/// `sideChatTitle`: a name of its own, else the untitled word and the chat's
/// place among the family's side chats (oldest first, then by id).
pub fn side_chat_title(session: &SessionInfo, untitled: &str, family: &[SessionInfo]) -> String {
    if let Some(name) = &session.name {
        if name != SIDE_SESSION_NAME {
            return name.clone();
        }
    }
    let mut sides: Vec<&SessionInfo> = family.iter().filter(|item| item.is_side()).collect();
    sides.sort_by(|a, b| a.created.cmp(&b.created).then_with(|| a.id.cmp(&b.id)));
    match sides.iter().position(|item| item.id == session.id) {
        None => untitled.to_string(),
        Some(index) => format!("{untitled} {}", index + 1),
    }
}

/// `canDeleteFamilyMember`: a side chat always (its run stops with its
/// wrapper), a subagent only once its run has settled.
pub fn can_delete_family_member(session: &SessionInfo, running_ids: &dyn Fn(&str) -> bool) -> bool {
    match &session.relation {
        Some(SessionRelation::Side { .. }) => true,
        Some(SessionRelation::Subagent { status, .. }) => {
            if running_ids(&session.id) {
                return false;
            }
            !matches!(
                status,
                SubagentSessionStatus::Starting
                    | SubagentSessionStatus::Queued
                    | SubagentSessionStatus::Running
            )
        }
        _ => false,
    }
}

/// `countRunningSubagents`.
pub fn count_running_subagents(
    subagents: &[SessionInfo],
    running_ids: &dyn Fn(&str) -> bool,
) -> usize {
    subagents
        .iter()
        .filter(|session| running_ids(&session.id))
        .count()
}

/// `getAgentsBadge`: how many run while any does, else how many there are.
pub fn get_agents_badge(
    subagents: &[SessionInfo],
    running_ids: &dyn Fn(&str) -> bool,
) -> (usize, bool) {
    let running = count_running_subagents(subagents, running_ids);
    if running > 0 {
        (running, true)
    } else {
        (subagents.len(), false)
    }
}

// ── Usage ──

/// One request of `fetchAgentUsage`: its ids and the request's body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatsRequest {
    pub ids: Vec<String>,
    pub body: String,
}

/// `fetchAgentUsage`'s batching: `MAX_SESSION_STATS_IDS` ids per request, one
/// after another, `null` for the whole read when any fails.
pub fn stats_requests(ids: &[String]) -> Vec<StatsRequest> {
    ids.chunks(MAX_SESSION_STATS_IDS)
        .map(|chunk| StatsRequest {
            ids: chunk.to_vec(),
            body: format!("{{\"ids\":{}}}", json_string_array(chunk)),
        })
        .collect()
}

fn json_string_array(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| json_string(value)).collect();
    format!("[{}]", items.join(","))
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", other as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// The stats route's answer: `{ stats?: { [id]: SessionUsageSummary } }`, or
/// `null` when the body has none.
pub fn read_stats_body(
    stats: Option<Vec<(String, SessionUsageSummary)>>,
) -> Option<Vec<(String, SessionUsageSummary)>> {
    stats
}

/// `useAgentUsage`'s state machine: read on open and whenever a run starts or
/// ends; polled while one runs, on a visible page, one request at a time.
///
/// TODO(untranslated): the `useEffect`/`setInterval`/`AbortController` wiring —
/// the decisions (when to load, when a load is skipped) are below.
#[derive(Clone, Debug, Default)]
pub struct AgentUsagePoll {
    ids_key: String,
    running_key: String,
    in_flight: bool,
}

impl AgentUsagePoll {
    /// A new `idsKey`/`runningKey` pair starts a fresh effect.
    pub fn set_keys(&mut self, ids: &[String], running_key: &str) -> bool {
        let ids_key = ids.join(",");
        if ids_key == self.ids_key && running_key == self.running_key {
            return false;
        }
        self.ids_key = ids_key;
        self.running_key = running_key.to_string();
        // `inFlight` belongs to the effect that is being replaced.
        self.in_flight = false;
        true
    }

    /// The effect's first read: `requested.length === 0` does nothing.
    pub fn requested_ids(&self) -> Vec<String> {
        if self.ids_key.is_empty() {
            Vec::new()
        } else {
            self.ids_key.split(',').map(|id| id.to_string()).collect()
        }
    }

    /// `load()`: skipped while a load is under way.
    pub fn begin_load(&mut self) -> bool {
        if self.in_flight {
            return false;
        }
        self.in_flight = true;
        true
    }

    pub fn end_load(&mut self) {
        self.in_flight = false;
    }

    /// Whether the poll runs at all: only while a run is going.
    pub fn polls(&self) -> bool {
        !self.running_key.is_empty()
    }

    /// The interval's body: a hidden page asks nothing.
    pub fn poll_due(&self, page_visible: bool) -> bool {
        page_visible
    }
}

/// `usageTooltip`: one line per figure, cache lines only when they were used,
/// the cost only above zero.
pub fn usage_tooltip(
    usage: &SessionUsageSummary,
    t: &dyn Fn(&str) -> String,
    format_number: &dyn Fn(u64) -> String,
) -> String {
    let tokens = &usage.tokens;
    let mut lines: Vec<String> = vec![
        format!(
            "{}: {}",
            t("session.totalActive"),
            format_active_duration(usage.total_active_ms)
        ),
        format!("{}: {}", t("session.input"), format_number(tokens.input)),
        format!("{}: {}", t("session.output"), format_number(tokens.output)),
    ];
    if tokens.cache_read > 0 {
        lines.push(format!(
            "{}: {}",
            t("session.cacheRead"),
            format_number(tokens.cache_read)
        ));
    }
    if tokens.cache_write > 0 {
        lines.push(format!(
            "{}: {}",
            t("session.cacheWrite"),
            format_number(tokens.cache_write)
        ));
    }
    lines.push(format!(
        "{}: {}",
        t("session.total"),
        format_number(tokens.total)
    ));
    if usage.cost > 0.0 {
        lines.push(format!("{}: ${:.4}", t("session.cost"), usage.cost));
    }
    lines.push(format!(
        "{}: {}",
        t("session.toolCalls"),
        format_number(usage.tool_calls)
    ));
    lines.join("\n")
}

/// `hasUsage`: a usage with numbers to show.
pub fn has_usage(usage: Option<&SessionUsageSummary>) -> bool {
    usage.is_some_and(|usage| usage.tokens.total > 0 || usage.total_active_ms > 0.0)
}

/// `sessionTitle`: the name, else the first message, else the id's first 12
/// characters.
pub fn session_title(session: &SessionInfo) -> String {
    session
        .name
        .clone()
        .filter(|name| !name.is_empty())
        .or_else(|| Some(session.first_message.clone()).filter(|text| !text.is_empty()))
        .unwrap_or_else(|| session.id.chars().take(12).collect())
}

/// A subagent row's first line: the session's name, which a spawn sets to the
/// task's description and a resume with a new description renames, else that
/// first description.
pub fn subagent_title(session: &SessionInfo) -> String {
    if let Some(name) = session.name.clone().filter(|name| !name.is_empty()) {
        return name;
    }
    if let Some((_, description, _)) = session.subagent_relation() {
        if !description.is_empty() {
            return description.to_string();
        }
    }
    session_title(session)
}

/// The icon's shapes: a person for the main agent, a bubble for a side chat, a
/// robot for a subagent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentKind {
    Main,
    Side,
    Subagent,
}

pub const AGENT_KIND_ICON_VIEW_BOX: [f32; 4] = [0.0, 0.0, 24.0, 24.0];
pub const AGENT_KIND_ICON_STROKE: f32 = 1.8;
/// The main agent: a head and shoulders.
pub const AGENT_KIND_MAIN_HEAD: (f32, f32, f32) = (12.0, 8.0, 4.0);
pub const AGENT_KIND_MAIN_BODY: &str = "M4 21a8 8 0 0 1 16 0";
/// The side chat: a speech bubble.
pub const AGENT_KIND_SIDE_PATH: &str =
    "M21 12a8 8 0 0 1-8 8H5.5a2 2 0 0 1-1.4-3.4A8 8 0 1 1 21 12z";
/// The subagent: a robot's head, eyes, mouth and antenna.
pub const AGENT_KIND_SUBAGENT_HEAD: (f32, f32, f32, f32, f32) = (5.0, 7.0, 14.0, 11.0, 2.0);
pub const AGENT_KIND_SUBAGENT_PATHS: [&str; 3] =
    ["M9 11h.01M15 11h.01", "M9 15h6", "M12 7V4M10 4h4"];

/// `formatRelativeTime`: `Intl.RelativeTimeFormat(locale, { numeric: "auto" })`
/// for seconds, minutes, hours and days. The units are the source's
/// `RELATIVE_TIME_UNITS` and the words are `lib/i18n/format.ts`'s
/// `short_time_units`, with `numeric: "auto"` reading 0 as "now"/"刚刚".
pub fn format_relative_time(value: &str, locale: &str, now_ms: i64) -> String {
    let Some(timestamp) = parse_iso_ms(value) else {
        return String::new();
    };
    let elapsed_seconds = ((timestamp - now_ms) as f64 / 1000.0).round() as i64;
    let format = |amount: i64, unit: &str| relative_time_format(amount, unit, locale);
    if elapsed_seconds.abs() < 60 {
        return format(elapsed_seconds, "second");
    }
    let elapsed_minutes = (elapsed_seconds as f64 / 60.0).round() as i64;
    if elapsed_minutes.abs() < 60 {
        return format(elapsed_minutes, "minute");
    }
    let elapsed_hours = (elapsed_minutes as f64 / 60.0).round() as i64;
    if elapsed_hours.abs() < 24 {
        return format(elapsed_hours, "hour");
    }
    format((elapsed_hours as f64 / 24.0).round() as i64, "day")
}

/// `Intl.RelativeTimeFormat.format(amount, unit)` with `numeric: "auto"` for the
/// four units the panel uses, in the languages pi ships.
fn relative_time_format(amount: i64, unit: &str, locale: &str) -> String {
    let words = relative_time_words(locale, unit);
    match amount {
        0 => words.now.to_string(),
        1 => words.one.to_string(),
        -1 => words.past_one.to_string(),
        value if value > 1 => words.future.replace("{n}", &value.to_string()),
        value => words.past.replace("{n}", &(-value).to_string()),
    }
}

struct RelativeTimeWords {
    now: &'static str,
    one: &'static str,
    past_one: &'static str,
    /// `{n}` is the count.
    future: &'static str,
    past: &'static str,
}

fn relative_time_words(locale: &str, unit: &str) -> RelativeTimeWords {
    match (locale, unit) {
        ("zh-CN", "second") => RelativeTimeWords {
            now: "此刻",
            one: "1 秒后",
            past_one: "1 秒前",
            future: "{n} 秒后",
            past: "{n} 秒前",
        },
        ("zh-CN", "minute") => RelativeTimeWords {
            now: "此刻",
            one: "1 分钟后",
            past_one: "1 分钟前",
            future: "{n} 分钟后",
            past: "{n} 分钟前",
        },
        ("zh-CN", "hour") => RelativeTimeWords {
            now: "此刻",
            one: "1 小时后",
            past_one: "1 小时前",
            future: "{n} 小时后",
            past: "{n} 小时前",
        },
        ("zh-CN", _) => RelativeTimeWords {
            now: "此刻",
            one: "1 天后",
            past_one: "1 天前",
            future: "{n} 天后",
            past: "{n} 天前",
        },
        ("zh-TW", "second") => RelativeTimeWords {
            now: "此刻",
            one: "1 秒後",
            past_one: "1 秒前",
            future: "{n} 秒後",
            past: "{n} 秒前",
        },
        ("zh-TW", "minute") => RelativeTimeWords {
            now: "此刻",
            one: "1 分鐘後",
            past_one: "1 分鐘前",
            future: "{n} 分鐘後",
            past: "{n} 分鐘前",
        },
        ("zh-TW", "hour") => RelativeTimeWords {
            now: "此刻",
            one: "1 小時後",
            past_one: "1 小時前",
            future: "{n} 小時後",
            past: "{n} 小時前",
        },
        ("zh-TW", _) => RelativeTimeWords {
            now: "此刻",
            one: "1 天後",
            past_one: "1 天前",
            future: "{n} 天後",
            past: "{n} 天前",
        },
        ("ko", "second") => RelativeTimeWords {
            now: "지금",
            one: "1초 후",
            past_one: "1초 전",
            future: "{n}초 후",
            past: "{n}초 전",
        },
        ("ko", "minute") => RelativeTimeWords {
            now: "지금",
            one: "1분 후",
            past_one: "1분 전",
            future: "{n}분 후",
            past: "{n}분 전",
        },
        ("ko", "hour") => RelativeTimeWords {
            now: "지금",
            one: "1시간 후",
            past_one: "1시간 전",
            future: "{n}시간 후",
            past: "{n}시간 전",
        },
        ("ko", _) => RelativeTimeWords {
            now: "지금",
            one: "1일 후",
            past_one: "1일 전",
            future: "{n}일 후",
            past: "{n}일 전",
        },
        ("ru", "second") => RelativeTimeWords {
            now: "сейчас",
            one: "через 1 секунду",
            past_one: "1 секунду назад",
            future: "через {n} секунд",
            past: "{n} секунд назад",
        },
        ("ru", "minute") => RelativeTimeWords {
            now: "сейчас",
            one: "через 1 минуту",
            past_one: "1 минуту назад",
            future: "через {n} минут",
            past: "{n} минут назад",
        },
        ("ru", "hour") => RelativeTimeWords {
            now: "сейчас",
            one: "через 1 час",
            past_one: "1 час назад",
            future: "через {n} часов",
            past: "{n} часов назад",
        },
        ("ru", _) => RelativeTimeWords {
            now: "сейчас",
            one: "через 1 день",
            past_one: "1 день назад",
            future: "через {n} дней",
            past: "{n} дней назад",
        },
        (_, "second") => RelativeTimeWords {
            now: "now",
            one: "in 1 second",
            past_one: "1 second ago",
            future: "in {n} seconds",
            past: "{n} seconds ago",
        },
        (_, "minute") => RelativeTimeWords {
            now: "now",
            one: "in 1 minute",
            past_one: "1 minute ago",
            future: "in {n} minutes",
            past: "{n} minutes ago",
        },
        (_, "hour") => RelativeTimeWords {
            now: "now",
            one: "in 1 hour",
            past_one: "1 hour ago",
            future: "in {n} hours",
            past: "{n} hours ago",
        },
        (_, _) => RelativeTimeWords {
            now: "now",
            one: "in 1 day",
            past_one: "1 day ago",
            future: "in {n} days",
            past: "{n} days ago",
        },
    }
}

/// `new Date(value).getTime()`, as epoch milliseconds.
fn parse_iso_ms(value: &str) -> Option<i64> {
    let bytes = value.as_bytes();
    if bytes.len() < 19 {
        return None;
    }
    let number = |range: std::ops::Range<usize>| -> Option<i64> { value.get(range)?.parse().ok() };
    let year = number(0..4)?;
    let month = number(5..7)?;
    let day = number(8..10)?;
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let (hour, minute, second) = if bytes.len() > 10 {
        if !matches!(bytes[10], b'T' | b' ') {
            return None;
        }
        (number(11..13)?, number(14..16)?, number(17..19)?)
    } else {
        (0, 0, 0)
    };
    let millis = if bytes.len() > 20 && bytes[19] == b'.' {
        let digits = bytes[20..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        let raw = &value[20..20 + digits];
        format!("{:0<3}", raw)[..3].parse().unwrap_or(0)
    } else {
        0
    };
    let offset_minutes = if value.ends_with('Z') || value.len() == 19 {
        0
    } else {
        // `+hh:mm` / `-hh:mm`
        let tail = &value[value.len().saturating_sub(6)..];
        let sign = match tail.as_bytes().first() {
            Some(b'+') => 1,
            Some(b'-') => -1,
            _ => 0,
        };
        let hours: i64 = tail
            .get(1..3)
            .and_then(|text| text.parse().ok())
            .unwrap_or(0);
        let minutes: i64 = tail
            .get(4..6)
            .and_then(|text| text.parse().ok())
            .unwrap_or(0);
        sign * (hours * 60 + minutes)
    };
    Some(
        (days_from_civil(year, month, day) as f64 * 86_400_000.0
            + (hour * 3600 + minute * 60 + second) as f64 * 1000.0
            + millis as f64) as i64
            - offset_minutes * 60_000,
    )
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// `statusColor`.
pub fn status_color(status: SubagentSessionStatus) -> &'static str {
    match status {
        SubagentSessionStatus::Running | SubagentSessionStatus::Starting => "var(--accent)",
        SubagentSessionStatus::Completed => "var(--success)",
        SubagentSessionStatus::Failed => "var(--danger)",
        SubagentSessionStatus::Aborted => "var(--warning)",
        _ => "var(--text-dim)",
    }
}

/// `StatusIcon`'s shapes: a spinner while running, a cross for failed, a stop
/// square for aborted or interrupted, a check otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusIcon {
    Spinner,
    Cross,
    Stop,
    Check,
}

pub const STATUS_ICON_SIZE: f32 = 13.0;
pub const STATUS_ICON_STROKE: f32 = 2.0;
pub const STATUS_ICON_RADIUS: f32 = 9.0;
/// The spinner's arc, drawn from 12 o'clock.
pub const STATUS_ICON_SPINNER_ARC: &str = "M21 12a9 9 0 0 0-9-9";
pub const STATUS_ICON_SPINNER_OPACITY: f32 = 0.25;
pub const STATUS_ICON_CROSS_PATH: &str = "m9 9 6 6M15 9l-6 6";
pub const STATUS_ICON_STOP_PATH: &str = "M9 9h6v6H9z";
pub const STATUS_ICON_CHECK_PATH: &str = "m8 12 3 3 5-6";

pub fn status_icon(status: SubagentSessionStatus) -> StatusIcon {
    match status {
        SubagentSessionStatus::Running | SubagentSessionStatus::Starting => StatusIcon::Spinner,
        SubagentSessionStatus::Failed => StatusIcon::Cross,
        SubagentSessionStatus::Aborted | SubagentSessionStatus::Interrupted => StatusIcon::Stop,
        _ => StatusIcon::Check,
    }
}

/// A row's status: a running session reads as running, whatever its relation
/// says; a settled one reads its relation's status, else completed.
pub fn row_status(session: &SessionInfo, running: bool) -> SubagentSessionStatus {
    if running {
        return SubagentSessionStatus::Running;
    }
    match session.subagent_relation() {
        Some((_, _, status)) => status,
        None => SubagentSessionStatus::Completed,
    }
}

/// A row's first line: the main agent's word, a side chat's title, a
/// subagent's own title.
pub fn row_primary(
    session: &SessionInfo,
    main: bool,
    side_title: Option<&str>,
    t: &dyn Fn(&str) -> String,
) -> String {
    if main {
        return t("agentSwitcher.main");
    }
    if session.is_side() {
        return side_title
            .map(|title| title.to_string())
            .unwrap_or_else(|| t("agentSwitcher.sideChat"));
    }
    subagent_title(session)
}

/// A row's second line, and the tooltip that spells it out.
pub fn row_secondary(
    session: &SessionInfo,
    main: bool,
    usage: Option<&SessionUsageSummary>,
    locale: &str,
    now_ms: i64,
    t: &dyn Fn(&str) -> String,
) -> (String, String) {
    let profile = match session.subagent_relation() {
        Some((profile, _, _)) => profile.to_string(),
        None => t("agentSwitcher.subagent"),
    };
    let thinking_level = usage
        .and_then(|usage| usage.thinking_level.as_deref())
        .filter(|level| *level != "off")
        .map(|level| level.to_string());
    if main {
        let title = session_title(session);
        return (title.clone(), title);
    }
    if session.is_side() {
        // Every side chat has the same name: when it last ran tells two rows apart.
        let when = format_relative_time(&session.modified, locale, now_ms);
        let model = usage
            .and_then(|usage| usage.model.as_ref())
            .map(|(provider, model_id)| format!("{provider}/{model_id}"));
        let secondary_title = [
            Some(profile.clone()),
            model,
            thinking_level,
            Some(when.clone()),
        ]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
        return (when, secondary_title);
    }
    let secondary_title = [
        Some(profile.clone()),
        thinking_level,
        Some(format_relative_time(&session.modified, locale, now_ms)),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    (profile, secondary_title)
}

/// A row's model id, shown beside the second line.
pub fn row_model_id(main: bool, usage: Option<&SessionUsageSummary>) -> Option<String> {
    if main {
        return None;
    }
    usage.and_then(|usage| usage.model.as_ref().map(|(_, model_id)| model_id.clone()))
}

/// A row's trailing cell: the current marker for the selected main agent or
/// side chat, else the status icon and word.
#[derive(Clone, Debug, PartialEq)]
pub enum RowStatus {
    Current,
    /// A selected main agent or side chat that is not running: nothing drawn.
    Nothing,
    Status {
        icon: StatusIcon,
        color: &'static str,
        key: String,
    },
}

pub fn row_status_cell(
    main: bool,
    session: &SessionInfo,
    selected: bool,
    running: bool,
) -> RowStatus {
    let status = row_status(session, running);
    if (main || session.is_side()) && !running {
        // `selected ? t("agentSwitcher.current") : null`: nothing drawn.
        return if selected {
            RowStatus::Current
        } else {
            RowStatus::Nothing
        };
    }
    RowStatus::Status {
        icon: status_icon(status),
        color: status_color(status),
        key: format!("agentSwitcher.status.{}", status.as_str()),
    }
}

/// A row's height and grid: `minHeight: 56`, a `28px` icon column and `9px`
/// gaps, `7px 12px` padding, a bottom border, and a 2px left edge that is the
/// accent when selected.
pub const ROW_MIN_HEIGHT: f32 = 56.0;
pub const ROW_ICON_SIZE: f32 = 28.0;
pub const ROW_GAP: f32 = 9.0;
pub const ROW_PADDING: (f32, f32) = (7.0, 12.0);
pub const ROW_GRID: &str = "28px minmax(0, 1fr) auto";
pub const ROW_BORDER_BOTTOM: &str = "1px solid var(--border)";
pub const ROW_BORDER_LEFT_SELECTED: &str = "2px solid var(--accent)";
pub const ROW_BORDER_LEFT: &str = "2px solid transparent";
pub const ROW_BACKGROUND_SELECTED: &str = "var(--bg-selected)";
pub const ROW_BACKGROUND: &str = "transparent";
pub const ROW_ICON_SIZE_MAIN: f32 = 17.0;
pub const ROW_SIDE_BUTTON_WIDTH: f32 = 36.0;
pub const ROW_SIDE_BUTTON_ICON_SIZE: f32 = 17.0;
pub const ROW_SIDE_BUTTON_ICON_SIZE_TAB: f32 = 14.0;
/// The confirmation row's tint: red at 6% and a 35% inset ring.
pub const CONFIRM_BACKGROUND: &str = "rgba(239, 68, 68, 0.06)";
pub const CONFIRM_SHADOW: &str = "inset 0 0 0 1px rgba(239, 68, 68, 0.35)";
pub const CONFIRM_PADDING: (f32, f32) = (7.0, 12.0);
pub const CONFIRM_MIN_HEIGHT: f32 = 56.0;
pub const CONFIRM_GAP: f32 = 5.0;

/// The panel's frame and its rows' scroll cap.
pub const PANEL_BORDER_RIGHT: &str = "1px solid var(--border)";
pub const PANEL_BORDER_BOTTOM: &str = "1px solid var(--border)";
pub const PANEL_BORDER_RADIUS: (f32, f32, f32, f32) = (0.0, 0.0, 6.0, 0.0);
pub const PANEL_SHADOW: &str = "0 10px 28px rgba(0,0,0,0.10)";
pub const PANEL_HEADER_MIN_HEIGHT: f32 = 44.0;
pub const PANEL_HEADER_PADDING: (f32, f32) = (7.0, 12.0);
pub const PANEL_ROWS_MAX_HEIGHT: &str = "min(58dvh, 480px)";
pub const PANEL_EMPTY_PADDING: (f32, f32) = (22.0, 12.0);
/// The search field appears past this many subagents.
pub const SEARCH_THRESHOLD: usize = 8;
pub const SEARCH_FIELD_HEIGHT: f32 = 32.0;
pub const SEARCH_FIELD_PADDING: (f32, f32) = (0.0, 10.0);
pub const SEARCH_FIELD_RADIUS: f32 = 6.0;

/// The subagents' order: running first, then the newest `modified`.
pub fn sorted_subagents(
    subagents: &[SessionInfo],
    running_ids: &dyn Fn(&str) -> bool,
) -> Vec<SessionInfo> {
    let mut next = subagents.to_vec();
    next.sort_by(|a, b| {
        let a_running = running_ids(&a.id);
        let b_running = running_ids(&b.id);
        if a_running != b_running {
            return if a_running {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            };
        }
        // `b.modified.localeCompare(a.modified)`: newest first.
        b.modified.cmp(&a.modified)
    });
    next
}

/// The search's filter: the query, trimmed and lowercased, matches the
/// description, profile, side-chat word, name or first message.
pub fn filter_subagents(
    subagents: &[SessionInfo],
    query: &str,
    t: &dyn Fn(&str) -> String,
) -> Vec<SessionInfo> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return subagents.to_vec();
    }
    subagents
        .iter()
        .filter(|session| {
            let relation_description = session
                .subagent_relation()
                .map(|(_, description, _)| description.to_string());
            let relation_profile = session
                .subagent_relation()
                .map(|(profile, _, _)| profile.to_string());
            let side_label = session.is_side().then(|| t("agentSwitcher.sideChat"));
            [
                relation_description,
                relation_profile,
                side_label,
                session.name.clone(),
                Some(session.first_message.clone()),
            ]
            .into_iter()
            .flatten()
            .any(|value| value.to_lowercase().contains(&needle))
        })
        .cloned()
        .collect()
}

/// The search field's Escape: the first Escape clears the query (a composition
/// in progress leaves it alone), so the next one closes the switcher.
pub fn search_escape_clears(query: &str, is_composing: bool, key_code: u32) -> bool {
    if query.is_empty() || is_composing || key_code == 229 {
        return false;
    }
    true
}

/// The family's usage added up: every figure summed, the listed ones only.
pub fn family_usage(
    family_ids: &[String],
    usage: &[(String, SessionUsageSummary)],
) -> Option<SessionUsageSummary> {
    let listed: Vec<&SessionUsageSummary> = family_ids
        .iter()
        .filter_map(|id| {
            usage
                .iter()
                .find(|(held, _)| held == id)
                .map(|(_, usage)| usage)
        })
        .filter(|usage| has_usage(Some(usage)))
        .collect();
    if listed.is_empty() {
        return None;
    }
    let mut total = SessionUsageSummary::default();
    for item in listed {
        total.tokens.input += item.tokens.input;
        total.tokens.output += item.tokens.output;
        total.tokens.cache_read += item.tokens.cache_read;
        total.tokens.cache_write += item.tokens.cache_write;
        total.tokens.total += item.tokens.total;
        total.cost += item.cost;
        total.tool_calls += item.tool_calls;
        total.total_active_ms += item.total_active_ms;
    }
    Some(total)
}

/// The count line beside the panel's title: one subagent or many.
pub fn subagent_count_key(count: usize) -> &'static str {
    if count == 1 {
        "agentSwitcher.countOne"
    } else {
        "agentSwitcher.count"
    }
}

/// The row's tab button's word: the selected row has no tab, and the rest say
/// what the click does.
pub fn tab_button_key(selected: bool, tab_shown: bool, side: bool) -> &'static str {
    if selected {
        return "agentSwitcher.openInMainChat";
    }
    match (side, tab_shown) {
        (true, true) => "sideChat.closeTab",
        (true, false) => "sideChat.openTab",
        (false, true) => "subagent.closeTab",
        (false, false) => "subagent.openTab",
    }
}

/// The label a subagent's tab is opened with: its name, else its description,
/// profile or title.
pub fn tab_label(session: &SessionInfo) -> String {
    if let Some(name) = session.name.clone().filter(|name| !name.is_empty()) {
        return name;
    }
    if let Some((profile, description, _)) = session.subagent_relation() {
        if !description.is_empty() {
            return description.to_string();
        }
        if !profile.is_empty() {
            return profile.to_string();
        }
    }
    session_title(session)
}

/// A row side button's class list: disabled greys it out, danger tints the
/// hover, pressed reads as the accent.
pub fn row_side_button_class(disabled: bool, danger: bool, pressed: bool) -> String {
    let state = if disabled {
        "cursor-not-allowed text-text-dim opacity-40"
    } else if danger {
        "cursor-pointer text-text-muted hover:bg-[rgba(239,68,68,0.08)] hover:text-danger focus-visible:bg-[rgba(239,68,68,0.08)] focus-visible:text-danger"
    } else if pressed {
        "cursor-pointer text-accent hover:bg-bg-hover"
    } else {
        "cursor-pointer text-text-muted hover:bg-bg-hover hover:text-text"
    };
    format!("bg-transparent {state}")
}

/// A chip's class list (the mini strip draws these too).
pub fn chip_class(current: bool) -> &'static str {
    if current {
        "cursor-pointer text-text"
    } else {
        "cursor-pointer bg-transparent text-text-muted hover:bg-bg-hover hover:text-text"
    }
}

/// `formatCostShort`'s presence: a cost above zero draws.
pub fn usage_cost(cost: f64) -> Option<String> {
    format_cost_short(cost)
}

/// `t("agentSwitcher.tokens", { count: formatCompactCount(total) })`.
pub fn tokens_label(total: u64, t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    t(
        "agentSwitcher.tokens",
        &[("count", &format_compact_count(total as f64))],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(key: &str) -> String {
        crate::lib::lib_i18n_messages_en::message(key)
            .map(|text| text.to_string())
            .unwrap_or_else(|| key.to_string())
    }

    fn en_params(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

    fn session(id: &str) -> SessionInfo {
        SessionInfo {
            id: id.to_string(),
            name: None,
            first_message: format!("First message of {id}"),
            modified: "2024-01-02T03:04:05.000Z".into(),
            created: "2024-01-01T00:00:00.000Z".into(),
            relation: None,
        }
    }

    fn subagent(id: &str, description: &str, status: SubagentSessionStatus) -> SessionInfo {
        SessionInfo {
            relation: Some(SessionRelation::Subagent {
                parent_session_id: "root".into(),
                profile: "researcher".into(),
                description: description.to_string(),
                status,
            }),
            ..session(id)
        }
    }

    fn side(id: &str) -> SessionInfo {
        SessionInfo {
            relation: Some(SessionRelation::Side {
                parent_session_id: "root".into(),
            }),
            ..session(id)
        }
    }

    #[test]
    fn module_and_numbers_match_source() {
        assert!(MODULE.contains('/'));
        assert_eq!(STATS_POLL_MS, 3000);
        assert_eq!(ROW_MIN_HEIGHT, 56.0);
        assert_eq!(ROW_ICON_SIZE, 28.0);
        assert_eq!(ROW_GAP, 9.0);
        assert_eq!(ROW_PADDING, (7.0, 12.0));
        assert_eq!(ROW_GRID, "28px minmax(0, 1fr) auto");
        assert_eq!(ROW_SIDE_BUTTON_WIDTH, 36.0);
        assert_eq!(PANEL_HEADER_MIN_HEIGHT, 44.0);
        assert_eq!(PANEL_ROWS_MAX_HEIGHT, "min(58dvh, 480px)");
        assert_eq!(SEARCH_THRESHOLD, 8);
        assert_eq!(SEARCH_FIELD_HEIGHT, 32.0);
        assert_eq!(CONFIRM_MIN_HEIGHT, 56.0);
        assert_eq!(STATUS_ICON_SIZE, 13.0);
        assert_eq!(AGENT_KIND_ICON_STROKE, 1.8);
    }

    #[test]
    fn usage_is_fetched_in_batches_of_two_hundred() {
        let ids: Vec<String> = (0..450).map(|index| format!("s{index}")).collect();
        let requests = stats_requests(&ids);
        assert_eq!(requests.len(), 3);
        assert_eq!(requests[0].ids.len(), MAX_SESSION_STATS_IDS);
        assert_eq!(requests[2].ids.len(), 50);
        assert!(requests[0].body.starts_with("{\"ids\":[\"s0\""));
        assert!(requests[0].body.ends_with("]}"));
        assert!(stats_requests(&[]).is_empty());
    }

    #[test]
    fn the_poll_restarts_only_on_a_new_key() {
        let mut poll = AgentUsagePoll::default();
        let ids = vec!["a".to_string(), "b".to_string()];
        assert!(poll.set_keys(&ids, ""));
        assert_eq!(poll.requested_ids(), vec!["a", "b"]);
        assert!(!poll.set_keys(&ids, ""));
        // A run starting is a new key.
        assert!(poll.set_keys(&ids, "a"));
        assert!(poll.polls());
        assert!(poll.set_keys(&[], "a"));
        // An empty ids key asks nothing.
        let mut empty = AgentUsagePoll::default();
        empty.set_keys(&[], "");
        assert!(empty.requested_ids().is_empty());
    }

    #[test]
    fn loads_are_one_at_a_time() {
        let mut poll = AgentUsagePoll::default();
        assert!(poll.begin_load());
        assert!(!poll.begin_load());
        poll.end_load();
        assert!(poll.begin_load());
        // A hidden page asks nothing.
        assert!(poll.poll_due(true));
        assert!(!poll.poll_due(false));
    }

    #[test]
    fn the_tooltip_lists_every_figure() {
        let usage = SessionUsageSummary {
            tokens: SessionTokens {
                input: 1200,
                output: 300,
                cache_read: 0,
                cache_write: 40,
                total: 1540,
            },
            cost: 0.12345,
            tool_calls: 7,
            total_active_ms: 65_000.0,
            ..Default::default()
        };
        let text = usage_tooltip(&usage, &en, &|value| value.to_string());
        let lines: Vec<&str> = text.split('\n').collect();
        // `${m}m ${s}s`, seconds not zero-padded.
        assert_eq!(lines[0], format!("{}: 1m 5s", en("session.totalActive")));
        assert_eq!(lines[1], format!("{}: 1200", en("session.input")));
        // No cache read line at zero; a cache write line at 40.
        assert!(!text.contains(&en("session.cacheRead")));
        assert!(text.contains(&format!("{}: 40", en("session.cacheWrite"))));
        assert!(text.contains("$0.1235"));
        assert_eq!(
            lines.last().unwrap(),
            &format!("{}: 7", en("session.toolCalls"))
        );
    }

    #[test]
    fn has_usage_needs_a_figure() {
        assert!(!has_usage(None));
        assert!(!has_usage(Some(&SessionUsageSummary::default())));
        let usage = SessionUsageSummary {
            total_active_ms: 1.0,
            ..Default::default()
        };
        assert!(has_usage(Some(&usage)));
    }

    #[test]
    fn titles_fall_back_in_the_sources_order() {
        assert_eq!(
            session_title(&session("abcdefghijklmnop")),
            "First message of abcdefghijklmnop"
        );
        let mut named = session("abcdefghijklmnop");
        named.name = Some("Named".into());
        assert_eq!(session_title(&named), "Named");
        let mut unnamed = session("abcdefghijklmnop");
        unnamed.first_message = String::new();
        assert_eq!(session_title(&unnamed), "abcdefghijkl");
        // A subagent takes its relation's description.
        assert_eq!(
            subagent_title(&subagent(
                "s",
                "look into it",
                SubagentSessionStatus::Running
            )),
            "look into it"
        );
        let mut named = subagent("s", "look into it", SubagentSessionStatus::Running);
        named.name = Some("Renamed".into());
        assert_eq!(subagent_title(&named), "Renamed");
    }

    #[test]
    fn status_colours_match_source() {
        assert_eq!(
            status_color(SubagentSessionStatus::Running),
            "var(--accent)"
        );
        assert_eq!(
            status_color(SubagentSessionStatus::Starting),
            "var(--accent)"
        );
        assert_eq!(
            status_color(SubagentSessionStatus::Completed),
            "var(--success)"
        );
        assert_eq!(status_color(SubagentSessionStatus::Failed), "var(--danger)");
        assert_eq!(
            status_color(SubagentSessionStatus::Aborted),
            "var(--warning)"
        );
        assert_eq!(
            status_color(SubagentSessionStatus::Queued),
            "var(--text-dim)"
        );
    }

    #[test]
    fn status_icons_match_source() {
        assert_eq!(
            status_icon(SubagentSessionStatus::Running),
            StatusIcon::Spinner
        );
        assert_eq!(
            status_icon(SubagentSessionStatus::Starting),
            StatusIcon::Spinner
        );
        assert_eq!(
            status_icon(SubagentSessionStatus::Failed),
            StatusIcon::Cross
        );
        assert_eq!(
            status_icon(SubagentSessionStatus::Aborted),
            StatusIcon::Stop
        );
        assert_eq!(
            status_icon(SubagentSessionStatus::Interrupted),
            StatusIcon::Stop
        );
        assert_eq!(
            status_icon(SubagentSessionStatus::Completed),
            StatusIcon::Check
        );
    }

    #[test]
    fn a_running_row_reads_as_running() {
        assert_eq!(
            row_status(&subagent("s", "d", SubagentSessionStatus::Completed), true),
            SubagentSessionStatus::Running
        );
        assert_eq!(
            row_status(&subagent("s", "d", SubagentSessionStatus::Failed), false),
            SubagentSessionStatus::Failed
        );
        // A session with no relation reads as completed.
        assert_eq!(
            row_status(&session("s"), false),
            SubagentSessionStatus::Completed
        );
    }

    #[test]
    fn a_side_chat_is_titled_by_its_place() {
        let family = vec![side("a"), session("root"), side("b")];
        // A chat named its own way keeps that name.
        let mut named = side("c");
        named.name = Some("Deploy check".into());
        assert_eq!(
            side_chat_title(&named, "Side chat", &family),
            "Deploy check"
        );
        // A chat still named "Side chat" gets its place, which is its index in
        // the family ordered by `created`, then by id.
        let mut untitled = side("d");
        untitled.name = Some("Side chat".into());
        let family = vec![side("a"), session("root"), side("b"), untitled.clone()];
        assert_eq!(
            side_chat_title(&untitled, "Side chat", &family),
            "Side chat 3"
        );
        assert_eq!(
            side_chat_title(&side("a"), "Side chat", &family),
            "Side chat 1"
        );
        // Not in the family: the untitled word alone.
        assert_eq!(
            side_chat_title(&side("zzz"), "Side chat", &family),
            "Side chat"
        );
    }

    #[test]
    fn delete_is_offered_like_the_source() {
        let running = |id: &str| id == "running";
        assert!(can_delete_family_member(&side("s"), &running));
        assert!(can_delete_family_member(
            &subagent("s", "d", SubagentSessionStatus::Completed),
            &running
        ));
        assert!(can_delete_family_member(
            &subagent("s", "d", SubagentSessionStatus::Failed),
            &running
        ));
        // A subagent still running, starting or queued cannot be deleted.
        for status in [
            SubagentSessionStatus::Running,
            SubagentSessionStatus::Starting,
            SubagentSessionStatus::Queued,
        ] {
            assert!(!can_delete_family_member(
                &subagent("s", "d", status),
                &running
            ));
        }
        // Nor can one whose id is running, whatever its status says.
        assert!(!can_delete_family_member(
            &subagent("running", "d", SubagentSessionStatus::Completed),
            &running
        ));
        // The root is not a family member.
        assert!(!can_delete_family_member(&session("root"), &running));
    }

    #[test]
    fn running_counts_and_the_badge() {
        let family = vec![
            subagent("a", "d", SubagentSessionStatus::Running),
            session("b"),
        ];
        assert_eq!(count_running_subagents(&family, &|id| id == "a"), 1);
        assert_eq!(get_agents_badge(&family, &|id| id == "a"), (1, true));
        assert_eq!(get_agents_badge(&family, &|_| false), (2, false));
    }

    #[test]
    fn relative_times_match_the_sources_units() {
        let now = parse_iso_ms("2024-01-02T03:04:05.000Z").unwrap();
        let at = |seconds: i64| {
            let ms = now + seconds * 1000;
            let days = ms.div_euclid(86_400_000);
            let rest = ms.rem_euclid(86_400_000);
            let (year, month, day) = civil_from_days(days);
            let hour = rest / 3_600_000;
            let minute = (rest % 3_600_000) / 60_000;
            let second = (rest % 60_000) / 1000;
            format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.000Z")
        };
        assert_eq!(format_relative_time(&at(30), "en", now), "in 30 seconds");
        assert_eq!(format_relative_time(&at(-30), "en", now), "30 seconds ago");
        assert_eq!(format_relative_time(&at(0), "en", now), "now");
        assert_eq!(format_relative_time(&at(-120), "en", now), "2 minutes ago");
        assert_eq!(format_relative_time(&at(-7200), "en", now), "2 hours ago");
        assert_eq!(
            format_relative_time(&at(-2 * 86_400), "en", now),
            "2 days ago"
        );
        assert_eq!(format_relative_time(&at(-3600), "en", now), "1 hour ago");
        // An unparsable time is empty.
        assert_eq!(format_relative_time("not a date", "en", now), "");
        // The panel's languages read their own words.
        assert_eq!(format_relative_time(&at(-120), "zh-CN", now), "2 分钟前");
        assert_eq!(format_relative_time(&at(0), "ko", now), "지금");
    }

    fn civil_from_days(days: i64) -> (i64, i64, i64) {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let day_of_era = z - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let year = year_of_era + era * 400;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_index = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_index + 2) / 5 + 1;
        let month = if month_index < 10 {
            month_index + 3
        } else {
            month_index - 9
        };
        (if month <= 2 { year + 1 } else { year }, month, day)
    }

    #[test]
    fn rows_put_running_first_then_newest() {
        let mut old = subagent("old", "d", SubagentSessionStatus::Completed);
        old.modified = "2024-01-01T00:00:00.000Z".into();
        let mut new = subagent("new", "d", SubagentSessionStatus::Completed);
        new.modified = "2024-02-01T00:00:00.000Z".into();
        let running = subagent("run", "d", SubagentSessionStatus::Running);
        let sorted = sorted_subagents(&[old, new, running.clone()], &|id| id == "run");
        assert_eq!(
            sorted
                .iter()
                .map(|session| session.id.as_str())
                .collect::<Vec<_>>(),
            vec!["run", "new", "old"]
        );
    }

    #[test]
    fn the_search_matches_five_fields() {
        let family = vec![
            subagent("a", "audit the parser", SubagentSessionStatus::Completed),
            side("b"),
            session("c"),
        ];
        assert_eq!(filter_subagents(&family, "AUDIT", &en).len(), 1);
        assert_eq!(filter_subagents(&family, "researcher", &en).len(), 1);
        // The side chat's word.
        assert_eq!(
            filter_subagents(&family, &en("agentSwitcher.sideChat"), &en).len(),
            1
        );
        // A name or a first message.
        assert_eq!(
            filter_subagents(&family, "First message of c", &en).len(),
            1
        );
        // A blank query keeps every row.
        assert_eq!(filter_subagents(&family, "  ", &en).len(), 3);
        assert!(filter_subagents(&family, "nothing", &en).is_empty());
    }

    #[test]
    fn the_search_escape_clears_once() {
        assert!(search_escape_clears("audit", false, 0));
        assert!(!search_escape_clears("", false, 0));
        assert!(!search_escape_clears("audit", true, 0));
        assert!(!search_escape_clears("audit", false, 229));
    }

    #[test]
    fn the_family_usage_adds_up() {
        let ids = vec!["a".to_string(), "b".to_string()];
        let usage = vec![
            (
                "a".to_string(),
                SessionUsageSummary {
                    tokens: SessionTokens {
                        input: 10,
                        total: 10,
                        ..Default::default()
                    },
                    cost: 0.5,
                    tool_calls: 2,
                    total_active_ms: 1000.0,
                    ..Default::default()
                },
            ),
            (
                "b".to_string(),
                SessionUsageSummary {
                    tokens: SessionTokens {
                        output: 5,
                        total: 5,
                        ..Default::default()
                    },
                    cost: 0.25,
                    tool_calls: 1,
                    total_active_ms: 500.0,
                    ..Default::default()
                },
            ),
            ("c".to_string(), SessionUsageSummary::default()),
        ];
        let total = family_usage(&ids, &usage).unwrap();
        assert_eq!(total.tokens.total, 15);
        assert_eq!(total.tool_calls, 3);
        assert!((total.cost - 0.75).abs() < 1e-9);
        assert_eq!(total.total_active_ms, 1500.0);
        // Nothing with figures: no total.
        assert_eq!(family_usage(&ids, &[]), None);
        assert_eq!(family_usage(&["c".to_string()], &usage), None);
    }

    #[test]
    fn count_and_tab_words_match_source() {
        assert_eq!(subagent_count_key(1), "agentSwitcher.countOne");
        assert_eq!(subagent_count_key(2), "agentSwitcher.count");
        assert_eq!(
            tab_button_key(true, false, false),
            "agentSwitcher.openInMainChat"
        );
        assert_eq!(tab_button_key(false, true, true), "sideChat.closeTab");
        assert_eq!(tab_button_key(false, false, true), "sideChat.openTab");
        assert_eq!(tab_button_key(false, true, false), "subagent.closeTab");
        assert_eq!(tab_button_key(false, false, false), "subagent.openTab");
        // Every word exists.
        for key in [
            subagent_count_key(1),
            subagent_count_key(2),
            tab_button_key(true, false, false),
            tab_button_key(false, true, true),
            tab_button_key(false, false, true),
            tab_button_key(false, true, false),
            tab_button_key(false, false, false),
        ] {
            assert!(
                crate::lib::lib_i18n_messages_en::message(key).is_some(),
                "missing {key}"
            );
        }
    }

    #[test]
    fn the_row_texts_match_source() {
        let mut main = session("root");
        main.name = Some("Main session".into());
        let (secondary, title) = row_secondary(&main, true, None, "en", 0, &en);
        assert_eq!(secondary, "Main session");
        assert_eq!(title, "Main session");
        assert_eq!(
            row_primary(&main, true, None, &en),
            en("agentSwitcher.main")
        );

        // A side chat's second line is when it last ran.
        let now = parse_iso_ms("2024-01-02T03:04:05.000Z").unwrap();
        let (secondary, title) = row_secondary(&side("s"), false, None, "en", now, &en);
        assert_eq!(secondary, "now");
        assert!(title.starts_with(&en("agentSwitcher.subagent")));

        // A subagent's second line is its profile.
        let (secondary, title) = row_secondary(
            &subagent("s", "do it", SubagentSessionStatus::Running),
            false,
            None,
            "en",
            now,
            &en,
        );
        assert_eq!(secondary, "researcher");
        assert!(title.starts_with("researcher"));
        assert!(title.contains("now"));
    }

    #[test]
    fn the_model_id_shows_beside_a_members_row() {
        let usage = SessionUsageSummary {
            model: Some(("openai".into(), "gpt-5".into())),
            ..Default::default()
        };
        assert_eq!(row_model_id(false, Some(&usage)).as_deref(), Some("gpt-5"));
        assert_eq!(row_model_id(true, Some(&usage)), None);
        assert_eq!(row_model_id(false, None), None);
    }

    #[test]
    fn the_trailing_cell_follows_selection_and_run() {
        let main = session("root");
        assert_eq!(
            row_status_cell(true, &main, true, false),
            RowStatus::Current
        );
        // A member's cell carries its status word.
        let cell = row_status_cell(
            false,
            &subagent("s", "d", SubagentSessionStatus::Failed),
            false,
            false,
        );
        match cell {
            RowStatus::Status { icon, color, key } => {
                assert_eq!(icon, StatusIcon::Cross);
                assert_eq!(color, "var(--danger)");
                assert_eq!(key, "agentSwitcher.status.failed");
                assert!(crate::lib::lib_i18n_messages_en::message(&key).is_some());
            }
            other => panic!("expected a status, got {other:?}"),
        }
        // A running member reads as running.
        let cell = row_status_cell(
            false,
            &subagent("s", "d", SubagentSessionStatus::Completed),
            false,
            true,
        );
        match cell {
            RowStatus::Status { key, .. } => assert_eq!(key, "agentSwitcher.status.running"),
            other => panic!("expected a status, got {other:?}"),
        }
    }

    #[test]
    fn the_tab_label_falls_back_in_order() {
        let mut named = subagent("s", "description", SubagentSessionStatus::Completed);
        named.name = Some("Named".into());
        assert_eq!(tab_label(&named), "Named");
        assert_eq!(
            tab_label(&subagent(
                "s",
                "description",
                SubagentSessionStatus::Completed
            )),
            "description"
        );
        let mut profile_only = subagent("s", "", SubagentSessionStatus::Completed);
        profile_only.relation = Some(SessionRelation::Subagent {
            parent_session_id: "root".into(),
            profile: "researcher".into(),
            description: String::new(),
            status: SubagentSessionStatus::Completed,
        });
        assert_eq!(tab_label(&profile_only), "researcher");
    }

    #[test]
    fn the_button_classes_match_source() {
        assert_eq!(
            row_side_button_class(true, true, true),
            "bg-transparent cursor-not-allowed text-text-dim opacity-40"
        );
        assert!(row_side_button_class(false, true, false).contains("hover:text-danger"));
        assert!(row_side_button_class(false, false, true).contains("text-accent"));
        assert!(row_side_button_class(false, false, false).contains("hover:bg-bg-hover"));
        assert_eq!(chip_class(true), "cursor-pointer text-text");
        assert!(chip_class(false).contains("text-text-muted"));
    }

    #[test]
    fn the_tokens_label_interpolates() {
        assert_eq!(
            tokens_label(12_500, &en_params),
            en_params(
                "agentSwitcher.tokens",
                &[("count", &format_compact_count(12_500.0))]
            )
        );
    }
}
