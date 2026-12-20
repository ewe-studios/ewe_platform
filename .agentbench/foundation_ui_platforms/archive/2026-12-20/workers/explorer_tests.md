# explorer_tests

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac fallback for Linux. Verify and fix strict Explorer test targets for issue 2541.

## 1 · verifying

Fix non-async test diagnostics. The desktop driver changes must compile before final verification. Check all features and defaults next.

## 2 · completed

Fix Explorer tests. Preserve 84 local test files and six matching imports. Keep separate List dispatch and white Avatar placeholders. The coordinator can review and apply the private overlay.

Evidence: Default strict Clippy passes in .artefacts/ci2663/td3.json. All features pass in explorer-full.log. Both patches reverse-check against merge/delivery. Rustfmt parses every overlay file. Checksums in merge/files.json cover 143 files.
