#!/usr/bin/env python3
"""UI-level comparison: geometry landmarks + clustered pixel diff in one report.

1. Runs the CPUI shot with PI_CPUI_SHOT_GEOM to dump measured rects.
2. Compares named landmarks against the browser DOM probe (elements.json).
3. Computes pixel diff and clusters it (dilated connected components) into
   bounding boxes with area + region, so a mismatch reads as "this block is
   off by N px" instead of a raw percentage.

Usage:
  python3 tools/ui_diff.py --scene model --width 1280
  python3 tools/ui_diff.py --scene chat --width 800 \
      --session ~/.pi/agent/sessions/...jsonl
"""
import argparse, json, os, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

SCENES = {
    "model": {
        "panel": "模型",
        "web_elements": "/tmp/geom-model/{w}/elements.json",
        "web_png": "/tmp/visual-model/{w}/web.png",
        "landmarks": [
            ("surface", "settings-dialog-surface", "surface"),
            ("header", "settings-dialog-header", "header"),
            ("close", "settings-dialog-close", "close"),
            ("banner", "enabled-models-banner", "cfg_banner"),
            ("sidebar", "config-sidebar", "cfg_sidebar"),
            ("detail", "config-detail", "cfg_detail"),
            ("footer", "config-footer", "footer"),
            ("save", "config-footer-actions", "save"),
        ],
        "focus": "surface",
        "zones": {
            "header": (0, 0, 1, 116),
            "sidebar": (0, 116, 341, 800),
            "detail": (341, 116, 1180, 683),
            "footer": (0, 683, 1, 800),
        },
    },
    "general": {
        "panel": "设置",
        "web_elements": "/tmp/geom-general/{w}/elements.json",
        "web_png": "/tmp/visual-general/{w}/web.png",
        "landmarks": [
            ("surface", "settings-dialog-surface", "surface"),
            ("header", "settings-dialog-header", "header"),
            ("close", "settings-dialog-close", "close"),
        ],
        "focus": "surface",
        "zones": {"header": (0, 0, 1, 116), "body": (0, 116, 1, 800)},
    },
    "chat": {
        "panel": "",
        "web_elements": "/tmp/geom/{w}/elements.json",
        "web_png": "/tmp/visual-diff-test/{w}/web.png",
        "landmarks": [
            ("sidebar", "session-sidebar", "sidebar"),
            ("composer_row", "chat-composer-row", "composer_row"),
            ("controls", "chat-input-controls", "controls"),
            ("files_section", "sidebar-files-section", "files_section"),
            ("files_head", "sidebar-files-head", "files_head"),
            ("topbar", "sidebar-header", "topbar"),
        ],
        "zones": {
            "topbar": (0, 0, 1, 36),
            "sidebar": (0, 36, 260, 800),
            "composer": (260, 660, 1, 800),
            "chat": (260, 36, 1244, 660),
            "minimap": (1244, 36, 1, 800),
        },
    },
}

