# Progress

14 December 2026

## Active unit

Continue the approved [Task 02](tasks/02-integrate-sandbox-import/task.md).
The owner approved revision `6a835841f268de7a876a30ca029164f596a55f27` on 13 December 2026.
The importer integration landed in merged pull request [#2240](https://github.com/ewe-studios/ewe_platform/pull/2240).
Release and safety follow-ups landed in merged pull requests #2291 and #2321.

## Master verification on 15 December 2026

The exact master revision is [`ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868`](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
The focused boundary test passes: one test passed and 107 tests were filtered.
The `Sandbox E2E` workflow also passed on this exact revision in [run 49325908318](https://github.com/ewe-studios/ewe_platform/actions/runs/49325908318).
Issue [#2260](https://github.com/ewe-studios/ewe_platform/issues/2260) is closed after these master checks.

The published crates `foundation_diskimage` 0.0.1 and `foundation_ext4_view` 1.0.1 are available.
A clean temporary consumer compiled both crates from the registry with locked, offline Cargo commands.
The consumer used no workspace patch and its temporary files were removed.
The exact master package check later passed with the assigned offline Cargo storage.
`cargo +nightly-2026-09-20 package --locked --offline -p foundation_sandbox --features images`
verified the packaged crate with 453 files and the published disk dependencies.
A clean registry consumer also compiled `foundation_diskimage` 0.0.1 and
`foundation_ext4_view` 1.0.1 without a workspace patch.
The disk acceptance suite includes the signed fractional timestamp case.
Issue [#2288](https://github.com/ewe-studios/ewe_platform/issues/2288) is closed after these checks.

The detailed Windows disk comparison below completes on candidate `1217d48b6`.
It validates Linux, Mac, and Windows outputs on one source revision.
It does not record a separate Windows run on master `ff0e58a2`.
The Linux guest baseline now includes cgroup memory, temporary storage and write-byte measurements.
The matched native-builder runs pass the same filesystem and payload checks.

### Public disk dependencies for #2288

The owner approved publication of `foundation_diskimage` 0.0.1 and the signed timestamp reader on 14 December 2026.
The clean source starts at consolidated candidate `67aca7e2a`.
The reader package is `foundation_ext4_view` 1.0.1 and keeps the Rust library name `ext4_view`.
The published archives include their manifests, provenance, licenses, and locked consumer pins.
The reader passes 58 tests and 2 documentation tests.
The disk builder passes 13 acceptance tests, including the pre-epoch fractional timestamp case.
The reader archive includes 50 files and passes package verification and the publication dry run.
Both versions resolve from crates.io in a clean consumer with locked, offline Cargo commands.
The exact master sandbox package check passes with the `images` feature.
Issue [#2288](https://github.com/ewe-studios/ewe_platform/issues/2288) is closed after those checks.

## Importer async boundary repair

On 14 December 2026, branch `fix/2260-importer-async` starts from master revision `c090346bc`.
The importer now awaits the disk builder through its existing cancellation race.
The boundary check passes 1 test, the importer suite passes 15 tests, and the registry suite passes 7 tests on this candidate.
The importer tests include stalled Docker cancellation and cleanup.
The Windows output comparison later passes on candidate `1217d48b6`; see the cross-platform section below.
The blocking-drive regression is fixed, and [issue 2260](https://github.com/ewe-studios/ewe_platform/issues/2260) is closed after master verification.

## Master verification for issues 2218, 2228, and 2234

At [master revision `c090346bc`](https://github.com/ewe-studios/ewe_platform/commit/c090346bcc07ddcfc483bcea092292d3f8973edc), the importer suite passes 15 tests in 48.91 seconds on Apple Silicon.
The registry suite passes 7 tests in 57.67 seconds on the same revision, including both blob-retention checks.
The 15 importer tests also pass on Dark Tower Linux at [candidate `1217d48b6`](https://github.com/ewe-studios/ewe_platform/commit/1217d48b6714d902bd32c51136b4e08a6e03a02d).
The candidate differs from master only in the async builder wait at `build_and_commit`.
The Linux-only `stage_release_python` route is unchanged from master.
The Linux importer suite and explicit Linux compile check pass.
The compile log is `/home/darkvoid/EweStore/workspace-tests/task02-2260-1217d48/linux-check.log`.
Issues [2218](https://github.com/ewe-studios/ewe_platform/issues/2218), [2228](https://github.com/ewe-studios/ewe_platform/issues/2228), and [2234](https://github.com/ewe-studios/ewe_platform/issues/2234) are verified on master.
Three Windows guests were active during this earlier check and were left untouched.
The later cross-platform section records the Windows output comparison on candidate `1217d48b6`.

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
- Routed tar, gzip, Docker, and registry imports through the native builder. The host route keeps store keys and staged publication.
- Added bounded Docker export spooling and source limits. Cancellation tests cover a stalled response and cleanup.
- Added a bounded independent ext4 traversal. It reads nested file extents before publication and reports unsupported timestamps as typed verification errors.
- Passed 14 focused importer tests, the registry import and fault-matrix tests, and the sandbox image feature check on macOS.
- Passed all seven registry tests after the two blob-retention cases switched to explicit 16 MiB images.
- Restored the bounded cached-layer reader and gzip decoder in the Linux release Python staging route.
- Passed 14 focused importer tests on Apple Silicon and 14 on native Linux.
- Pushed the Linux route fix in `cb0da4755bc25e79af480080128dcc9af4ca0f6d`.
- Kept issues [2228](https://github.com/ewe-studios/ewe_platform/issues/2228) and [2234](https://github.com/ewe-studios/ewe_platform/issues/2234) open until the consolidated change reaches master.
- Imported and verified the Alpine root file system on Apple Silicon macOS from candidate `dec946bd0`.
- Booted the imported image with libkrun. The guest printed Alpine version `3.22.8`.
- Removed the test image from the private state directory after the boot.
- Updated the sandbox image guide for host import and independent verification.
- Patched the independent reader to decode signed seconds and keep its nanosecond check.
- Passed 15 native importer tests on both Apple Silicon and Dark Tower with the timestamp patch.
- Passed all 15 importer tests on Apple Silicon and Dark Tower with exact timestamp values and malformed nanoseconds.
- Passed all 14 focused importer tests on Apple Silicon and native Linux after restoring the Linux release layer reader.
- Passed all seven registry tests on Apple Silicon after adding the timestamp patch.
- Imported and independently verified the 256 MiB Alpine disk on Dark Tower. `e2fsck` passed five checks, and `debugfs` confirmed Alpine 3.22.8.
- Booted the disk with Firecracker 1.18.0. The guest printed Alpine 3.22.8 and exited in three seconds. The temporary state was removed.
- Verified [issue 2218](https://github.com/ewe-studios/ewe_platform/issues/2218) at master revision `c090346bc`.
- Verified [issue 2234](https://github.com/ewe-studios/ewe_platform/issues/2234) with the Linux importer suite at candidate `1217d48b6`.

## Next

Add staged-ext4 corruption coverage if the verifier test seam is approved.

## Known gaps

The production native import route is integrated and passes the master Sandbox E2E run.
The builder rejects unknown archive extensions and extended attributes above one 4,096-byte filesystem block.
The existing guest extractor keeps the security capability attribute and ignores other extended attributes.
[Issue 2135](https://github.com/ewe-studios/ewe_platform/issues/2135)

The registry cache retention tests previously selected 4,096 MiB images for each import.
They now select 16 MiB images and retain the same blob assertions.
[Issue 2228](https://github.com/ewe-studios/ewe_platform/issues/2228)

## Last check report

See [native prototype results and the production baseline](verification.md).

## CLI export path repair on 14 December 2026

The `image build` command now writes portable guest files under the selected context.
Its regression test passes with both relative and absolute context paths.
Both command runs use a file provider rooted at a different working directory.
The user guide and index link to the regression and describe the output location.
Issue [#2168](https://github.com/ewe-studios/ewe_platform/issues/2168) awaits master verification.

## Verification receipt limit on 14 December 2026

`ImageLimits` now configures the cached receipt read limit with a 2,048-byte default.
The focused receipt test passes one case, and the image store suite passes 11 cases.
Issue [#2198](https://github.com/ewe-studios/ewe_platform/issues/2198) awaits master verification.

## Windows disk comparison on candidate 1217d48b6

On 14 December 2026, the assigned Windows Server 2022 guest passed all 13 `foundation_diskimage` acceptance tests.
The Windows, Linux, and Mac fixed-capacity outputs are 268,435,456 bytes.
All three outputs have SHA-256 digest `5875cab984d20ff9c847a6f2ed95b6d5332e4ac38d01481d3aa70e1768468eac`.
Linux `e2fsck` and the independent payload checker accepted the Linux and Windows outputs.
They matched all 143 archive files and metadata.
The Windows run also checked automatic sizing and a layered boot image.

The Mac importer used the production `image import` command.
Its first 143-file import took 44.50 seconds and used 20.8 MiB maximum resident memory.
The repeat import hit the image store and took 14.32 seconds.
The image list and verify commands passed.

The same candidate booted Alpine 3.22.8 through libkrun on the Mac and Firecracker on Linux.
The fixed-source baseline at `00b57f359` completes three guest imports in 99.527, 31.402, and 142.439 seconds.
The source contains the #1637 readiness repair and uses the unchanged five-second `unpack_chunk` call limit.
All three images pass the independent filesystem and payload checks.
The historical operator binary fails three current attempts, but its source revision is unknown and the same binary has earlier successful runs.
Those failures do not establish a new issue or show a failure in the repaired source.
The native image builder comparison completed three runs on the Mac.
The exact timings and command receipts are in [verification.md](verification.md).

The exact source, commands, output paths, and results are in [verification.md](verification.md).
The user steps are in the [image import guide](../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md)
and [disk boot guide](../../backends/foundation_sandbox/docs/guides/local/how-to-boot-a-composed-disk.md).
The user workflow proofs now pass on the same candidate.
The Linux comparison now records three guest-baseline and three native-builder runs with memory, storage, and write-byte metrics.
