//! Web SVG icons redrawn with CPUI's canvas painter, using the exact paths,
//! stroke widths, caps and joins from pi-web components (AppShell.tsx,
//! SidebarIcons.tsx, ChatInput.tsx, ModelSelector.tsx).
//!
//! CPUI's built-in icon glyphs are close in bounding box but differ in shape
//! (panel toggle divider side, chip proportions, eye curvature, volume arcs).
//! These draw the source geometry instead.

use cpui::{Bitmap, Color, FillRule, LineCap, LineJoin, Painter, Path, Rect, Response, StrokeStyle, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebIcon {
    // AppShell (24 grid, stroke 2 unless noted)
    PanelLeft,
    PanelRight,
    Menu,
    History,
    Edit,
    Agents,
    System,
    Attach,
    Shrink,
    ExpandPanel,
    RestorePanel,
    Volume,
    VolumeOff,
    // ModelSelector / SidebarIcons (24 grid, stroke 2)
    Chip,
    Plus,
    ChevronRight,
    Folder,
    FolderPlus,
    FolderOpen,
    Branch,
    Archive,
    Restore,
    Terminal,
    Upload,
    Eye,
    Changes,
    Search,
    Clock,
    Refresh,
    Lightbulb,
    Debug,
    Wrench,
    Tools,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    External,
    MoreDots,
    MinimapList,
    CloseX,
    Check,
    Warning,
    Copy,
    Spinner,
    StatUp,
    StatDown,
    File,
    Models,
    Skills,
    Settings,
    Mcp,
    Plugins,
    Cloudflare,
    User,
    MessagePlus,
    AgentSide,
    Bot,
    Trash,
    Lock,
    Unlock,
    // SelectorRow StarIcon (24 grid, stroke 2)
    Star,
    /// GetStarted starter card sparkle (24 grid, stroke 1.7, two paths).
    Sparkle,
    StarFilled,
    // ChatInput run buttons
    ArrowRight,
    ArrowUp,
    StopSquare,
    // FileViewer toolbar (24 grid, stroke 2 / 2.2)
    FileEdit,
    Wrap,
    Mention,
    Download,
    // ChatInput send (14 grid, stroke 2)
    Send,
    // AppShell stats (10 grid, stroke 1.2)
    ArrowUp10,
    ArrowDown10,
    Cache10,
    Context10,
}

impl WebIcon {
    fn viewbox(self) -> f32 {
        match self {
            WebIcon::Send => 14.0,
            WebIcon::ArrowUp10
            | WebIcon::ArrowDown10
            | WebIcon::Cache10
            | WebIcon::Context10 => 10.0,
            _ => 24.0,
        }
    }
}

fn stroke(width: f32) -> StrokeStyle<'static> {
    StrokeStyle::new(width).cap(LineCap::Round).join(LineJoin::Round)
}

fn line(p: &mut Painter<'_>, k: f32, sw: f32, color: Color, a: (f32, f32), b: (f32, f32)) {
    let mut path = Path::new();
    path.move_to(a.0 * k, a.1 * k).line_to(b.0 * k, b.1 * k);
    p.stroke_path(&path, stroke(sw * k), color);
}

fn poly(p: &mut Painter<'_>, k: f32, sw: f32, color: Color, pts: &[(f32, f32)], close: bool) {
    let mut path = Path::new();
    if let Some((x, y)) = pts.first() {
        path.move_to(x * k, y * k);
        for (x, y) in &pts[1..] {
            path.line_to(x * k, y * k);
        }
        if close {
            path.close();
        }
    }
    p.stroke_path(&path, stroke(sw * k), color);
}

/// Stroke an SVG path string from pi-web at scale `k` and stroke `sw`.
fn svg(p: &mut Painter<'_>, k: f32, sw: f32, color: Color, d: &str) {
    let path = crate::svg_path::parse_scaled(d, k);
    p.stroke_path(&path, stroke(sw * k), color);
}

fn circle(p: &mut Painter<'_>, k: f32, sw: f32, color: Color, cx: f32, cy: f32, r: f32) {
    p.circle((cx * k, cy * k), r * k, sw * k, color);
}

fn rrect(p: &mut Painter<'_>, k: f32, sw: f32, color: Color, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let mut path = Path::new();
    path.rounded_rect(Rect::new(x * k, y * k, w * k, h * k), r * k);
    p.stroke_path(&path, stroke(sw * k), color);
}

fn paint(p: &mut Painter<'_>, icon: WebIcon, k: f32, color: Color) {
    paint_scaled(p, icon, k, color, 1.0)
}

