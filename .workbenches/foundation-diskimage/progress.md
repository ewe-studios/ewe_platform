# Progress

13 December 2026

## Active unit

`tower_checks` owns the production integration in the assigned `foundation-diskimage` worktree.
The owner approved [Task 02](https://github.com/ewe-studios/ewe_platform/blob/6a835841f268de7a876a30ca029164f596a55f27/.workbenches/foundation-diskimage/tasks/02-integrate-sandbox-import/task.md) in plan commit `6a835841f`. `tower_checks` starts production work on `feature/sandbox-diskimage-integration`.
The plan covers offline composition for supported archives, metadata, containment, bounded memory, and cancellation.
It defines explicit handling of unsupported archive metadata and sparse formats.
Sandboxfile `RUN` stays inside an isolated guest.

## Merged prototype

- Merged [the overlay copy repair](https://github.com/ewe-studios/ewe_platform/pull/2142).
- Merged [prototype #2143](https://github.com/ewe-studios/ewe_platform/pull/2143) at `d30afe2d2`.
- Ran the original overlay and prototype test suites on macOS, Linux, and Windows.
- Booted the generated images under Firecracker and libkrun.
- Verified all 143 files and matched the exact-capacity disk digest across hosts.
- Ran three paired exact-capacity comparisons on the Mac.
- Ran three paired comparisons on Linux with the staged Firecracker repair for [#2135](https://github.com/ewe-studios/ewe_platform/issues/2135).

## Production baseline on 13 December 2026

Master revision `00b57f359` passes all 10 native image tests on Linux, Windows, and Apple Silicon macOS.
Linux also passes 80 image and importer tests and 31 Sandboxfile tests.
The same archive produces identical 256-mebibyte disks on all three hosts.
Independent checks match the filesystem and all 143 file contents and metadata values.
A fresh Arm64 disk boots on native Apple Silicon libkrun in 3.31 seconds and keeps its digest.
The [disk verification record](https://github.com/ewe-studios/ewe_platform/blob/763f13e8f63dc69d67d8bf0aac5d4cfb5a65a8b8/.workbenches/foundation-diskimage/verification.md) gives separate fixture and performance results.
The [BlobDelta follow-up](https://github.com/ewe-studios/ewe_platform/commit/05b3f3df5d5eb88136416391721d0fdfeaa09adb) records 41 native macOS tests and the separate Linux and Windows proof.

## Related release proof

The hosted package run builds all four target packages and assembles a version 3 catalog.
The [protected-home repair](https://github.com/ewe-studios/ewe_platform/commit/57f53c18f7dd54a4806f860dcefb5ade087cab23) passes the signed replay and both live guest boots on Dark Tower.
The [replacement rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49106191533) waits for its Ubuntu planner runner.
The version 6 producer input and approved registry digests remain open under [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076).

## Next

Keep [the Task 02 topic](https://github.com/ewe-studios/ewe_platform/tree/feature/sandbox-diskimage-integration) in the same worktree.
Implement the approved production importer on `feature/sandbox-diskimage-integration`. Use the current importer, native image, and guest boot checks as the comparison baseline.

[Historical prototype results](verification.md)
