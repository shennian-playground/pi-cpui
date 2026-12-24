# 接线员6号 TODO：并行翻译集成验收

状态：2026-12-24 用户已派发多位 agent 按 docs/并行翻译/ 七份任务单并行深译。接线员6号停止自己翻译，转集成验收。基线提交 875，HEAD ecf61cf，1398 测试全过，stub 四目录全零，逻辑深度约一成。

## 等交付时收集

- [ ] 每条线分支名、commit 列表、已译文件清单、TODO(untranslated) 未译清单、需集成改的共享文件清单。
- [ ] 核对每条线只改自己任务单清单内文件；清单外改动单独列出，不直接合并。
- [ ] 核对禁改共享文件未被改：各目录 mod.rs、src/root.rs、Cargo.toml、src/theme.rs、src/model.rs。

## 集成顺序

- [ ] 按 lib、hooks、components、app 顺序合并分支，冲突只由集成解决。
- [ ] 每合并一条线增量编译一次；编译错误先修集成层，修不动退回原翻译并写清报错。
- [ ] 全部合并后跑全量 cargo test，确认全部 test result: ok 才 commit 和 push。
- [ ] 跑 python3 tools/audit.py，更新文件数、行数、stub 数、测试数、TODO 未译数。
- [ ] hover 测试 hover_session_row_changes_frame 已抖十二次，集成时单独标记，定位帧时序根因，不混进翻译交付结论。

## 验收口径

- [ ] 文件级：lib327、hooks42、components96、app77 对齐，stub 为零。
- [ ] 逻辑级：逐文件导出与源码对照，TODO 未译有清单；计数核心不算全译。
- [ ] 视觉级：三档 golden 基线 diff、离屏出图亲眼看；深色同状态采集只量不测，不操控用户 pi-web 30141 活页面。
- [ ] 互动级：滚底、转圈大小、右预留 52/16、输入堆叠真正切换、侧栏拖宽 180 到 480、380/480 小屏档、composer 菜单动作。
- [ ] theme 手写色换 tokens 生成色等用户拍板，未答前不换。
- [ ] 真 agent 不接，等用户明确发话；不读真会话，不接 AgentLine 后端。
- [ ] 更新 docs/翻译清单.md 和 docs/验收清单.md 前先读回原文，再更新到最新审计数字。

## 汇报格式

每次集成后在 pi 通道汇报实测数字：合并了哪条线、提交数、HEAD、测试数、stub 数、TODO 未译数、还剩什么。web 旁聊保持静默，不双回。
