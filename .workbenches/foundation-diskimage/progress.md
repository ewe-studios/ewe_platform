# Progress

13 December 2026

## Active unit

Implement the approved [Task 02](tasks/02-integrate-sandbox-import/task.md) on `feature/sandbox-diskimage-integration`.
The owner approved revision `6a835841f268de7a876a30ca029164f596a55f27` on 13 December 2026.
Map importer routes, archive compatibility, cache keys, and publication before source changes.

## Done

- Merged [the overlay copy repair](https://github.com/ewe-studios/ewe_platform/pull/2142).
- Ran the overlay and prototype test suites on macOS, Linux, and Windows.
- Booted the generated images under Firecracker and libkrun.
- Verified all 143 files and matched the exact-capacity disk digest across hosts.
- Ran three paired exact-capacity comparisons on the Mac.
- Ran three paired exact-capacity comparisons on Linux with the staged Firecracker repair.
- Merged the [prototype](https://github.com/ewe-studios/ewe_platform/pull/2143).
- Recorded the production integration scope and verification checks.
- Rechecked the fixtures and current importer at master revision `00b57f359`.
- Verified matching Linux, macOS, and Windows disks from the fixed comparison archive.
- Booted a newly composed Arm64 disk with native Apple Silicon libkrun.

## Next

Complete the route map, then connect supported archive streams to the existing store entry point.

## Known gaps

The host builder rejects unknown extensions and sparse archive records.
The guest extractor keeps the security capability attribute and ignores other extended attributes.
The host builder drops fractional modification time. Resolve each format difference before changing the default.
[Issue 2135](https://github.com/ewe-studios/ewe_platform/issues/2135)

## Last check report

See [native prototype results and the production baseline](verification.md).
