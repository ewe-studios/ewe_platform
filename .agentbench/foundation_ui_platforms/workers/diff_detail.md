# diff_detail

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Separate EditorDiff visible labels and line alignment from desktop renderer measurements under issue 2510.

## 1 · completed

Separate visible EditorDiff labels, line numbers and scroll outcomes from exact desktop geometry.

Evidence: Four shared scenarios cover both widths and modes. The renderer retains both toggles, column measurements and wheel events. Format and link checks pass. Cargo verification continues.
