# UI Diff 方法论与统一流水线

> 把「像不像」拆成可测、可定位、可回归的三层：**几何（主）→ 源码响应式公式 → 像素聚类（辅）**。
> 所有工具入口收敛到 `tools/ui_lab.py`（2026-12-31 合并：旧 `tools/legacy/*` 已删，13 断点宽度表并入 `BREAKPOINT_WIDTHS`，`probe --widths` 默认全套）；CPUI 侧几何不再手填，由 `src/geom.rs` 在 shot 时实测导出。

## 1. 原则（先定规矩再动手）

1. **源码是唯一真源**：位置/尺寸/颜色/字号来自 pi-web 的 CSS/TSX；数值必须能指到文件行或公式，禁止在某个宽度量一个值写死。
2. **几何优先，像素辅助**：先保证 DOM rect（landmark）在容差内；像素差只用来找颜色/字形/内容问题，且必须区分焦点区与背景噪声。
3. **响应式是公式不是快照**：`width:min(1080px, calc(100vw - 16px))`、`@media (max-width:640px)`、`max-width:600` 等直接翻译成 `min/clamp/if phone`；内容宽度用 `w_fill()/max_w()`，禁止 838/798/420 这种 1280 专用常量。
4. **状态噪声隔离**：背景会话列表/展开状态/鼠标悬停造成的差异不计入弹窗 UI 质量；弹窗只统计 `inside surface`，外部单列 `backdrop`。
5. **一处配置，多场景复用**：新增页面/场景只改 `ui_lab.py` 的 `SCENES` 表 + 在组件里 `geom::record/tag`，不写一次性脚本。
6. **每轮有数字、可回退**：改动前后跑同一命令，保留 `report.json` / `overlay.jpg`，阈内才 commit。

## 2. 三层比对

### 2.1 几何（主）
- web 侧：Playwright 打开页面（按 `aria-label`/文本点击进入目标面板）→ 遍历 DOM 记录每个可见元素 `tag/cls/text/x/y/w/h/fontSize/padding/gap` 到 `elements.json`。
- CPUI 侧：`examples/shot.rs` 渲染同尺寸帧；组件用 `src/geom.rs` 的 `record(name, rect)`（或 `tag(name, children_with_response(...))`）记录关键容器 rect，`PI_CPUI_SHOT_GEOM` 落盘 `geom.json`。
- 比对：`SCENES[scene]["landmarks"]` 把 `(名字, web 选择器片段, cpui tag)` 配对，输出 dx/dy/dw/dh；容差默认 2px，超差计入 `geometry_bad`。
- 目前覆盖：设置弹窗 `surface/header/close/banner/sidebar/detail/footer/save`；主界面 `sessions_panel/files_panel/files_section/files_head/composer_row/composer_shell/controls/topbar/sidebar`。

### 2.2 响应式公式（`responsive` 子命令）
断言的是源码 CSS 规则而不是某个截图：
- 弹窗 surface：`w=vw if vw<=640 else min(1080, vw-16)`；`h=vh if phone else min(84vh, vh-16)`；居中。
- 布局：桌面 sidebar 240 含 1px 右边框（内容 239 + 1px sep）→ detail `fw-2-240`；banner 43；footer 52（1px border + 51 内容）。
- 手机（<=640）：全屏无边框；列表态 `cfg_detail` 不存在；sidebar 满高；行高 44/字号 14 等。
- 当前矩阵：模型/技能/设置 × 1280/800/641/360 全部 PASS。

### 2.3 像素聚类（辅）
- 阈值：`max(|ΔR|,|ΔG|,|ΔB|) > 24`。
- 连通域：mask 膨胀 2px 后 `scipy.ndimage.label`，输出 Top-10 聚类块的 bbox/像素数/平均Δ/区域。
- 焦点分离：弹窗场景以 `surface` rect 为焦点，输出 `inside / backdrop / full`；overlay 图上红=差异、黄框=Top 聚类。
- 区域统计：header/sidebar/detail/footer 等按 zone 给百分比。

## 3. 统一流水线 `tools/ui_lab.py`

```bash
# 仅抓 web（元素几何 + 截图）→ /tmp/ui-lab/<scene>/<w>/
python3 tools/ui_lab.py probe --scene model --widths 1280,800

# 单场景单宽度完整审计：缺 web 自动 probe，CPUI 出图+geom，几何比对，像素聚类
python3 tools/ui_lab.py audit --scene model --width 1280

# 主对话页（需要 cpui 会话文件）
python3 tools/ui_lab.py audit --scene chat --width 800 \
  --session ~/.pi/agent/sessions/--tmp-pi-cpui-test--/xxx.jsonl

# 响应式公式门禁
python3 tools/ui_lab.py responsive --widths 1280,800,641,360

# 全量：responsive + 指定审计 + 汇总 /tmp/ui-lab/pipeline-report.json
python3 tools/ui_lab.py pipeline \
  --audit model:1280,general:1280,chat:800 \
  --session ~/.pi/agent/sessions/--tmp-pi-cpui-test--/xxx.jsonl --gate
```

