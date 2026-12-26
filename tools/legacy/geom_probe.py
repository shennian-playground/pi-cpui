#!/usr/bin/env python3
"""Element-geometry probe: dump every visible element rect from pi-web.

Position/size is the target. This walks the DOM, records tag/class/text
snippet + getBoundingClientRect + key computed styles for every visible
element, so cpui layout can be compared element by element instead of
by pixel percentages (content differences pollute pixel diff).

Usage:
  python3 tools/geom_probe.py [--widths 1280,800,641,360] [--height 800]
      [--click "pi-cpui-test>只回复两个字"] [--out /tmp/geom]
Output: <out>/<w>/elements.json + elements.txt (sorted by y,x)
"""
import argparse, json
from pathlib import Path

JS = """() => {
  const out = [];
  const walk = (el, depth) => {
    const r = el.getBoundingClientRect();
    const cs = getComputedStyle(el);
    const visible = r.width > 0 && r.height > 0 && cs.display !== 'none'
      && cs.visibility !== 'hidden';
    if (visible) {
      const text = (el.children.length === 0 ? (el.textContent || '') : '')
        .trim().slice(0, 40);
      out.push({tag: el.tagName.toLowerCase(),
        cls: (el.className && el.className.baseVal !== undefined
          ? el.className.baseVal : String(el.className || '')).slice(0, 80),
        text, depth,
        x: +r.x.toFixed(1), y: +r.y.toFixed(1),
        w: +r.width.toFixed(1), h: +r.height.toFixed(1),
        fontSize: cs.fontSize, padding: cs.padding, margin: cs.margin,
        gap: cs.gap, radius: cs.borderRadius, display: cs.display,
        flexDir: cs.flexDirection});
    }
    for (const c of el.children) walk(c, depth + 1);
  };
  walk(document.body, 0);
  return out;
}"""

def probe(url, w, h, click_text):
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
        els = page.evaluate(JS)
        browser.close()
    return els

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--widths", default="1280,800,641,360")
    ap.add_argument("--height", type=int, default=800)
    ap.add_argument("--web", default="http://127.0.0.1:30141")
    ap.add_argument("--click", default='')
    ap.add_argument("--out", default="/tmp/geom")
    args = ap.parse_args()
    out = Path(args.out)
    for w in [int(x) for x in args.widths.split(",") if x]:
        els = probe(args.web, w, args.height, args.click)
        d = out / str(w); d.mkdir(parents=True, exist_ok=True)
        (d / "elements.json").write_text(
            json.dumps(els, indent=1, ensure_ascii=False))
        lines = []
        for e in sorted(els, key=lambda e: (e["y"], e["x"])):
            lines.append(
                f"y={e['y']:7.1f} x={e['x']:7.1f} w={e['w']:7.1f} h={e['h']:6.1f} "
                f"{e['tag']}.{e['cls'][:48]} {e['text']!r} "
                f"fs={e['fontSize']} pad={e['padding']} gap={e['gap']}")
        (d / "elements.txt").write_text("\n".join(lines))
        print(f"w={w} elements={len(els)} -> {d}/elements.txt")

if __name__ == "__main__":
    main()
