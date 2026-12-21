# Progress

Updated 2026-12-15.

## Active unit

[Task 02 · Configure existing and future Cargo homes](tasks/02-automatic-setup/task.md).

## Current step

The local checks pass. The owner controls the merge into master.

## Linux support

The storage root now comes from `EWE_STORAGE_ROOT`.
macOS uses `/Volumes/MacSSD` by default. Linux uses `~/.worktrees` by default.
The `.envrc` file selects the root. The scripts no longer hard-code `/Volumes/MacSSD`.
The setup, setup-all, stats, disable and bypass Mise tasks work on Linux.
A portable lock replaces `shlock`. The macOS checks remain Mac-only.

## Last check report

| Check | Result on macOS |
| --- | --- |
| Registered worktrees | Plain Cargo reports the shared wrapper and disabled acceptance profile incremental compilation in all 20 registered homes. |
| [Plain Cargo](checks/automatic-setup/check.md) | Two homes share a wrapper. Each first request misses, each repeat hits and each change misses. |
| Active directories | The nested build defers only its own worktree. The test keeps user settings and unrelated homes intact. |
| [Setup](guide.md#setup) | Two runs keep the same service process and socket. The opt-in enables the wrapper and sets acceptance profile incremental compilation to false. |
| [Status](guide.md#daily-builds) | The service reports one disk level at the shared MacSSD path and a 20 GiB limit. |
| [Cache reuse](checks/cache-reuse/check.md) | Two runs each record two Rust hits, three misses and zero cache errors. Both temporary projects are removed. |
| Source change | The first library answers 41. A repeat hits and still answers 41. A source change misses and the rebuilt library answers 42. |
| [Bypass](guide.md#disable-and-recover) | The dedicated task restores the usual acceptance profile incremental setting in nested Mise. A fresh shell excludes the project wrapper when the bypass variable is set. |
| [Disable and re-enable](guide.md#disable-and-recover) | Disable removes the enable marker and clears the override in a fresh Mise command. Setup restores the opt-in. |

The check uses sccache 0.18.0 and Rust `nightly-2026-09-20`.
It measures the local fixture. Full-workspace hit rates and elapsed build times remain unmeasured.