输出：
- `/tmp/ui-lab/<scene>/<w>/web.png`、`cpui.png`、`elements.json/txt`、`geom.json`、`report.json`、`overlay.jpg`
- 终端：几何 OK/BAD 列表（含 dx/dy/dw/dh）、`inside/backdrop/full`、区域百分比、Top 聚类块。

## 4. 场景扩展方法

1. 组件里给关键容器命名：
   ```rust
   let (_, resp) = ui.row().w_fill().h(30).children_with_response(|ui| { ... });
   crate::geom::record("cfg_sidebar", resp.rect());
   ```
   注意：最后一个 `children_with_response` 才能拿到容器 rect（`children` 无 rect）；tag 名全局唯一，避免底层页面同名（设置弹窗统一 `cfg_*`）。
2. 在 `tools/ui_lab.py` 的 `SCENES` 增一项：`panel`、`aria`（web 入口按钮的 aria-label，如 模型/技能/设置）、`landmarks`、`zones`、`focus`。
3. 跑 `audit`，按报告表格 + 聚类块修代码；需要新 web 断点时加进 `probe --widths`。
4. 指向源码：每个数值修改在注释/commit 里写明 CSS/TSX 出处（如 `settings.css:430 enabled-models-banner`）。

## 5. 聚类/差异的根因图鉴

| 现象 | 常见根因 | 修法 |
|---|---|---|
| 整块文本/控件偏移 >2px | padding/margin/gap/line-height 与源码不同；写了定值宽度 | 查 `config-detail-stack gap16`、`.config-field-label line-height:1.35` 等；用 `w_fill/max_w` |
| 大面积均匀色差（如输入框内部） | 用错背景 token（`bg` vs `bg-panel`）、透明叠加色写实色（backdrop 0.38、气泡边框 rgba） | 按源码 token / 用 `Color::alpha()` 真混合 |
| 只有文字笔画差、bbox 一致 | 字体族/字号/字重/字距（FreeType vs Skia） | 用 CDP 抓 Chrome 实际字体配置 `src/fonts.rs`；字距/字重要按源码 |
| 图标形状不同 | cpui 内置 icon vs web SVG path | `src/icons.rs` + `src/svg_path.rs` 贴源码 path（弧线用解析器，不手算） |
| 背景/其他区域红但弹窗干净 | 底层页面状态差（会话展开/悬停） | 看 `inside` 指标；背景忽略或对齐状态 |
| 分隔线 1px 错位/颜色暗 | 用了 `ui.separator()` 默认色或把 border 画成额外行 | 源码 border-box 内含线；手动 1px row 用 `theme::BORDER` |

## 6. 标准工作流（每轮照做）

1. `probe` / 复用缓存 → 读 `elements.txt` 目标元素 rect（或从源码 CSS 推公式）。
2. 对照 TSX/CSS 定位数值来源，改 CPUI 代码（先响应式公式，再内部控件）。
3. 给新容器加 `geom::record` tag。
4. `ui_lab.py audit --scene X --width W` → 几何全 OK；看聚类块消掉哪些。
5. `ui_lab.py responsive` → 12/12 PASS（改弹窗/布局必跑）。
6. `ui_lab.py pipeline --gate` → 汇总数字写进 commit message，提交推送。

## 7. 当前基线（2026-12 基线，随改动更新）

- `responsive`：模型/技能/设置 × 1280/800/641/360 = 12/12 PASS。
- 统一视口 sweep（2026-12-31）：model/general/skills/agents/plugins/mcp/new × 1280/800/641/360 = 28 项几何全 OK；chat × 1280/800/641 6/6 OK。
- `model@1280`：inside 1.37% / backdrop 0.85% / full 1.82%。
- `new@1280`：full 2.14%（sidebar 聚类是会话列表内容差，web 工作目录与 shot 不同）。
- `general@1280`：inside 1.37% / full 1.82%。
- `agents@1280`：inside 1.22% / full 1.72%。
- `plugins@1280`：inside 0.93% / full 1.51%。
- `mcp@1280`：inside 2.23% / full 2.43%（主差是会话连接状态文本：web 有 origin:"session" 实时状态，cpui 无数据源）。
- `skills@1280`：inside 0.28% / full 1.05%。
- 关键修正：cpui 原生控件（输入框/下拉/开关）此前走 light 主题（前景 #18181b 在深色面板上几乎不可见），现在 `theme::cpui_theme()` 按 pi-web 调色板同步；设置输入框 12px（web inputStyle）；placeholder 为 text 50% alpha；composer 空闲 56 / 流式带标签 58 / 无标签 50。

## 8. 后续增强（待办）

- `--json` 导出稳定 schema，CI 用历史基线做“不得回退”门禁（几何 + inside diff + 聚类数）。
- 聚类分类：按平均色差/bbox 自动标注「位置偏移 / 纯色块 / 仅文字抗锯齿」，降低人工判读成本。
- 为每个 scene 增加“关键子控件 landmark”（fields/rows/buttons/inputs），从结构级覆盖到控件级。
- 手机 detail 栈导航（点行进入 detail、返回）补齐后，把 `model@360 detail` 纳入审计。
