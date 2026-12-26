#!/usr/bin/env python3
"""Reusable responsive geometry check for the CPUI settings dialog.

Renders the dialog at several widths through examples/shot.rs with
PI_CPUI_SHOT_GEOM, then asserts the recorded rects against pi-web's source
formulas (settings.css:1533 surface 1080x84vh max vw-16/vh-16; sidebar 240
incl 1px right border; @media <=640 full screen, tabs hidden, split column,
rows 44px).  Any fixed-width regression fails here before pixels are compared.
"""
import argparse, json, os, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOL = 1.5

def near(a, b):
    return abs(a - b) <= TOL

def shot(panel, w, h):
    ppm = f"/tmp/geom-resp-{panel}-{w}.ppm"
    geo = f"/tmp/geom-resp-{panel}-{w}.json"
    env = dict(os.environ, PI_CPUI_SHOT_PANEL=panel, PI_CPUI_SHOT_GEOM=geo,
               PI_CPUI_CWD="/tmp")
    subprocess.run(["cargo", "run", "-q", "--example", "shot", "--",
                    str(w), str(h), "1", ppm], cwd=ROOT, env=env,
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return json.loads(Path(geo).read_text())

def check(panel, w, h):
    g = shot(panel, w, h)
    phone = w <= 640
    exp_surface = (0 if phone else (w - min(1080, w - 16)) // 2,
                   0 if phone else (h - min((h * 84) // 100, h - 16)) // 2,
                   w if phone else min(1080, w - 16),
                   h if phone else min((h * 84) // 100, h - 16))
    errs = []
    def expect(name, vals):
        if name not in g:
            errs.append(f"{name} MISSING")
            return None
        r = g[name]
        got = (r["x"], r["y"], r["w"], r["h"])
        for i, k in enumerate("xywh"):
            if not near(got[i], vals[i]):
                errs.append(f"{name}.{k} got {got[i]:.1f} want {vals[i]:.1f}")
        return got
    s = expect("surface", exp_surface)
    if s:
        pad = 0 if phone else 1
        hd = expect("header", (s[0] + pad, s[1] + pad, s[2] - 2 * pad, 50))
        if panel == "设置":
            for absent in ("cfg_sidebar", "cfg_detail", "footer", "cfg_banner"):
                if absent in g:
                    errs.append(f"{absent} should not exist on general page")
        else:
            if panel == "模型":
                ph = expect("cfg_banner", (s[0] + pad, s[1] + pad + 51, s[2] - 2 * pad, 43))
                top = s[1] + pad + 51 + 43
            else:
                top = s[1] + pad + 51
            bottom = s[1] + s[3] - pad - 52
            if phone:
                expect("cfg_sidebar", (s[0], top, s[2], bottom - top))
                if "cfg_detail" in g:
                    errs.append("detail should be hidden on phone list pane")
            else:
                sb = expect("cfg_sidebar", (s[0] + 1, top, 239, bottom - top))
                if sb:
                    expect("cfg_detail", (sb[0] + 239 + 1, top, s[2] - 2 - 240, bottom - top))
            expect("footer", (s[0] + pad, bottom + 1, s[2] - 2 * pad, 51))
    status = "OK" if not errs else "BAD"
    print(f"{status} panel={panel} {w}x{h}" + ("" if not errs else " :: " + "; ".join(errs)))
    return not errs

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--widths", default="1280,800,641,360")
    ap.add_argument("--height", type=int, default=800)
    ap.add_argument("--panels", default="模型,技能,设置")
    a = ap.parse_args()
    ok = True
    for panel in a.panels.split(","):
        for w in (int(x) for x in a.widths.split(",") if x):
            ok = check(panel, w, a.height) and ok
    raise SystemExit(0 if ok else 1)

if __name__ == "__main__":
    main()
