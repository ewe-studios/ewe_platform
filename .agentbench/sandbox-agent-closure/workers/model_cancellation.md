# model_cancellation

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Implement missing controlled model generation disconnect tests under the approved Task 04 cancellation policy.

## 1 · verifying

The native response disconnect reproduces issue #2501. The model stays active beyond five seconds. The fix checks abort during generation and wakes a parked model loop. The Mac tests wait for the shared Cargo build lock. The reconnect case holds the old model in a timed wait.

Evidence: cargo test --locked --profile uat -p foundation_ai_agentrpc --test connect_stream_tests chat_stream_disconnect_stops_the_active_generation reproduced the failure on Apple Silicon macOS.
