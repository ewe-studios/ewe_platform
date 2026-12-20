# browser_tabs

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Check platform gates and fix strict native examples and test targets for the hosted workflow on Mac and Linux.

## 1 · active

Verify and repair the browser frame failure for ten signed Tabs checks under issue 2537. Check Linux desktop readiness.

## 2 · active

Review stories 41 to 79 against the updated specifications. Verify browser Tabs and native platform fixes.

## 3 · verifying

All ten signed Tabs cases failed before the browser repair. The frame tests now pass 51 checks. Chromium and Linux verification are running. Native checks passed 13 focused tests and the explicit unsupported platform response. The story review covers 39 stories and 51 linked images.

Evidence: .artefacts/ci2663/coverage-41.md

## 4 · verifying

All 13 signed browser checks pass. These include drawing pixels, viewport range changes, and both Tabs widths. The wire suite passes all 104 tests. The script suite passes 200 tests and skips one missing legacy fixture. Mac strict native lint passes. Linux builds continue in Kiri.

Evidence: .artefacts/ci2663/native-targets/mac-integrated.log

## 5 · verifying

Kiri X11 passes four observer checks and both real wheel dismissal cases. Original window size, labels, colors and deadlines remain in force. Checking banner pixel samples and strict lint.

Evidence: .artefacts/ci2663/select-build/alert-wheel.log

## 6 · completed

Kiri X11 passes six Alert checks in both modes, four window checks, strict Clippy and rustfmt. The checks preserve the viewport, deadlines, positions and colors. The shared driver uses the rail for setup. The footer checks remain. The isolated proof excludes Wayland.

Evidence: .artefacts/ci2663/select-build/alert-lint.log
