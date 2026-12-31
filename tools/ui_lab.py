#!/usr/bin/env python3
"""ui_lab — pi-web vs pi-cpui 的 UI 级比对统一流水线。

三层：
  1) 几何（主）：浏览器 DOM probe → elements.json；CPUI 用 shot + PI_CPUI_SHOT_GEOM
     导出布局 rect（src/geom.rs），按 scene 的 landmark 表逐项比 x/y/w/h。
  2) 响应式公式：对设置弹窗跨 panel × 宽度断言 pi-web CSS 规则（1080/84vh、
     <=640 全屏单栏、sidebar 240 含边框等）。
  3) 像素（辅）：差分连通域聚类，给出 bbox/面积/均值Δ/区域，区分
     inside(focus)/backdrop；输出 overlay jpg 与 report.json。

子命令：
  probe      仅抓 web 侧（截图 + DOM 元素几何）到 --base/<scene>/<w>/
  audit      单场景单宽度：CPUI 渲染 + 几何 + 像素聚类 + 报告（缺 web 时自动 probe）
  responsive 设置弹窗响应式公式检查（默认 模型/技能/设置 × 1280/800/641/360）
  pipeline   全量：responsive + 指定 scene 审计 + 汇总
示例：
  python3 tools/ui_lab.py audit --scene model --width 1280
  python3 tools/ui_lab.py audit --scene chat --width 800 --session ~/.pi/agent/sessions/x.jsonl
  python3 tools/ui_lab.py pipeline --session ~/.pi/agent/sessions/x.jsonl
"""
import argparse, json, os, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = Path("/tmp/ui-lab")
# pi-web 源码断点全集（380/480/640/960，±1 边界），沿用 legacy/visual_diff.py。
BREAKPOINT_WIDTHS = [360, 380, 381, 480, 481, 640, 641, 800, 959, 960, 961, 1280, 1600]
WEB_URL = "http://127.0.0.1:30141"
HEIGHT = 800

