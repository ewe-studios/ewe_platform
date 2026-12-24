# mobile_inprocess_actions_rust

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Add InProcessActionKind, InProcessActionRequest, InProcessActionReceipt, and perform_action to foundation_mobile::capture with JSON bridge helpers and spec-by-example tests on macOS and Kiri Linux.

## 1 · completed

Added InProcessActionKind, InProcessActionRequest, InProcessActionReceipt, JSON bridge helpers, and perform_action to foundation_mobile::capture with 4 new spec-by-example tests (16/16 total in foundation_mobile).

Evidence: macOS and Kiri Linux x86_64 foundation_mobile --features inspection 16/16 PASS (9 in_process_capture_spec + 7 inspection_tests); clippy -D warnings PASS; cargo fmt --check PASS
