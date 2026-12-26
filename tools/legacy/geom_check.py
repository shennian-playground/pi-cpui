#!/usr/bin/env python3
"""Geometry checklist: assert cpui landmark positions against web probe.

Reads /tmp/geom/<w>/elements.json (geom_probe.py) and a cpui landmark
table (tools/geom_cpui.json, hand-maintained from layout constants /
shot measurements), prints per-element dx/dy/dw/dh and fails over tol.

Usage: python3 tools/geom_check.py [--width 1280] [--tol 1]
"""
import argparse, json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--width", type=int, default=1280)
    ap.add_argument("--tol", type=float, default=1.0)
    ap.add_argument("--geom", default="/tmp/geom")
    args = ap.parse_args()
    web = json.loads((Path(args.geom) / str(args.width)
                      / "elements.json").read_text())
    table = json.loads((ROOT / "tools" / "geom_cpui.json").read_text())
    rows = table.get(str(args.width), {})
    bad = 0
    for name, spec in rows.items():
        sel = spec["web"]
        hit = next((e for e in web
                    if sel in e["cls"] or e["text"] == sel), None)
        if hit is None:
            print(f"{name:24s} WEB MISSING sel={sel}")
            bad += 1
            continue
        d = {k: round(spec["cpui"][k] - hit[k], 1)
             for k in ("x", "y", "w", "h")}
        flag = "OK " if max(abs(v) for v in d.values()) <= args.tol else "BAD"
        if flag == "BAD":
            bad += 1
        print(f"{name:24s} {flag} web=({hit['x']},{hit['y']},{hit['w']}x{hit['h']}) "
              f"cpui={tuple(spec['cpui'][k] for k in ('x','y','w','h'))} d={d}")
    print(f"bad={bad}/{len(rows)}")
    raise SystemExit(1 if bad else 0)

if __name__ == "__main__":
    main()
