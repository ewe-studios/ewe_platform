# Reuse Rust compilation results across worktrees

## Outcome

Set up one local compiler cache for this repository on a Mac.
Cargo can use it in existing worktrees and when the project prepares storage for a new worktree.
Each worktree keeps its own target directory, Cargo home and package locks.

## Scope

Use the sccache version from [Mise](../../mise.toml) and the existing [MacSSD storage layout](../../docs/build-storage.md).
Share eligible compiler results. Keep development settings and disable incremental compilation for the user acceptance testing (`uat`) profile.
Give developers a bypass for one build and a persistent way to disable the integration.
Keep unrelated projects and hosted builders independent.

A compiler cache hit avoids compilation. Each worktree still stores the build outputs it needs.
The cache size limit applies to the shared compiler results only.
