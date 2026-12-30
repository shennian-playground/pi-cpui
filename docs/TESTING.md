# 测试方向（2026-12-31 用户下令）

## 原则
- 全走官方测试工具，不要靠惯性自造路子。动手前先查官方有没有现成能力。
- CPUI 侧：官方 `cpui-test`（Harness/Setup/Role/snapshot/assert_snapshot）。
- pi-web 侧：无头 Chrome 只取参考值（几何/色板），且必须带 timeout；带 session 参数会挂（SSE 长连），不要用。
- 禁止：Xvfb 截图对测、xdotool 拉窗口、肉眼估数字、mock 造假回复。

## cpui-test 用法
- `Harness::with(Setup::new().size(1600,1000), Shell::default())`，`settle()` 后 `snapshot()` 像素断言（pixels u32 ARGB，&0x00ffffff 取 RGB）。
- 交互：click/click_at/type_text/scroll_at/key/hover/drag_at；元素：all/find/get(Role)。
- 隔离：测试里先 set_var PI_CPUI_AGENT=off + PI_CPUI_AGENT_DIR=/tmp/pi-cpui-test-agent，单线程跑（env 全局）。
- 参考值来自 pi-web 源码或无头截图实测，写进用例注释；例：tests/ui_smoke.rs cpui_test_geometry_matches_piweb（分隔线 259/260、顶栏 35/36、侧栏 0x242424、chat bg 0x1a1a1a）。

## 测试会话
- 自己开会话用测试模型：/tmp 目录 + `pi -p --model cpa/lingsante-3.1-flash`，不碰用户活会话。
- 老 session 只看不发。

## 现有套件
- lib（3525）、geometry、markdown_model、interaction、ui_smoke、scroll_perf（PI_CPUI_PERF_ITERS / PI_CPUI_BENCH_SESSION）。
- 过期测试按现语义重写，不留假断言；无 agent 时 steer/enqueue/回车恢复草稿+报错。
