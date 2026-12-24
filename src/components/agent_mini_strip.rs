//! Translated from pi-web components/AgentMiniStrip.tsx, function by function:
//! `LOCK_FOCUS_KEY`, the roving tab stop's rule, `handleKeyDown`'s arrow keys,
//! each chip's label/title/kind, and the `Chip` component's class list and
//! geometry.
//!
//! TODO(untranslated): the React tree (`useRef`/`useState`,
//! `useHorizontalStrip`, `<button>`/`<svg>` bodies, `LockToggle`) — the
//! decisions and numbers they render are below; the elements need a renderer.

use crate::components::agent_session_panel::{
    chip_class, side_chat_title, subagent_title, AgentKind, SessionInfo, StatusIcon,
    STATUS_ICON_SIZE,
};

pub const MODULE: &str = "components/AgentMiniStrip.tsx";

/// The lock button's key in the roving tab stop, which no session id can take.
pub const LOCK_FOCUS_KEY: &str = "\u{0}lock";

/// The strip's frame: `flex`, a `6px` gap, 34px tall, `0 8px` padding, the
/// panel's background and a bottom border.
pub const STRIP_HEIGHT: f32 = 34.0;
pub const STRIP_GAP: f32 = 6.0;
pub const STRIP_PADDING: (f32, f32) = (0.0, 8.0);
pub const STRIP_BACKGROUND: &str = "var(--bg-panel)";
pub const STRIP_BORDER_BOTTOM: &str = "1px solid var(--border)";
/// The two dividers between the way back, the chips and the lock.
pub const DIVIDER_WIDTH: f32 = 1.0;
pub const DIVIDER_HEIGHT: f32 = 16.0;
pub const DIVIDER_BACKGROUND: &str = "var(--border)";
/// The scroller: `flex: 1`, sideways overflow with the vertical hidden.
pub const SCROLLER_CLASS: &str = "tabbar-scroll";
pub const SCROLLER_GAP: f32 = 6.0;

/// A chip: 24px tall, at most 200px wide, `0 9px` padding, a `12px` radius,
/// 11px text, and the accent border with a 600 weight while current.
pub const CHIP_MAX_WIDTH: f32 = 200.0;
pub const CHIP_HEIGHT: f32 = 24.0;
pub const CHIP_PADDING: (f32, f32) = (0.0, 9.0);
pub const CHIP_RADIUS: f32 = 12.0;
pub const CHIP_FONT_SIZE: f32 = 11.0;
pub const CHIP_FONT_WEIGHT_CURRENT: u32 = 600;
pub const CHIP_FONT_WEIGHT: u32 = 500;
pub const CHIP_GAP: f32 = 5.0;
pub const CHIP_BORDER_CURRENT: &str = "1px solid var(--accent)";
pub const CHIP_BORDER: &str = "1px solid var(--border)";
pub const CHIP_BACKGROUND_CURRENT: &str = "var(--bg-selected)";
pub const CHIP_ICON_COLOR_ACTIVE: &str = "var(--accent)";
pub const CHIP_ICON_COLOR: &str = "var(--text-dim)";
/// The lock toggle's own frame: 24 × 24 with a `6px` radius and a 14px icon.
pub const LOCK_SIZE: (f32, f32) = (24.0, 24.0);
pub const LOCK_RADIUS: f32 = 6.0;
pub const LOCK_ICON_SIZE: f32 = 14.0;

/// The way back's arrow: `M19 12H5M11 6l-6 6 6 6`.
pub const BACK_ARROW_PATH: &str = "M19 12H5M11 6l-6 6 6 6";
pub const BACK_ARROW_VIEW_BOX: [f32; 4] = [0.0, 0.0, 24.0, 24.0];
pub const BACK_ARROW_STROKE: f32 = 2.0;
/// The chips' and the way back's icons.
pub const STRIP_ICON_SIZE: f32 = 12.0;

