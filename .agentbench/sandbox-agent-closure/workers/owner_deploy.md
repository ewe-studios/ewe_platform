# owner_deploy

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Verify the approved personal deployment checks for 2462 and identify remaining acceptance work on the integrated revision.

## 1 · verifying

The recorded 39-test command builds revision f683d88bf on Apple Silicon with the assigned target and Cargo home. The preview checks a second deployment after the first finishes. Concurrent creation, separate bearer values, and live acceptance remain open. The live preview needs a deployment token, an owner email, a staged guest image, and the Worker build.

Evidence: backends/foundation_sandbox/examples/cf-sandbox-demo/test/rust-deploy.sh

## 2 · completed

All 39 recorded deployment checks pass on Apple Silicon macOS at f683d88bf in 18.92 seconds. Cargo builds in 8 minutes and 15 seconds with the assigned storage. Preview syntax and offline name checks pass. No live resources change. Issue #2462 remains open for concurrent creation, separate bearer values, and live acceptance. The live proof needs a deployment token, owner email, staged guest image, and Worker build.

Evidence: f683d88bf: mise exec -- cargo test --locked -j 2 --profile uat -p foundation_sandbox --no-default-features --features "testing operator-cli" --test mod deploy:: -- --test-threads=1; 39 passed, 0 failed, 545 filtered out
