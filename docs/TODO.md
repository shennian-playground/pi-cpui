# pi-cpui TODO（2026-12-29 清理后唯一欠账清单）

规则：只留没做的真功能/真差距；做完直接删行，不勾选留尸。旧 TODO-欠账清单/TODO-131细看/集成验收TODO 已删（git 可恢复），其中已完成项不再记账。代码内 TODO(untranslated) 已清零。

## 移动端（2026-12-29 对比后剩余）
- [ ] 抽屉滑入/滑出动画 0.25s + 阴影（现直接出现）
- [ ] 背景 rgba(0,0,0,0.4) alpha 填充离屏不混合（抽屉/DirectoryPicker 同病），查 CPUI alpha 语义或换预混合色
- [ ] minimap 目录按钮点开的面板渲染（状态位 mobile_minimap_open 已接，面板未画）
- [ ] 输入框移动端：controls 菜单收 thinking/tool、发送键 36 图标、shell padding 6/6/6/12、控件行 grid
- [ ] 触摸行按钮 32（--row-button）落到侧栏行内按钮
- [ ] 返回键关抽屉/面板（useBackToClose）、安全区 inset
- [ ] 真机/桌面真实点击验收移动端三处（顶栏格子、More 条、抽屉）

## 交互/hover
- [ ] 输入框各按钮 tooltip（attach/thinking/tool/model/send 等，黑底白字）
- [ ] 顶栏 stats 按钮 tooltip
- [ ] 归档列表行 hover 恢复/… 按钮（覆盖不挤压）
- [ ] 分组头 hover 动作按钮
- [ ] 会话行 hover 残留复查（移出无残影）
- [ ] 右面板工具栏 svg 图标/高亮/tab 拖拽/中键关/diff/预览/watch、开关 0.2s 动画、拖拽柄 hover 线
- [ ] minimap 定位高亮/面板阴影/最近放大/轨道 scrub
- [ ] 模型选择器星标仅 hover 显示、enabledModels 模糊匹配
- [ ] 项目设置阴影拒绝+提示（.pi/settings.json 遮蔽全局时）

## 功能接线
- [ ] tool preset 菜单选择真接 pi（现只记状态）
- [ ] thinking 菜单 availableThinkingLevels 过滤（现全 8 项）
- [ ] thinking 星标点击真写全局 defaultThinkingLevel 桌面点验（隔离配置）
- [ ] hero 项目选择器 worktree（分支）按钮；切项目 draft/model 带过去与 web 对齐
- [ ] DirectoryPicker 上次自定义目录跨重启记忆（saveLastCustomCwd）
- [ ] 回合文件 chips：失败 write/edit 排除（is_error 穿过 Message）、apply_patch 文件、按扩展名文件图标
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