def run_cpui(scene, w, h, session, panel_override):
    cfg = SCENES[scene]
    ppm = f"/tmp/ui-diff-{scene}-{w}.ppm"
    geom = f"/tmp/ui-diff-{scene}-{w}.json"
    env = dict(os.environ, PI_CPUI_SHOT_GEOM=geom, PI_CPUI_CWD="/tmp")
    panel = panel_override or cfg["panel"]
    if panel:
        env["PI_CPUI_SHOT_PANEL"] = panel
    if scene == "chat":
        env["PI_CPUI_SHOT_END"] = "1"
        if session:
            env["PI_CPUI_SHOT_SESSION"] = session
    subprocess.run(["cargo", "run", "-q", "--example", "shot", "--",
                    str(w), str(h), "1", ppm], cwd=ROOT, env=env,
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    from PIL import Image
    png = ppm.replace(".ppm", ".png")
    Image.open(ppm).save(png)
    return png, json.loads(Path(geom).read_text())

def find_web(els, sel, vw):
    for e in els:
        if e["x"] > vw + 1:
            continue
        if sel in e.get("cls", "") or e.get("text") == sel:
            return e
    return None

def region_of(box, zones, w):
    cx = (box[0] + box[2]) / 2
    cy = (box[1] + box[3]) / 2
    for name, (x0, y0, x1, y1) in zones.items():
        if x0 <= cx <= (w if x1 <= 1 else x1) and y0 <= cy <= (800 if y1 == 800 else y1):
            return name
    return "other"

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--scene", default="model", choices=SCENES.keys())
    ap.add_argument("--width", type=int, default=1280)
    ap.add_argument("--height", type=int, default=800)
    ap.add_argument("--session", default="")
    ap.add_argument("--panel", default="")
    ap.add_argument("--tol", type=float, default=2.0)
    ap.add_argument("--top", type=int, default=8)
    args = ap.parse_args()
    w, h = args.width, args.height
    cfg = SCENES[args.scene]
    cpui_png, cpui_geom = run_cpui(args.scene, w, h, args.session, args.panel)

    # 1. geometry landmarks
    els_path = Path(cfg["web_elements"].format(w=w))
    bad = 0
    if els_path.exists():
        els = json.loads(els_path.read_text())
        print(f"== geometry @ {w}x{h} (web {len(els)} elements, cpui {len(cpui_geom)} tags) ==")
        for name, sel, cpui_name in cfg["landmarks"]:
            web = find_web(els, sel, w)
            cp = cpui_geom.get(cpui_name)
            if web is None or cp is None:
                print(f"  {name:14s} SKIP web={'ok' if web else 'missing'} cpui={'ok' if cp else 'missing'}")
                continue
            d = {k: round(cp[k] - web[k], 1) for k in ("x", "y", "w", "h")}
            ok = max(abs(v) for v in d.values()) <= args.tol
            bad += 0 if ok else 1
            print(f"  {'OK ' if ok else 'BAD'} {name:14s} web=({web['x']:.0f},{web['y']:.0f},{web['w']:.0f}x{web['h']:.0f}) "
                  f"cpui=({cp['x']:.0f},{cp['y']:.0f},{cp['w']:.0f}x{cp['h']:.0f}) d={d}")
    else:
        print(f"== geometry skipped: {els_path} missing (run tools/geom_probe.py) ==")

    # 2. pixel diff clusters
    web_png = Path(cfg["web_png"].format(w=w))
    if not web_png.exists():
        print(f"== pixels skipped: {web_png} missing ==")
        sys.exit(1 if bad else 0)
    import numpy as np
    from PIL import Image, ImageDraw
    from scipy import ndimage
    a = np.asarray(Image.open(web_png).convert("RGB"), dtype=np.int16)
    b = np.asarray(Image.open(cpui_png).convert("RGB"), dtype=np.int16)
    if a.shape != b.shape:
        print("size mismatch", a.shape, b.shape)
        sys.exit(1)
    delta = np.abs(a - b).max(axis=2)
    mask = delta > 24
    full_mask = mask
    focus = cfg.get("focus")
    if focus and focus in cpui_geom:
        r = cpui_geom[focus]
        fx0, fy0 = max(0, int(r["x"])), max(0, int(r["y"]))
        fx1, fy1 = min(w, int(r["x"] + r["w"])), min(h, int(r["y"] + r["h"]))
        inside = mask[fy0:fy1, fx0:fx1]
        outside = full_mask.copy(); outside[fy0:fy1, fx0:fx1] = False
        print(f"== pixels @ {w}x{h}: inside {focus} {inside.mean()*100:.2f}% | backdrop {outside.mean()*100:.2f}% | full {mask.mean()*100:.2f}% ==")
        mask = np.zeros_like(mask); mask[fy0:fy1, fx0:fx1] = inside
    else:
        print(f"== pixels @ {w}x{h}: diff {mask.mean()*100:.2f}% ==")
    merged = ndimage.binary_dilation(mask, iterations=2)
    lab, n = ndimage.label(merged, structure=np.ones((3, 3)))
    objs = ndimage.find_objects(lab)
    clusters = []
    for i, sl in enumerate(objs, 1):
        if sl is None:
            continue
        ys, xs = sl
        sub = mask[ys, xs] & (lab[ys, xs] == i)
        area = int(sub.sum())
        if area < 8:
            continue
        box = (xs.start, ys.start, xs.stop - 1, ys.stop - 1)
        mean = float(delta[ys, xs][sub].mean())
        clusters.append({"box": box, "area": area, "mean": round(mean, 1),
                         "region": region_of(box, cfg["zones"], w)})
    clusters.sort(key=lambda c: -c["area"])
    for c in clusters[: args.top]:
        x0, y0, x1, y1 = c["box"]
        print(f"  [{c['region']:8s}] box=({x0},{y0})-({x1},{y1}) {x1-x0+1}x{y1-y0+1} "
              f"px={c['area']} meanΔ={c['mean']}")
    # annotated overlay
    heat = (a // 3).astype(np.uint8)
    heat[full_mask] = [255, 40, 40]
    img = Image.fromarray(heat)
    dr = ImageDraw.Draw(img)
    for idx, c in enumerate(clusters[: args.top]):
        dr.rectangle(c["box"], outline=(255, 220, 0), width=1)
        dr.text((c["box"][0] + 2, max(0, c["box"][1] - 10)), str(idx + 1), fill=(255, 220, 0))
    img.save(f"/tmp/ui-diff-{args.scene}-{w}.png")
    small = img.resize((960, int(img.height * 960 / img.width)))
    small.save(f"/tmp/ui-diff-{args.scene}-{w}.jpg", quality=72)
    print(f"overlay: /tmp/ui-diff-{args.scene}-{w}.jpg")
    sys.exit(1 if bad else 0)

if __name__ == "__main__":
    main()
