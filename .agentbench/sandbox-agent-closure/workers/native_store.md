# native_store

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Integrate paired native control-plane storage

## 1 · verifying

Traced the service identity and the independent state and cache roots. Ordinary restart reattaches supported guests and skips new launches. The coordinator confirms the current policy and paths. Added control-plane restart, damaged upload and incomplete pair tests. Cargo verification runs on the Mac.

## 2 · blocked

Both new adapter tests pass. The existing Mac restart check fails at tests/workload_receive/replacement.rs:172. The fixture changes an x86 kernel field to 183. The verifier requires the Arm64 image signature at bytes 56 to 59. A fixture repair needs permission to change replacement.rs.

## 3 · verifying

Twenty Mac tests pass for storage, identity, record recovery and transfer handling. The coordinator approves the fixture repair for issue #2503. Both host fixtures now build the correct kernel header for each architecture. The production verifier stays unchanged. The rerun waits for Cargo.
