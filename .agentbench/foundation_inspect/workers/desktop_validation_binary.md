# desktop_validation_binary

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Build standalone inspect_validation_app binary with --inspection-driver and private Unix socket transport plus real process-spawn tests in foundation_ui_native.

## 1 · completed

Added standalone inspect_validation_app binary and validation_binary process-spawn tests proving all four --inspection-driver activation states and live Unix socket session on macOS and Kiri Linux.

Evidence: macOS feature-off 2/2, feature-on 2/2, clippy -D warnings (both), cargo fmt --check PASS; Kiri Linux x86_64 feature-off 2/2, feature-on 2/2 PASS
