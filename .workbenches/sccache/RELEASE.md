# Releases

## 01 · Local MacSSD compiler cache

| Capability | Evidence |
| --- | --- |
| Enable the pinned local cache for an assigned worktree | [Setup guide](guide.md#setup) |
| Observe hits and verify source changes | [Cache reuse check](checks/cache-reuse/check.md) |
| Disable the integration and recover from a service problem | [Recovery guide](guide.md#disable-and-recover) |

## 02 · Automatic configuration

Use [automatic setup](guide.md#setup) for registered homes and later storage setup.
The [two-home check](checks/automatic-setup/check.md) verifies plain Cargo, source changes and removal.
Each home reuses its own result. Sharing a service cannot guarantee a hit between worktrees.

The [independent macOS checks](progress.md#last-check-report) pass.
Delivery remains pending review.
