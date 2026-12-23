#!/usr/bin/env python3
"""Catalog inline-style numbers from web components, mechanically.

Scans tsx files for style={{ ... }} objects and tallies numeric
properties (padding, fontSize, borderRadius, gap, height, width...)
per file. Output is a checklist for translating a component to CPUI:
every number the web side uses, with frequency, so alignment work
compares against source values instead of memory.

Usage: tools/extract_styles.py [pi-web-path] [component...]
Writes docs/样式数值表.md
"""

import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PI_WEB = Path(sys.argv[1] if len(sys.argv) > 1 else "/mnt/shared/ref-project/agent/pi-web")
COMPONENTS = sys.argv[2:] or [
    "components/AppShell.tsx",
    "components/SessionSidebar.tsx",
    "components/ChatWindow.tsx",
    "components/MessageView.tsx",
    "components/ChatInput.tsx",
]

PROP = re.compile(
    r"\b(padding|margin|fontSize|borderRadius|gap|height|width|minWidth|maxWidth|"
    r"minHeight|maxHeight|lineHeight|top|left|right|bottom)\s*:\s*"
    r"(\"[^\"]*\"|'[^']*'|[\d.]+)"
)


def main() -> None:
    out = [
        "# 样式数值表（机械抽取）",
        "",
        "由 tools/extract_styles.py 从 pi-web 内联样式抽取。",
        "翻译组件时逐项对照；条件表达式里的值需人工看原处。",
        "",
    ]
    for rel in COMPONENTS:
        path = PI_WEB / rel
        if not path.exists():
            out.append(f"## {rel}\n\n（不存在）\n")
            continue
        text = path.read_text(errors="ignore")
        per_prop: dict[str, Counter] = defaultdict(Counter)
        for prop, value in PROP.findall(text):
            per_prop[prop][value.strip("\"'")] += 1
        out.append(f"## {rel}（{len(text.splitlines())} 行）\n")
        out.append("| 属性 | 值×次数 |")
        out.append("|---|---|")
        for prop in sorted(per_prop):
            values = "，".join(
                f"{v}×{n}" for v, n in per_prop[prop].most_common(12)
            )
            out.append(f"| {prop} | {values} |")
        out.append("")
    dest = ROOT / "docs" / "样式数值表.md"
    dest.write_text("\n".join(out))
    print(f"wrote {dest}")


if __name__ == "__main__":
    main()
