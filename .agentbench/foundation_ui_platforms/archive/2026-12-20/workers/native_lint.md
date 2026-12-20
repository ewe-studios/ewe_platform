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

## 3 · verifying

Native default, desktop, minimal and full feature checks pass. The greeting feature checks pass. Native headless checks pass 84 tests, including paired scrolling. The shared library passes 108 Rust and 15 browser tests. The shared patch adds reveal_inline and fixes strict diagnostics. The full shared feature matrix runs now.

Evidence: .artefacts/ci2663/native.patch, native-tests2.log, native-visual.log, base.patch, base-tests.log, base-node.log and base-all.log

## 4 · completed

The shared library passes 32 strict feature checks. All 33 tested files match the native, shared and drawing patches. The combined all-feature check passes for four crates. Rust passes 108 shared and 84 headless checks. The browser passes 15 tests. The greeting package passes its feature matrix. Native checks cover all features, desktop, minimal and default builds. The full native matrix of 6337 commands remains unverified.

Evidence: .artefacts/ci2663/base.patch, native.patch, native-check2.log, base-power.log, base-node.log, native-combined.log, base-combined-tests.log, native-combined-tests.log, native-combined-visual.log and native-greeting.log
