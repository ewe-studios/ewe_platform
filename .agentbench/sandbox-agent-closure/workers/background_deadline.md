# background_deadline

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Check accepted background command recovery when the caller deadline expires. Verify owner result retrieval under Task 04.

## 1 · completed

Two Linux tests pass. A request timeout preserves the accepted command and its execution limit. A new owner request retrieves the saved file. Issue 2525 tracks output and exit event replay.

Evidence: backends/foundation_sandbox/tests/slave/exec.rs and the background command guide
