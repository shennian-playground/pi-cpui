//! Translated from pi-web components/SidebarIcons.tsx.
//!
//! Small stroke icons for the session sidebar: rows, group headers, menus and
//! the files tab. One 24 grid, stroked with `currentColor`, so the parent's
//! color (muted, dim, accent, danger) decides how they look. Decorative by
//! default (`aria-hidden`); pass `label` when the icon is the only thing that
//! says what it means (the running spinner in a row's status slot).
//!
//! TODO(untranslated): the React components themselves (`<svg>`/`<path>`/
//! `<circle>` elements) — the Rust view layer draws from this table. Every
//! icon's geometry, default size, stroke width and accessible-name rule is
//! translated.

/// `size = 13`: the sidebar icons' default box.
pub const SIDEBAR_ICON_SIZE: f32 = 13.0;
/// `strokeWidth = 2`.
pub const SIDEBAR_ICON_STROKE: f32 = 2.0;
/// `MentionIcon`'s own default (`size = 11`).
pub const MENTION_ICON_SIZE: f32 = 11.0;
/// Both mention icons stroke at 2.2.
pub const MENTION_ICON_STROKE: f32 = 2.2;
/// `SpinnerIcon` strokes at 2.8.
pub const SPINNER_ICON_STROKE: f32 = 2.8;
/// The spinner's class; its rotation is `sidebar-spin` (app/sidebar-menu.css).
pub const SPINNER_CLASS: &str = "sidebar-spin";
/// Section headers pass this to `ChevronIcon`: at 12px a 1.5px line.
pub const SECTION_CHEVRON_STROKE: f32 = 3.0;
/// `viewBox="0 0 24 24"`.
pub const SIDEBAR_ICON_VIEWBOX: f32 = 24.0;
/// `MentionPathIcon`'s grid is 40 wide and 24 high.
pub const MENTION_PATH_VIEWBOX: (f32, f32) = (40.0, 24.0);
/// `MentionPathIcon`: `width={Math.round((size * 40) / 24)}`.
pub const MENTION_PATH_ASPECT: f32 = 40.0 / 24.0;

/// The `SidebarIcon` names, in the source's order.
pub fn sidebar_icon_names() -> &'static [&'static str] {
    &[
        "plus", "more", "archive", "restore", "pin", "pin-off", "chevron", "branch", "fork", "open-in-new-tab", "trash",
        "pencil", "dot", "dot-outline", "check", "close", "folder", "file", "folder-plus", "folder-open", "terminal",
        "clock", "search", "upload", "download", "copy", "refresh", "changes", "eye",
    ]
}

/// One drawing command of an icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IconShape {
    Path(&'static str),
    Rect { x: f32, y: f32, width: f32, height: f32, rx: f32, ry: Option<f32> },
    Circle { cx: f32, cy: f32, r: f32, filled: bool },
    Line { x1: f32, y1: f32, x2: f32, y2: f32 },
    /// `<polyline points="…">`, as written.
    Polyline(&'static str),
}

/// One icon: its name, geometry and stroke.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidebarIconSpec {
    pub name: &'static str,
    pub shapes: &'static [IconShape],
    /// `strokeWidth`, already resolved from the component's own default.
    pub stroke_width: f32,
}

const fn path(d: &'static str) -> IconShape {
    IconShape::Path(d)
}

const fn circle(cx: f32, cy: f32, r: f32) -> IconShape {
    IconShape::Circle { cx, cy, r, filled: false }
}

const fn filled_circle(cx: f32, cy: f32, r: f32) -> IconShape {
    IconShape::Circle { cx, cy, r, filled: true }
}

const fn line(x1: f32, y1: f32, x2: f32, y2: f32) -> IconShape {
    IconShape::Line { x1, y1, x2, y2 }
}

const fn rect(x: f32, y: f32, width: f32, height: f32, rx: f32) -> IconShape {
    IconShape::Rect { x, y, width, height, rx, ry: None }
}

