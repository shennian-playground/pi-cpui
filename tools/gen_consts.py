#!/usr/bin/env python3
"""Mechanically extract simple export const literals from pi-web lib into Rust modules."""
import os,re
SRC="/mnt/shared/ref-project/agent/pi-web/lib"
DST="/mnt/shared/pi-cpui/src/lib"
pat=re.compile(r'export const ([A-Z][A-Z0-9_]*)(?::[^=]+)?=\s*("[^"]*"|\'[^\']*\'|-?\d[\d_]*(?:\.\d+)?(?:\s*\*\s*\d[\d_]*)*|true|false)\s*;')
added=0
for f in sorted(os.listdir(SRC)):
    if not f.endswith(".ts"): continue
    rust=os.path.join(DST,f[:-3].replace("-","_")+".rs")
    if f=="markdown.ts": rust=os.path.join(DST,"markdown_lib.rs")
    if not os.path.exists(rust): continue
    src=open(os.path.join(SRC,f),errors="ignore").read()
    cur=open(rust).read()
    lines=[]
    for name,val in pat.findall(src):
        if f"const {name}" in cur: continue
        if val.startswith(('"',"'")):
            v='"'+val[1:-1].replace('"','\\"')+'"'; typ="&str"
        elif val in ("true","false"): v=val; typ="bool"
        elif "." in val: v=val.replace("_",""); typ="f64"
        else: v=val.replace("_",""); typ="i64"
        lines.append(f"pub const {name}: {typ} = {v};")
    if lines:
        open(rust,"a").write("\n// extracted consts (gen_consts.py)\n"+"\n".join(lines)+"\n")
        added+=len(lines); print(f,len(lines))
print("total added",added)
