#!/usr/bin/env python3
"""Extract pi-web i18n message packs into Rust const tables (mechanical)."""
import json, re
from pathlib import Path
SRC = Path("/mnt/shared/ref-project/agent/pi-web/lib/i18n/messages")
DST = Path("/mnt/shared/pi-cpui/src/lib")
LOCALES = {"en":"en","zh-CN":"zh_cn","zh-TW":"zh_tw","ko":"ko","ru":"ru","ar":"ar"}
pat = re.compile(r'^\s*"((?:[^"\\]|\\.)*)"\s*:\s*("(?:[^"\\]|\\.)*")\s*,?\s*$')
for loc, suffix in LOCALES.items():
    pairs = []
    for line in (SRC / f"{loc}.ts").read_text(encoding="utf-8").splitlines():
        m = pat.match(line)
        if m:
            pairs.append((json.loads('"'+m.group(1)+'"'), json.loads(m.group(2))))
    target = DST / f"lib_i18n_messages_{suffix}.rs"
    cur = target.read_text(encoding="utf-8")
    if "pub const MESSAGES" in cur:
        print("skip", loc, len(pairs)); continue
    rows = ",\n".join("    (%s, %s)" % (json.dumps(k, ensure_ascii=False), json.dumps(v, ensure_ascii=False)) for k, v in pairs)
    code = "\npub const MESSAGE_COUNT: usize = %d;\npub const MESSAGES: [(&str, &str); %d] = [\n%s,\n];\npub fn message(key: &str) -> Option<&'static str> {\n    MESSAGES.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)\n}\n" % (len(pairs), len(pairs), rows)
    target.write_text(cur + code, encoding="utf-8")
    print("gen", loc, len(pairs))
