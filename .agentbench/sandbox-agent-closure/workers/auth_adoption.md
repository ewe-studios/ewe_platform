# auth_adoption

Workbench: sandbox-agent-closure

**Worktree** `closure-integration`

**Checkout path** `.worktrees/closure-integration`

**Shared branch** `integration/sandbox-agent-closure`

## Assignment

Hand off the tested authentication patch with the matching runtime pin. Verify the combined dependency graph.

## 1 · active

The workspace needs the matching foundation_ui_runtime test dependency for foundation_auth 0.0.20. The patch from 0c58bb8e7 applies cleanly. The interface owner receives the request for simultaneous integration. Verify in isolation. Keep the interface file outside the worker branch.

## 2 · waiting

The worker reports that all 11 locked dependency checks, formatting and whitespace checks pass. The isolated snapshot includes the matching runtime dependency. The Rust test prior_signing_keys_verify_old_and_current_tokens remains pending due to high Mac load. Keep the source local until verification. The worker retains target/auth2317-final.patch in sandbox-recovery.

## 3 · active

The owner directs continued work. Resume the approved checks on the assigned branch. Keep local builds small and proceed with independent tasks when blocked.

## 4 · active

Hand off the tested authentication patch with the matching runtime pin. Verify the combined dependency graph.

## 5 · waiting

Use the shared worktree only after the integration owner releases the assigned files. Never change branches or commit independently.

## 6 · active

Finish the existing signing test in sandbox-recovery. Remove the temporary copy after handoff. The integration owner controls the shared files.

## 7 · completed

The integration owner delivers all 38 authentication files. The coordinator removes sandbox-recovery, its temporary source copy, target and Cargo cache. Issue #2317 still needs master verification.

Evidence: Signed commit 5e810cc12 on pull request #2492 includes the approved runtime dependency. The signing test and all 11 dependency checks pass.
