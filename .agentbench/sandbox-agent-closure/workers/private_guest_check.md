# private_guest_check

Worktree: .worktrees/sandbox-agent-closure

Workbench: sandbox-agent-closure

## Assignment

Awaiting assignment.

## 1 · active

Run the local two-owner Python guest check and verify cleanup with Kiri. Keep hosted operations separate.

## 2 · active

Run the local two-owner Python guest check and verify cleanup with Kiri. Keep hosted operations separate.

## 3 · completed

The local Python guest check passes. The worker removes only the 15 fixture containers. Issue #2649 tracks automatic cleanup.

Evidence: Both authenticated fetch paths return separate responses for the two owners. Denied stop requests leave both services available. Final image and container inventories match the baseline.