/// Every icon's geometry, in `sidebar_icon_names()` order plus the mention,
/// path-mention and spinner icons.
pub const SIDEBAR_ICONS: [SidebarIconSpec; 29] = [
    SidebarIconSpec { name: "plus", shapes: &[path("M12 5v14M5 12h14")], stroke_width: SIDEBAR_ICON_STROKE },
    SidebarIconSpec {
        name: "more",
        shapes: &[filled_circle(5.0, 12.0, 1.4), filled_circle(12.0, 12.0, 1.4), filled_circle(19.0, 12.0, 1.4)],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "archive",
        shapes: &[
            rect(3.0, 4.0, 18.0, 5.0, 1.0),
            path("M5 9v9a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V9"),
            path("M10 13h4"),
        ],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "restore",
        shapes: &[path("M3 12a9 9 0 1 0 3-6.7L3 8"), path("M3 3v5h5")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "pin",
        shapes: &[
            path("M12 17v5"),
            path("M9 10.8a2 2 0 0 1-1.1 1.8l-1.8.9A2 2 0 0 0 5 15.2V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.8a2 2 0 0 0-1.1-1.8l-1.8-.9a2 2 0 0 1-1.1-1.8V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"),
        ],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "pin-off",
        shapes: &[
            path("M12 17v5"),
            path("M15 9.3V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8.5"),
            path("m2 2 20 20"),
            path("M9 9v1.8a2 2 0 0 1-1.1 1.8l-1.8.9A2 2 0 0 0 5 15.2V16a1 1 0 0 0 1 1h11"),
        ],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec { name: "chevron", shapes: &[path("m9 6 6 6-6 6")], stroke_width: SIDEBAR_ICON_STROKE },
    SidebarIconSpec {
        name: "branch",
        shapes: &[line(6.0, 3.0, 6.0, 15.0), circle(18.0, 6.0, 3.0), circle(6.0, 18.0, 3.0), path("M18 9a9 9 0 0 1-9 9")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "fork",
        shapes: &[
            circle(6.0, 5.0, 2.5),
            circle(18.0, 5.0, 2.5),
            circle(12.0, 19.0, 2.5),
            path("M6 7.5v1.5a3 3 0 0 0 3 3h6a3 3 0 0 0 3-3V7.5"),
            path("M12 12v4.5"),
        ],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "open-in-new-tab",
        shapes: &[path("M14 4h6v6"), path("M20 4 11 13"), path("M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "trash",
        shapes: &[
            path("M3 6h18"),
            path("M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"),
            path("M10 11v6M14 11v6"),
            path("M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"),
        ],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "pencil",
        shapes: &[path("M17 3a2.83 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec { name: "dot", shapes: &[filled_circle(12.0, 12.0, 4.5)], stroke_width: SIDEBAR_ICON_STROKE },
    SidebarIconSpec { name: "dot-outline", shapes: &[circle(12.0, 12.0, 4.5)], stroke_width: SIDEBAR_ICON_STROKE },
    SidebarIconSpec { name: "check", shapes: &[path("M20 6 9 17l-5-5")], stroke_width: SIDEBAR_ICON_STROKE },
    SidebarIconSpec { name: "close", shapes: &[path("M18 6 6 18M6 6l12 12")], stroke_width: SIDEBAR_ICON_STROKE },
    SidebarIconSpec {
        name: "folder",
        shapes: &[path("M3 8a2 2 0 0 1 2-2h3.4l1.9 1.9H19a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "file",
        shapes: &[path("M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8Z"), path("M14 3v5h5")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "folder-plus",
        shapes: &[
            path("M3 8a2 2 0 0 1 2-2h3.4l1.9 1.9H19a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"),
            path("M12 11v5M9.5 13.5h5"),
        ],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "folder-open",
        shapes: &[
            path("M21 12.5V9.9a2 2 0 0 0-2-2h-8.7L8.4 6H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h7"),
            path("M16 19h5m0 0v-5m0 5-6-6"),
        ],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "terminal",
        shapes: &[IconShape::Polyline("4 17 10 11 4 5"), line(12.0, 19.0, 20.0, 19.0)],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "clock",
        shapes: &[circle(12.0, 12.0, 9.0), path("M12 7v5l3 2")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "search",
        shapes: &[circle(11.0, 11.0, 7.0), path("m20 20-4-4")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "upload",
        shapes: &[path("M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"), path("m17 8-5-5-5 5"), path("M12 3v12")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "download",
        shapes: &[path("M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"), path("m7 10 5 5 5-5"), path("M12 15V3")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "copy",
        shapes: &[
            IconShape::Rect { x: 9.0, y: 9.0, width: 13.0, height: 13.0, rx: 2.0, ry: Some(2.0) },
            path("M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"),
        ],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "refresh",
        shapes: &[path("M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"), path("M3 3v5h5")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "changes",
        shapes: &[circle(12.0, 12.0, 3.0), path("M3 12h6M15 12h6")],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
    SidebarIconSpec {
        name: "eye",
        shapes: &[path("M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12Z"), circle(12.0, 12.0, 3.0)],
        stroke_width: SIDEBAR_ICON_STROKE,
    },
];

/// `MessageIcon`: the speech bubble, its own path.
pub const MESSAGE_ICON: SidebarIconSpec = SidebarIconSpec {
    name: "message",
    shapes: &[path("M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z")],
    stroke_width: SIDEBAR_ICON_STROKE,
};

/// `MentionIcon`: the `@` glyph, at 2.2 and 11px by default.
pub const MENTION_ICON: SidebarIconSpec = SidebarIconSpec {
    name: "mention",
    shapes: &[circle(12.0, 12.0, 4.0), path("M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8")],
    stroke_width: MENTION_ICON_STROKE,
};

/// `MentionPathIcon`: the `@` followed by two text lines, on a 40×24 grid.
pub const MENTION_PATH_SHAPES: [IconShape; 3] = [
    circle(12.0, 12.0, 4.0),
    path("M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8"),
    path("M28 9h10M28 15h7"),
];

/// `SpinnerIcon`: the running-agent spinner, which turns through
/// `sidebar-spin` (still under prefers-reduced-motion).
pub const SPINNER_ICON: SidebarIconSpec = SidebarIconSpec {
    name: "spinner",
    shapes: &[path("M21 12a9 9 0 1 1-3.8-7.4")],
    stroke_width: SPINNER_ICON_STROKE,
};

/// Look an icon up by name (including `message`, `mention`, `spinner`).
pub fn sidebar_icon(name: &str) -> Option<SidebarIconSpec> {
    if let Some(spec) = SIDEBAR_ICONS.iter().find(|spec| spec.name == name) {
        return Some(*spec);
    }
    match name {
        "message" => Some(MESSAGE_ICON),
        "mention" => Some(MENTION_ICON),
        "spinner" => Some(SPINNER_ICON),
        _ => None,
    }
}

/// How an icon is announced: a name makes it an image, otherwise it is
/// decoration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IconAccessibility {
    /// `role="img"` with the label.
    Image { role: &'static str, label: String },
    /// `aria-hidden="true"`.
    Decorative,
}

pub fn sidebar_icon_accessibility(label: Option<&str>) -> IconAccessibility {
    match label {
        Some(label) => IconAccessibility::Image { role: "img", label: label.to_string() },
        None => IconAccessibility::Decorative,
    }
}

/// A resolved icon render.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidebarIconRender {
    pub size: f32,
    pub stroke_width: f32,
    pub shapes: &'static [IconShape],
    pub viewbox: f32,
}

/// Resolve an icon's box and stroke: `size = 13` and `strokeWidth = 2` unless
/// the caller or the component says otherwise.
pub fn sidebar_icon_render(spec: &SidebarIconSpec, size: Option<f32>) -> SidebarIconRender {
    SidebarIconRender {
        size: size.unwrap_or(SIDEBAR_ICON_SIZE),
        stroke_width: spec.stroke_width,
        shapes: spec.shapes,
        viewbox: SIDEBAR_ICON_VIEWBOX,
    }
}

/// `MentionPathIcon`: `width={Math.round((size * 40) / 24)}`, height `size`.
pub fn mention_path_size(size: Option<f32>) -> (f32, f32) {
    let size = size.unwrap_or(SIDEBAR_ICON_SIZE);
    (((size * MENTION_PATH_ASPECT).round()), size)
}

/// `ChevronIcon`: the caller's stroke width, else 2; section headers pass 3.
pub fn chevron_stroke_width(stroke_width: Option<f32>) -> f32 {
    stroke_width.unwrap_or(SIDEBAR_ICON_STROKE)
}

/// `SpinnerIcon`'s class: `sidebar-spin` plus the caller's own.
pub fn spinner_class_name(extra: Option<&str>) -> String {
    match extra {
        Some(extra) if !extra.is_empty() => format!("{} {}", SPINNER_CLASS, extra),
        _ => SPINNER_CLASS.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_icons_matches_source() {
        assert_eq!(SIDEBAR_ICON_SIZE, 13.0);
        assert_eq!(SIDEBAR_ICON_STROKE, 2.0);
        assert_eq!(MENTION_ICON_SIZE, 11.0);
        assert_eq!(SIDEBAR_ICON_VIEWBOX, 24.0);
    }

    #[test]
    fn icon_rules_match_source() {
        assert_eq!(sidebar_icon_names().len(), 29);
        assert_eq!(sidebar_icon_names()[0], "plus");
        assert_eq!(SIDEBAR_ICONS.len(), 29);
    }

    #[test]
    fn every_named_icon_has_geometry() {
        for name in sidebar_icon_names() {
            let spec = sidebar_icon(name).unwrap_or_else(|| panic!("missing icon {}", name));
            assert!(!spec.shapes.is_empty(), "{} has no shapes", name);
        }
        assert_eq!(sidebar_icon("message").unwrap().shapes.len(), 1);
        assert_eq!(sidebar_icon("mention").unwrap().stroke_width, 2.2);
        assert_eq!(sidebar_icon("spinner").unwrap().stroke_width, 2.8);
        assert_eq!(sidebar_icon("nope"), None);
    }

    #[test]
    fn geometry_spot_checks() {
        let plus = sidebar_icon("plus").unwrap();
        assert_eq!(plus.shapes[0], IconShape::Path("M12 5v14M5 12h14"));
        let more = sidebar_icon("more").unwrap();
        assert_eq!(more.shapes.len(), 3);
        assert!(matches!(more.shapes[0], IconShape::Circle { filled: true, r: 1.4, .. }));
        let archive = sidebar_icon("archive").unwrap();
        assert_eq!(archive.shapes[0], IconShape::Rect { x: 3.0, y: 4.0, width: 18.0, height: 5.0, rx: 1.0, ry: None });
        let copy = sidebar_icon("copy").unwrap();
        assert_eq!(
            copy.shapes[0],
            IconShape::Rect { x: 9.0, y: 9.0, width: 13.0, height: 13.0, rx: 2.0, ry: Some(2.0) }
        );
        let terminal = sidebar_icon("terminal").unwrap();
        assert_eq!(terminal.shapes[0], IconShape::Polyline("4 17 10 11 4 5"));
        let branch = sidebar_icon("branch").unwrap();
        assert_eq!(branch.shapes[0], IconShape::Line { x1: 6.0, y1: 3.0, x2: 6.0, y2: 15.0 });
    }

    #[test]
    fn accessibility_follows_the_label() {
        assert_eq!(
            sidebar_icon_accessibility(Some("Running")),
            IconAccessibility::Image { role: "img", label: "Running".into() }
        );
        assert_eq!(sidebar_icon_accessibility(None), IconAccessibility::Decorative);
    }

    #[test]
    fn sizes_and_classes() {
        let render = sidebar_icon_render(&MESSAGE_ICON, None);
        assert_eq!(render.size, 13.0);
        assert_eq!(render.stroke_width, 2.0);
        assert_eq!(sidebar_icon_render(&SPINNER_ICON, Some(16.0)).size, 16.0);
        assert_eq!(mention_path_size(None), (22.0, 13.0));
        assert_eq!(mention_path_size(Some(20.0)), (33.0, 20.0));
        assert_eq!(chevron_stroke_width(None), 2.0);
        assert_eq!(chevron_stroke_width(Some(SECTION_CHEVRON_STROKE)), 3.0);
        assert_eq!(spinner_class_name(None), "sidebar-spin");
        assert_eq!(spinner_class_name(Some("row-status")), "sidebar-spin row-status");
    }
}
