//! Translated from pi-web components/SettingsSectionIcon.tsx (icon core).
//!
//! One icon per settings section; anything but the five named sections draws the
//! fallback glyph (a plug).

/// The component's name.
pub const SETTINGS_SECTION_ICON_COMPONENT: &str = "SettingsSectionIcon";

/// The svg's shared attributes.
pub const SETTINGS_SECTION_ICON_VIEW_BOX: &str = "0 0 24 24";
pub const SETTINGS_SECTION_ICON_STROKE: &str = "currentColor";
pub const SETTINGS_SECTION_ICON_CLASS: &str = "settings-section-icon";
pub const SETTINGS_SECTION_ICON_AGENT_CLASS: &str = "settings-section-icon is-agent";

/// The defaults: `size = 16, strokeWidth = 1.8`.
pub const SETTINGS_SECTION_ICON_SIZE: f64 = 16.0;
pub const SETTINGS_SECTION_ICON_STROKE_WIDTH: f64 = 1.8;

/// A section's icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSectionIcon {
    General,
    Models,
    Skills,
    Agents,
    Mcp,
    /// The fallback: every other section draws the plug.
    Fallback,
}

/// The section's icon, by its id.
pub fn settings_section_icon(section: &str) -> SettingsSectionIcon {
    match section {
        "general" => SettingsSectionIcon::General,
        "models" => SettingsSectionIcon::Models,
        "skills" => SettingsSectionIcon::Skills,
        "agents" => SettingsSectionIcon::Agents,
        "mcp" => SettingsSectionIcon::Mcp,
        _ => SettingsSectionIcon::Fallback,
    }
}

/// The icon's class: only the agents icon adds `is-agent`.
pub fn settings_section_icon_class(icon: SettingsSectionIcon) -> &'static str {
    if icon == SettingsSectionIcon::Agents {
        SETTINGS_SECTION_ICON_AGENT_CLASS
    } else {
        SETTINGS_SECTION_ICON_CLASS
    }
}

/// One drawn primitive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IconShape {
    Path(&'static str),
    Circle { cx: f64, cy: f64, r: f64 },
    Rect { x: f64, y: f64, width: f64, height: f64, rx: f64 },
}

/// The icon's shapes, in source order.
pub fn settings_section_icon_shapes(icon: SettingsSectionIcon) -> &'static [IconShape] {
    match icon {
        SettingsSectionIcon::General => &[
            IconShape::Path("M20 7h-9M14 17H5"),
            IconShape::Circle { cx: 7.0, cy: 7.0, r: 3.0 },
            IconShape::Circle { cx: 17.0, cy: 17.0, r: 3.0 },
        ],
        SettingsSectionIcon::Models => &[
            IconShape::Rect { x: 4.0, y: 4.0, width: 16.0, height: 16.0, rx: 2.0 },
            IconShape::Rect { x: 9.0, y: 9.0, width: 6.0, height: 6.0, rx: 0.0 },
            IconShape::Path("M9 1v3M15 1v3M9 20v3M15 20v3M20 9h3M20 15h3M1 9h3M1 15h3"),
        ],
        SettingsSectionIcon::Skills => &[
            IconShape::Path("m12 2-10 5 10 5 10-5-10-5Z"),
            IconShape::Path("m2 12 10 5 10-5M2 17l10 5 10-5"),
        ],
        SettingsSectionIcon::Agents => &[
            IconShape::Rect { x: 5.0, y: 7.0, width: 14.0, height: 11.0, rx: 2.0 },
            IconShape::Path("M9 11h.01M15 11h.01M9 15h6M12 7V4M10 4h4"),
        ],
        SettingsSectionIcon::Mcp => &[
            IconShape::Rect { x: 3.0, y: 3.0, width: 18.0, height: 7.0, rx: 2.0 },
            IconShape::Rect { x: 3.0, y: 14.0, width: 18.0, height: 7.0, rx: 2.0 },
            IconShape::Path("M7 6.5h.01M7 17.5h.01M11 6.5h6M11 17.5h6"),
        ],
        SettingsSectionIcon::Fallback => &[
            IconShape::Path("M9 7V2M15 7V2M6 13V8a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v5a6 6 0 0 1-12 0ZM12 19v3"),
        ],
    }
}

// TODO(untranslated): the JSX tree — React rendering is not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_section_icon_matches_source() {
        assert_eq!(SETTINGS_SECTION_ICON_COMPONENT, "SettingsSectionIcon");
        assert_eq!(SETTINGS_SECTION_ICON_VIEW_BOX, "0 0 24 24");
        assert_eq!(SETTINGS_SECTION_ICON_SIZE, 16.0);
        assert_eq!(SETTINGS_SECTION_ICON_STROKE_WIDTH, 1.8);
    }
    #[test]
    fn sections_map_to_icons() {
        assert_eq!(settings_section_icon("general"), SettingsSectionIcon::General);
        assert_eq!(settings_section_icon("models"), SettingsSectionIcon::Models);
        assert_eq!(settings_section_icon("skills"), SettingsSectionIcon::Skills);
        assert_eq!(settings_section_icon("agents"), SettingsSectionIcon::Agents);
        assert_eq!(settings_section_icon("mcp"), SettingsSectionIcon::Mcp);
        assert_eq!(settings_section_icon("appearance"), SettingsSectionIcon::Fallback);
        assert_eq!(settings_section_icon(""), SettingsSectionIcon::Fallback);
    }
    #[test]
    fn classes_and_shapes() {
        assert_eq!(
            settings_section_icon_class(SettingsSectionIcon::Agents),
            "settings-section-icon is-agent"
        );
        assert_eq!(
            settings_section_icon_class(SettingsSectionIcon::General),
            "settings-section-icon"
        );
        assert_eq!(settings_section_icon_shapes(SettingsSectionIcon::General).len(), 3);
        assert_eq!(settings_section_icon_shapes(SettingsSectionIcon::Models).len(), 3);
        assert_eq!(settings_section_icon_shapes(SettingsSectionIcon::Skills).len(), 2);
        assert_eq!(settings_section_icon_shapes(SettingsSectionIcon::Agents).len(), 2);
        assert_eq!(settings_section_icon_shapes(SettingsSectionIcon::Mcp).len(), 3);
        assert_eq!(settings_section_icon_shapes(SettingsSectionIcon::Fallback).len(), 1);
    }
}
