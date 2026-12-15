# agent_specs

Workbench: sandbox-agent-closure

**Worktree** `sandbox-workstream`

**Checkout path** `.worktrees/sandbox-workstream`

**Shared branch** `integration/sandbox-agent-closure`

## Assignment

Finish Cloudflare identity and provisioning after the integration owner releases the sandbox files.

## 1 · active

The checkout branch holds unrelated edits. Use the isolated snapshot under .tmp/2462.hP3TpY/source. The first identity test passes. Check account authority before provisioning. No approval covers additional token permissions.

## 2 · active

Use local topic fix/2462-personal-plane-identity for the isolated snapshot. The checkout remains on fix/931-typed-model-secret-ref. Keep the 21 existing changes separate.

## 3 · active

Implement #2462 on fix/2462-personal-plane-identity in the isolated source snapshot. Keep the existing checkout branch and edits intact.

## 4 · active

Finish Cloudflare identity and provisioning after the integration owner releases the sandbox files.

## 5 · waiting

Use the shared worktree only after the integration owner releases the assigned files. Never change branches or commit independently.

## 6 · active

The integration owner releases the direct Cloudflare command files for editing and tests. Return the workspace for the authentication lock update after the tests.

## 7 · active

Check the readiness test for the account, owner email and control plane. Keep the token format unchanged. Give verified changes to storage_owner.

Evidence: The first deployment run passes 38 of 39 tests before the authentication update. The direct command tests pass.

## 8 · completed

The worker delivers the full identity readiness check and defers secret reads until authorization. Atomic creation and per-plane token isolation remain separate work.

Evidence: All 39 deployment tests pass on macOS. The readiness test rejects a different owner before List.
