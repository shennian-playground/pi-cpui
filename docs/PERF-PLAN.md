# 性能优化计划（2026-12-28，参考 winc）

实测基线（:98 滚动 muse1，debug opt1）：chat 9.8ms/帧 avg、sidebar 6.5ms、
ui_build 16-30ms、启动尖峰 858ms。目标 ui_build < 8ms（120fps 余量）。

## winc 做法（只读思路，GPL 不抄代码）
- 只用 cpui-render + 自写布局，保留式：布局结果缓存，只重绘脏区。
- typeset memo：markdown 排版结果按内容 memo，滚动不重排。
- frame_log 慢帧归因；依赖 opt2、自有 crate 低 opt 保迭代速度。

## pi-cpui 落地顺序
1. markdown 渲染缓存：pulldown-cmark 解析结果按文本 hash 缓存（便宜 key），
   可见行只做 widget 拼装。预期 chat 9.8 -> 4ms。
2. sidebar 行缓存：会话/文件行 widget 描述缓存，数据没变不重建；
   文件树 walk 已缓存 2s，再加行级 memo。预期 sidebar 6.5 -> 2ms。
3. 图片纹理：Bitmap 已缓存解码，确认 ui.image 不每帧重传纹理；
   若重传，缩略图预缩放。
4. 启动尖峰：sidebar 首帧 823ms 是会话扫描+文件 walk 同步做，
   已挪后台扫描，再把首帧 walk 延后/分片。
5. 长远：聊天区保留式布局（winc 路线），只在前四步不够时评估。
