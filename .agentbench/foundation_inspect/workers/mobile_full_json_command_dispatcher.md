# mobile_full_json_command_dispatcher

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Add unified dispatchCommandJson(window, commandJson) supporting all 7 commands to InProcessIOSWindowObserver.swift and InProcessAndroidWindowObserver.kt, verify compilation, and run live iOS Simulator 7-command proof.

## 1 · completed

Added unified 7-command dispatchCommandJson to InProcessIOSWindowObserver.swift and InProcessAndroidWindowObserver.kt (plus dispatchCommandJsonSync for Android JNI/Rust callers). Verified all 3 Swift typechecks, Android kotlinc compile, and live iPhone 18 Pro 7-command proof (all ok=true, 0 password leaks).

Evidence: iOS non-test/XCTest/macOS swiftc -typecheck PASS; Android kotlinc PASS; live iPhone 18 Pro 7/7 commands ok=true, 3 drained live stream frames, 0 secret leaks
