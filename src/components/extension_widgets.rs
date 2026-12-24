//! Translated from pi-web components/ExtensionWidgets.tsx, function by
//! function: `DEFAULT_EXPANDED_WIDGET_LINES`, `WIDGET_UPDATE_IDLE_MS`,
//! `formatExtensionWidgetContent`, `snapshotExtensionWidgetContents`,
//! `getUpdatedExtensionWidgetKeys`, `getDefaultExpandedWidgetKey`,
//! `getNextExpandedWidgetKey`, and the `useEffect` body's update bookkeeping
//! (which keys are updating, which timers clear them).
//!
//! TODO(untranslated): `ExtensionWidgets`' React tree (`useId`, the `<section>`
//! / `<pre>` / `<button>` bodies, the placement triangle's `path`) — the state
//! machine it drives is `ExtensionWidgetsState` below; the elements need a
//! renderer.

pub const MODULE: &str = "components/ExtensionWidgets.tsx";
pub const EXTENSION_WIDGETS_COMPONENT: &str = "ExtensionWidgets";

pub const DEFAULT_EXPANDED_WIDGET_LINES: usize = 3;
pub const WIDGET_UPDATE_IDLE_MS: u64 = 1100;

/// pi-web `lib/types.ts` `ExtensionWidgetItem`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionWidgetItem {
    pub key: String,
    pub lines: Vec<String>,
    /// "aboveEditor" | "belowEditor"
    pub placement: &'static str,
}

pub fn format_extension_widget_content(lines: &[String]) -> String {
    lines.join("\n")
}

/// A copy of every widget's lines, by key.
pub fn snapshot_extension_widget_contents(
    widgets: &[ExtensionWidgetItem],
) -> Vec<(String, Vec<String>)> {
    widgets
        .iter()
        .map(|widget| (widget.key.clone(), widget.lines.clone()))
        .collect()
}

/// The keys whose lines changed, appeared or changed length. A key the previous
/// snapshot lacked is not "updated" (there is nothing to flash), but a key whose
/// line count differs is.
pub fn get_updated_extension_widget_keys(
    previous: Option<&[(String, Vec<String>)]>,
    next: &[(String, Vec<String>)],
) -> Vec<String> {
    let Some(previous) = previous else {
        return Vec::new();
    };
    next.iter()
        .filter_map(|(key, lines)| {
            let previous_lines = previous
                .iter()
                .find(|(held, _)| held == key)
                .map(|(_, lines)| lines);
            let previous_lines = match previous_lines {
                None => return None,
                Some(previous_lines) => previous_lines,
            };
            if previous_lines.len() != lines.len() {
                return Some(key.clone());
            }
            lines
                .iter()
                .zip(previous_lines)
                .any(|(line, previous)| line != previous)
                .then(|| key.clone())
        })
        .collect()
}

/// The widget expanded on mount: the first with more than one line and no more
/// than `DEFAULT_EXPANDED_WIDGET_LINES` of them.
pub fn get_default_expanded_widget_key(widgets: &[ExtensionWidgetItem]) -> Option<String> {
    widgets
        .iter()
        .find(|widget| {
            let line_count = widget.lines.len();
            line_count > 1 && line_count <= DEFAULT_EXPANDED_WIDGET_LINES
        })
        .map(|widget| widget.key.clone())
}

/// A click on the expanded widget's trigger collapses it; any other expands it.
pub fn get_next_expanded_widget_key(
    current_key: Option<&str>,
    requested_key: &str,
) -> Option<String> {
    if current_key == Some(requested_key) {
        None
    } else {
        Some(requested_key.to_string())
    }
}

/// What a trigger shows and how it behaves.
#[derive(Clone, Debug, PartialEq)]
pub struct ExtensionWidgetTrigger {
    pub key: String,
    /// A widget with lines can expand; one without is a plain row.
    pub expandable: bool,
    pub expanded: bool,
    pub updating: bool,
    /// `chat.extensionWidgetLine` / `chat.extensionWidgetLines`.
    pub line_count_key: &'static str,
    pub line_count: usize,
    /// `chat.extensionWidgetBelow` / `chat.extensionWidgetAbove`.
    pub placement_key: &'static str,
    /// The arrow's `data-direction`.
    pub direction: &'static str,
    /// The triangle's `path`, empty for an upward one's mirror... see below.
    pub placement_path: &'static str,
    pub trigger_id: String,
    pub panel_id: String,
    /// The label an expanding trigger's `title` carries: `i18n.collapse` /
    /// `i18n.expand`.
    pub toggle_key: Option<&'static str>,
}

