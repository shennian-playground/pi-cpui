---
name: web-to-cpui
description: Translate a web UI (React/Tailwind/inline styles) to native CPUI rendering with quantitative verification. Use when replicating a web interface in CPUI, aligning responsive breakpoints, or checking pixel/geometry parity between browser and native frames.
---

# Web → CPUI 翻译验证对齐

一边做一边沉淀。原则：结构一比一远比 UI 重要；数值以源码为准，
截图只定观感；测量定位误差，识图判断对错，两者缺一不可。

## 工具链

| 工具 | 作用 | 来源 |
|---|---|---|
| `tools/extract_tokens.py` | CSS 变量 → Rust 常量（机械生成，不手抄） | 本仓库 |
| `tools/extract_styles.py` | 组件内联样式数值目录 → 对照清单 | 本仓库 |
| `examples/shot.rs` | CPUI Offscreen 离屏渲染，任意逻辑尺寸×缩放出图 | CPUI 自带 Offscreen |
| `tools/diff.py` | 同尺寸两帧像素差，分区报告 | 本仓库 |
| webclone `clone.mjs capture` | 浏览器真实几何/DOM/计算样式采集 | ~/webclone-skill |
| pi 客户端 read 工具 | 图片回传，模型亲眼对比 | AgentLine |

## 流程

1. **结构映射**：web 组件树 → CPUI view 函数，逐项登记对照表
   （例：docs/结构对照.md）。先结构，后观感。
2. **令牌翻译**：跑 extract_tokens，生成 tokens.rs；手写 theme
   只留布局常量。源码更新后重跑看 diff。
3. **断点对齐**：响应式参数查源码常量（如 panel-layout.ts），
   不凭感觉。移动/紧凑/桌面三档，弹性公式照抄夹取逻辑。
4. **组件翻译**：跑 extract_styles 得数值清单，逐组件对照改
   view 代码；条件表达式（三元、compact/mobile 分支）人工看原处。
5. **离屏验证**：shot 出同逻辑尺寸、同缩放的帧（用户 150%
   缩放：1280×720@1.5 = 1920×1080，与浏览器截图同规格）。
   read 回传亲眼比；diff.py 分区像素差定位最差区域。
6. **几何验证**（按需）：webclone 独立上下文无动作采集参考页，
   量 bounding box 与计算样式。活页面只量不测、不操控；
   新上下文主题/状态可能不同，几何可比、颜色慎比。
7. **每轮提交**：增量编译、离屏验证、commit+push，汇报带数字。

## CPUI 测试手段

- `Offscreen` + `Context::frame`：无窗口确定性渲染，测试与
  截图共用（CPUI 自己的 zero_alloc 测试即如此驱动）。
- `snapshot()` 像素数组：可直接断言颜色/区域，不必落盘。
- 输入注入：Context 接受 Input 事件，可测 hover/click/键盘
  状态帧（待沉淀）。
- 性能：frame_times / frame_trace 查帧耗时。

## 已知坑

- 深色覆盖选择器不止 `[data-theme="dark"]`，还有 `html.dark`，
  抽取器漏一个就抽到浅色值。
- 显示缩放：逻辑像素×缩放=物理像素，比较前统一规格；
  浏览器与原生同缩放时可直接叠比。
- rich_text 不加 `w_fill()` 不换行，会撑宽内容列。
- 截图里的侧栏宽可能是用户拖宽的状态，不是默认值；
  默认值查源码。
- 像素差只是辅助证据；内容不同（假数据 vs 真会话）时
  差异率无意义，先对齐状态再比。

## 从 webclone 学的（2026-12-24）

- 证据分级：数值标 MEASURED / INFERRED / UNKNOWN；推断规则
  在第三个尺寸和断点附近复验，不拿两个样本当规律。
- 按范围报 PASS / FAIL / BLOCKED / NOT_RUN：局部通过不扩展
  成整页通过；没测的写 NOT_RUN，不许默默算过。
- 互动清单列：验收清单必须有显式 interactions 列，
  没勾互动不许标完成（webclone 教训：只写文档不够）。
- 抽取数据落盘：数值进 JSON/生成文件作单一真源，
  不靠提示词文本传数值（文本传值会近似化）。
- 真实输入：hover/click 用真实指针注入，派发事件不算
  证明 :hover；等状态出现，sleep 不证明任何事。
- 同层比较：内层对内层、内容网格对内容网格，
  不拿带 padding 的外壳比内层元素。
- 原始误差保留：相对祖先的差只诊断父级漂移，
  不覆盖 raw 失败。
