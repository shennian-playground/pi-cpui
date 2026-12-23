#!/usr/bin/env python3
"""Audit pi-web -> pi-cpui translation coverage. Counts files/lines, flags stubs."""
import os,sys
SRC="/mnt/shared/ref-project/agent/pi-web"
DST="/mnt/shared/pi-cpui/src"
PAIRS=[("lib","lib"),("hooks","hooks"),("components","components"),("app","app_routes")]
def lines(p):
    try: return sum(1 for _ in open(p,errors="ignore"))
    except: return 0
for s,d in PAIRS:
    sf=[os.path.join(r,f) for r,_,fs in os.walk(os.path.join(SRC,s)) for f in fs if f.endswith((".ts",".tsx"))]
    df=[os.path.join(r,f) for r,_,fs in os.walk(os.path.join(DST,d)) for f in fs if f.endswith(".rs") and f!="mod.rs"]
    stubs=sum(1 for p in df if lines(p)<=20)
    print(f"{s}: src {len(sf)} files {sum(lines(p) for p in sf)} lines | rust {len(df)} files {sum(lines(p) for p in df)} lines | stub<=20L {stubs}")
