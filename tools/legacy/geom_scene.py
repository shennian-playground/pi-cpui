#!/usr/bin/env python3
"""Advanced geometry alignment: extract named landmarks from web
elements.json for a scene and compare with cpui layout constants.
Scenes: chat, model, skills, settings. Reports dx/dy/dw/dh per landmark."""
import argparse, json, sys
SCENES = {
 "model": [
  ("surface","settings-dialog-surface"),("header","settings-dialog-header"),
  ("tabs","settings-section-tabs"),("tab0","settings-section-tab"),
  ("close","settings-dialog-close"),("title","settings-dialog-title"),
  ("main","settings-dialog-main"),("sidebar","config-sidebar"),
  ("sidebar_list","config-sidebar-list"),("item0","config-sidebar-item"),
  ("detail","config-detail"),("detail_stack","config-detail-stack"),
  ("field0","config-field"),("footer","config-footer"),
 ],
 "chat": [
  ("sidebar","session-sidebar"),("brand","sidebar-brand"),
  ("new_button","sidebar-new-button"),("group","session-tree-group"),
  ("session","session-tree-session"),("composer","chat-composer-row"),
  ("controls","chat-input-controls"),("textarea","chat-input-textarea"),
 ],
}
def main():
    ap=argparse.ArgumentParser(); ap.add_argument("--scene",default="model")
    ap.add_argument("--width",type=int,default=1280)
    ap.add_argument("--geom",default="/tmp/geom-model")
    a=ap.parse_args()
    els=json.load(open(f"{a.geom}/{a.width}/elements.json"))
    print(f"scene={a.scene} w={a.width} elements={len(els)}")
    for name,cls in SCENES[a.scene]:
        hit=[e for e in els if cls in e.get("cls","") and e["x"]<a.width]
        if not hit: print(f"{name:14} MISSING cls={cls}"); continue
        e=hit[0]
        print(f"{name:14} x={e['x']:.1f} y={e['y']:.1f} w={e['w']:.1f} h={e['h']:.1f} fs={e.get('fs')} pad={e.get('pad')} gap={e.get('gap')}")
if __name__=="__main__": main()
