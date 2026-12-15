---
workbench: sccache
created: 2026-12-15
status: active
stack: [rust]
---

# Share Rust compilation results on MacSSD

The [goal](GOAL.md) is to reuse matching Rust compiler results across worktrees on one Mac.
Start with the [setup guide](guide.md#setup).
See [daily builds](guide.md#daily-builds), [verification](guide.md#verify-reuse) and [recovery](guide.md#disable-and-recover).

## Order

| Step | Tooling task | Check |
| --- | --- | --- |
| 01 | [Use the shared service](tasks/01-map-the-feature-matrix/task.md) | [Check compiler hits and source changes](checks/cache-reuse/check.md) |
| 02 | [Configure existing and future worktrees](tasks/02-automatic-setup/task.md) | [Check automatic setup and isolation](checks/automatic-setup/check.md) |

## Gates

- Check that a second setup preserves the shared service.
- Check the registered homes for this repository. Test how a future worktree receives the same settings.
- Verify plain Cargo and Mise. Check that unrelated settings remain intact.
- Force a compiler request and verify the result. Check that a source change produces new output.
- Check the one-command bypass and persistent disable option.
- Record independent evidence and any limits on the measurements.

## Records

[Release scope](RELEASE.md) · [Progress](progress.md) · [Learnings](learnings.md)
