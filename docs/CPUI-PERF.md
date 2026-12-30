# CPUI performance references

Sources: DEEIX-AI/cpui (vendor/cpui), cpui.io performance guide, winc (ideas only).

- Virtual list: `ui.list(count).row_height(h).fill().show(|ui,row|...)`
  declares only visible rows; 100k rows ~0.2ms/frame upstream.
  Sidebar/chat should migrate long row lists to this instead of
  declaring every row each frame.
- Dirty-region redraw: idle draws nothing; change redraws affected
  region only. Avoid per-frame allocations (format!/clone/collect)
  in row builders so unchanged frames stay cheap.
- Culled rows: vendor list.rs end_culled/culled_gap replaces skipped
  rows with one spacer leaf.
- Estimated row height for variable rows: estimated_row_height(h).
- scroll_to_row/top_row keep selection visible without declaring
  off-screen rows.

Measured 2026-12-30 (Xvfb): topbar 3.36ms, sidebar 10.49ms
(sb_sessions 9.94ms), chat 1.20ms. Next: sidebar virtual list.