# ── scene 配置（唯一真源：加场景只改这里） ──────────────────────────────────
SCENES = {
    "new": {
        "panel": "",
        "aria": "",
        "click": "",
        "focus": None,
        "landmarks": [
            ("hero", "new-session-hero", "hero"),
            ("hero_inner", "new-session-hero-inner", "hero_inner"),
            ("hero_brand", "new-session-brand", "hero_brand"),
            ("hero_logo", "new-session-logo", "hero_logo"),
            ("hero_meta", "new-session-meta", "hero_meta"),
            ("hero_context", "new-session-context", "hero_context"),
            ("hero_project", "project-picker is-inline", "hero_project"),
            ("composer_row", "chat-composer-row", "composer_row"),
            ("controls", "chat-input-controls", "controls"),
            ("sessions_panel", "sidebar-sessions-panel", "sessions_panel"),
            ("files_panel", "sidebar-files-panel", "files_panel"),
        ],
        "zones": {
            "topbar": (0, 0, 1, 36),
            "sidebar": (0, 36, 260, 800),
            "hero": (260, 300, 1280, 415),
            "composer": (260, 660, 1, 800),
        },
        "env": {},
    },
    "chat": {
        "panel": "",
        "aria": "",
        "click": "pi-cpui-test>只回复两个字",
        # web probe: the seeded text has no match on the live site, so open
        # the first listed session row instead to land on a real chat page.
        "first_session": True,
        "focus": None,
        "landmarks": [
            ("sessions_panel", "sidebar-sessions-panel", "sessions_panel"),
            ("files_panel", "sidebar-files-panel", "files_panel"),
            ("files_section", "sidebar-files-section", "files_section"),
            ("files_head", "sidebar-files-head", "files_head"),
            ("composer_row", "chat-composer-row", "composer_row"),
            ("controls", "chat-input-controls", "controls"),
        ],
        "zones": {
            "topbar": (0, 0, 1, 36),
            "sidebar": (0, 36, 260, 800),
            "composer": (260, 660, 1, 800),
            "chat": (260, 36, 1244, 660),
            "minimap": (1244, 36, 1, 800),
        },
        "env": {"PI_CPUI_SHOT_END": "1"},
    },
    "model": {
        "panel": "模型",
        "aria": "模型",
        "focus": "surface",
        "landmarks": [
            ("surface", "settings-dialog-surface", "surface"),
            ("header", "settings-dialog-header", "header"),
            ("close", "settings-dialog-close", "close"),
            ("tabs", "settings-section-tabs", "cfg_tabs"),
            ("banner", "enabled-models-banner", "cfg_banner"),
            ("sidebar", "config-sidebar", "cfg_sidebar"),
            ("sidebar_item", "config-sidebar-item", "cfg_sidebar_item"),
            ("model_row", "models-sidebar-indented-item", "cfg_model_row"),
            ("detail", "config-detail", "cfg_detail"),
            ("footer", "config-footer", "footer"),
            ("save", "config-footer-actions", "save"),
            ("field", "config-field", "cfg_field"),
        ],
        "zones": {
            "header": (0, 0, 1, 116),
            "sidebar": (0, 116, 341, 800),
            "detail": (341, 116, 1180, 683),
            "footer": (0, 683, 1, 800),
        },
        "env": {},
    },
    "skills": {
        "panel": "技能",
        "aria": "技能",
        "focus": "surface",
        "landmarks": [
            ("surface", "settings-dialog-surface", "surface"),
            ("header", "settings-dialog-header", "header"),
            ("close", "settings-dialog-close", "close"),
            ("tabs", "settings-section-tabs", "cfg_tabs"),
            ("sidebar", "config-sidebar", "cfg_sidebar"),
            ("sidebar_item", "config-sidebar-item", "cfg_sidebar_item"),
            ("detail", "config-detail", "cfg_detail"),
            ("footer", "config-footer", "footer"),
        ],
        "zones": {},
        "env": {},
    },
    "agents": {
        "panel": "子代理",
        "aria": "设置",
        "tab": "子代理",
        "focus": "surface",
        "landmarks": [
            ("surface", "settings-dialog-surface", "surface"),
            ("header", "settings-dialog-header", "header"),
            ("close", "settings-dialog-close", "close"),
            ("tabs", "settings-section-tabs", "cfg_tabs"),
            ("feature", "agents-feature-setting", "agents_feature"),
            ("detail_header", "config-detail-header", "cfg_detail_header"),
            ("sidebar", "config-sidebar", "cfg_sidebar"),
            ("sidebar_item", "config-sidebar-item", "cfg_sidebar_item"),
            ("detail", "config-detail", "cfg_detail"),
            ("footer", "config-footer", "footer"),
            ("field", "config-field", "cfg_field"),
        ],
        "zones": {"header": (0, 0, 1, 116), "feature": (0, 116, 1, 184), "sidebar": (0, 184, 341, 683), "detail": (341, 184, 1180, 683), "footer": (0, 683, 1, 800)},
        "env": {},
    },
    "plugins": {
        "panel": "插件",
        "aria": "设置",
        "tab": "插件",
        "focus": "surface",
        "landmarks": [
            ("surface", "settings-dialog-surface", "surface"),
            ("header", "settings-dialog-header", "header"),
            ("close", "settings-dialog-close", "close"),
            ("tabs", "settings-section-tabs", "cfg_tabs"),
            ("sidebar", "config-sidebar", "cfg_sidebar"),
            ("sidebar_item", "config-sidebar-item", "cfg_sidebar_item"),
            ("detail", "config-detail", "cfg_detail"),
            ("detail_header", "config-detail-header", "cfg_detail_header"),
            ("footer", "config-footer", "footer"),
        ],
        "zones": {"header": (0, 0, 1, 116), "sidebar": (0, 116, 341, 683), "detail": (341, 116, 1180, 683), "footer": (0, 683, 1, 800)},
        "env": {},
    },
    "mcp": {
        "panel": "MCP",
        "aria": "设置",
        "tab": "MCP",
        "focus": "surface",
        "landmarks": [
            ("surface", "settings-dialog-surface", "surface"),
            ("header", "settings-dialog-header", "header"),
            ("close", "settings-dialog-close", "close"),
            ("tabs", "settings-section-tabs", "cfg_tabs"),
            ("sidebar", "config-sidebar", "cfg_sidebar"),
            ("sidebar_item", "config-sidebar-item", "cfg_sidebar_item"),
            ("detail", "config-detail", "cfg_detail"),
            ("detail_header", "config-detail-header", "cfg_detail_header"),
            ("footer", "config-footer", "footer"),
        ],
        "zones": {"header": (0, 0, 1, 116), "sidebar": (0, 116, 341, 683), "detail": (341, 116, 1180, 683), "footer": (0, 683, 1, 800)},
        "env": {},
    },
    "general": {
        "panel": "设置",
        "aria": "设置",
        "focus": "surface",
        "landmarks": [
            ("surface", "settings-dialog-surface", "surface"),
            ("header", "settings-dialog-header", "header"),
            ("close", "settings-dialog-close", "close"),
            ("tabs", "settings-section-tabs", "cfg_tabs"),
            ("theme_option", "settings-theme-swatch", "cfg_theme_option"),
        ],
        "zones": {"header": (0, 0, 1, 116), "body": (0, 116, 1, 800)},
        "env": {},
    },
}

