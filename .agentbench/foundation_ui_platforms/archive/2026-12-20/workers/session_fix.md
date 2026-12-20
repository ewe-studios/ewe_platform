# session_fix

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Review and resolve the session_fix check for pull request 2673 on the Mac.

## 1 · verifying

AI integration Clippy passed for #2664. Both sandbox disconnect checks passed 20 repeat runs on macOS for #2683. The test waits for tag publication after cleanup. The linked guide records that order. Provider, mutex and terminal checks continue for #2679 and #2680.

Evidence: .artefacts/ci2663/sandbox-repeat.log

## 2 · verifying

Both AI test targets pass history replay with the retry change. All 20 mock session tests pass. Both sandbox profiles pass both disconnect tests. The spin backend passes 33 checks and 100 repeated pairs. Strict AWS and Cloudflare checks pass. The terminal examples pass with default features and without features. Other profiles continue.

Evidence: .artefacts/ci2663/ai-wiring.log

## 3 · completed

The three patches cover #2664, #2679, #2680 and #2683. The affected feature checks pass. The default Hetzner tests, explicit standard mutex checks and strict AWS powerset also pass. Extra feature combinations and sandbox lints continue. The mock session tests use no live model.

Evidence: .artefacts/ci2663/platform.patch
