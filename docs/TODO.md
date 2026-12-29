# pi-cpui TODO（2026-12-29 清理后唯一欠账清单）

规则：只留没做的真功能/真差距；做完直接删行，不勾选留尸。旧 TODO-欠账清单/TODO-131细看/集成验收TODO 已删（git 可恢复），其中已完成项不再记账。代码内 TODO(untranslated) 已清零。

## 移动端（2026-12-29 对比后剩余）
- [ ] 触摸行按钮 32（--row-button）落到侧栏行内按钮
- [ ] 返回键关抽屉/面板（useBackToClose）、安全区 inset
- [ ] 真机/桌面真实点击验收移动端三处（顶栏格子、More 条、抽屉）

## 交互/hover
- [ ] 会话行 hover 残留复查（移出无残影）
- [ ] 右面板 diff/预览/watch、开关 0.2s 动画、拖拽柄 hover 线（tab 拖拽/中键关已接）
- [ ] minimap 当前回合定位高亮（activeIndex 随滚动位置；最近放大/scrub/面板阴影已接）

## 功能接线
- [ ] 调试面板完整实现（web DebugPanel.tsx：本页面 SSE/轮询/Lease + 服务器连接/会话持有者/回收倒计时；现仅 fps/消息/排队占位）
- [ ] 斜杠命令面板渲染触发（/ 开头出面板，逻辑翻译在 composer_slash_commands，渲染未接）
- [ ] icons.rs 改源码 path 原样复用（现手拆 quad/line 近似）
- [ ] thinking 星标点击真写全局 defaultThinkingLevel 桌面点验（隔离配置）
- [ ] hero 项目选择器 worktree（分支）按钮；切项目 draft/model 带过去与 web 对齐
- [ ] 回合文件 chips：apply_patch 文件（details.appliedFiles 未穿过）
- [ ] 文件打开 modeHint diff / target 页行跳转 / sourceSessionId（非 chip 入口）
- [ ] MCP OAuth 真授权人验（端点已通）
- [ ] 拖拽快速移动桌面实测
- [ ] 原生 select 下拉菜单（自绘近似，待核对）

## 性能
- [ ] 侧栏行虚拟化（windowing）
- [ ] 滚动整帧 <16.7ms（ui_build 17-26ms）
- [ ] 顶栏子项计时、启动尖峰 ~953ms

## 验收（人验，等用户逐项）
- [ ] 视觉/交互整体验收（未点头不宣称对齐）
- [ ] 验收清单剩余 5 项：回车发送/工具卡展开互动、深色同状态逐区 diff、滚底/转圈、右预留 52/16+侧栏拖宽+小屏档、theme 手写色换 tokens（等拍板）
- [ ] markdown 残差（字形估宽、class/er 关系线、flowchart 边标签、中文假斜体）——用户嫌了再压
