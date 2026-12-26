#!/usr/bin/env python3
"""Mechanical visual diff: pi-web (real browser) vs pi-cpui (offline shot)
at the same CSS viewport, across every breakpoint.

Methodology (webclone-skill references/measurement-workflow.md):
same viewport + DPR for both sides, landmark geometry from the DOM,
pixel diff only as an auxiliary signal, regions reported separately,
raw numbers kept (no stretching mismatched sizes into a pass).

Breakpoints come from pi-web source: globals.css/sidebar.css media
queries max-width 380/480/640, min-width 641/960; JS compact < 960
(SPLIT_PANEL_MIN_WIDTH), mobile <= 640 (MOBILE_MAX_WIDTH). Each
breakpoint is sampled on both sides.

Usage:
  python3 tools/visual_diff.py [--widths 1280,800] [--height 800]
      [--session <session.jsonl>] [--out /tmp/visual-diff]
      [--web http://127.0.0.1:30141] [--skip-web] [--skip-cpui]
"""
import argparse, json, os, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_WIDTHS = [360, 380, 381, 480, 481, 640, 641, 800, 959, 960, 961, 1280, 1600]
# Position first: every landmark rect is the target; pixel diff is noise
# from content differences and only auxiliary.
LANDMARKS = {
    "sidebar": ".session-sidebar",
    "sidebar_header": ".sidebar-header",
    "brand": ".sidebar-brand",
    "files_section": ".sidebar-files-section",
    "files_head": ".sidebar-files-head",
    "composer_row": ".chat-composer-row",
    "new_session_brand": ".new-session-brand",
    "topbar": ".chat-top-bar, header",
    "session_row": ".session-tree-session",
    "group_header": ".session-tree-group",
    "composer": ".chat-composer",
    "composer_footer": ".chat-composer-footer, .composer-footer",
    "minimap": ".chat-minimap",
    "user_bubble": ".user-message, .message-user",
}

def web_shot(url, w, h, out_png, click_text=''):
    from playwright.sync_api import sync_playwright
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path="/usr/bin/google-chrome",
                                    args=["--no-sandbox"])
        ctx = browser.new_context(viewport={"width": w, "height": h},
                                  device_scale_factor=1)
        ctx.add_init_script(
            "try{localStorage.setItem('pi-theme','dark')}catch(e){}")
        page = ctx.new_page()
        page.goto(url, wait_until="networkidle", timeout=30000)
        page.wait_for_timeout(1200)
        if click_text:
            # Never send keys: the page may share a live session.
            for part in click_text.split('>'):
                try:
                    page.get_by_text(part.strip(), exact=False).first.click(timeout=3000)
                except Exception:
                    break
                page.wait_for_timeout(1500)
        rects = page.evaluate("""(sels) => {
          const out = {};
          for (const [name, sel] of Object.entries(sels)) {
            const el = document.querySelector(sel);
            if (!el) { out[name] = null; continue; }
            const r = el.getBoundingClientRect();
            const cs = getComputedStyle(el);
            out[name] = {x: r.x, y: r.y, w: r.width, h: r.height,
                         fontSize: cs.fontSize, padding: cs.padding,
                         gap: cs.gap, borderRadius: cs.borderRadius};
          }
          out.__viewport = {innerWidth, innerHeight, dpr: devicePixelRatio};
          return out;
        }""", LANDMARKS)
        page.screenshot(path=str(out_png))
        browser.close()
    return rects

def cpui_shot(w, h, out_png, session):
    ppm = out_png.with_suffix(".ppm")
    env = dict(os.environ, PI_CPUI_SHOT_END="1", PI_CPUI_CWD="/tmp")
    if session:
        env["PI_CPUI_SHOT_SESSION"] = session
    subprocess.run(["cargo", "run", "-q", "--example", "shot", "--",
                    str(w), str(h), "1", str(ppm)],
                   cwd=ROOT, env=env, check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    from PIL import Image
    Image.open(ppm).save(out_png)

def regions(w, h):
    top = 44 if w <= 640 else 36
    regs = {"topbar": (0, 0, w, top), "composer_zone": (0, h - 130, w, h)}
    if w > 640:
        regs["sidebar"] = (0, top, 260, h)
        regs["chat"] = (260, top, w - 36, h - 130)
        regs["minimap"] = (w - 36, top, w, h)
    else:
        regs["chat"] = (0, top, w, h - 130)
    return regs

def diff_region(a, b, box, threshold=24):
    import numpy as np
    x0, y0, x1, y1 = box
    aa = np.asarray(a.crop(box), dtype=np.int16)
    bb = np.asarray(b.crop(box), dtype=np.int16)
    mask = np.abs(aa - bb).max(axis=2) > threshold
    return round(float(mask.mean()) * 100, 2), mask

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--widths", default=",".join(map(str, DEFAULT_WIDTHS)))
    ap.add_argument("--height", type=int, default=800)
    ap.add_argument("--session", default="")
    ap.add_argument("--out", default="/tmp/visual-diff")
    ap.add_argument("--web", default="http://127.0.0.1:30141")
    ap.add_argument("--click", default='', help='session title to open on web side')
    ap.add_argument("--skip-web", action="store_true")
    ap.add_argument("--skip-cpui", action="store_true")
    args = ap.parse_args()
    from PIL import Image
    import numpy as np
    out = Path(args.out); out.mkdir(parents=True, exist_ok=True)
    report = {}
    for w in [int(x) for x in args.widths.split(",") if x]:
        h = args.height
        d = out / str(w); d.mkdir(exist_ok=True)
        entry = {"width": w, "height": h}
        if not args.skip_web:
            entry["landmarks"] = web_shot(args.web, w, h, d / "web.png", args.click)
        if not args.skip_cpui:
            cpui_shot(w, h, d / "cpui.png", args.session)
        web_p, cpui_p = d / "web.png", d / "cpui.png"
        if web_p.exists() and cpui_p.exists():
            a = Image.open(web_p).convert("RGB")
            b = Image.open(cpui_p).convert("RGB")
            entry["sizes"] = {"web": a.size, "cpui": b.size}
            if a.size == b.size:
                pct, mask = diff_region(a, b, (0, 0, w, h))
                entry["diff_pct"] = pct
                entry["regions"] = {name: diff_region(a, b, box)[0]
                                    for name, box in regions(w, h).items()}
                heat = np.zeros((h, w, 3), dtype=np.uint8)
                heat[mask] = [255, 40, 40]
                heat[~mask] = (np.asarray(a) // 3)[~mask]
                Image.fromarray(heat).save(d / "diff.png")
                side = Image.new("RGB", (w * 2 + 8, h), (255, 0, 255))
                side.paste(a, (0, 0)); side.paste(b, (w + 8, 0))
                side.save(d / "side.png")
            else:
                entry["diff_pct"] = None
                entry["note"] = "size mismatch, not stretched"
        report[str(w)] = entry
        lm = (entry.get("landmarks") or {}).get("composer_row")
        if lm:
            print(f"  composer_row web x={lm['x']:.0f} w={lm['w']:.0f} h={lm['h']:.0f} right_gap={w - lm['x'] - lm['w']:.0f}")
        regs = entry.get("regions", {})
        print(f"w={w:5d} diff={entry.get('diff_pct')}% " +
              " ".join(f"{k}={v}%" for k, v in regs.items()))
    (out / "report.json").write_text(json.dumps(report, indent=1, ensure_ascii=False))
    print(f"report: {out}/report.json")

if __name__ == "__main__":
    main()
