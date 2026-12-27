# Winc 借鉴笔记（2026-12-27 实查）

DEEIX-AI/Winc，cpui 同一家招牌项目：Rust+CPUI 桌面编辑器。裁剪后在
`/mnt/shared/ref-project/winc`，2048 文件/25.7MB，约 60 万行 Rust
（winc-app 41.3 万、winc-editor 7.2 万、winc-preview 4.1 万、winc-config 3.2 万）。

## 最关键发现

Winc 不用 cpui UI 框架，只用 `cpui-render`（文字整形/光栅/CPU 合成）+
`cpui-icons`（零依赖线性图标几何），布局自己写（winc-layout 9716 行：
dialog/overlays/settings/workspace/wrap）。我们 pi-cpui 用 cpui 0.4.3 全框架，
hover 字色、子元素吞 click 等坑都是框架层给的；winc 路线是渲染层+自有布局，
几何完全自己控。对齐 pi-web 这种像素级活，长远这条路更可控，但现在换等于重写，
只记账不动作。

## 可直接借的

1. **cpui-icons**：我们 icons.rs 手绘 pi-web SVG；非 pi-web 原生图标可用官方图标集，
   笔宽 1.25 圆头（winc 实测 1x/2x 不断点）、chevron 1.2、mark 1.5。
2. **profile 写法**：dev debug=line-tables-only、依赖 opt2+debug=false、自己 crate 0；
   注释带实测（target 1.4→0.9GB、测试构建 29→24s）。我们已 debug=0，
   可抄依赖 opt2 提升交互流畅评估，代价首次编译慢。
3. **依赖选型注释**：每个依赖为什么选、关了什么 feature、省多少体积，全写在
   workspace Cargo.toml（ropey 关 unicode_lines、regex 关 unicode 属性表省 250KB 等）。
   我们刚换成熟库，正该补这种注释。
4. **winc-typeset**（10563 行）：Markdown 排版 block/inline/table/code/math/diagram/memo，
   我们 markdown.rs 165 行只有基础版；聊天里表格/公式/图要做时照它分层。
5. **winc-theme**（4301 行）：palettes/kinds/vscode 主题导入/veil；我们 13 主题手写 token，
   跟随系统、自定义主题可照它结构。
6. **winc-layout/settings**：nav/controls/choices/parts/pages 分文件，
   我们 settings_dialog+settings_pages 两大文件，可按此拆。
7. **frame_log**：环境变量开帧日志（绘制耗时/慢帧/鼠标到画面延迟），排查卡顿用；
   我们只有 geom 记录，可加同款。
8. **成熟库清单对照**：ropey（文本）、ignore（gitignore 遍历）、notify（文件监视）、
   arboard（剪贴板）、encoding_rs+chardetng（非 UTF-8）、zeno（SVG 光栅）、
   pulldown-cmark（与我们同选）、fluent-bundle+sys-locale（i18n/跟随系统语言）。
9. **lints**：unsafe deny、missing_docs、clippy 文档规范；edition 2024、rust 1.91。
10. **winc-watch/pty/search/syntax/keymap/vim**：文件监视、终端、全局搜索、
    语法高亮、键位、vim 模式——pi-cpui 文件区/工具卡片将来要的都在这有现成实现可读。

## 不借的

- GPL-3.0-or-later：只能读思路，不能抄代码进 MIT 的 pi-cpui。
- 60 万行单体 winc-app 41 万行：分 crate 是好，app 层仍巨大，别学堆叠。
