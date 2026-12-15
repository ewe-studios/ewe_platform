# Learnings

| Item | Finding |
| --- | --- |
| [L1](#l1) | The compiler cache and each Cargo target store different data. |
| [L2](#l2) | A fresh Cargo build can report no compiler hits. |
| [L3](#l3) | An already activated Mise shell can keep its current wrapper. |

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
