//! Minimal SVG path-data parser to CPUI `Path`, for icons lifted verbatim
//! from pi-web's SVG markup. Supports M/m L/l H/h V/v C/c S/s Q/q T/t A/a Z/z.

use cpui::Path;

pub fn parse(d: &str) -> Path {
    parse_scaled(d, 1.0)
}

pub fn parse_scaled(d: &str, k: f32) -> Path {
    let mut p = Path::new();
    let bytes = d.as_bytes();
    let mut i = 0usize;
    let mut cmd = b' ';
    let (mut x, mut y) = (0.0f32, 0.0f32);
    let (mut sx, mut sy) = (0.0f32, 0.0f32);
    let (mut cp1x, mut cp1y, mut cp2x, mut cp2y) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut prev_cmd = b' ';
    let mut first = true;

    // skip whitespace/commas
    let skip = |i: &mut usize, b: &[u8]| {
        while *i < b.len() && (b[*i] == b' ' || b[*i] == b',' || b[*i] == b'\n' || b[*i] == b'\t' || b[*i] == b'\r') {
            *i += 1;
        }
    };
    let number = |i: &mut usize, b: &[u8]| -> f32 {
        skip(i, b);
        let start = *i;
        if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') {
            *i += 1;
        }
        let before = *i;
        while *i < b.len() && (b[*i].is_ascii_digit() || b[*i] == b'.') {
            *i += 1;
        }
        let has_digits = *i > before;
        if *i < b.len() && (b[*i] == b'e' || b[*i] == b'E') {
            let save = *i;
            *i += 1;
            if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') {
                *i += 1;
            }
            let exp_start = *i;
            while *i < b.len() && b[*i].is_ascii_digit() {
                *i += 1;
            }
            if *i == exp_start {
                *i = save;
            }
        }
        if !has_digits || start >= b.len() {
            return 0.0;
        }
        let s = std::str::from_utf8(&b[start..*i]).unwrap_or("0");
        s.parse().unwrap_or(0.0)
    };
    let flag = |i: &mut usize, b: &[u8]| -> bool {
        skip(i, b);
        let v = *i < b.len() && b[*i] == b'1';
        if *i < b.len() {
            *i += 1;
        }
        v
    };
    let is_cmd = |c: u8| c.is_ascii_alphabetic() && c != b'e' && c != b'E';

    skip(&mut i, bytes);
    while i < bytes.len() {
        skip(&mut i, bytes);
        if i < bytes.len() && is_cmd(bytes[i]) {
            cmd = bytes[i];
            i += 1;
        }
        skip(&mut i, bytes);
        if i >= bytes.len() {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        let up = cmd.to_ascii_uppercase();
        match up {
            b'M' => {
                let nx = number(&mut i, bytes);
                let ny = number(&mut i, bytes);
                x = if rel { x + nx } else { nx };
                y = if rel { y + ny } else { ny };
                sx = x;
                sy = y;
                if first {
                    p.move_to(x * k, y * k);
                    first = false;
                } else {
                    p.line_to(x * k, y * k);
                }
                prev_cmd = b'M';
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                let nx = number(&mut i, bytes);
                let ny = number(&mut i, bytes);
                x = if rel { x + nx } else { nx };
                y = if rel { y + ny } else { ny };
                p.line_to(x * k, y * k);
                prev_cmd = b'L';
            }
            b'H' => {
                let nx = number(&mut i, bytes);
                x = if rel { x + nx } else { nx };
                p.line_to(x * k, y * k);
                prev_cmd = b'H';
            }
            b'V' => {
                let ny = number(&mut i, bytes);
                y = if rel { y + ny } else { ny };
                p.line_to(x * k, y * k);
                prev_cmd = b'V';
            }
            b'C' => {
                let (x1, y1, x2, y2, nx, ny) = (
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                );
                let (a, b, c, d, e, f) = if rel {
                    (x + x1, y + y1, x + x2, y + y2, x + nx, y + ny)
                } else {
                    (x1, y1, x2, y2, nx, ny)
                };
                p.cubic_to(a * k, b * k, c * k, d * k, e * k, f * k);
                cp2x = c;
                cp2y = d;
                x = e;
                y = f;
                prev_cmd = b'C';
            }
            b'S' => {
                let (x2, y2, nx, ny) = (
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                );
                let (x1, y1) = if matches!(prev_cmd, b'C' | b'S') {
                    (2.0 * x - cp2x, 2.0 * y - cp2y)
                } else {
                    (x, y)
                };
                let (c, d, e, f) = if rel {
                    (x + x2, y + y2, x + nx, y + ny)
                } else {
                    (x2, y2, nx, ny)
                };
                p.cubic_to(x1 * k, y1 * k, c * k, d * k, e * k, f * k);
                cp2x = c;
                cp2y = d;
                x = e;
                y = f;
                prev_cmd = b'S';
            }
            b'Q' => {
                let (x1, y1, nx, ny) = (
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                    number(&mut i, bytes),
                );
                let (a, b, e, f) = if rel {
                    (x + x1, y + y1, x + nx, y + ny)
                } else {
                    (x1, y1, nx, ny)
                };
                p.quad_to(a * k, b * k, e * k, f * k);
                cp1x = a;
                cp1y = b;
                x = e;
                y = f;
                prev_cmd = b'Q';
            }
            b'T' => {
                let (nx, ny) = (number(&mut i, bytes), number(&mut i, bytes));
                let (cx, cy) = if matches!(prev_cmd, b'Q' | b'T') {
                    (2.0 * x - cp1x, 2.0 * y - cp1y)
                } else {
                    (x, y)
                };
                let (e, f) = if rel { (x + nx, y + ny) } else { (nx, ny) };
                p.quad_to(cx * k, cy * k, e * k, f * k);
                cp1x = cx;
                cp1y = cy;
                x = e;
                y = f;
                prev_cmd = b'T';
            }
            b'A' => {
                let rx = number(&mut i, bytes).abs();
                let ry = number(&mut i, bytes).abs();
                let rot = number(&mut i, bytes);
                let large = flag(&mut i, bytes);
                let sweep = flag(&mut i, bytes);
                let nx = number(&mut i, bytes);
                let ny = number(&mut i, bytes);
                let (ex, ey) = if rel { (x + nx, y + ny) } else { (nx, ny) };
                svg_arc(&mut p, x * k, y * k, rx * k, ry * k, rot, large, sweep, ex * k, ey * k);
                x = ex;
                y = ey;
                prev_cmd = b'A';
            }
            b'Z' => {
                p.close();
                x = sx;
                y = sy;
                prev_cmd = b'Z';
                cmd = b' ';
            }
            _ => {
                // Unknown command: bail out to avoid an infinite loop.
                break;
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
