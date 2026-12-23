#!/usr/bin/env python3
"""Pixel-diff two same-size frames, per region.

Reference frame: webclone capture screenshot (browser).
Target frame: CPUI offscreen shot (examples/shot.rs).
Both must share logical size and scale; convert PNG to PPM first
(ImageMagick: convert in.png out.ppm).

Reports overall differing-pixel ratio and a grid of region ratios,
so alignment work targets the worst region first. Pixel diff is
auxiliary evidence only; geometry and visual judgement decide.

Usage: tools/diff.py reference.ppm target.ppm [grid=4]
"""

import sys
from pathlib import Path


def read_ppm(path: Path):
    data = path.read_bytes()
    parts = data.split(b"\n", 3)
    assert parts[0] == b"P6", f"{path}: not P6 PPM"
    width, height = (int(x) for x in parts[1].split())
    assert parts[2] == b"255"
    return width, height, parts[3]


def main() -> None:
    ref = read_ppm(Path(sys.argv[1]))
    tgt = read_ppm(Path(sys.argv[2]))
    grid = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    assert ref[:2] == tgt[:2], f"size mismatch {ref[:2]} vs {tgt[:2]}"
    width, height, a, b = ref[0], ref[1], ref[2], tgt[2]

    regions = [[0] * grid for _ in range(grid)]
    totals = [[0] * grid for _ in range(grid)]
    diff = 0
    for y in range(height):
        gy = min(grid - 1, y * grid // height)
        row = y * width * 3
        for x in range(width):
            gx = min(grid - 1, x * grid // width)
            totals[gy][gx] += 1
            i = row + x * 3
            if abs(a[i] - b[i]) + abs(a[i + 1] - b[i + 1]) + abs(a[i + 2] - b[i + 2]) > 24:
                diff += 1
                regions[gy][gx] += 1

    print(f"{width}x{height} differing pixels: {diff / (width * height):.2%}")
    for gy in range(grid):
        print("  ".join(f"{regions[gy][gx] / totals[gy][gx]:6.1%}" for gx in range(grid)))


if __name__ == "__main__":
    main()