fn paint_scaled(p: &mut Painter<'_>, icon: WebIcon, k: f32, color: Color, sw_scale: f32) {
    let S: f32 = 2.0 * sw_scale;
    match icon {
        WebIcon::PanelLeft => {
            rrect(p, k, S, color, 3.0, 3.0, 18.0, 18.0, 2.0);
            line(p, k, S, color, (9.0, 3.0), (9.0, 21.0));
        }
        WebIcon::PanelRight => {
            rrect(p, k, S, color, 3.0, 3.0, 18.0, 18.0, 2.0);
            line(p, k, S, color, (15.0, 3.0), (15.0, 21.0));
        }
        WebIcon::Menu => {
            for y in [6.0, 12.0, 18.0] {
                line(p, k, S, color, (3.0, y), (21.0, y));
            }
        }
        WebIcon::MinimapList => {
            // AppShell.tsx renderMinimapToggle: three filled r=1 dots at
            // x=4, y=7/12/17 and path M8 7h12M8 12h12M8 17h12.
            for cy in [7.0, 12.0, 17.0] {
                p.rounded(Rect::new(3.0 * k, (cy - 1.0) * k, 2.0 * k, 2.0 * k), 1.0 * k, color);
            }
            svg(p, k, S, color, "M8 7h12M8 12h12M8 17h12");
        }
        WebIcon::CloseX => {
            // SidebarIcons CloseIcon.
            svg(p, k, S, color, "M18 6 6 18M6 6l12 12");
        }
        WebIcon::History => {
            // AppShell.tsx:2214-2216 (also SidebarIcons restore).
            svg(p, k, S, color, "M3 12a9 9 0 1 0 3-6.7L3 8");
            svg(p, k, S, color, "M3 3v5h5");
            svg(p, k, S, color, "M12 7v5l3 2");
        }
        WebIcon::Edit => {
            // m15 4 5 5L7 22l-5-5Z / m14 5 5 5 / M6 4V2M5 3H3M19 19v3M17.5 20.5h3
            poly(p, k, S, color, &[(15.0, 4.0), (20.0, 9.0), (7.0, 22.0), (2.0, 17.0)], true);
            line(p, k, S, color, (14.0, 5.0), (19.0, 10.0));
            line(p, k, S, color, (6.0, 4.0), (6.0, 2.0));
            line(p, k, S, color, (5.0, 3.0), (3.0, 3.0));
            line(p, k, S, color, (19.0, 19.0), (19.0, 22.0));
            line(p, k, S, color, (17.5, 20.5), (20.5, 20.5));
        }
        WebIcon::Agents => {
            // strokeWidth 1.9: rect 5 7 14 11 rx2 + dots + mouth + antenna
            let sw = 1.9;
            rrect(p, k, sw, color, 5.0, 7.0, 14.0, 11.0, 2.0);
            line(p, k, sw, color, (9.0, 11.0), (9.05, 11.0));
            line(p, k, sw, color, (15.0, 11.0), (15.05, 11.0));
            line(p, k, sw, color, (9.0, 15.0), (15.0, 15.0));
            line(p, k, sw, color, (12.0, 7.0), (12.0, 4.0));
            line(p, k, sw, color, (10.0, 4.0), (14.0, 4.0));
        }
        WebIcon::System => {
            // FileText: M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0
            // 2-2V8z + polyline 14 2 14 8 20 8 + two text lines.
            let mut path = Path::new();
            path.move_to(14.0 * k, 2.0 * k)
                .line_to(6.0 * k, 2.0 * k)
                .quad_to(4.0 * k, 2.0 * k, 4.0 * k, 4.0 * k)
                .line_to(4.0 * k, 20.0 * k)
                .quad_to(4.0 * k, 22.0 * k, 6.0 * k, 22.0 * k)
                .line_to(18.0 * k, 22.0 * k)
                .quad_to(20.0 * k, 22.0 * k, 20.0 * k, 20.0 * k)
                .line_to(20.0 * k, 8.0 * k)
                .close();
            p.stroke_path(&path, stroke(S * k), color);
            poly(p, k, S, color, &[(14.0, 2.0), (14.0, 8.0), (20.0, 8.0)], false);
            line(p, k, S, color, (8.0, 13.0), (16.0, 13.0));
            line(p, k, S, color, (8.0, 17.0), (13.0, 17.0));
        }
        WebIcon::Attach => {
            // Image svg: strokeWidth 1.8, rect 3 3 18 18 rx2, circle 8.5 8.5
            // r1.5, polyline 21 15 16 10 5 21.
            let sw = 1.8;
            rrect(p, k, sw, color, 3.0, 3.0, 18.0, 18.0, 2.0);
            circle(p, k, sw, color, 8.5, 8.5, 1.5);
            poly(p, k, sw, color, &[(21.0, 15.0), (16.0, 10.0), (5.0, 21.0)], false);
        }
        WebIcon::Shrink => {
            // ChatInput.tsx:3116 compact-context button.
            poly(p, k, S, color, &[(4.0, 14.0), (10.0, 14.0), (10.0, 20.0)], false);
            poly(p, k, S, color, &[(20.0, 10.0), (14.0, 10.0), (14.0, 4.0)], false);
            line(p, k, S, color, (10.0, 14.0), (3.0, 21.0));
            line(p, k, S, color, (21.0, 3.0), (14.0, 10.0));
        }
        WebIcon::ExpandPanel => {
            // AppShell right-panel header expand (strokeWidth 1.7 via draw_sw).
            svg(p, k, S, color,
                "M8 3H3v5m13-5h5v5M3 16v5h5m13-5v5h-5M3 3l6 6m12-6-6 6M3 21l6-6m12 6-6-6");
        }
        WebIcon::RestorePanel => {
            // AppShell right-panel header restore width.
            svg(p, k, S, color,
                "M9 3v6H3m12-6v6h6M9 21v-6H3m12 6v-6h6M3 3l6 6m12-6-6 6M3 21l6-6m12 6-6-6");
        }
        WebIcon::Volume => {
            poly(
                p,
                k,
                S,
                color,
                &[(11.0, 5.0), (6.0, 9.0), (2.0, 9.0), (2.0, 15.0), (6.0, 15.0), (11.0, 19.0)],
                true,
            );
            let mut path = Path::new();
            path.arc((12.0 * k, 12.0 * k), 5.0 * k, -std::f32::consts::FRAC_PI_4, std::f32::consts::FRAC_PI_4);
            path.arc((12.0 * k, 12.0 * k), 10.0 * k, -std::f32::consts::FRAC_PI_4, std::f32::consts::FRAC_PI_4);
            p.stroke_path(&path, stroke(S * k), color);
        }
        WebIcon::VolumeOff => {
            poly(
                p,
                k,
                S,
                color,
                &[(11.0, 5.0), (6.0, 9.0), (2.0, 9.0), (2.0, 15.0), (6.0, 15.0), (11.0, 19.0)],
                true,
            );
            line(p, k, S, color, (23.0, 9.0), (17.0, 15.0));
            line(p, k, S, color, (17.0, 9.0), (23.0, 15.0));
        }
        WebIcon::Chip => {
            // ModelSelector.tsx:291 (11x11): rect 4 4 16 16 rx2 + rect 9 9 6 6
            // + 8 pin lines.
            rrect(p, k, S, color, 4.0, 4.0, 16.0, 16.0, 2.0);
            poly(p, k, S, color, &[(9.0, 9.0), (15.0, 9.0), (15.0, 15.0), (9.0, 15.0)], true);
            line(p, k, S, color, (9.0, 1.0), (9.0, 4.0));
            line(p, k, S, color, (15.0, 1.0), (15.0, 4.0));
            line(p, k, S, color, (9.0, 20.0), (9.0, 23.0));
            line(p, k, S, color, (15.0, 20.0), (15.0, 23.0));
            line(p, k, S, color, (20.0, 9.0), (23.0, 9.0));
            line(p, k, S, color, (20.0, 14.0), (23.0, 14.0));
            line(p, k, S, color, (1.0, 9.0), (4.0, 9.0));
            line(p, k, S, color, (1.0, 14.0), (4.0, 14.0));
        }
        WebIcon::Plus => {
            line(p, k, S, color, (12.0, 5.0), (12.0, 19.0));
            line(p, k, S, color, (5.0, 12.0), (19.0, 12.0));
        }
        WebIcon::ChevronRight => {
            poly(p, k, S, color, &[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)], false);
        }
        WebIcon::Branch => {
            // SidebarIcons BranchIcon.
            line(p, k, S, color, (6.0, 3.0), (6.0, 15.0));
            circle(p, k, S, color, 18.0, 6.0, 3.0);
            circle(p, k, S, color, 6.0, 18.0, 3.0);
            svg(p, k, S, color, "M18 9a9 9 0 0 1-9 9");
        }
        WebIcon::Folder => {
            // M3 8a2 2 0 0 1 2-2h3.4l1.9 1.9H19a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z
            let mut path = Path::new();
            path.move_to(3.0 * k, 8.0 * k)
                .quad_to(3.0 * k, 6.0 * k, 5.0 * k, 6.0 * k)
                .line_to(8.4 * k, 6.0 * k)
                .line_to(10.3 * k, 7.9 * k)
                .line_to(19.0 * k, 7.9 * k)
                .quad_to(21.0 * k, 7.9 * k, 21.0 * k, 9.9 * k)
                .line_to(21.0 * k, 17.0 * k)
                .quad_to(21.0 * k, 19.0 * k, 19.0 * k, 19.0 * k)
                .line_to(5.0 * k, 19.0 * k)
                .quad_to(3.0 * k, 19.0 * k, 3.0 * k, 17.0 * k)
                .close();
            p.stroke_path(&path, stroke(S * k), color);
        }
        WebIcon::FolderPlus => {
            paint_scaled(p, WebIcon::Folder, k, color, sw_scale);
            line(p, k, S, color, (12.0, 11.0), (12.0, 16.0));
            line(p, k, S, color, (9.5, 13.5), (14.5, 13.5));
        }
        WebIcon::FolderOpen => {
            // M21 12.5V9.9a2 2 0 0 0-2-2h-8.7L8.4 6H5a2 2 0 0 0-2 2v9a2
            // 2 0 0 0 2 2h7 + M16 19h5m0 0v-5m0 5-6-6
            let mut path = Path::new();
            path.move_to(21.0 * k, 12.5 * k)
                .line_to(21.0 * k, 9.9 * k)
                .quad_to(21.0 * k, 7.9 * k, 19.0 * k, 7.9 * k)
                .line_to(10.3 * k, 7.9 * k)
                .line_to(8.4 * k, 6.0 * k)
                .line_to(5.0 * k, 6.0 * k)
                .quad_to(3.0 * k, 6.0 * k, 3.0 * k, 8.0 * k)
                .line_to(3.0 * k, 17.0 * k)
                .quad_to(3.0 * k, 19.0 * k, 5.0 * k, 19.0 * k)
                .line_to(12.0 * k, 19.0 * k);
            p.stroke_path(&path, stroke(S * k), color);
            poly(p, k, S, color, &[(16.0, 19.0), (21.0, 19.0), (21.0, 14.0)], false);
            line(p, k, S, color, (21.0, 19.0), (15.0, 13.0));
        }
        WebIcon::Archive => {
            // SidebarIcons ArchiveIcon.
            rrect(p, k, S, color, 3.0, 4.0, 18.0, 5.0, 1.0);
            svg(p, k, S, color, "M5 9v9a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V9");
            svg(p, k, S, color, "M10 13h4");
        }
        WebIcon::Terminal => {
            poly(p, k, S, color, &[(4.0, 17.0), (10.0, 11.0), (4.0, 5.0)], false);
            line(p, k, S, color, (12.0, 19.0), (20.0, 19.0));
        }
        WebIcon::Upload => {
            let mut path = Path::new();
            path.move_to(21.0 * k, 15.0 * k)
                .line_to(21.0 * k, 19.0 * k)
                .quad_to(21.0 * k, 21.0 * k, 19.0 * k, 21.0 * k)
                .line_to(5.0 * k, 21.0 * k)
                .quad_to(3.0 * k, 21.0 * k, 3.0 * k, 19.0 * k)
                .line_to(3.0 * k, 15.0 * k);
            p.stroke_path(&path, stroke(S * k), color);
            poly(p, k, S, color, &[(17.0, 8.0), (12.0, 3.0), (7.0, 8.0)], false);
            line(p, k, S, color, (12.0, 3.0), (12.0, 15.0));
        }
        WebIcon::Eye => {
            // SidebarIcons EyeIcon.
            svg(p, k, S, color, "M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12Z");
            circle(p, k, S, color, 12.0, 12.0, 3.0);
        }
        WebIcon::Changes => {
            circle(p, k, S, color, 12.0, 12.0, 3.0);
            line(p, k, S, color, (3.0, 12.0), (9.0, 12.0));
            line(p, k, S, color, (15.0, 12.0), (21.0, 12.0));
        }
        WebIcon::Search => {
            circle(p, k, S, color, 11.0, 11.0, 7.0);
            line(p, k, S, color, (20.0, 20.0), (16.0, 16.0));
        }
        WebIcon::User => {
            // AgentKindIcon main (AgentSessionPanel.tsx, strokeWidth 1.8).
            let sw = 1.8;
            circle(p, k, sw, color, 12.0, 8.0, 4.0);
            svg(p, k, sw, color, "M4 21a8 8 0 0 1 16 0");
        }
        WebIcon::AgentSide => {
            // AgentKindIcon side bubble (strokeWidth 1.8).
            svg(p, k, 1.8, color, "M21 12a8 8 0 0 1-8 8H5.5a2 2 0 0 1-1.4-3.4A8 8 0 1 1 21 12z");
        }
        WebIcon::MessagePlus => {
            // AgentSessionPanel row New side chat button (strokeWidth 1.8).
            let sw = 1.8;
            svg(p, k, sw, color, "M21 12a8 8 0 0 1-8 8H5.5a2 2 0 0 1-1.4-3.4A8 8 0 1 1 21 12z");
            svg(p, k, sw, color, "M13 8.5v7M9.5 12h7");
        }
        WebIcon::Bot => {
            // AgentKindIcon subagent (strokeWidth 1.8).
            let sw = 1.8;
            rrect(p, k, sw, color, 5.0, 7.0, 14.0, 11.0, 2.0);
            svg(p, k, sw, color, "M9 11h.01M15 11h.01M9 15h6M12 7V4M10 4h4");
        }
        WebIcon::Trash => {
            // SidebarIcons TrashIcon.
            svg(p, k, S, color, "M3 6h18");
            svg(p, k, S, color, "M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6");
            svg(p, k, S, color, "M10 11v6M14 11v6");
            svg(p, k, S, color, "M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2");
        }
        WebIcon::Lock => {
            // LockToggle.tsx locked padlock.
            rrect(p, k, S, color, 4.0, 11.0, 16.0, 10.0, 2.0);
            svg(p, k, S, color, "M8 11V7a4 4 0 0 1 8 0v4");
        }
        WebIcon::Unlock => {
            rrect(p, k, S, color, 4.0, 11.0, 16.0, 10.0, 2.0);
            svg(p, k, S, color, "M8 11V7a4 4 0 0 1 7.9-.9");
        }
        // STAT_ICON_PATHS (12 grid, x2): up M6 10.5V1.5M2.5 5 6 1.5 9.5 5
        WebIcon::StatUp => {
            poly(p, k, S, color, &[(12.0, 21.0), (12.0, 3.0)], false);
            poly(p, k, S, color, &[(5.0, 10.0), (12.0, 3.0), (19.0, 10.0)], false);
        }
        WebIcon::StatDown => {
            poly(p, k, S, color, &[(12.0, 3.0), (12.0, 21.0)], false);
            poly(p, k, S, color, &[(5.0, 14.0), (12.0, 21.0), (19.0, 14.0)], false);
        }
        WebIcon::Clock => {
            circle(p, k, S, color, 12.0, 12.0, 9.0);
            poly(p, k, S, color, &[(12.0, 7.0), (12.0, 12.0), (15.0, 14.0)], false);
        }
        WebIcon::ChevronDown => {
            poly(p, k, S, color, &[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)], false);
        }
        WebIcon::ChevronUp => {
            poly(p, k, S, color, &[(18.0, 15.0), (12.0, 9.0), (6.0, 15.0)], false);
        }
        WebIcon::ChevronLeft => {
            poly(p, k, S, color, &[(15.0, 18.0), (9.0, 12.0), (15.0, 6.0)], false);
        }
        WebIcon::Check => {
            poly(p, k, S, color, &[(20.0, 6.0), (9.0, 17.0), (4.0, 12.0)], false);
        }
        WebIcon::Warning => {
            // ChatInput ModelNoticeBanner triangle-alert path.
            poly(p, k, S, color, &[(10.3, 2.9), (1.8, 17.0), (3.5, 20.0), (20.5, 20.0), (22.2, 17.0), (13.7, 2.9), (10.3, 2.9)], true);
            line(p, k, S, color, (12.0, 9.0), (12.0, 13.0));
            line(p, k, S, color, (12.0, 17.0), (12.01, 17.0));
        }
        WebIcon::Star | WebIcon::StarFilled => {
            // SelectorRow.tsx StarIcon polygon.
            let pts = [
                (12.0, 2.5), (14.9, 8.6), (21.5, 9.4), (16.6, 13.9),
                (17.9, 20.5), (12.0, 17.2), (6.1, 20.5), (7.4, 13.9),
                (2.5, 9.4), (9.1, 8.6),
            ];
            if icon == WebIcon::StarFilled {
                let mut path = Path::new();
                path.move_to(pts[0].0 * k, pts[0].1 * k);
                for pt in &pts[1..] {
                    path.line_to(pt.0 * k, pt.1 * k);
                }
                path.close();
                p.fill_path(&path, FillRule::NonZero, color);
            }
            poly(p, k, S, color, &pts, true);
        }
        WebIcon::Sparkle => {
            // GetStarted.tsx starter choice:
            // M11 3l1.9 5.1L18 10l-5.1 1.9L11 17l-1.9-5.1L4 10l5.1-1.9z
            // M18.5 15l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8z
            svg(p, k, S, color, "M11 3l1.9 5.1L18 10l-5.1 1.9L11 17l-1.9-5.1L4 10l5.1-1.9z");
            svg(p, k, S, color, "M18.5 15l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8z");
        }
        WebIcon::ArrowRight => {
            line(p, k, S, color, (4.0, 12.0), (20.0, 12.0));
            poly(p, k, S, color, &[(13.0, 5.0), (20.0, 12.0), (13.0, 19.0)], false);
        }
        WebIcon::ArrowUp => {
            line(p, k, S, color, (12.0, 20.0), (12.0, 4.0));
            poly(p, k, S, color, &[(5.0, 11.0), (12.0, 4.0), (19.0, 11.0)], false);
        }
        WebIcon::StopSquare => {
            poly(p, k, S, color, &[(6.0, 6.0), (18.0, 6.0), (18.0, 18.0), (6.0, 18.0)], true);
        }
        WebIcon::Copy => {
            // SidebarIcons CopyIcon: rect 9 9 13 13 rx2 + back sheet path.
            rrect(p, k, S, color, 9.0, 9.0, 13.0, 13.0, 2.0);
            svg(p, k, S, color, "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1");
        }
        WebIcon::MoreDots => {
            // AppShell mobile more: 3 filled dots r1.5 at x 5/12/19 y12.
            for cx in [5.0, 12.0, 19.0] {
                p.rounded(Rect::new((cx - 1.5) * k, 10.5 * k, 3.0 * k, 3.0 * k), 1.5 * k, color);
            }
        }
        WebIcon::External => {
            // ChatWindow NewSessionUpdateLink: M7 17 17 7 + M7 7h10v10 (10x10).
            line(p, k, S, color, (7.0, 17.0), (17.0, 7.0));
            poly(p, k, S, color, &[(7.0, 7.0), (17.0, 7.0), (17.0, 17.0)], false);
        }
        WebIcon::File => {
            // SidebarIcons FileIcon.
            svg(p, k, S, color, "M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8Z");
            svg(p, k, S, color, "M14 3v5h5");
        }
        WebIcon::Models => {
            // SettingsSectionIcon models: rect 4 4 16 16 rx2, rect 9 9 6 6,
            // pins at 9/15 (x) and 9/15 (y).
            rrect(p, k, S, color, 4.0, 4.0, 16.0, 16.0, 2.0);
            poly(p, k, S, color, &[(9.0, 9.0), (15.0, 9.0), (15.0, 15.0), (9.0, 15.0)], true);
            line(p, k, S, color, (9.0, 1.0), (9.0, 4.0));
            line(p, k, S, color, (15.0, 1.0), (15.0, 4.0));
            line(p, k, S, color, (9.0, 20.0), (9.0, 23.0));
            line(p, k, S, color, (15.0, 20.0), (15.0, 23.0));
            line(p, k, S, color, (20.0, 9.0), (23.0, 9.0));
            line(p, k, S, color, (20.0, 15.0), (23.0, 15.0));
            line(p, k, S, color, (1.0, 9.0), (4.0, 9.0));
            line(p, k, S, color, (1.0, 15.0), (4.0, 15.0));
        }
        WebIcon::Skills => {
            // SettingsSectionIcon skills: m12 2-10 5 10 5 10-5-10-5Z +
            // m2 12 10 5 10-5M2 17l10 5 10-5
            poly(p, k, S, color, &[(12.0, 2.0), (2.0, 7.0), (12.0, 12.0), (22.0, 7.0)], true);
            poly(p, k, S, color, &[(2.0, 12.0), (12.0, 17.0), (22.0, 12.0)], false);
            poly(p, k, S, color, &[(2.0, 17.0), (12.0, 22.0), (22.0, 17.0)], false);
        }
        WebIcon::Mcp => {
            // SettingsSectionIcon mcp: rect 3 3 18 7 rx2, rect 3 14 18 7 rx2,
            // dots at 7,6.5 / 7,17.5 and lines 11 6.5-17 6.5, 11 17.5-17 17.5.
            rrect(p, k, S, color, 3.0, 3.0, 18.0, 7.0, 2.0);
            rrect(p, k, S, color, 3.0, 14.0, 18.0, 7.0, 2.0);
            line(p, k, S, color, (7.0, 6.5), (7.05, 6.5));
            line(p, k, S, color, (7.0, 17.5), (7.05, 17.5));
            line(p, k, S, color, (11.0, 6.5), (17.0, 6.5));
            line(p, k, S, color, (11.0, 17.5), (17.0, 17.5));
        }
        WebIcon::Plugins => {
            // SettingsSectionIcon plugin (default): M9 7V2M15 7V2M6 13V8a1
            // 1 0 0 1 1-1h10a1 1 0 0 1 1 1v5a6 6 0 0 1-12 0ZM12 19v3
            line(p, k, S, color, (9.0, 7.0), (9.0, 2.0));
            line(p, k, S, color, (15.0, 7.0), (15.0, 2.0));
            let mut path = Path::new();
            let pi = std::f32::consts::PI;
            path.move_to(6.0 * k, 13.0 * k)
                .line_to(6.0 * k, 8.0 * k)
                .quad_to(6.0 * k, 7.0 * k, 7.0 * k, 7.0 * k)
                .line_to(17.0 * k, 7.0 * k)
                .quad_to(18.0 * k, 7.0 * k, 18.0 * k, 8.0 * k)
                .line_to(18.0 * k, 13.0 * k)
                .arc((12.0 * k, 13.0 * k), 6.0 * k, 0.0, pi)
                .close();
            p.stroke_path(&path, stroke(S * k), color);
            line(p, k, S, color, (12.0, 19.0), (12.0, 22.0));
        }
        WebIcon::Settings => {
            // SettingsSectionIcon general: M20 7h-9 M14 17H5 + circle 7,7 r3
            // + circle 17,17 r3
            line(p, k, S, color, (20.0, 7.0), (11.0, 7.0));
            line(p, k, S, color, (14.0, 17.0), (5.0, 17.0));
            circle(p, k, S, color, 7.0, 7.0, 3.0);
            circle(p, k, S, color, 17.0, 17.0, 3.0);
        }
        WebIcon::Wrench => {
            // ChatInput.tsx:3032 thinking/tools menu wrench.
            svg(p, k, S, color, "M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z");
        }
        WebIcon::Tools => {
            // AppShell.tsx:2404 top-panel tools wrench.
            svg(p, k, S, color, "M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.8-3.8a6 6 0 0 1-7.9 7.9l-6.9 6.9a2.1 2.1 0 0 1-3-3l6.9-6.9a6 6 0 0 1 7.9-7.9z");
        }
        WebIcon::Cloudflare => {
            // /provider-icons.svg#cloudflare (24 grid, two filled paths).
            let p1 = crate::svg_path::parse_scaled(
                "M16.493 17.4c.135-.52.08-.983-.161-1.338-.215-.328-.592-.519-1.05-.519l-8.663-.109a.148.148 0 01-.135-.082c-.027-.054-.027-.109-.027-.163.027-.082.108-.164.189-.164l8.744-.11c1.05-.054 2.153-.9 2.556-1.937l.511-1.31c.027-.055.027-.11.027-.164C17.92 8.91 15.66 7 12.942 7c-2.503 0-4.628 1.638-5.381 3.903a2.432 2.432 0 00-1.803-.491c-1.21.109-2.153 1.092-2.287 2.32-.027.328 0 .628.054.9C1.56 13.688 0 15.326 0 17.319c0 .19.027.355.027.545 0 .082.08.137.161.137h15.983c.08 0 .188-.055.215-.164l.107-.437",
                k,
            );
            let p2 = crate::svg_path::parse_scaled(
                "M19.238 11.75h-.242c-.054 0-.108.054-.135.109l-.35 1.2c-.134.52-.08.983.162 1.338.215.328.592.518 1.05.518l1.855.11c.054 0 .108.027.135.082.027.054.027.109.027.163-.027.082-.108.164-.188.164l-1.91.11c-1.05.054-2.153.9-2.557 1.937l-.134.355c-.027.055.026.137.107.137h6.592c.081 0 .162-.055.162-.137.107-.41.188-.846.188-1.31-.027-2.62-2.153-4.777-4.762-4.777",
                k,
            );
            p.fill_path(&p1, FillRule::NonZero, Color::hex(0xF38020));
            p.fill_path(&p2, FillRule::NonZero, Color::hex(0xFCAD32));
            let _ = color;
        }
        WebIcon::Lightbulb => {
            // ChatInput.tsx:2933.
            svg(p, k, S, color, "M9.5 2A5.5 5.5 0 0 0 4 7.5c0 1.7.78 3.21 2 4.21V14a1 1 0 0 0 1 1h5a1 1 0 0 0 1-1v-2.29c1.22-1 2-2.51 2-4.21A5.5 5.5 0 0 0 9.5 2z");
            line(p, k, S, color, (7.0, 18.0), (12.0, 18.0));
            line(p, k, S, color, (8.0, 21.0), (11.0, 21.0));
        }
        WebIcon::Debug => {
            // AppShell.tsx:2642-2644 bug icon.
            svg(p, k, S, color, "M8 2l1.9 1.9M16 2l-1.9 1.9M9 7.1v-1a3 3 0 0 1 6 0v1");
            svg(p, k, S, color, "M12 20c-3.3 0-6-2.7-6-6v-3a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v3c0 3.3-2.7 6-6 6zM12 20v-9");
            svg(p, k, S, color, "M6.5 9C4.6 8.8 3 7.1 3 5M6 13H2M3 21c0-2.1 1.7-3.9 3.8-4M21 5c0 2.1-1.6 3.8-3.5 4M22 13h-4M17.2 17c2.1.1 3.8 1.9 3.8 4");
        }
        WebIcon::Restore => {
            // SidebarIcons RestoreIcon (archive row quick action).
            svg(p, k, S, color, "M3 12a9 9 0 1 0 3-6.7L3 8");
            svg(p, k, S, color, "M3 3v5h5");
        }
        WebIcon::Refresh => {
            // SidebarIcons RefreshIcon / SettingsPanel restore.
            svg(p, k, S, color, "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8");
            svg(p, k, S, color, "M3 3v5h5");
        }
        WebIcon::Spinner => {
            // SidebarIcons SpinnerIcon: M21 12a9 9 0 1 1-3.8-7.4, stroke 2.8.
            svg(p, k, 2.8, color, "M21 12a9 9 0 1 1-3.8-7.4");
        }
        WebIcon::FileEdit => {
            // FileViewer edit action.
            svg(p, k, S, color, "M12 20h9");
            svg(p, k, S, color, "M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z");
        }
        WebIcon::Wrap => {
            // FileViewer wrap toggle.
            svg(p, k, S, color, "M3 6h18");
            svg(p, k, S, color, "M3 12h15a3 3 0 1 1 0 6h-4");
            svg(p, k, S, color, "m16 16-2 2 2 2");
            svg(p, k, S, color, "M3 18h7");
        }
        WebIcon::Mention => {
            // SidebarIcons MentionIcon (14px, stroke 2.2 via draw_sw).
            circle(p, k, S, color, 12.0, 12.0, 4.0);
            svg(p, k, S, color, "M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8");
        }
        WebIcon::Download => {
            // FileViewer DownloadLink (stroke 2.2 via draw_sw).
            svg(p, k, S, color, "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4");
            poly(p, k, S, color, &[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)], false);
            line(p, k, S, color, (12.0, 15.0), (12.0, 3.0));
        }
        WebIcon::Send => {
            // viewBox 14: line 2 7 11 7 / polyline 7.5 3 12 7 7.5 11
            line(p, k, S, color, (2.0, 7.0), (11.0, 7.0));
            poly(p, k, S, color, &[(7.5, 3.0), (12.0, 7.0), (7.5, 11.0)], false);
        }
        WebIcon::ArrowUp10 => {
            let sw = 1.2;
            line(p, k, sw, color, (5.0, 8.5), (5.0, 1.5));
            poly(p, k, sw, color, &[(2.0, 4.0), (5.0, 1.5), (8.0, 4.0)], false);
        }
        WebIcon::ArrowDown10 => {
            let sw = 1.2;
            line(p, k, sw, color, (5.0, 1.5), (5.0, 8.5));
            poly(p, k, sw, color, &[(2.0, 6.0), (5.0, 8.5), (8.0, 6.0)], false);
        }
        WebIcon::Cache10 => {
            // AppShell.tsx session stats cache icon.
            let sw = 1.2;
            svg(p, k, sw, color, "M8.5 5a3.5 3.5 0 1 1-1-2.45");
            poly(p, k, sw, color, &[(6.5, 1.5), (8.5, 2.5), (7.5, 4.5)], false);
        }
        WebIcon::Context10 => {
            // AppShell.tsx session stats context icon.
            let sw = 1.2;
            svg(p, k, sw, color, "M1 9 L1 5 Q1 1 5 1 Q9 1 9 5 L9 9");
            line(p, k, sw, color, (1.0, 9.0), (9.0, 9.0));
        }
    }
}

