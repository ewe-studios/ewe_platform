# auth_adoption

Workbench: sandbox-agent-closure

**Worktree** `sandbox-recovery`

**Checkout path** `.worktrees/sandbox-recovery`

**Assigned branch** `fix/2317-auth-adoption`

## Assignment

Adopt published authentication dependencies for #2317 and verify the operator and Worker dependency trees.

## 1 · active

The workspace needs the matching foundation_ui_runtime test dependency for foundation_auth 0.0.20. The patch from 0c58bb8e7 applies cleanly. The interface owner receives the request for simultaneous integration. Verify in isolation. Keep the interface file outside the worker branch.

## 2 · waiting

The worker reports that all 11 locked dependency checks, formatting and whitespace checks pass. The isolated snapshot includes the matching runtime dependency. The Rust test prior_signing_keys_verify_old_and_current_tokens remains pending due to high Mac load. Keep the source local until verification. The worker retains target/auth2317-final.patch in sandbox-recovery.
