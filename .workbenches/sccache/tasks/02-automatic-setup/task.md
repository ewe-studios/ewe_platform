# Enable the compiler cache for the project on this Mac

## Outcome

The owner approves automatic reuse for current and future project worktrees.
The owner requests a separate pull request against master and retains merge control.

## Plan

1. Use the existing MacSSD storage ownership records to identify this repository's Cargo homes.
2. Install the compiler cache settings in these homes. Keep unrelated projects and user settings intact.
3. Apply the same settings when the project prepares storage for a new worktree after installation.
4. Keep the pinned executable, shared disk cache and service independent of any one checkout.
5. Keep development settings, separate package locks and targets. Disable incremental compilation for acceptance builds.
6. Keep an explicit bypass and persistent local opt-out. Do not clear caches.
7. Verify plain Cargo and Mise, including a repeat build and a source change.
8. Verify each registered home, a new storage fixture, an unrelated home and an existing user configuration.
9. Document installation, rollback, scope and measured results. Submit only cache changes against master.

## Evidence

Record actual checks in the workbench. Separate cache reuse from disk savings.
This build tooling task changes no screen or application workflow.
