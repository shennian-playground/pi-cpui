//! SVG path-data to CPUI `Path`, for icons lifted verbatim from
//! pi-web's SVG markup. Parsing by svgtypes (resvg's parser);
//! segment-to-Path conversion incl. arc-to-cubic stays here.

use cpui::Path;
use svgtypes::{PathParser, PathSegment};

pub fn parse(d: &str) -> Path {
    parse_scaled(d, 1.0)
}

pub fn parse_scaled(d: &str, k: f32) -> Path {
    // Memoized (Winc pattern): icons redraw every frame, SVG parse is
    // pure function of (d, k). Key by static-string identity + k bits.
    use std::collections::HashMap;
    use std::sync::Mutex;
    static CACHE: Mutex<Option<HashMap<(usize, usize, u32), Path>>> = Mutex::new(None);
    let key = (d.as_ptr() as usize, d.len(), k.to_bits());
    if let Some(hit) = CACHE.lock().unwrap().as_ref().and_then(|m| m.get(&key)) {
        return hit.clone();
    }
    let path = parse_scaled_uncached(d, k);
    CACHE.lock().unwrap().get_or_insert_with(HashMap::new).insert(key, path.clone());
    path
}

fn parse_scaled_uncached(d: &str, k: f32) -> Path {
    let mut p = Path::new();
    let (mut x, mut y) = (0.0f32, 0.0f32);
    let (mut sx, mut sy) = (0.0f32, 0.0f32);
    let (mut cp2x, mut cp2y) = (0.0f32, 0.0f32);
    let (mut qx, mut qy) = (0.0f32, 0.0f32);
    let mut prev_curve = false;
    let mut prev_quad = false;
    for seg in PathParser::from(d) {
        let Ok(seg) = seg else { break };
        let abs = seg.is_abs();
        let rel = |v: f64, cur: f32| if abs { v as f32 } else { cur + v as f32 };
        match seg {
            PathSegment::MoveTo { x: nx, y: ny, .. } => {
                x = rel(nx, x); y = rel(ny, y); sx = x; sy = y;
                p.move_to(x * k, y * k);
                prev_curve = false; prev_quad = false;
            }
            PathSegment::LineTo { x: nx, y: ny, .. } => {
                x = rel(nx, x); y = rel(ny, y);
                p.line_to(x * k, y * k);
                prev_curve = false; prev_quad = false;
            }
            PathSegment::HorizontalLineTo { x: nx, .. } => {
                x = rel(nx, x);
                p.line_to(x * k, y * k);
                prev_curve = false; prev_quad = false;
            }
            PathSegment::VerticalLineTo { y: ny, .. } => {
                y = rel(ny, y);
                p.line_to(x * k, y * k);
                prev_curve = false; prev_quad = false;
            }
            PathSegment::CurveTo { x1, y1, x2, y2, x: nx, y: ny, .. } => {
                let (a, b) = (rel(x1, x), rel(y1, y));
                let (c, dd) = (rel(x2, x), rel(y2, y));
                let (e, f) = (rel(nx, x), rel(ny, y));
                p.cubic_to(a * k, b * k, c * k, dd * k, e * k, f * k);
                cp2x = c; cp2y = dd; x = e; y = f;
                prev_curve = true; prev_quad = false;
            }
            PathSegment::SmoothCurveTo { x2, y2, x: nx, y: ny, .. } => {
                let (x1, y1) = if prev_curve { (2.0 * x - cp2x, 2.0 * y - cp2y) } else { (x, y) };
                let (c, dd) = (rel(x2, x), rel(y2, y));
                let (e, f) = (rel(nx, x), rel(ny, y));
                p.cubic_to(x1 * k, y1 * k, c * k, dd * k, e * k, f * k);
                cp2x = c; cp2y = dd; x = e; y = f;
                prev_curve = true; prev_quad = false;
            }
            PathSegment::Quadratic { x1, y1, x: nx, y: ny, .. } => {
                let (a, b) = (rel(x1, x), rel(y1, y));
                let (e, f) = (rel(nx, x), rel(ny, y));
                p.quad_to(a * k, b * k, e * k, f * k);
                qx = a; qy = b; x = e; y = f;
                prev_curve = false; prev_quad = true;
            }
            PathSegment::SmoothQuadratic { x: nx, y: ny, .. } => {
                let (cx, cy) = if prev_quad { (2.0 * x - qx, 2.0 * y - qy) } else { (x, y) };
                let (e, f) = (rel(nx, x), rel(ny, y));
                p.quad_to(cx * k, cy * k, e * k, f * k);
                qx = cx; qy = cy; x = e; y = f;
                prev_curve = false; prev_quad = true;
            }
            PathSegment::EllipticalArc { rx, ry, x_axis_rotation, large_arc, sweep, x: nx, y: ny, .. } => {
                let (ex, ey) = (rel(nx, x), rel(ny, y));
                svg_arc(&mut p, x * k, y * k, (rx as f32).abs() * k, (ry as f32).abs() * k,
                    x_axis_rotation as f32, large_arc, sweep, ex * k, ey * k);
                x = ex; y = ey;
                prev_curve = false; prev_quad = false;
            }
            PathSegment::ClosePath { .. } => {
                p.close();
                x = sx; y = sy;
                prev_curve = false; prev_quad = false;
            }
        }
    }
    p
}