pub fn widget_trigger(
    widget: &ExtensionWidgetItem,
    index: usize,
    expanded_key: Option<&str>,
    updating: bool,
    id_prefix: &str,
) -> ExtensionWidgetTrigger {
    let expandable = !widget.lines.is_empty();
    let expanded = expandable && Some(widget.key.as_str()) == expanded_key;
    let line_count = widget.lines.len();
    let below = widget.placement == "belowEditor";
    ExtensionWidgetTrigger {
        key: widget.key.clone(),
        expandable,
        expanded,
        updating,
        line_count_key: if line_count == 1 {
            "chat.extensionWidgetLine"
        } else {
            "chat.extensionWidgetLines"
        },
        line_count,
        placement_key: if below {
            "chat.extensionWidgetBelow"
        } else {
            "chat.extensionWidgetAbove"
        },
        direction: if below { "down" } else { "up" },
        // `M0 0h8L4 6z` points down; `M4 0l4 6H0z` points up.
        placement_path: if below { "M0 0h8L4 6z" } else { "M4 0l4 6H0z" },
        trigger_id: format!("{id_prefix}-trigger-{index}"),
        panel_id: format!("{id_prefix}-panel-{index}"),
        toggle_key: expandable.then_some(if expanded {
            "i18n.collapse"
        } else {
            "i18n.expand"
        }),
    }
}

/// The trigger's `aria-label`: "{placement}: {key}, {line count}".
pub fn widget_trigger_label(
    trigger: &ExtensionWidgetTrigger,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    let line_count = t(
        trigger.line_count_key,
        &[("count", &trigger.line_count.to_string())],
    );
    format!(
        "{}: {}, {}",
        t(trigger.placement_key, &[]),
        trigger.key,
        line_count
    )
}

/// The trigger's `title`: "{key} - {placement}", and the toggle word on an
/// expandable one.
pub fn widget_trigger_title(
    trigger: &ExtensionWidgetTrigger,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    let placement = t(trigger.placement_key, &[]);
    match trigger.toggle_key {
        Some(toggle) => format!("{} - {} - {}", trigger.key, placement, t(toggle, &[])),
        None => format!("{} - {}", trigger.key, placement),
    }
}

/// The panel's content: the expanded widget's lines joined.
pub fn expanded_widget_content(
    widgets: &[ExtensionWidgetItem],
    expanded_key: Option<&str>,
) -> Option<String> {
    let expanded = widgets
        .iter()
        .find(|widget| Some(widget.key.as_str()) == expanded_key && !widget.lines.is_empty())?;
    Some(format_extension_widget_content(&expanded.lines))
}

/// The component's state machine: the previous snapshot, the keys still
/// updating (and the timers that will clear them), and the expanded key.
#[derive(Clone, Debug, Default)]
pub struct ExtensionWidgetsState {
    previous: Option<Vec<(String, Vec<String>)>>,
    updating: Vec<String>,
    expanded_key: Option<String>,
}

impl ExtensionWidgetsState {
    /// The mount: the default expanded widget, nothing updating, no snapshot yet.
    pub fn mount(widgets: &[ExtensionWidgetItem]) -> Self {
        Self {
            previous: None,
            updating: Vec::new(),
            expanded_key: get_default_expanded_widget_key(widgets),
        }
    }

    pub fn expanded_key(&self) -> Option<&str> {
        self.expanded_key.as_deref()
    }

    pub fn updating_keys(&self) -> &[String] {
        &self.updating
    }

    /// The `useEffect` on `widgets`: snapshot, diff, drop the keys that left,
    /// add the changed ones, and return the keys whose clear timer is to be
    /// started (`WIDGET_UPDATE_IDLE_MS`).
    pub fn widgets_changed(&mut self, widgets: &[ExtensionWidgetItem]) -> Vec<String> {
        let next_contents = snapshot_extension_widget_contents(widgets);
        let updated_keys =
            get_updated_extension_widget_keys(self.previous.as_deref(), &next_contents);
        self.previous = Some(next_contents.clone());

        // A widget that left takes its timer and its "updating" mark with it.
        self.updating
            .retain(|key| next_contents.iter().any(|(held, _)| held == key));
        for key in &updated_keys {
            if !self.updating.contains(key) {
                self.updating.push(key.clone());
            }
        }
        updated_keys
    }

