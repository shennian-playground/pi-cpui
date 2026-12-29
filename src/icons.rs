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
    Volume,
    VolumeOff,
    // ModelSelector / SidebarIcons (24 grid, stroke 2)
    Chip,
    Plus,
    ChevronRight,
    Folder,
    FolderPlus,
    FolderOpen,
    Archive,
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
    Copy,
    Spinner,
    File,
    Models,
    Skills,
    Settings,
    Mcp,
    Plugins,
    Cloudflare,
    User,
    MessagePlus,
    Bot,
    Trash,
    Lock,
    Unlock,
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
            for y in [7.0, 12.0, 17.0] {
                line(p, k, S, color, (3.9, y), (4.1, y));
                line(p, k, S, color, (8.0, y), (20.0, y));
            }
        }
        WebIcon::CloseX => {
            line(p, k, S, color, (5.0, 5.0), (19.0, 19.0));
            line(p, k, S, color, (19.0, 5.0), (5.0, 19.0));
        }
        WebIcon::History => {
            // M3 12a9 9 0 1 0 3-6.7L3 8 / M3 3v5h5 / M12 7v5l3 2
            let mut path = Path::new();
            let end = (-6.7_f32).atan2(-6.0);
            path.arc((12.0 * k, 12.0 * k), 9.0 * k, std::f32::consts::PI, end);
            path.line_to(3.0 * k, 8.0 * k);
            p.stroke_path(&path, stroke(S * k), color);
            poly(p, k, S, color, &[(3.0, 3.0), (3.0, 8.0), (8.0, 8.0)], false);
            poly(p, k, S, color, &[(12.0, 7.0), (12.0, 12.0), (15.0, 14.0)], false);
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
            // polyline 4 14 10 14 10 20 / 20 10 14 10 14 4 / lines 10 14-3 21, 21 3-14 10
            poly(p, k, S, color, &[(4.0, 14.0), (10.0, 14.0), (10.0, 20.0)], false);
            poly(p, k, S, color, &[(20.0, 10.0), (14.0, 10.0), (14.0, 4.0)], false);
            line(p, k, S, color, (10.0, 14.0), (3.0, 21.0));
            line(p, k, S, color, (21.0, 3.0), (14.0, 10.0));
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
            rrect(p, k, S, color, 3.0, 4.0, 18.0, 5.0, 1.0);
            poly(p, k, S, color, &[(5.0, 9.0), (5.0, 18.0)], false);
            let mut path = Path::new();
            path.move_to(5.0 * k, 9.0 * k)
                .line_to(5.0 * k, 18.0 * k)
                .quad_to(5.0 * k, 20.0 * k, 7.0 * k, 20.0 * k)
                .line_to(17.0 * k, 20.0 * k)
                .quad_to(19.0 * k, 20.0 * k, 19.0 * k, 18.0 * k)
                .line_to(19.0 * k, 9.0 * k);
            p.stroke_path(&path, stroke(S * k), color);
            line(p, k, S, color, (10.0, 13.0), (14.0, 13.0));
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
            // M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12Z
            let mut path = Path::new();
            path.move_to(2.0 * k, 12.0 * k)
                .cubic_to(
                    2.0 * k, 12.0 * k,
                    5.6 * k, 5.0 * k,
                    12.0 * k, 5.0 * k,
                )
                .cubic_to(
                    18.4 * k, 5.0 * k,
                    22.0 * k, 12.0 * k,
                    22.0 * k, 12.0 * k,
                )
                .cubic_to(
                    22.0 * k, 12.0 * k,
                    18.4 * k, 19.0 * k,
                    12.0 * k, 19.0 * k,
                )
                .cubic_to(
                    5.6 * k, 19.0 * k,
                    2.0 * k, 12.0 * k,
                    2.0 * k, 12.0 * k,
                )
                .close();
            p.stroke_path(&path, stroke(S * k), color);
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
            // AgentKindIcon main: circle cx12 cy8 r4 + M4 21a8 8 0 0 1 16 0.
            circle(p, k, S, color, 12.0, 8.0, 4.0);
            poly(p, k, S, color, &[(4.0, 21.0), (6.0, 16.5), (9.0, 14.5), (12.0, 14.0), (15.0, 14.5), (18.0, 16.5), (20.0, 21.0)], false);
        }
        WebIcon::MessagePlus => {
            // Side-chat new: bubble + plus.
            circle(p, k, S, color, 12.0, 11.0, 8.0);
            line(p, k, S, color, (13.0, 8.5), (13.0, 15.5));
            line(p, k, S, color, (9.5, 12.0), (16.5, 12.0));
        }
        WebIcon::Bot => {
            // AgentKindIcon subagent: rect + antenna + eyes.
            poly(p, k, S, color, &[(5.0, 9.0), (19.0, 9.0), (19.0, 19.0), (5.0, 19.0)], true);
            line(p, k, S, color, (12.0, 9.0), (12.0, 5.0));
            circle(p, k, S, color, 12.0, 4.0, 1.2);
            circle(p, k, S, color, 9.0, 13.5, 0.8);
            circle(p, k, S, color, 15.0, 13.5, 0.8);
            line(p, k, S, color, (9.5, 16.5), (14.5, 16.5));
        }
        WebIcon::Trash => {
            poly(p, k, S, color, &[(4.0, 7.0), (20.0, 7.0)], false);
            poly(p, k, S, color, &[(6.0, 7.0), (7.0, 20.0), (17.0, 20.0), (18.0, 7.0)], false);
            poly(p, k, S, color, &[(9.0, 7.0), (9.5, 4.0), (14.5, 4.0), (15.0, 7.0)], false);
        }
        WebIcon::Lock => {
            // lucide lock: rect + shackle.
            poly(p, k, S, color, &[(5.0, 11.0), (19.0, 11.0), (19.0, 21.0), (5.0, 21.0)], true);
            poly(p, k, S, color, &[(8.0, 11.0), (8.0, 7.0), (9.5, 4.5), (12.0, 3.5), (14.5, 4.5), (16.0, 7.0), (16.0, 11.0)], false);
        }
        WebIcon::Unlock => {
            poly(p, k, S, color, &[(5.0, 11.0), (19.0, 11.0), (19.0, 21.0), (5.0, 21.0)], true);
            poly(p, k, S, color, &[(8.0, 11.0), (8.0, 7.0), (9.5, 4.5), (12.0, 3.5), (14.5, 4.5), (16.0, 7.0)], false);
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
        WebIcon::Copy => {
            // SidebarIcons CopyIcon: rect 9 9 13 13 rx2 + back sheet path.
            rrect(p, k, S, color, 9.0, 9.0, 13.0, 13.0, 2.0);
            poly(p, k, S, color, &[(5.0, 15.0), (4.0, 15.0), (4.0, 4.0), (15.0, 4.0), (15.0, 5.0)], false);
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
            // SidebarIcons FileIcon: M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2
            // 2h10a2 2 0 0 0 2-2V8Z + M14 3v5h5
            let mut path = Path::new();
            path.move_to(14.0 * k, 3.0 * k)
                .line_to(7.0 * k, 3.0 * k)
                .quad_to(5.0 * k, 3.0 * k, 5.0 * k, 5.0 * k)
                .line_to(5.0 * k, 19.0 * k)
                .quad_to(5.0 * k, 21.0 * k, 7.0 * k, 21.0 * k)
                .line_to(17.0 * k, 21.0 * k)
                .quad_to(19.0 * k, 21.0 * k, 19.0 * k, 19.0 * k)
                .line_to(19.0 * k, 8.0 * k)
                .close();
            p.stroke_path(&path, stroke(S * k), color);
            poly(p, k, S, color, &[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)], false);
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
        WebIcon::Wrench | WebIcon::Tools => {
            // ChatInput.tsx:2981 / AppShell.tsx:2376 wrench path, arcs sampled
            // from the source SVG arc commands (W3C endpoint->center).
            const PTS: &[(f32, f32)] = &[
                (14.70, 6.30), (14.64, 6.37), (14.58, 6.45), (14.53, 6.53),
                (14.49, 6.62), (14.46, 6.71), (14.43, 6.81), (14.42, 6.90),
                (14.41, 7.00), (14.42, 7.10), (14.43, 7.19), (14.46, 7.29),
                (14.49, 7.38), (14.53, 7.47), (14.58, 7.55), (14.64, 7.63),
                (14.70, 7.70), (16.30, 9.30), (16.37, 9.36), (16.45, 9.42),
                (16.53, 9.47), (16.62, 9.51), (16.71, 9.54), (16.81, 9.57),
                (16.90, 9.58), (17.00, 9.59), (17.10, 9.58), (17.19, 9.57),
                (17.29, 9.54), (17.38, 9.51), (17.47, 9.47), (17.55, 9.42),
                (17.63, 9.36), (17.70, 9.30), (21.47, 5.53), (21.78, 6.38),
                (21.96, 7.27), (22.00, 8.18), (21.91, 9.08), (21.68, 9.96),
                (21.32, 10.79), (20.84, 11.56), (20.25, 12.25), (19.56, 12.84),
                (18.79, 13.32), (17.96, 13.68), (17.08, 13.91), (16.18, 14.00),
                (15.27, 13.96), (14.38, 13.78), (13.53, 13.47), (6.62, 20.38),
                (6.30, 20.64), (5.93, 20.84), (5.53, 20.96), (5.12, 21.00),
                (4.71, 20.96), (4.31, 20.84), (3.94, 20.64), (3.62, 20.38),
                (3.36, 20.06), (3.16, 19.69), (3.04, 19.29), (3.00, 18.88),
                (3.04, 18.47), (3.16, 18.07), (3.36, 17.70), (3.62, 17.38),
                (10.53, 10.47), (10.22, 9.62), (10.04, 8.73), (10.00, 7.82),
                (10.09, 6.92), (10.32, 6.04), (10.68, 5.21), (11.16, 4.44),
                (11.75, 3.75), (12.44, 3.16), (13.21, 2.68), (14.04, 2.32),
                (14.92, 2.09), (15.82, 2.00), (16.73, 2.04), (17.62, 2.22),
                (18.47, 2.53), (14.71, 6.29), (14.70, 6.30),
            ];
            poly(p, k, S, color, PTS, false);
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
            // ChatInput.tsx:2879 (11x11): M9.5 2A5.5 5.5 0 0 0 4 7.5c0 1.7.78
            // 3.21 2 4.21V14a1 1 0 0 0 1 1h5a1 1 0 0 0 1-1v-2.29c1.22-1
            // 2-2.51 2-4.21A5.5 5.5 0 0 0 9.5 2z + lines 7 18-12 18, 8 21-11 21.
            let mut path = Path::new();
            let pi = std::f32::consts::PI;
            path.arc((9.5 * k, 7.5 * k), 5.5 * k, -pi / 2.0, -pi);
            path.cubic_to(4.0 * k, 9.2 * k, 4.78 * k, 10.71 * k, 6.0 * k, 11.71 * k);
            path.line_to(6.0 * k, 14.0 * k);
            path.arc((7.0 * k, 14.0 * k), 1.0 * k, pi, pi / 2.0);
            path.line_to(12.0 * k, 15.0 * k);
            path.arc((12.0 * k, 14.0 * k), 1.0 * k, pi / 2.0, 0.0);
            path.line_to(13.0 * k, 11.71 * k);
            path.cubic_to(14.22 * k, 10.71 * k, 15.0 * k, 9.2 * k, 15.0 * k, 7.5 * k);
            path.arc((9.5 * k, 7.5 * k), 5.5 * k, 0.0, -pi / 2.0);
            path.close();
            p.stroke_path(&path, stroke(S * k), color);
            line(p, k, S, color, (7.0, 18.0), (12.0, 18.0));
            line(p, k, S, color, (8.0, 21.0), (11.0, 21.0));
        }
        WebIcon::Debug => {
            // AppShell.tsx:2607 (13x13) bug icon.
            line(p, k, S, color, (8.0, 2.0), (9.9, 3.9));
            line(p, k, S, color, (16.0, 2.0), (14.1, 3.9));
            let mut path = Path::new();
            let pi = std::f32::consts::PI;
            path.move_to(9.0 * k, 7.1 * k)
                .line_to(9.0 * k, 6.1 * k)
                .arc((12.0 * k, 6.1 * k), 3.0 * k, pi, 2.0 * pi)
                .line_to(15.0 * k, 7.1 * k);
            p.stroke_path(&path, stroke(S * k), color);
            let mut body = Path::new();
            body.move_to(12.0 * k, 20.0 * k)
                .cubic_to(8.7 * k, 20.0 * k, 6.0 * k, 17.3 * k, 6.0 * k, 14.0 * k)
                .line_to(6.0 * k, 11.0 * k)
                .arc((10.0 * k, 11.0 * k), 4.0 * k, pi, 1.5 * pi)
                .line_to(14.0 * k, 7.0 * k)
                .arc((14.0 * k, 11.0 * k), 4.0 * k, -pi / 2.0, 0.0)
                .line_to(18.0 * k, 14.0 * k)
                .cubic_to(18.0 * k, 17.3 * k, 15.3 * k, 20.0 * k, 12.0 * k, 20.0 * k)
                .close()
                .move_to(12.0 * k, 20.0 * k)
                .line_to(12.0 * k, 11.0 * k);
            p.stroke_path(&body, stroke(S * k), color);
            let mut legs = Path::new();
            legs.move_to(6.5 * k, 9.0 * k)
                .cubic_to(4.6 * k, 8.8 * k, 3.0 * k, 7.1 * k, 3.0 * k, 5.0 * k);
            legs.move_to(6.0 * k, 13.0 * k).line_to(2.0 * k, 13.0 * k);
            legs.move_to(3.0 * k, 21.0 * k)
                .cubic_to(3.0 * k, 18.9 * k, 4.7 * k, 17.1 * k, 6.8 * k, 17.0 * k);
            legs.move_to(21.0 * k, 5.0 * k)
                .cubic_to(21.0 * k, 7.1 * k, 19.4 * k, 8.8 * k, 17.5 * k, 9.0 * k);
            legs.move_to(22.0 * k, 13.0 * k).line_to(18.0 * k, 13.0 * k);
            legs.move_to(17.2 * k, 17.0 * k)
                .cubic_to(19.3 * k, 17.1 * k, 21.0 * k, 18.9 * k, 21.0 * k, 21.0 * k);
            p.stroke_path(&legs, stroke(S * k), color);
        }
        WebIcon::Refresh => {
            let mut path = Path::new();
            path.arc((12.0 * k, 12.0 * k), 9.0 * k, std::f32::consts::PI, -std::f32::consts::FRAC_PI_2);
            path.line_to(3.0 * k, 8.0 * k);
            p.stroke_path(&path, stroke(S * k), color);
            poly(p, k, S, color, &[(3.0, 3.0), (3.0, 8.0), (8.0, 8.0)], false);
        }
        WebIcon::Spinner => {
            // SidebarIcons SpinnerIcon: M21 12a9 9 0 1 1-3.8-7.4, stroke 2.8.
            let mut path = Path::new();
            let end = (-7.4_f32).atan2(5.2).rem_euclid(std::f32::consts::TAU);
            path.arc((12.0 * k, 12.0 * k), 9.0 * k, 0.0, end);
            p.stroke_path(&path, stroke(2.8 * k), color);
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
            let sw = 1.2;
            let mut path = Path::new();
            let end = (-2.45_f32).atan2(2.5);
            path.arc((5.0 * k, 5.0 * k), 3.5 * k, 0.0, end + std::f32::consts::TAU);
            p.stroke_path(&path, stroke(sw * k), color);
            poly(p, k, sw, color, &[(6.5, 1.5), (8.5, 2.5), (7.5, 4.5)], false);
        }
        WebIcon::Context10 => {
            let sw = 1.2;
            let mut path = Path::new();
            path.move_to(1.0 * k, 9.0 * k)
                .line_to(1.0 * k, 5.0 * k)
                .quad_to(1.0 * k, 1.0 * k, 5.0 * k, 1.0 * k)
                .quad_to(9.0 * k, 1.0 * k, 9.0 * k, 5.0 * k)
                .line_to(9.0 * k, 9.0 * k);
            p.stroke_path(&path, stroke(sw * k), color);
            line(p, k, sw, color, (1.0, 9.0), (9.0, 9.0));
        }
    }
}

/// Draw an icon at logical `size` px in `color`; passive so parent rows keep
/// the pointer for their own click targets.
pub fn draw(ui: &mut Ui<'_>, icon: WebIcon, size: f32, color: Color) -> Response {
    draw_sw(ui, icon, size, color, 2.0)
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
