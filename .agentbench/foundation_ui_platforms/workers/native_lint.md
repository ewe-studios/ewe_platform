# native_lint

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Dark Tower Linux or Mac fallback. Fix all strict Clippy checks in foundation_ui_native.

## 1 · verifying

The native patch fixes the reported library and greeting diagnostics. Strict Clippy passes all features, desktop, and minimal builds. The greeting application passes its feature combinations. Editor tests wait for the shared build lock. The complete native matrix has 6337 commands.

Evidence: .artefacts/ci2663/native.patch and native-{zero,desktop,all,greeting}.log

## 2 · verifying

The revised patch extracts rendering and input helpers. It removes all new function length exceptions. Native strict Clippy passes with all features. The greeting application passes its feature combinations. Desktop and default checks and headless tests wait for the build lock.

Evidence: .artefacts/ci2663/native.patch, native-all.log and native-greeting.log
