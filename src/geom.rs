//! Layout geometry recorder: components tag key containers with a name and
//! their last-frame rect; examples/shot.rs dumps them as JSON so
//! tools/geom_compare.py can diff against web elements.json (same method as
//! the browser DOM probe, but for cpui).

use std::cell::RefCell;

use cpui::{Rect, Response};

thread_local! {
    static RECTS: RefCell<Vec<(String, [f32; 4])>> = const { RefCell::new(Vec::new()) };
}

pub fn record(name: &str, r: Rect) {
    RECTS.with(|m| {
        let mut m = m.borrow_mut();
        let v = [r.x, r.y, r.w, r.h];
        if let Some(slot) = m.iter_mut().find(|(n, _)| n == name) {
            slot.1 = v;
        } else {
            m.push((name.to_string(), v));
        }
    });
}

/// Record the container's rect from `children_with_response`.
pub fn tag<T>(name: &str, out: (T, Response)) -> T {
    record(name, out.1.rect());
    out.0
}

pub fn record_first(name: &str, r: Rect) {
    RECTS.with(|m| {
        let mut m = m.borrow_mut();
        // Keep the topmost non-zero rect (first frame rects are 0).
        if r.w <= 0.0 { return; }
        if let Some(slot) = m.iter_mut().find(|(n, _)| n == name) {
            if slot.1[2] <= 0.0 || r.y < slot.1[1] { slot.1 = [r.x, r.y, r.w, r.h]; }
        } else {
            m.push((name.to_string(), [r.x, r.y, r.w, r.h]));
        }
    });
}

/// The last recorded rect for `name` (x, y, w, h), if any.
pub fn get(name: &str) -> Option<[f32; 4]> {
    RECTS.with(|m| m.borrow().iter().find(|(n, _)| n == name).map(|(_, r)| *r))
}

pub fn clear() {
    RECTS.with(|m| m.borrow_mut().clear());
}

pub fn write_json(path: &str) {
    RECTS.with(|m| {
        let mut out = String::from("{\n");
        for (i, (name, [x, y, w, h])) in m.borrow().iter().enumerate() {
            if i > 0 {
                out.push_str(",\n");
            }
            out.push_str(&format!(
                "  \"{name}\": {{\"x\": {x:.1}, \"y\": {y:.1}, \"w\": {w:.1}, \"h\": {h:.1}}}"
            ));
        }
        out.push_str("\n}\n");
        let _ = std::fs::write(path, out);
    });
}
