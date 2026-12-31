---
name: web-to-cpui
description: Translate a web UI to native CPUI rendering with quantitative verification. Use when replicating a web interface in CPUI, aligning responsive breakpoints, or checking pixel/geometry/interaction parity between browser and native frames.
---

# Web → CPUI 翻译验证对齐

做对四件事：结构一比一、数值有出处、每轮有验证、互动真能用。

## 工具（都在仓库里）

- `tools/extract_tokens.py` — CSS 变量机械生成 Rust 常量，
  `--check` 防漂移
- `tools/extract_styles.py` — 组件内联样式数值目录
- `examples/shot.rs` — CPUI Offscreen 离屏出图，任意尺寸×缩放
- `tools/ui_lab.py` — UI 级比对统一流水线：`probe`(web DOM 几何+截图) / `audit`(几何 landmark+像素聚类+overlay) / `responsive`(源码响应式公式门禁) / `pipeline`(全量汇总)，详见 `docs/UI_DIFF.md`（旧 diff/geom 脚本已于 2026-12-31 删除，功能全并入 ui_lab）
- `tests/geometry.rs` — 像素探针量布局边界
- `tests/interaction.rs` — Input 注入模拟点击/悬停/滚动/打字
- `tests/baselines/` — 三档断点 golden 图
- webclone capture — 浏览器真实几何采集（按需）

## 每轮动作

1. 结构映射：web 组件树对 CPUI view 函数，登记对照表。
2. 数值翻译：令牌跑抽取器，组件样式查数值目录，
   断点查源码常量，弹性公式照抄夹取逻辑。
3. 改代码：逐区对齐，先结构后观感。
4. 验证：增量编译 → 几何/互动测试 → 离屏出图 diff 基线
   → 亲眼看图。改动有意就更新基线。
5. 提交：commit+push，汇报带数字和下一步。

## 验收

清单见 docs/验收清单.md：区域 × 结构/几何/视觉/互动，
每格 PASS/FAIL/NOT_RUN，数值标 MEASURED/INFERRED。
互动列勾完才算区域完成。

## 好经验

- 状态对齐再比较：主题、会话、滚动位置一致，像素差才有意义。
- 真实输入验证互动：注入指针和键盘，等状态变化出现。
- 同层比较：内层对内层，内容列对内容列。
- 抽取数据落盘作单一真源，数值从文件读。
- 显示缩放统一规格：逻辑像素×缩放，浏览器与原生同缩放叠比。
- rich_text 加 w_fill 才换行。
- 截图里的尺寸可能是用户拖出来的状态，默认值查源码。
