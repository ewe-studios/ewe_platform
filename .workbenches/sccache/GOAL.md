# Reuse Rust compilation results across worktrees

## Outcome

A developer can enable a shared local compiler cache with one Mise command.
The developer can check reuse and disable the cache for their worktree.
Each worktree keeps its own Cargo home, target and package locks.

## Scope

Use the existing sccache tool pin and the MacSSD build-storage layout.
Keep the shared cache local to the Mac and limit its disk usage.
Keep cache reuse optional for developers.
The task adds no application features.
