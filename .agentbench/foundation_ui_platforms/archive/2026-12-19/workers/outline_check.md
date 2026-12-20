# outline_check

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac. Fix issue 2637 in the existing story coverage checker. Add a focused regression check and verify all component stories.

## 1 · completed

Fixed issue #2637 in the story coverage check. Both scenario forms require a preceding named Rule. Added and documented two regression tests. Changes are limited to checks/story-coverage.

Evidence: On macOS, the new regression test first failed for Scenario Outline. After the fix, both tests passed. The BarChart check and the full check passed with zero problems across all 118 component stories. The scoped Git whitespace check passed.
