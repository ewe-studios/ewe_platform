# sandbox_lint

Worktree: .worktrees/sandbox-agent-closure

Workbench: sandbox-agent-closure

## Assignment

Own all #2633 Rust changes in foundation_sandbox. Verify the approved plan and report hosted gaps.

## 1 · active

Own all #2633 Rust changes in foundation_sandbox. Verify the approved plan and report hosted gaps.

## 2 · verifying

The focused sandbox checks pass. Continue configured lint profiles and repeat the WebAssembly checks after #2641.

Evidence: The Mac passes 71 focused tests, package formatting and the strict Cloudflare profile. The new test verifies read and write errors.

## 3 · completed

The sandbox package repair and all configured local checks pass on the Mac. The separate guest profile in #2642 is outside the Mac matrix.

Evidence: The final run passes 38 single-feature selections, 15 named profiles, five WebAssembly builds, 83 focused tests and formatting. Logs stay in .artefacts/sandbox-2633.
