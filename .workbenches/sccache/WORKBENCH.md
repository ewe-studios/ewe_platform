---
workbench: sccache
created: 2026-12-15
status: active
stack: [rust]
---

# Share Rust compilation results

The [goal](GOAL.md) is to reuse compiler results on MacSSD across assigned worktrees.
Read the [user guide](guide.md) for setup, daily use and recovery.

## Order

| Step | Unit | Kind | Check |
| --- | --- | --- | --- |
| 01 | [Share Rust compilation results on MacSSD](tasks/01-map-the-feature-matrix/task.md) | Tooling task | [Cache reuse](checks/cache-reuse/check.md) |

## Gates

- Verify the setup, status and disable commands in a MacSSD worktree.
- Verify Cargo replay after moving the prior target aside.
- Verify a source change and direct compiler reuse across separate output paths.
- Verify storage paths and settings against the implementation.
- Record a separate worker's results before closing the task.

## Records

[Release scope](RELEASE.md) · [Progress](progress.md) · [Learnings](learnings.md)
