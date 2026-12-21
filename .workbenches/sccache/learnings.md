# Learnings

| Item | Finding |
| --- | --- |
| [L1](#l1) | The compiler cache and each Cargo target store different data. |
| [L2](#l2) | A fresh Cargo build can report no compiler hits. |
| [L3](#l3) | An already activated Mise shell can keep its current wrapper. |
| [L4](#l4) | Separate Cargo homes can produce separate cache keys. |
| [L5](#l5) | Active builds can run in a worktree inside another worktree. |
| [L6](#l6) | The storage root must be one variable, not a hard-coded path. |

## L1

Cargo keeps target outputs and incremental compilation state by worktree.
Sccache keeps reusable compiler results in a separate bounded location.
Reducing the cache limit does not reclaim target files. [Cargo storage](../../docs/build-storage.md)

## L2

A build that Cargo considers fresh does not call the compiler wrapper.
The check moves the fixture target aside so each repeat calls the wrapper.
A direct compiler check also verifies reuse across separate output paths. [Cache reuse check](checks/cache-reuse/check.md)

## L3

A fresh bypass skips the worktree wrapper. A nested Mise invocation can inherit the wrapper from its parent.
The [bypass task](guide.md#disable-and-recover) restores the prior settings for its Cargo subprocess.

## L4

The [plain Cargo check](checks/automatic-setup/check.md) uses one library path and separate homes.
The first request from the second home missed. Both repeats hit.
The [compiler cache](https://github.com/mozilla/sccache/blob/v0.18.0/src/compiler/rust.rs#L1503-L1525) includes Cargo environment values and the working directory in the key.
Keep each compiler environment intact. The test measures reuse within each home.

## L5

A prefix comparison deferred both a nested checkout and its idle parent.
Select the longest registered checkout path that contains each active directory.
Keep direct checks for builds under the worktree storage path.

## L6

The setup scripts hard-coded `/Volumes/MacSSD` in many places.
One storage-root variable serves both the storage helper and the cache scripts.
The variable is `EWE_STORAGE_ROOT`. Its default is `/Volumes/MacSSD` on macOS and `~/.worktrees` on Linux.
The `.envrc` file exports the value for the current system.
The `shlock` lock tool exists on macOS but not on Linux. A portable lock replaces it.
