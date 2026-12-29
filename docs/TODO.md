# pi-cpui TODO（2026-12-29 晚审计后：只留真没做的）

规则：只留没做的真功能/真差距；做完直接删行，不勾选留尸。2026-12-29 晚逐项对代码审计：调试面板本体、返回键、FileViewer、斜杠面板、icons 原 path、worktree、minimap 高亮等已落地，旧措辞已清。

## 真没做（代码缺口）
- [ ] 移动端触摸行按钮 32（--row-button）：侧栏行内按钮现 24/28，未按触摸档放大
- [ ] 安全区 inset（env(safe-area-inset-*) 无对应实现；桌面端无刘海，真机才验）
- [ ] 文件打开 target 页行跳转 / sourceSessionId（非 chip 入口，代码无此逻辑）
- [ ] 调试面板剩余差距：FreshnessCells notches、BadgeRun、RunChips、容器宽度 <=1239 布局切换、持有者列语义
- [ ] 原生 select 下拉菜单（现自绘 select_box 近似，未与 web 原生核对）
- [ ] 侧栏行虚拟化（windowing，代码无）
- [ ] 滚动整帧 <16.7ms（ui_build 17-26ms）；顶栏子项计时、启动尖峰 ~953ms

## 等人验（代码已在，未验收）
- [ ] 视觉/交互整体验收（未点头不宣称对齐）
- [ ] 移动端真机/桌面真实点击：顶栏格子、More 条、抽屉
- [ ] 会话行 hover 残留复查（移出无残影）
- [ ] MCP OAuth 真授权人验（端点已通）
- [ ] 拖拽快速移动桌面实测
- [ ] 验收清单剩余 5 项：回车发送/工具卡展开互动、深色同状态逐区 diff、滚底/转圈、右预留 52/16+侧栏拖宽+小屏档、theme 手写色换 tokens（等拍板）
- [ ] markdown 残差（字形估宽、class/er 关系线、flowchart 边标签、中文假斜体）——用户嫌了再压