/// Draw an icon at logical `size` px in `color`; passive so parent rows keep
/// the pointer for their own click targets.
pub fn draw(ui: &mut Ui<'_>, icon: WebIcon, size: f32, color: Color) -> Response {
    draw_sw(ui, icon, size, color, 2.0)
}

/// SidebarIcons SpinnerIcon: arc M21 12a9 9 0 1 1-3.8-7.4, stroke 2.8,
/// .sidebar-spin 0.9s linear infinite.
pub fn spinner(ui: &mut Ui<'_>, size: f32, color: Color) -> Response {
    use std::sync::OnceLock;
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    let t = START.get_or_init(std::time::Instant::now).elapsed().as_secs_f32();
    let _ = t;
    let angle = 0.0f32; // user-verified: original does not visibly spin
    let k = size / 24.0;
    ui.canvas(size, size)
        .pointer_events_none()
        .paint(move |p| {
            // Arc from angle 0 spanning the source path's sweep
            // (endpoint 17.2,4.6 on r9 circle: ~307 degrees).
            let sweep = 5.36f32;
            let mut path = Path::new();
            let steps = 40;
            for i in 0..=steps {
                let a = angle + sweep * (i as f32 / steps as f32);
                let x = (12.0 + 9.0 * a.cos()) * k;
                let y = (12.0 + 9.0 * a.sin()) * k;
                if i == 0 {
                    path.move_to(x, y);
                } else {
                    path.line_to(x, y);
                }
            }
            p.stroke_path(&path, stroke(2.8 * k), color);
        })
}

/// Draw with an explicit source stroke width (SettingsSectionIcon uses 1.8).
pub fn draw_sw(ui: &mut Ui<'_>, icon: WebIcon, size: f32, color: Color, stroke_width: f32) -> Response {
    let k = size / icon.viewbox();
    let scale = stroke_width / 2.0;
    ui.canvas(size, size)
        .pointer_events_none()
        .paint(|p| paint_scaled(p, icon, k, color, scale))
}

/// The new-session logo `/icons/icon-192.png` (40x40 shown).
pub fn hero_logo() -> &'static Bitmap {
    use std::sync::OnceLock;
    static LOGO: OnceLock<Bitmap> = OnceLock::new();
    LOGO.get_or_init(|| {
        Bitmap::from_png(include_bytes!("../assets/icon-192.png"))
            .unwrap_or_else(|_| Bitmap::from_rgba(1, 1, vec![0, 0, 0, 0]).unwrap())
    })
}
