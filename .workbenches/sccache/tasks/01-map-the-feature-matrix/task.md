---
id: task-01
status: verified
depends-on: []
blocks: []
checks: [cache-reuse]
---

# Share Rust compilation results on MacSSD

## Outcome

The owner requests setup, Mise integration and a detailed workbench.
Enable the shared compiler cache for an assigned worktree with one setup command.
Keep each worktree's target directory, Cargo home and package locks independent.

## Why this is not a story

This tooling task changes the build environment. It adds no application screens.

## Dependencies

Use the project tool pin and the existing MacSSD storage setup. No story depends on this task.

## Steps

1. Check the mounted disk and the local tool before starting a cache service.
2. Keep generated data on MacSSD. Give the compiler service its own local endpoint.
3. Enable reuse for subsequent Mise builds in this worktree. Preserve other machines and hosted builds.
4. Document the development and acceptance profiles, size limit, status, bypass and rollback.
5. Test repeated compilation, source changes and storage isolation. Keep results in this workbench.

## Checks

| Check | Command | Expected |
| --- | --- | --- |
| [Setup](../../guide.md#setup) | `mise run sccache:setup` | A second run preserves the local setup. |
| Cache reuse | `mise run sccache:check` | A repeat uses the cache. A source change produces new output. |
| Status | `mise run sccache:stats` | Statistics identify the shared disk cache. |

## Done when

A separate worker verifies the commands and the local storage paths.
The workbench records results and limitations. The pull request contains the setup and the guide.

## Verification

The [independent macOS check](../../progress.md#last-check-report) passes setup, status, reuse, bypass and disable.
Release delivery remains pending review.

## Risks and rollback

Cache limits do not reserve disk space. Check available space before initial use.
Disable local integration to return to the previous Cargo settings. Preserve build outputs and shared data.