DOM_JS = """() => {
  const out = [];
  const walk = (el, depth) => {
    const r = el.getBoundingClientRect();
    const cs = getComputedStyle(el);
    const visible = r.width > 0 && r.height > 0 && cs.display !== 'none'
      && cs.visibility !== 'hidden';
    if (visible) {
      const text = (el.children.length === 0 ? (el.textContent || '') : '')
        .trim().slice(0, 40);
      out.push({tag: el.tagName.toLowerCase(),
        cls: (el.className && el.className.baseVal !== undefined
          ? el.className.baseVal : String(el.className || '')).slice(0, 80),
        text, depth,
        x: +r.x.toFixed(1), y: +r.y.toFixed(1),
        w: +r.width.toFixed(1), h: +r.height.toFixed(1),
        fontSize: cs.fontSize, padding: cs.padding, margin: cs.margin,
        gap: cs.gap, radius: cs.borderRadius, display: cs.display,
        flexDir: cs.flexDirection});
    }
    for (const c of el.children) walk(c, depth + 1);
  };
  walk(document.body, 0);
  return out;
}"""

# ── web probe ───────────────────────────────────────────────────────────────
def probe_web(scene, w, h, base, click_override=""):
    from playwright.sync_api import sync_playwright
    d = base / scene / str(w)
    d.mkdir(parents=True, exist_ok=True)
    cfg = SCENES[scene]
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path="/usr/bin/google-chrome",
                                    args=["--no-sandbox"])
        ctx = browser.new_context(viewport={"width": w, "height": h},
                                  device_scale_factor=1)
        ctx.add_init_script("try{localStorage.setItem('pi-theme','dark')}catch(e){}")
        page = ctx.new_page()
        page.goto(WEB_URL, wait_until="networkidle", timeout=30000)
        page.wait_for_timeout(1200)
        if cfg.get("aria"):
            page.evaluate("""(label) => {
              const btn = [...document.querySelectorAll('button')].find(
                b => b.getAttribute('aria-label') === label || b.title === label);
              if (btn) btn.click();
            }""", cfg["aria"])
            page.wait_for_timeout(1200)
            if cfg.get("tab"):
                try:
                    page.locator(".settings-section-tab", has_text=cfg["tab"]).first.click(timeout=2500)
                    page.wait_for_timeout(900)
                except Exception as e:
                    print(f"tab click failed: {cfg['tab']}: {e}")
        else:
            if cfg.get("first_session"):
                try:
                    # An idle session: a running one shows the run buttons and a
                    # taller composer, which the offline CPUI shot never has.
                    sel = ".session-tree-session:not(.is-running)"
                    row = page.locator(sel).first
                    box = row.bounding_box()
                    if box is None or box["x"] < 0:
                        page.evaluate("""() => {
                            const b = [...document.querySelectorAll('button')].find(x =>
                                (x.getAttribute('aria-label') || x.title || '').includes('显示侧边栏'));
                            if (b) b.click();
                        }""")
                        page.wait_for_timeout(700)
                        row = page.locator(sel).first
                    row.click(timeout=3000)
                    page.wait_for_timeout(1500)
                except Exception as e:
                    print(f"first session click failed: {e}")
            click = click_override or cfg.get("click", "")
            for part in [x for x in click.split(">") if x]:
                try:
                    page.get_by_text(part.strip(), exact=False).first.click(timeout=3000)
                    page.wait_for_timeout(1200)
                except Exception:
                    break
        els = page.evaluate(DOM_JS)
        page.screenshot(path=str(d / "web.png"))
        browser.close()
    (d / "elements.json").write_text(json.dumps(els, ensure_ascii=False))
    lines = [f"y={e['y']:7.1f} x={e['x']:7.1f} w={e['w']:7.1f} h={e['h']:6.1f} "
             f"{e['tag']}.{e['cls'][:48]} {e['text']!r} fs={e['fontSize']} "
             f"pad={e['padding']} gap={e['gap']}"
             for e in sorted(els, key=lambda e: (e["y"], e["x"]))]
    (d / "elements.txt").write_text("\n".join(lines))
    return d

