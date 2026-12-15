# model_cancellation

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Implement missing controlled model generation disconnect tests under the approved Task 04 cancellation policy.

## 1 · verifying

The native response disconnect reproduces issue #2501. The model stays active beyond five seconds. The fix checks abort during generation and wakes a parked model loop. The Mac tests wait for the shared Cargo build lock. The reconnect case holds the old model in a timed wait.

Evidence: cargo test --locked --profile uat -p foundation_ai_agentrpc --test connect_stream_tests chat_stream_disconnect_stops_the_active_generation reproduced the failure on Apple Silicon macOS.

## 2 · verifying

The Apple Silicon parked-model check passes. The reconnect test reproduces issue #2504. The new turn returns an empty result after reading the old turn abort. The fix gives each turn a separate abort signal and makes model timer waits interruptible. Mac verification is in progress.

Evidence: Native Connect transport reproduced #2501 before the fix. The in-process service reproduced #2504 while the prior model waited. The parked HTTP/2 test passed after the abort wake fix.

## 3 · verifying

All seven native Connect streaming checks pass on Apple Silicon macOS. The old model stops during its timer wait. A new turn on the same instance emits text and completes. The existing agent loop regression suite is compiling.

Evidence: cargo test --locked --profile uat -p foundation_ai_agentrpc --test connect_stream_tests -- --test-threads=1 passed seven tests. The new delayed, parked, and immediate reconnect tests pass.

## 4 · completed

Fixed active generation cancellation and the shared abort race on reconnect. The controlled Mac tests confirm that delayed and parked model streams stop. The replacement turn completes. Specification 83 records the results and open continuation and storage prerequisites.

Evidence: On Apple Silicon macOS 27.2.1, all seven Connect streaming tests and 343 agent loop tests pass. The agent loop suite covers shell cancellation and priority steering. The two commands use the locked acceptance-test profile. Formatting and diff checks pass.