/// The roving tab stop: the chip last focused when it is still on the strip
/// (the root, the lock or a member), else the current session.
pub fn tab_stop_id(
    focused_id: Option<&str>,
    root_id: &str,
    members: &[SessionInfo],
    selected_id: &str,
) -> String {
    match focused_id {
        Some(focused)
            if focused == root_id
                || focused == LOCK_FOCUS_KEY
                || members.iter().any(|session| session.id == focused) =>
        {
            focused.to_string()
        }
        _ => selected_id.to_string(),
    }
}

/// The arrow keys' next index, or None when the key moves nothing or there are
/// no chips.
pub fn arrow_target(key: &str, index: usize, chip_count: usize) -> Option<usize> {
    if index >= chip_count || chip_count == 0 {
        return None;
    }
    let last = chip_count - 1;
    match key {
        "ArrowRight" => Some((index + 1).min(last)),
        "ArrowLeft" => Some(index.saturating_sub(1)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

/// One chip as the strip draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripChip {
    pub id: String,
    pub label: String,
    pub title: String,
    pub current: bool,
    pub tab_stop: bool,
    /// The icon: a running spinner, else the agent kind's own.
    pub icon: ChipIcon,
    pub running: bool,
    pub class: &'static str,
    pub icon_color: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipIcon {
    Running,
    Kind(AgentKind),
    /// The way back: an arrow.
    Back,
}

/// The way back: the main agent's chip.
pub fn main_chip(
    root: &SessionInfo,
    selected_id: &str,
    running_ids: &dyn Fn(&str) -> bool,
    tab_stop: &str,
    t: &dyn Fn(&str) -> String,
) -> StripChip {
    let on_main = selected_id == root.id;
    let running = running_ids(&root.id);
    // On a member it reads as the way back; locked on the main agent, as the
    // agent shown.
    let icon = if running {
        ChipIcon::Running
    } else if on_main {
        ChipIcon::Kind(AgentKind::Main)
    } else {
        ChipIcon::Back
    };
    StripChip {
        id: root.id.clone(),
        label: t("agentSwitcher.main"),
        title: if on_main {
            t("agentSwitcher.main")
        } else {
            t("agentSwitcher.backToMain")
        },
        current: on_main,
        tab_stop: tab_stop == root.id,
        icon,
        running,
        class: chip_class(on_main),
        icon_color: if running || on_main {
            CHIP_ICON_COLOR_ACTIVE
        } else {
            CHIP_ICON_COLOR
        },
    }
}

/// A member's chip: a side chat's title or a subagent's, its kind word and —
/// while running — the running word in the tooltip.
pub fn member_chip(
    session: &SessionInfo,
    members: &[SessionInfo],
    selected_id: &str,
    running_ids: &dyn Fn(&str) -> bool,
    tab_stop: &str,
    t: &dyn Fn(&str) -> String,
) -> StripChip {
    let side = session.is_side();
    let relation = session.subagent_relation();
    let label = if side {
        side_chat_title(session, &t("agentSwitcher.sideChat"), members)
    } else {
        subagent_title(session)
    };
    let running = running_ids(&session.id);
    let kind = if side {
        t("agentSwitcher.sideChat")
    } else {
        relation
            .map(|(profile, _, _)| profile.to_string())
            .unwrap_or_else(|| t("agentSwitcher.subagent"))
    };
    let status_text = t("agentSwitcher.status.running");
    let title = [
        Some(label.clone()),
        Some(kind),
        running.then_some(status_text),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    let current = session.id == selected_id;
    StripChip {
        id: session.id.clone(),
        label,
        title,
        current,
        tab_stop: tab_stop == session.id,
        icon: if running {
            ChipIcon::Running
        } else {
            ChipIcon::Kind(if side {
                AgentKind::Side
            } else {
                AgentKind::Subagent
            })
        },
        running,
        class: chip_class(current),
        icon_color: if running || current {
            CHIP_ICON_COLOR_ACTIVE
        } else {
            CHIP_ICON_COLOR
        },
    }
}

/// The strip's accessible name and the lock's two titles.
pub fn strip_label(t: &dyn Fn(&str) -> String) -> String {
    t("agentSwitcher.strip")
}

pub fn lock_title(locked: bool, t: &dyn Fn(&str) -> String) -> String {
    if locked {
        t("agentSwitcher.unlockStrip")
    } else {
        t("agentSwitcher.lockStrip")
    }
}

pub fn lock_aria_label(t: &dyn Fn(&str) -> String) -> String {
    t("agentSwitcher.lockStrip")
}

/// The lock's tab index: 0 only while it holds the roving stop.
pub fn lock_tab_index(tab_stop: &str) -> i32 {
    if tab_stop == LOCK_FOCUS_KEY {
        0
    } else {
        -1
    }
}

/// A chip's tab index: 0 only on the roving stop.
pub fn chip_tab_index(tab_stop: bool) -> i32 {
    if tab_stop {
        0
    } else {
        -1
    }
}

/// `aria-current`: "true" while current, absent otherwise.
pub fn chip_aria_current(current: bool) -> Option<&'static str> {
    current.then_some("true")
}

/// The running status icon's size.
pub const RUNNING_ICON_SIZE: f32 = STATUS_ICON_SIZE;

/// The icon a chip draws, as a value a renderer switches on.
pub fn chip_status_icon(icon: ChipIcon) -> Option<StatusIcon> {
    match icon {
        ChipIcon::Running => Some(StatusIcon::Spinner),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::agent_session_panel::{SessionRelation, SubagentSessionStatus};

    fn en(key: &str) -> String {
        crate::lib::lib_i18n_messages_en::message(key)
            .map(|text| text.to_string())
            .unwrap_or_else(|| key.to_string())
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

    fn subagent(id: &str, description: &str) -> SessionInfo {
        SessionInfo {
            relation: Some(SessionRelation::Subagent {
                parent_session_id: "root".into(),
                profile: "researcher".into(),
                description: description.to_string(),
                status: SubagentSessionStatus::Completed,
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
    fn module_and_geometry_match_source() {
        assert_eq!(LOCK_FOCUS_KEY, "\u{0}lock");
        assert_eq!(STRIP_HEIGHT, 34.0);
        assert_eq!(STRIP_GAP, 6.0);
        assert_eq!(STRIP_PADDING, (0.0, 8.0));
        assert_eq!(DIVIDER_WIDTH, 1.0);
        assert_eq!(DIVIDER_HEIGHT, 16.0);
        assert_eq!(CHIP_MAX_WIDTH, 200.0);
        assert_eq!(CHIP_HEIGHT, 24.0);
        assert_eq!(CHIP_PADDING, (0.0, 9.0));
        assert_eq!(CHIP_RADIUS, 12.0);
        assert_eq!(CHIP_FONT_SIZE, 11.0);
        assert_eq!(CHIP_FONT_WEIGHT_CURRENT, 600);
        assert_eq!(CHIP_FONT_WEIGHT, 500);
        assert_eq!(CHIP_GAP, 5.0);
        assert_eq!(LOCK_SIZE, (24.0, 24.0));
        assert_eq!(LOCK_RADIUS, 6.0);
        assert_eq!(LOCK_ICON_SIZE, 14.0);
        assert_eq!(STRIP_ICON_SIZE, 12.0);
        assert_eq!(SCROLLER_CLASS, "tabbar-scroll");
        assert_eq!(BACK_ARROW_PATH, "M19 12H5M11 6l-6 6 6 6");
    }

    #[test]
    fn the_tab_stop_falls_back_to_the_current_chip() {
        let members = vec![subagent("s", "d")];
        assert_eq!(tab_stop_id(None, "root", &members, "s"), "s");
        assert_eq!(tab_stop_id(Some("root"), "root", &members, "s"), "root");
        assert_eq!(tab_stop_id(Some("s"), "root", &members, "root"), "s");
        assert_eq!(
            tab_stop_id(Some(LOCK_FOCUS_KEY), "root", &members, "s"),
            LOCK_FOCUS_KEY
        );
        // A chip that left the strip no longer holds the stop.
        assert_eq!(tab_stop_id(Some("gone"), "root", &members, "s"), "s");
    }

    #[test]
    fn arrow_keys_move_within_the_strip() {
        assert_eq!(arrow_target("ArrowRight", 0, 3), Some(1));
        assert_eq!(arrow_target("ArrowRight", 2, 3), Some(2));
        assert_eq!(arrow_target("ArrowLeft", 0, 3), Some(0));
        assert_eq!(arrow_target("ArrowLeft", 2, 3), Some(1));
        assert_eq!(arrow_target("Home", 2, 3), Some(0));
        assert_eq!(arrow_target("End", 0, 3), Some(2));
        assert_eq!(arrow_target("Enter", 0, 3), None);
        // No chip is focused: nothing moves.
        assert_eq!(arrow_target("ArrowRight", 3, 3), None);
        assert_eq!(arrow_target("ArrowRight", 0, 0), None);
    }

    #[test]
    fn the_way_back_reads_as_back_on_a_member() {
        let root = session("root");
        let chip = main_chip(&root, "s", &|_| false, "s", &en);
        assert_eq!(chip.label, en("agentSwitcher.main"));
        assert_eq!(chip.title, en("agentSwitcher.backToMain"));
        assert!(!chip.current);
        assert_eq!(chip.icon, ChipIcon::Back);
        assert_eq!(chip.icon_color, CHIP_ICON_COLOR);
        // On the main agent it is the agent shown.
        let chip = main_chip(&root, "root", &|_| false, "root", &en);
        assert!(chip.current);
        assert_eq!(chip.icon, ChipIcon::Kind(AgentKind::Main));
        assert_eq!(chip.icon_color, CHIP_ICON_COLOR_ACTIVE);
        assert_eq!(chip.title, en("agentSwitcher.main"));
        // Running wins over both.
        let chip = main_chip(&root, "root", &|id| id == "root", "root", &en);
        assert_eq!(chip.icon, ChipIcon::Running);
        assert!(chip.running);
    }

    #[test]
    fn a_member_chip_carries_its_kind() {
        let members = vec![subagent("s", "audit"), side("c")];
        let running = |id: &str| id == "s";
        let chip = member_chip(&members[0], &members, "s", &running, "s", &en);
        assert_eq!(chip.label, "audit");
        assert!(chip.current);
        assert!(chip.running);
        assert_eq!(chip.icon, ChipIcon::Running);
        // The title names the label, the profile and the running word.
        assert_eq!(
            chip.title,
            format!(
                "audit · researcher · {}",
                en("agentSwitcher.status.running")
            )
        );
        // A side chat reads its place and its own kind.
        let chip = member_chip(&members[1], &members, "s", &running, "s", &en);
        assert_eq!(chip.label, format!("{} 1", en("agentSwitcher.sideChat")));
        assert_eq!(chip.icon, ChipIcon::Kind(AgentKind::Side));
        assert!(chip.title.contains(&en("agentSwitcher.sideChat")));
        // Not running: no running word in the title.
        let idle = member_chip(&members[0], &members, "root", &|_| false, "root", &en);
        assert!(!idle.title.contains(&en("agentSwitcher.status.running")));
        assert_eq!(idle.icon, ChipIcon::Kind(AgentKind::Subagent));
    }

    #[test]
    fn the_lock_holds_the_roving_stop() {
        assert_eq!(lock_tab_index(LOCK_FOCUS_KEY), 0);
        assert_eq!(lock_tab_index("root"), -1);
        assert_eq!(chip_tab_index(true), 0);
        assert_eq!(chip_tab_index(false), -1);
        assert_eq!(lock_title(true, &en), en("agentSwitcher.unlockStrip"));
        assert_eq!(lock_title(false, &en), en("agentSwitcher.lockStrip"));
        assert_eq!(lock_aria_label(&en), en("agentSwitcher.lockStrip"));
        assert_eq!(strip_label(&en), en("agentSwitcher.strip"));
    }

    #[test]
    fn aria_current_is_only_set_while_current() {
        assert_eq!(chip_aria_current(true), Some("true"));
        assert_eq!(chip_aria_current(false), None);
    }

    #[test]
    fn a_running_chip_draws_the_spinner() {
        assert_eq!(
            chip_status_icon(ChipIcon::Running),
            Some(StatusIcon::Spinner)
        );
        assert_eq!(chip_status_icon(ChipIcon::Back), None);
        assert_eq!(chip_status_icon(ChipIcon::Kind(AgentKind::Main)), None);
    }
}
