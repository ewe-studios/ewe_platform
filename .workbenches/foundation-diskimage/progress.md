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
- Verified native Linux file capabilities, other supported extended attributes, fractional modification times, and sparse files on Apple Silicon.
- Passed 13 crate acceptance tests. Independent filesystem tools confirmed a clean image and exact binary attribute values.

## Next

Complete the importer route and its compatibility checks.
Run native Linux and Windows checks and real guest boots on the integrated candidate.

## Known gaps

The builder rejects unknown archive extensions and extended attributes that exceed one filesystem attribute block.
The block is 4,096 bytes and also holds attribute headers, names, and padding.
The existing guest extractor keeps the security capability attribute and ignores other extended attributes.
The production import and compatibility checks remain open.
[Issue 2135](https://github.com/ewe-studios/ewe_platform/issues/2135)

## Last check report

See [native prototype results and the production baseline](verification.md).