# ── cpui shot + geometry dump ───────────────────────────────────────────────
def shot_cpui(scene, w, h, base, session=""):
    cfg = SCENES[scene]
    d = base / scene / str(w)
    d.mkdir(parents=True, exist_ok=True)
    ppm, geo = d / "cpui.ppm", d / "geom.json"
    agent_dir = base / "agent"
    agent_dir.mkdir(parents=True, exist_ok=True)
    # Mirror the real agent config (models.json/provider list) so the shot
    # renders the same model sidebar as the live pi-web probe.
    real_agent = Path(os.path.expanduser("~/.pi/agent"))
    for name in ("models.json", "settings.json", "mcp.json"):
        src_file, dst = real_agent / name, agent_dir / name
        if src_file.exists() and not dst.exists():
            shutil.copyfile(src_file, dst)
    env = dict(os.environ, PI_CPUI_SHOT_GEOM=str(geo), PI_CPUI_CWD="/tmp", PI_CPUI_AGENT_DIR=str(agent_dir), **cfg.get("env", {}))
    if cfg["panel"]:
        env["PI_CPUI_SHOT_PANEL"] = cfg["panel"]
    if scene == "chat" and session:
        env["PI_CPUI_SHOT_SESSION"] = session
    subprocess.run(["cargo", "run", "-q", "--example", "shot", "--",
                    str(w), str(h), "1", str(ppm)], cwd=ROOT, env=env,
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    from PIL import Image
    Image.open(ppm).save(d / "cpui.png")
    return json.loads(geo.read_text()) if geo.exists() else {}

def find_web(els, sel, vw):
    for e in els:
        if e["x"] > vw + 1:
            continue
        if sel in e.get("cls", "") or e.get("text") == sel:
            return e
    return None

def geom_compare(scene, w, elements, cpui_geom, tol=2.0):
    rows, bad = [], 0
    for name, sel, cname in SCENES[scene]["landmarks"]:
        web = find_web(elements, sel, w)
        cp = cpui_geom.get(cname)
        if web is None or cp is None:
            rows.append({"name": name, "skip": True,
                         "web": web is not None, "cpui": cp is not None})
            continue
        d = {k: round(cp[k] - web[k], 1) for k in ("x", "y", "w", "h")}
        ok = max(abs(v) for v in d.values()) <= tol
        bad += 0 if ok else 1
        rows.append({"name": name, "ok": ok,
                     "web": [web[k] for k in ("x", "y", "w", "h")],
                     "cpui": [cp[k] for k in ("x", "y", "w", "h")], "d": d})
    return rows, bad

# ── pixel diff + clusters ───────────────────────────────────────────────────
def pixel_audit(scene, w, h, d, cpui_geom, laptops=None):
    import numpy as np
    from PIL import Image, ImageDraw
    from scipy import ndimage
    web_p, cp_p = d / "web.png", d / "cpui.png"
    if not (web_p.exists() and cp_p.exists()):
        return None
    a = np.asarray(Image.open(web_p).convert("RGB"), dtype=np.int16)
    b = np.asarray(Image.open(cp_p).convert("RGB"), dtype=np.int16)
    if a.shape != b.shape:
        return {"error": f"size mismatch web={a.shape} cpui={b.shape}"}
    delta = np.abs(a - b).max(axis=2)
    mask = delta > 24
    full_mask = mask.copy()
    focus = SCENES[scene].get("focus")
    inside_pct = outside_pct = None
    if focus and focus in cpui_geom:
        r = cpui_geom[focus]
        x0, y0 = max(0, int(r["x"])), max(0, int(r["y"]))
        x1, y1 = min(w, int(r["x"] + r["w"])), min(h, int(r["y"] + r["h"]))
        inside = mask[y0:y1, x0:x1]
        outside = full_mask.copy(); outside[y0:y1, x0:x1] = False
        inside_pct = round(float(inside.mean()) * 100, 2)
        outside_pct = round(float(outside.mean()) * 100, 2)
        mask = np.zeros_like(mask); mask[y0:y1, x0:x1] = inside
    # region breakdown (whole frame zones)
    zones = SCENES[scene].get("zones", {})
    if focus and focus in cpui_geom and not zones:
        r = cpui_geom[focus]
        zones = {"surface": (int(r["x"]), int(r["y"]), int(r["x"] + r["w"]), int(r["y"] + r["h"]))}
    region_pct = {}
    for zname, (x0, y0, x1, y1) in zones.items():
        xx0 = 0 if x0 <= 1 else int(x0);
        xx1 = w if x1 <= 1 else int(x1);
        yy0 = 0 if y0 <= 1 else int(y0);
        yy1 = h if y1 <= 1 or y1 == 800 else int(y1)
        if focus and focus in cpui_geom:
            r = cpui_geom[focus]
            zx0, zy0 = max(xx0, int(r["x"])), max(yy0, int(r["y"]))
            zx1, zy1 = min(xx1, int(r["x"] + r["w"])), min(yy1, int(r["y"] + r["h"]))
        else:
            zx0, zy0, zx1, zy1 = xx0, yy0, xx1, yy1
        if zx1 > zx0 and zy1 > zy0:
            region_pct[zname] = round(float(mask[zy0:zy1, zx0:zx1].mean()) * 100, 2)
    merged = ndimage.binary_dilation(mask, iterations=2)
    lab, _ = ndimage.label(merged, structure=np.ones((3, 3)))
    objs = ndimage.find_objects(lab)
    clusters = []
    for i, sl in enumerate(objs, 1):
        if sl is None:
            continue
        ys, xs = sl
        sub = mask[ys, xs] & (lab[ys, xs] == i)
        area = int(sub.sum())
        if area < 8:
            continue
        box = (int(xs.start), int(ys.start), int(xs.stop - 1), int(ys.stop - 1))
        cx, cy = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2
        reg = "other"
        for zname, (x0, y0, x1, y1) in zones.items():
            xx0 = 0 if x0 <= 1 else x0; xx1 = w if x1 <= 1 else x1
            yy0 = 0 if y0 <= 1 else y0; yy1 = h if (y1 <= 1 or y1 == 800) else y1
            if xx0 <= cx <= xx1 and yy0 <= cy <= yy1:
                reg = zname; break
        clusters.append({"box": box, "area": area,
                         "mean": round(float(delta[ys, xs][sub].mean()), 1),
                         "region": reg})
    clusters.sort(key=lambda c: -c["area"])
    # overlay
    heat = (a // 3).astype(np.uint8)
    heat[full_mask] = [255, 40, 40]
    img = Image.fromarray(heat)
    dr = ImageDraw.Draw(img)
    for idx, c in enumerate(clusters[:10]):
        dr.rectangle(c["box"], outline=(255, 220, 0), width=1)
        dr.text((c["box"][0] + 2, max(0, c["box"][1] - 10)), str(idx + 1), fill=(255, 220, 0))
    img.resize((960, int(img.height * 960 / img.width))).save(d / "overlay.jpg", quality=72)
    img.save(d / "overlay.png")
    return {
        "inside_pct": inside_pct,
        "backdrop_pct": outside_pct,
        "full_pct": round(float(full_mask.mean()) * 100, 2),
        "regions": region_pct,
        "clusters": clusters[:10],
    }

# ── responsive formula gate ─────────────────────────────────────────────────
def responsive_gate(widths, height, panels, tol=1.5):
    ok_all = True
    for panel in panels:
        scene = {"模型": "model", "技能": "skills", "设置": "general",
                 "子代理": "agents", "插件": "plugins", "MCP": "mcp"}[panel]
        for w in widths:
            g = shot_cpui(scene, w, height, BASE, "")
            phone = w <= 640
            sw = w if phone else min(1080, w - 16)
            sh = height if phone else min((height * 84) // 100, height - 16)
            sx = 0 if phone else (w - sw) // 2
            sy = 0 if phone else (height - sh) // 2
            errs = []
            def expect(name, vals, optional=False):
                if name not in g:
                    if not optional:
                        errs.append(f"{name} MISSING")
                    return None
                r = g[name]
                got = (r["x"], r["y"], r["w"], r["h"])
                for i, k in enumerate("xywh"):
                    if abs(got[i] - vals[i]) > tol:
                        errs.append(f"{name}.{k} {got[i]:.1f}≠{vals[i]:.1f}")
                return got
            s = expect("surface", (sx, sy, sw, sh))
            if s:
                pad = 0 if phone else 1
                expect("header", (s[0] + pad, s[1] + pad, s[2] - 2 * pad, 50))
                if scene == "general":
                    for absent in ("cfg_sidebar", "cfg_detail", "footer", "cfg_banner"):
                        if absent in g:
                            errs.append(f"{absent} should not exist")
                else:
                    top = s[1] + pad + 51
                    if scene == "model":
                        # EnabledModelsBanner shows only while scoped
                        # (enabledModels patterns in settings.json); when it
                        # exists it is 43px above the split.
                        if "cfg_banner" in g:
                            expect("cfg_banner", (s[0] + pad, top, s[2] - 2 * pad, 43))
                            top += 43
                    elif scene == "agents":
                        expect("agents_feature", (s[0] + pad, top, s[2] - 2 * pad, 68))
                        top += 68
                    bottom = s[1] + s[3] - pad - 52
                    if phone:
                        expect("cfg_sidebar", (s[0], top, s[2], bottom - top))
                        if "cfg_detail" in g:
                            errs.append("cfg_detail should be hidden on phone")
                    else:
                        sb = expect("cfg_sidebar", (s[0] + 1, top, 239, bottom - top))
                        if sb:
                            expect("cfg_detail", (sb[0] + 240, top, s[2] - 2 - 240, bottom - top))
                    expect("footer", (s[0] + pad, bottom + 1, s[2] - 2 * pad, 51))
            status = "OK " if not errs else "BAD"
            print(f"  {status} {panel}@{w}x{height}" + ("" if not errs else " :: " + "; ".join(errs)))
            ok_all = ok_all and not errs
    return ok_all

# ── audit one scene/width ───────────────────────────────────────────────────
def audit_scene(scene, w, height, base, session="", refresh_probe=False,
                click_override="", tol=2.0, probe_if_missing=True):
    d = base / scene / str(w)
    need = refresh_probe or not ((d / "web.png").exists() and (d / "elements.json").exists())
    if need:
        if probe_if_missing or refresh_probe:
            probe_web(scene, w, height, base, click_override)
        else:
            print(f"  SKIP {scene}@{w}: missing web probe")
            return None
    elements = json.loads((d / "elements.json").read_text())
    if scene == "chat" and not session:
        # Default to the pi-cpui-test session so cpui shot shows the
        # same transcript web probe clicked (else hero vs chat BAD).
        import glob as _g
        cands = sorted(_g.glob(str(Path.home() / ".pi/agent/sessions/--tmp-pi-cpui-test--/*.jsonl")))
        if cands:
            session = cands[-1]
            Path("/tmp/pi-cpui-test").mkdir(parents=True, exist_ok=True)
    cpui_geom = shot_cpui(scene, w, height, base, session)
    rows, bad = geom_compare(scene, w, elements, cpui_geom, tol)
    pix = pixel_audit(scene, w, height, d, cpui_geom)
    report = {"scene": scene, "width": w, "height": height,
              "geometry_bad": bad, "geometry": rows, "pixels": pix,
              "cpui_geom": cpui_geom}
    (d / "report.json").write_text(json.dumps(report, indent=1, ensure_ascii=False))
    print(f"  geometry {scene}@{w}: {len(rows)-bad}/{len(rows)} OK (tol {tol}px)")
    for r in rows:
        if r.get("skip"):
            print(f"    SKIP {r['name']:14s} web={'ok' if r['web'] else 'missing'} cpui={'ok' if r['cpui'] else 'missing'}")
        elif not r["ok"]:
            print(f"    BAD  {r['name']:14s} web={tuple(r['web'])} cpui={tuple(r['cpui'])} d={r['d']}")
        else:
            print(f"    OK   {r['name']:14s} d={r['d']}")
    if pix and "error" not in pix:
        tag = (f"inside={pix['inside_pct']}% backdrop={pix['backdrop_pct']}%"
               if pix["inside_pct"] is not None else "")
        print(f"  pixels   {scene}@{w}: full={pix['full_pct']}% {tag} clusters={len(pix['clusters'])}")
        if pix["regions"]:
            print("    regions: " + " ".join(f"{k}={v}%" for k, v in pix["regions"].items()))
        for idx, c in enumerate(pix["clusters"][:5], 1):
            x0, y0, x1, y1 = c["box"]
            print(f"    #{idx} [{c['region']}] ({x0},{y0})-({x1},{y1}) px={c['area']} meanΔ={c['mean']}")
    return report

# ── CLI ─────────────────────────────────────────────────────────────────────
def main():
    ap = argparse.ArgumentParser(description="pi-web vs pi-cpui UI lab")
    sub = ap.add_subparsers(dest="cmd", required=True)
    p_base = dict(default=str(BASE))

    p = sub.add_parser("probe")
    p.add_argument("--scene", required=True, choices=SCENES.keys())
    p.add_argument("--widths", default="1280")
    p.add_argument("--height", type=int, default=HEIGHT)
    p.add_argument("--base", **p_base)
    p.add_argument("--click", default="")

    a = sub.add_parser("audit")
    a.add_argument("--scene", required=True, choices=SCENES.keys())
    a.add_argument("--width", type=int, default=1280)
    a.add_argument("--height", type=int, default=HEIGHT)
    a.add_argument("--session", default="")
    a.add_argument("--base", **p_base)
    a.add_argument("--refresh-probe", action="store_true")
    a.add_argument("--click", default="")
    a.add_argument("--tol", type=float, default=2.0)
    a.add_argument("--gate", action="store_true")

    r = sub.add_parser("responsive")
    r.add_argument("--widths", default="1280,800,641,360")
    r.add_argument("--height", type=int, default=HEIGHT)
    r.add_argument("--panels", default="模型,技能,子代理,插件,MCP,设置")
    r.add_argument("--base", **p_base)

    pl = sub.add_parser("pipeline")
    pl.add_argument("--widths", default="1280,800,641,360")
    pl.add_argument("--audit", default="model:1280,new:1280,general:1280,agents:1280,plugins:1280,mcp:1280,skills:1280,chat:800",
                    help="逗号分隔 scene:width；chat 需要 --session")
    pl.add_argument("--height", type=int, default=HEIGHT)
    pl.add_argument("--session", default="")
    pl.add_argument("--base", **p_base)
    pl.add_argument("--refresh-probe", action="store_true")
    pl.add_argument("--tol", type=float, default=2.0)
    pl.add_argument("--gate", action="store_true")
    args = ap.parse_args()
    base = Path(args.base)
    base.mkdir(parents=True, exist_ok=True)

    if args.cmd == "probe":
        for w in [int(x) for x in args.widths.split(",") if x]:
            d = probe_web(args.scene, w, args.height, base, args.click)
            print(f"probed {args.scene}@{w} -> {d} ({len(json.loads((d/'elements.json').read_text()))} elements)")
        return
    if args.cmd == "audit":
        rep = audit_scene(args.scene, args.width, args.height, base,
                          args.session, args.refresh_probe, args.click, args.tol)
        if args.gate and rep and rep["geometry_bad"]:
            sys.exit(1)
        return
    if args.cmd == "responsive":
        ok = responsive_gate([int(x) for x in args.widths.split(",") if x],
                             args.height, args.panels.split(","))
        print(f"responsive: {'PASS' if ok else 'FAIL'}")
        sys.exit(0 if ok else 1)
    if args.cmd == "pipeline":
        print("== responsive formula gate ==")
        widths = [int(x) for x in args.widths.split(",") if x]
        ok = responsive_gate(widths, args.height, ["模型", "技能", "子代理", "插件", "MCP", "设置"])
        bad_geom = 0
        reports = []
        for spec in [x for x in args.audit.split(",") if x]:
            scene, w = spec.split(":")
            w = int(w)
            print(f"== audit {scene}@{w} ==")
            if scene == "chat" and not args.session:
                print("  SKIP chat audit: --session required for cpui shot")
                continue
            rep = audit_scene(scene, w, args.height, base, args.session,
                              args.refresh_probe, "", args.tol)
            if rep:
                bad_geom += rep["geometry_bad"]
                reports.append(rep)
        (base / "pipeline-report.json").write_text(
            json.dumps({"responsive_ok": ok, "geometry_bad": bad_geom,
                        "reports": reports}, indent=1, ensure_ascii=False))
        print(f"== summary: responsive={'PASS' if ok else 'FAIL'} geometry_bad={bad_geom} ==")
        if args.gate and (not ok or bad_geom):
            sys.exit(1)

if __name__ == "__main__":
    main()
