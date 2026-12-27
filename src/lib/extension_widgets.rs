//! Translated from pi-web `lib/extension-widgets.ts`: the array of widget lines an
//! extension set with `ctx.ui.setWidget(key, lines)`, replaced in place by key.
//!
//! Done(interaction-depth): the widgets a factory returns are components the page renders
//! (`render(width)`); `lib/extension-ui-host.ts` keeps that state machine, and this
//! module only carries the plain lines.

pub const MODULE: &str = "lib/extension-widgets.ts";

/// `ExtensionWidgetItem["placement"]`: above the composer, or below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetPlacement {
    AboveEditor,
    BelowEditor,
}

impl WidgetPlacement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AboveEditor => "aboveEditor",
            Self::BelowEditor => "belowEditor",
        }
    }

    /// The default `setWidget` placement.
    pub fn default_placement() -> Self {
        Self::AboveEditor
    }
}

impl Default for WidgetPlacement {
    fn default() -> Self {
        Self::default_placement()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionWidgetItem {
    pub key: String,
    pub lines: Vec<String>,
    pub placement: WidgetPlacement,
}

/// `updateExtensionWidgets()`: `None` lines remove the widget, otherwise the widget is
/// replaced where it already sits or appended at the end.
pub fn update_extension_widgets(
    widgets: &[ExtensionWidgetItem],
    key: &str,
    lines: Option<Vec<String>>,
    placement: WidgetPlacement,
) -> Vec<ExtensionWidgetItem> {
    let Some(lines) = lines else {
        return widgets
            .iter()
            .filter(|widget| widget.key != key)
            .cloned()
            .collect();
    };
    let updated = ExtensionWidgetItem {
        key: key.to_string(),
        lines,
        placement,
    };
    let Some(index) = widgets.iter().position(|widget| widget.key == key) else {
        let mut next = widgets.to_vec();
        next.push(updated);
        return next;
    };
    widgets
        .iter()
        .enumerate()
        .map(|(at, widget)| if at == index { updated.clone() } else { widget.clone() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &str, line: &str, placement: WidgetPlacement) -> ExtensionWidgetItem {
        ExtensionWidgetItem {
            key: key.to_string(),
            lines: vec![line.to_string()],
            placement,
        }
    }

    #[test]
    fn the_placement_strings_match_the_source() {
        assert_eq!(WidgetPlacement::AboveEditor.as_str(), "aboveEditor");
        assert_eq!(WidgetPlacement::BelowEditor.as_str(), "belowEditor");
        assert_eq!(WidgetPlacement::default(), WidgetPlacement::AboveEditor);
    }

    #[test]
    fn a_new_key_is_appended() {
        let widgets = vec![item("a", "one", WidgetPlacement::AboveEditor)];
        let next = update_extension_widgets(
            &widgets,
            "b",
            Some(vec!["two".to_string()]),
            WidgetPlacement::BelowEditor,
        );
        assert_eq!(next.len(), 2);
        assert_eq!(next[1].key, "b");
        assert_eq!(next[1].placement, WidgetPlacement::BelowEditor);
    }

    #[test]
    fn an_existing_key_is_replaced_where_it_sits() {
        let widgets = vec![
            item("a", "one", WidgetPlacement::AboveEditor),
            item("b", "two", WidgetPlacement::AboveEditor),
        ];
        let next = update_extension_widgets(
            &widgets,
            "a",
            Some(vec!["uno".to_string(), "dos".to_string()]),
            WidgetPlacement::BelowEditor,
        );
        assert_eq!(next.len(), 2);
        assert_eq!(next[0].key, "a");
        assert_eq!(next[0].lines, vec!["uno".to_string(), "dos".to_string()]);
        assert_eq!(next[0].placement, WidgetPlacement::BelowEditor);
        assert_eq!(next[1].key, "b");
    }

    #[test]
    fn no_lines_remove_the_widget() {
        let widgets = vec![
            item("a", "one", WidgetPlacement::AboveEditor),
            item("b", "two", WidgetPlacement::AboveEditor),
        ];
        let next = update_extension_widgets(&widgets, "a", None, WidgetPlacement::AboveEditor);
        assert_eq!(next.len(), 1);
        assert_eq!(next[0].key, "b");
        // Removing a key that is not there changes nothing.
        assert_eq!(
            update_extension_widgets(&next, "zz", None, WidgetPlacement::AboveEditor),
            next
        );
    }
}


#[cfg(test)]
mod extension_widgets_depth_tests {
    use super::*;

    #[test]
    fn a_widget_keeps_its_order_and_placement_on_update() {
        let widgets = vec![ExtensionWidgetItem {
            key: "a".to_string(),
            lines: vec!["one".to_string()],
            placement: WidgetPlacement::AboveEditor,
        }];
        let next = update_extension_widgets(
            &widgets,
            "a",
            Some(vec!["updated".to_string()]),
            WidgetPlacement::BelowEditor,
        );
        assert_eq!(next.len(), 1);
        assert_eq!(next[0].lines, vec!["updated".to_string()]);
        assert_eq!(next[0].placement, WidgetPlacement::BelowEditor);
    }

    #[test]
    fn removing_preserves_other_widgets_in_order() {
        let widgets = vec![
            ExtensionWidgetItem {
                key: "a".to_string(),
                lines: vec!["1".to_string()],
                placement: WidgetPlacement::AboveEditor,
            },
            ExtensionWidgetItem {
                key: "b".to_string(),
                lines: vec!["2".to_string()],
                placement: WidgetPlacement::BelowEditor,
            },
        ];
        let next = update_extension_widgets(&widgets, "a", None, WidgetPlacement::AboveEditor);
        assert_eq!(next, vec![widgets[1].clone()]);
        let unchanged = update_extension_widgets(&widgets, "missing", None, WidgetPlacement::AboveEditor);
        assert_eq!(unchanged, widgets);
    }

    #[test]
    fn the_default_placement_is_above_the_editor() {
        assert_eq!(WidgetPlacement::default(), WidgetPlacement::AboveEditor);
        assert_eq!(WidgetPlacement::AboveEditor.as_str(), "aboveEditor");
    }
}
