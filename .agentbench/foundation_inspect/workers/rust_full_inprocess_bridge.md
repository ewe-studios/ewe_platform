# rust_full_inprocess_bridge

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Expose all 7 in-process mobile capabilities (control-tree, lossless-png, synchronized-frame, perform-action, start/drain/stop live stream) plus InProcessCommand/InProcessResponse and JsonInProcessBridge in foundation_mobile::capture.

## 1 · completed

Exposed all 7 in-process mobile capabilities (capture_control_tree, capture_lossless_png, capture_synchronized, perform_action, start/drain/stop remote live stream) plus InProcessCommand, LiveStreamStatus, LiveStreamBatch, and JsonInProcessBridge in foundation_mobile::capture.

Evidence: macOS and Kiri Linux x86_64 foundation_mobile --features inspection 19/19 PASS (12 in_process_capture_spec + 7 inspection_tests); clippy -D warnings PASS; cargo fmt --check PASS
