#!/usr/bin/env python3
"""Pixel-diff two same-size frames, per region, with tolerance knobs.

Visual-regression pattern (Playwright): golden baseline in repo,
three tolerance knobs, exit code for CI.
  --threshold N   per-pixel channel-sum delta counted as differing
                  (default 24, roughly Playwright threshold 0.03*765)
  --max-ratio R   allowed differing-pixel fraction (default 0.01)
  --grid N        region grid for the report (default 4)

Reference: golden baseline or webclone capture.
Target: CPUI offscreen shot (examples/shot.rs).
PNG inputs are converted via ImageMagick; PPM read directly.
Both frames must share logical size and scale, and state must be
aligned first (theme/session/scroll) or the ratio is meaningless.

Usage: tools/diff.py reference.png target.png [--max-ratio 0.01]
Exit 0 within tolerance, 1 over, 2 usage/size error.
"""

import subprocess
import sys
from pathlib import Path


def read_frame(path: Path):
    if path.suffix.lower() == ".png":
        data = subprocess.run(
            ["convert", str(path), "ppm:-"], capture_output=True, check=True
        ).stdout
    else:
        data = path.read_bytes()
    # PPM header: P6, optional comments, "W H", maxval, single whitespace.
    tokens = []
    i = 0
    while len(tokens) < 4:
        while data[i : i + 1].isspace():
            i += 1
        if data[i : i + 1] == b"#":
            i = data.index(b"\n", i)
            continue
        j = i
        while not data[j : j + 1].isspace():
            j += 1
        tokens.append(data[i:j])
        i = j
    assert tokens[0] == b"P6", f"{path}: not P6 PPM"
    width, height = int(tokens[1]), int(tokens[2])
    assert tokens[3] == b"255"
    return width, height, data[i + 1 :]


def main() -> None:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    opts = dict(
        a[2:].split("=", 1) if "=" in a else (a[2:], "1")
        for a in sys.argv[1:]
        if a.startswith("--")
    )
    if len(args) != 2:
        print(__doc__)
        sys.exit(2)
    threshold = int(opts.get("threshold", 24))
    max_ratio = float(opts.get("max-ratio", 0.01))
    grid = int(opts.get("grid", 4))

    ref = read_frame(Path(args[0]))
    tgt = read_frame(Path(args[1]))
    if ref[:2] != tgt[:2]:
        print(f"size mismatch {ref[:2]} vs {tgt[:2]}")
        sys.exit(2)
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
            if (
                abs(a[i] - b[i]) + abs(a[i + 1] - b[i + 1]) + abs(a[i + 2] - b[i + 2])
                > threshold
            ):
                diff += 1
                regions[gy][gx] += 1

    ratio = diff / (width * height)
    print(f"{width}x{height} differing pixels: {ratio:.2%} (allowed {max_ratio:.2%})")
    for gy in range(grid):
        print("  ".join(f"{regions[gy][gx] / totals[gy][gx]:6.1%}" for gx in range(grid)))
    sys.exit(0 if ratio <= max_ratio else 1)


if __name__ == "__main__":
    main()
