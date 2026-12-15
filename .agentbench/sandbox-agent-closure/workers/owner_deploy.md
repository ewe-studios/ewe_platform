# owner_deploy

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Verify the approved personal deployment checks for 2462 and identify remaining acceptance work on the integrated revision.

## 1 · verifying

The recorded 39-test command builds revision f683d88bf on Apple Silicon with the assigned target and Cargo home. The preview checks a second deployment after the first finishes. Concurrent creation, separate bearer values, and live acceptance remain open. The live preview needs a deployment token, an owner email, a staged guest image, and the Worker build.

Evidence: backends/foundation_sandbox/examples/cf-sandbox-demo/test/rust-deploy.sh
