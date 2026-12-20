# explorer_controls

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Implement approved Explorer panels for #2684 in both modes. Check controls on the Mac.

## 1 · verifying

Local and signed frame checks pass for Alert, Kbd, Tag and Tooltip. The macOS observer compiles and the heading role check passes. Testing native pointer timing and menu actions.

Evidence: .artefacts/ci2663/controls-frame.log

## 2 · completed

Delivered controls.patch and controls-manifest.json for coordinator review. The export covers Alert, Kbd, Tag, Tooltip and native heading support. Both focused tests and 21 selected workflows passed on macOS. Strict all-feature Clippy passed for Explorer and the native library. The live desktop visual comparisons and Linux heading check remain unverified.

Evidence: .artefacts/ci2663/controls-strict.log, .artefacts/ci2663/controls-frame2.log, .artefacts/ci2663/controls-existing.log, .artefacts/ci2663/controls-native.log