    /// A clear timer firing: the key stops updating.
    pub fn update_idle(&mut self, key: &str) {
        self.updating.retain(|held| held != key);
    }

    /// The unmount: every timer is cleared.
    pub fn unmount(&mut self) {
        self.updating.clear();
    }

    /// `toggleWidget`: the clicked widget's key.
    pub fn toggle(&mut self, key: &str) {
        self.expanded_key = get_next_expanded_widget_key(self.expanded_key.as_deref(), key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn widget(key: &str, lines: &[&str], placement: &'static str) -> ExtensionWidgetItem {
        ExtensionWidgetItem {
            key: key.to_string(),
            lines: lines.iter().map(|line| line.to_string()).collect(),
            placement,
        }
    }

    fn en(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

    #[test]
    fn module_and_timings_match_source() {
        assert_eq!(EXTENSION_WIDGETS_COMPONENT, "ExtensionWidgets");
        assert_eq!(DEFAULT_EXPANDED_WIDGET_LINES, 3);
        assert_eq!(WIDGET_UPDATE_IDLE_MS, 1100);
    }

    #[test]
    fn content_is_the_lines_joined() {
        assert_eq!(
            format_extension_widget_content(&["a".into(), "b".into()]),
            "a\nb"
        );
        assert_eq!(format_extension_widget_content(&[]), "");
    }

    #[test]
    fn the_snapshot_copies_the_lines() {
        let widgets = vec![widget("a", &["x"], "aboveEditor")];
        let snapshot = snapshot_extension_widget_contents(&widgets);
        assert_eq!(snapshot, vec![("a".to_string(), vec!["x".to_string()])]);
    }

    #[test]
    fn updates_need_a_previous_snapshot() {
        let next = vec![("a".to_string(), vec!["x".to_string()])];
        assert!(get_updated_extension_widget_keys(None, &next).is_empty());
    }

    #[test]
    fn a_changed_line_or_count_is_an_update() {
        let previous = vec![
            ("a".to_string(), vec!["x".to_string()]),
            ("b".to_string(), vec!["y".to_string()]),
            ("c".to_string(), vec!["z".to_string()]),
        ];
        let next = vec![
            ("a".to_string(), vec!["x".to_string()]),
            ("b".to_string(), vec!["y2".to_string()]),
            ("c".to_string(), vec!["z".to_string(), "w".to_string()]),
            ("d".to_string(), vec!["new".to_string()]),
        ];
        // Unchanged: not a key. A new widget: not a key (nothing to compare).
        assert_eq!(
            get_updated_extension_widget_keys(Some(&previous), &next),
            vec!["b", "c"]
        );
    }

    #[test]
    fn the_default_expansion_is_short_and_multi_line() {
        let widgets = vec![
            widget("one", &["a"], "aboveEditor"),
            widget("empty", &[], "aboveEditor"),
            widget("four", &["a", "b", "c", "d"], "aboveEditor"),
            widget("two", &["a", "b"], "belowEditor"),
        ];
        assert_eq!(
            get_default_expanded_widget_key(&widgets).as_deref(),
            Some("two")
        );
        assert_eq!(get_default_expanded_widget_key(&[]), None);
    }

    #[test]
    fn a_second_click_collapses() {
        assert_eq!(
            get_next_expanded_widget_key(None, "a").as_deref(),
            Some("a")
        );
        assert_eq!(get_next_expanded_widget_key(Some("a"), "a"), None);
        assert_eq!(
            get_next_expanded_widget_key(Some("a"), "b").as_deref(),
            Some("b")
        );
    }

    #[test]
    fn a_trigger_reads_its_widget() {
        let widgets = vec![
            widget("one", &["a"], "belowEditor"),
            widget("none", &[], "aboveEditor"),
        ];
        let one = widget_trigger(&widgets[0], 0, Some("one"), true, "p");
        assert!(one.expandable);
        assert!(one.expanded);
        assert!(one.updating);
        assert_eq!(one.line_count_key, "chat.extensionWidgetLine");
        assert_eq!(one.placement_key, "chat.extensionWidgetBelow");
        assert_eq!(one.direction, "down");
        assert_eq!(one.placement_path, "M0 0h8L4 6z");
        assert_eq!(one.trigger_id, "p-trigger-0");
        assert_eq!(one.panel_id, "p-panel-0");
        assert_eq!(one.toggle_key, Some("i18n.collapse"));

        let none = widget_trigger(&widgets[1], 1, Some("one"), false, "p");
        assert!(!none.expandable);
        assert!(!none.expanded);
        assert_eq!(none.direction, "up");
        assert_eq!(none.placement_path, "M4 0l4 6H0z");
        assert_eq!(none.toggle_key, None);
    }

    #[test]
    fn labels_and_titles_match_source() {
        let trigger = widget_trigger(
            &widget("ctx", &["a", "b"], "belowEditor"),
            0,
            None,
            false,
            "p",
        );
        let label = widget_trigger_label(&trigger, &en);
        assert_eq!(
            label,
            format!(
                "{}: ctx, {}",
                en("chat.extensionWidgetBelow", &[]),
                en("chat.extensionWidgetLines", &[("count", "2")])
            )
        );
        assert!(label.contains("ctx"));
        assert!(label.contains('2'));
        let title = widget_trigger_title(&trigger, &en);
        assert!(title.contains("ctx"));
        assert!(title.contains(&en("i18n.expand", &[])));
        // A widget without lines has no toggle word in its title.
        let plain = widget_trigger(&widget("ctx", &[], "aboveEditor"), 0, None, false, "p");
        assert!(!widget_trigger_title(&plain, &en).contains(&en("i18n.expand", &[])));
    }

    #[test]
    fn only_a_widget_with_lines_expands() {
        let widgets = vec![
            widget("empty", &[], "aboveEditor"),
            widget("full", &["a", "b"], "aboveEditor"),
        ];
        assert_eq!(expanded_widget_content(&widgets, Some("empty")), None);
        assert_eq!(
            expanded_widget_content(&widgets, Some("full")).as_deref(),
            Some("a\nb")
        );
        assert_eq!(expanded_widget_content(&widgets, Some("missing")), None);
        assert_eq!(expanded_widget_content(&widgets, None), None);
    }

    #[test]
    fn the_state_machine_tracks_updates() {
        let widgets = vec![widget("a", &["x"], "aboveEditor")];
        let mut state = ExtensionWidgetsState::mount(&widgets);
        // No previous snapshot: nothing flashes.
        assert!(state.widgets_changed(&widgets).is_empty());
        assert!(state.updating_keys().is_empty());

        let changed = vec![widget("a", &["y"], "aboveEditor")];
        assert_eq!(state.widgets_changed(&changed), vec!["a"]);
        assert_eq!(state.updating_keys(), ["a"]);
        state.update_idle("a");
        assert!(state.updating_keys().is_empty());

        // A widget that leaves stops updating.
        let two = vec![
            widget("a", &["y"], "aboveEditor"),
            widget("b", &["z"], "aboveEditor"),
        ];
        state.widgets_changed(&two);
        let three = vec![
            widget("a", &["y"], "aboveEditor"),
            widget("b", &["z2"], "aboveEditor"),
        ];
        assert_eq!(state.widgets_changed(&three), vec!["b"]);
        let left = vec![widget("a", &["y"], "aboveEditor")];
        state.widgets_changed(&left);
        assert!(state.updating_keys().is_empty());
    }

    #[test]
    fn the_state_machine_toggles_and_clears() {
        let widgets = vec![widget("a", &["x", "y"], "aboveEditor")];
        let mut state = ExtensionWidgetsState::mount(&widgets);
        assert_eq!(state.expanded_key(), Some("a"));
        state.toggle("a");
        assert_eq!(state.expanded_key(), None);
        state.toggle("a");
        assert_eq!(state.expanded_key(), Some("a"));
        state.widgets_changed(&widgets);
        state.widgets_changed(&[widget("a", &["x", "z"], "aboveEditor")]);
        assert_eq!(state.updating_keys(), ["a"]);
        state.unmount();
        assert!(state.updating_keys().is_empty());
    }
}
