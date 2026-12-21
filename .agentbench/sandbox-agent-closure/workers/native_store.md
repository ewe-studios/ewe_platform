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

## 4 · verifying

Mac test binary target/uat/build/foundation_sandbox/9830a88c1bab03a8/out/mod-9830a88c1bab03a8 dates from 23:09. Both new tests and all three workload receive tests are present and pass. Twenty-three checks pass with default settings. tests/serve/workload_staging.rs:134 fails on the default Mac temporary path. The same check passes with a real directory inside the worktree. The queued Cargo check remains active.

## 5 · completed

Added control-plane pair restart, interrupted upload, corrupt artifact and binding rejection cases in tests/project_deploy/storage.rs. Shared the transfer checks in tests/workload_receive/mod.rs. Fixed both Arm64 fixtures in that module and replacement.rs for #2503. The staging check in tests/serve/workload_staging.rs compares the canonical expected cache directory for #2507. Production identity, paths and restart policy remain unchanged. The coordinator handles review and delivery.

Evidence: Apple Silicon macOS. cargo test --locked -p foundation_sandbox --no-default-features --features testing,workload-delivery,libkrun --test mod -- project_deploy::storage control::restore host_client::files::a_new_context_reuses_the_local_host_identity workload_receive::replacement::selected_guest_follows_restart_policy_and_explicit_stop workload_receive::workload_receive native_host::record --test-threads=1 passed 21 tests. The resulting binary target/debug/build/foundation_sandbox/e7f06af2d1dc258b/out/mod-e7f06af2d1dc258b passed 23 tests with storage, restore, identity, record, workload receive, staging and activation deadline filters. The default temporary directory passed. The operator binary mod-9830a88c1bab03a8 also passed the certificate receipt check. Formatting and git diff --check pass.
