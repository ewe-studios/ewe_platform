# preset_catalog

Workbench: sandbox-agent-closure

**Worktree** `closure-integration`

**Checkout path** `.worktrees/closure-integration`

**Shared branch** `integration/sandbox-agent-closure`

## Assignment

Verify release inputs against the integrated source. Keep production publication separate.

## 1 · active

The disk bundle duplicates the separate Worker archive. Four handoff tests pass after the staging correction. Verify the remote fix. Keep #2076 open pending source-matched private inputs and a verified release.

## 2 · waiting

Pull request #2488 delivers the producer fix at f11be3fbd. GitHub confirms six files. The worker reports 50 initial checks and 12 focused checks with simulated commands. Issue #2076 remains open. Verify same-revision disks, kernels, image digests, Worker archive, manifests, signed catalog, installation, cache and guest startup.

## 3 · active

The owner directs continued work. Resume the approved checks on the assigned branch. Keep local builds small and proceed with independent tasks when blocked.

## 4 · active

Verify release inputs against the integrated source. Keep production publication separate.

## 5 · waiting

Use the shared worktree only after the integration owner releases the assigned files. Never change branches or commit independently. On c857fd780, 22 release checks and 51 Python checks pass. Source-matched release artifacts remain unavailable.

## 6 · active

Check release inputs at 1a8476910 against c857fd780. Keep publication separate.

## 7 · blocked

Issue #2076 needs packages, kernels, disks, image digests and a signed catalog from one revision. Installation and boot checks depend on those inputs.

Evidence: At 1a8476910 no release run supplies matching artifacts. At c857fd780 the 22 Rust checks and 51 Python checks pass.