/// SVG elliptical arc (endpoint parameterization) as cubic segments.
fn svg_arc(
    p: &mut Path,
    x1: f32,
    y1: f32,
    mut rx: f32,
    mut ry: f32,
    rot_deg: f32,
    large: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
) {
    if rx == 0.0 || ry == 0.0 {
        p.line_to(x2, y2);
        return;
    }
    let phi = rot_deg.to_radians();
    let (sin_phi, cos_phi) = (phi.sin(), phi.cos());
    let dx2 = (x1 - x2) / 2.0;
    let dy2 = (y1 - y2) / 2.0;
    let x1p = cos_phi * dx2 + sin_phi * dy2;
    let y1p = -sin_phi * dx2 + cos_phi * dy2;
    let lam = x1p * x1p / (rx * rx) + y1p * y1p / (ry * ry);
    if lam > 1.0 {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
    }
    let num = (rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p).max(0.0);
    let den = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
    let mut co = if den > 0.0 { (num / den).sqrt() } else { 0.0 };
    if large == sweep {
        co = -co;
    }
    let cxp = co * rx * y1p / ry;
    let cyp = -co * ry * x1p / rx;
    let cx = cos_phi * cxp - sin_phi * cyp + (x1 + x2) / 2.0;
    let cy = sin_phi * cxp + cos_phi * cyp + (y1 + y2) / 2.0;
    let ang = |ux: f32, uy: f32, vx: f32, vy: f32| -> f32 {
        let dot = ux * vx + uy * vy;
        let len = (ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt();
        let mut a = (dot / len).clamp(-1.0, 1.0).acos();
        if ux * vy - uy * vx < 0.0 {
            a = -a;
        }
        a
    };
    let th1 = ang(1.0, 0.0, (x1p - cxp) / rx, (y1p - cyp) / ry);
    let mut dth = ang(
        (x1p - cxp) / rx,
        (y1p - cyp) / ry,
        (-x1p - cxp) / rx,
        (-y1p - cyp) / ry,
    );
    if !sweep && dth > 0.0 {
        dth -= std::f32::consts::TAU;
    } else if sweep && dth < 0.0 {
        dth += std::f32::consts::TAU;
    }
    let segs = (dth.abs() / (std::f32::consts::FRAC_PI_2)).ceil().max(1.0) as usize;
    let delta = dth / segs as f32;
    let t = (delta / 4.0).tan() * 4.0 / 3.0;
    for i in 0..segs {
        let a1 = th1 + delta * i as f32;
        let a2 = a1 + delta;
        let (s1, c1) = a1.sin_cos();
        let (s2, c2) = a2.sin_cos();
        let e1x = -rx * s1;
        let e1y = ry * c1;
        let e2x = -rx * s2;
        let e2y = ry * c2;
        let p1x = (cos_phi * rx * c1 - sin_phi * ry * s1) + cx;
        let p1y = (sin_phi * rx * c1 + cos_phi * ry * s1) + cy;
        let p2x = (cos_phi * rx * c2 - sin_phi * ry * s2) + cx;
        let p2y = (sin_phi * rx * c2 + cos_phi * ry * s2) + cy;
        let q1x = p1x + t * (cos_phi * e1x - sin_phi * e1y);
        let q1y = p1y + t * (sin_phi * e1x + cos_phi * e1y);
        let q2x = p2x - t * (cos_phi * e2x - sin_phi * e2y);
        let q2y = p2y - t * (sin_phi * e2x + cos_phi * e2y);
        p.cubic_to(q1x, q1y, q2x, q2y, p2x, p2y);
    }
}
