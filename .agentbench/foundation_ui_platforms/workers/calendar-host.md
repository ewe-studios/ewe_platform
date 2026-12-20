# calendar-host

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Worker /root/accordion_motion handles calendar-host on the Mac for issue 2781.

## 1 · verifying

All 89 native and 50 shared checks pass. Week and month keys keep the selection. Verify horizontal position after repaint for issue 2786.

Evidence: backends/foundation_ui_native/tests/desktop_language/calendar_colors.rs

## 2 · completed

All 90 native and 50 shared checks pass. Horizontal scrolling keeps the selected day visible after repaint.

Evidence: backends/foundation_ui_native/tests/desktop_language/collection_input.rs
