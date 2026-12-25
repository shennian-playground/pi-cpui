#!/usr/bin/env python3
"""Depth audit: pi-web exported names vs pi-cpui Rust coverage, per file.

Usage: python3 tools/depth.py [pi-web-root]
Prints files sorted by missing exported names (camelCase -> snake_case
absent from the Rust file). A name present only in a comment still counts
as present, so treat this as a floor, not proof of depth.
"""
import pathlib, re, sys

SRC = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "/mnt/shared/ref-project/agent/pi-web")
ROOT = pathlib.Path(__file__).resolve().parent.parent / "src"

def kebab(s):
    return s.replace("_", "-")

def snake(s):
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", s)
    return s.lower()

rows = []
for rs in sorted(ROOT.rglob("*.rs")):
    rel = rs.relative_to(ROOT)
    if rel.name in ("mod.rs", "root.rs", "markdown.rs", "theme.rs", "model.rs", "main.rs", "lib.rs") or "i18n" in rel.name:
        continue
    stem = kebab(rs.stem)
    pascal = "".join(part.capitalize() for part in stem.split("-"))
    own = rel.parts[0] if len(rel.parts) > 1 else ""
    dirs = [own] + [d for d in ("lib", "components", "hooks", "app") if d != own]
    cands = []
    for d in dirs:
        for name in (stem, pascal):
            for ext in (".ts", ".tsx"):
                p = SRC / d / (name + ext)
                if p.exists():
                    cands.append(p)
    if not cands:
        continue
    st = cands[0].read_text(errors="ignore")
    rt = rs.read_text(errors="ignore")
    exports = set(re.findall(r"export\s+(?:async\s+)?function\s+(\w+)", st)) | set(
        re.findall(r"export\s+const\s+(\w+)\s*=", st))
    missing = sorted(e for e in exports if snake(e) not in rt and e not in rt)
    rows.append((rel.as_posix(), len(st.splitlines()), len(rt.splitlines()),
                 len(exports), missing, rt.count("TODO(untranslated)"), rt.count("#[test]")))

rows.sort(key=lambda r: (-len(r[4]), -r[1]))
print(f"files {len(rows)} exports {sum(r[3] for r in rows)} "
      f"missing-name {sum(len(r[4]) for r in rows)} todos {sum(r[5] for r in rows)}")
for rel, sl, rl, ex, missing, todo, tests in rows:
    if missing:
        print(f"{rel} src={sl} rust={rl} exports={ex} missing={len(missing)} todo={todo} tests={tests} {missing}")
