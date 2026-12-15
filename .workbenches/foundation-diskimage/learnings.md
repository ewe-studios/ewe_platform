# Learnings

## Index

- [Bounded overlay copy](#bounded-overlay-copy)
- [Native archive metadata](#native-archive-metadata)
- [Production importer integration](#production-importer-integration)
- [Keep cache tests small](#keep-cache-tests-small)

## Bounded overlay copy

The original [copy operation](https://github.com/ewe-studios/ewe_platform/blob/8f560ea09/backends/foundation_nativeapis/src/shared/vfs/overlay_fs.rs#L135-L149) reads a complete file before it writes the change.
One large file can exhaust memory. This observation does not establish a measured crash.
Check the storage backend as well as the overlay. A bounded caller cannot prove bounded storage use by itself.

## Archive overlay metadata

The archive overlay stores byte names and numeric Linux metadata before it writes extents.
It preserves case, hard links, and device numbers without using the host pathname rules.
Separate deletion processing makes an opaque directory independent of the position of its marker.

## Image and boot parity

Identical fixed-capacity input produces the same disk digest on macOS, Linux, and Windows.
Firecracker boots the native Linux and Windows results.
A read-only libkrun guest needs the working directory in its input image.

## Comparison boundaries

The Mac result measures validation, hashing, and publication on both paths.
The native builder writes a second copy of file data in its anonymous payload file.
The repaired Firecracker path needs more than 150 seconds to import the fixture on Linux.
Measure the Linux filesystem check after the timed import. The host builder checks its image before publication.
The [verification record](verification.md) identifies the staging build, timing limits, and memory measurements.

## Production format review

The guest extractor preserves the security capability attribute and ignores other extended attribute records.
It rejects old GNU sparse headers.
The original prototype rejected sparse archives and discarded fractional modification time.
Add explicit format checks before making the host builder the default.

## Production importer approval

The owner approved Task 02 revision `6a835841f268de7a876a30ca029164f596a55f27` on 13 December 2026.
The production route must preserve the current store, cache, cancellation, and verification boundaries.
The next check maps source formats and cache keys before source changes.

## Native archive metadata

An extended attribute stores a named byte value on a file.
Linux stores file privileges in the `security.capability` attribute.
The tape archive (tar) extension declares the length of each record.
Read each record by that length because a binary value can contain a line break or a zero byte.
Apply these values only to the image.

A sparse file stores data ranges and leaves holes that read as zeros.
Validate the ordered ranges and charge the logical size against the expansion limit before writing blocks.
A hard link uses the target inode, so both names retain the same attributes, times, and ranges.

The fourth extended filesystem (ext4) uses one 4,096-byte attribute block per inode in this writer.
Attribute headers, names, and padding occupy part of that block.
The builder returns an unsupported data error when a file's attributes do not fit.
Unknown archive encodings also return an unsupported data error.

## Production importer integration

Tar, gzip, Docker, and registry layers can feed the native disk builder as ordered streams.
Docker export needs a private bounded spool because its response stream must finish before the builder reads the archive.
The spool and builder output must stay private until independent verification succeeds.

The ext4 reader returns `.` and `..` entries during directory traversal.
Skip those entries or traversal follows parent paths until the path limit fails.
Read every regular file in bounded chunks so nested extents receive independent checks.

The released ext4-view 1.0.0 reader treated the base time word as an unsigned number.
The base word holds signed seconds. The extra word adds two epoch bits and stores the nanoseconds.
The workspace patch reads signed seconds before it adds the epoch. Invalid nanoseconds still fail verification.
The importer continues to inspect the entire tree before publication.
See [issue 2218](https://github.com/ewe-studios/ewe_platform/issues/2218).

## Keep cache tests small

The registry retention checks need small images because they test cache eviction, not capacity.
The default image size is 4,096 MiB, so two default imports build eight GiB of disks.
Use an explicit test capacity while keeping the blob retention assertions unchanged.
See [issue 2228](https://github.com/ewe-studios/ewe_platform/issues/2228).

## Keep image building async

The sandbox importer previously drove the disk builder future with `futures::executor::block_on` inside a background job.
The disk builder already sends its blocking filesystem preparation to `blocking::unblock`.
Await its future through the import cancellation race instead of adding a second executor boundary.
The cancellation race sets the builder token and waits for staged cleanup before it returns.
The boundary test catches the synchronous drive, and the stalled-body test confirms import cancellation still cleans up.
See [issue 2260](https://github.com/ewe-studios/ewe_platform/issues/2260).

Linux-only release staging must be compiled on Linux.
macOS importer tests do not compile that conditional route.
The release path previously called a removed reader helper.
Open each cached layer through the native file system, enforce the archive limit, and decode gzip layers.
The Linux importer suite caught a moved-path error in the first repair attempt.
The corrected route passes the focused Linux importer suite.
See [issue 2234](https://github.com/ewe-studios/ewe_platform/issues/2234).

The 143 MiB fixture `archive-143.tar` contains payload blocks, not a Linux root file system.
It is suitable for file-tree parity checks but cannot boot commands such as `/bin/cat`.
Use `alpine-arm64.tar` for the Apple Silicon guest proof.
Its imported image passes independent verification, boots with libkrun, and prints Alpine `3.22.8`.
Remove the tagged image after the proof to keep the private test state small.

## Keep portable build exports inside the selected context

The file provider resolves relative paths from its working root.
The output lock and exported files must use the build context path.
Anchor `builds` to the context so relative and absolute contexts stay together.
The CLI regression runs both forms with a provider rooted outside the context.

## Configure the cached receipt read bound

The receipt limit bounds reading, not receipt creation.
Read at most one byte beyond the configured maximum to detect an oversized receipt.
Use saturating addition after checked conversion so the read bound cannot overflow.
An oversized receipt triggers a full disk verification.

## Compare the fixed image across operating systems

Candidate `1217d48b6` produces the same fixed-capacity image on Apple Silicon, Linux, and Windows.
The 143-file archive produces a 268,435,456-byte disk with digest
`5875cab984d20ff9c847a6f2ed95b6d5332e4ac38d01481d3aa70e1768468eac` on all three hosts.
Linux `e2fsck` and the payload checker independently accept the Linux and Windows outputs.
The Windows host uses the native ext4 reader because it has no `e2fsck` tool.

The production Mac import path publishes the archive through `image import` and verifies it in 44.50 seconds.
A second import finds the stored image in 14.32 seconds.
This confirms the command path and its cache hit on the candidate.
The same candidate boots Alpine 3.22.8 on both Mac and Linux.
The source-built pre-Task 02 guest baseline includes the #1637 readiness repair and completes three imports.
Its three runs take 99.527, 31.402, and 142.439 seconds with the unchanged five-second unpack call limit.
Each output passes filesystem and payload checks.
The older comparison binary fails three current runs but has unknown source provenance and earlier successful runs.
Do not attribute that variable result to the repaired source or use it as the fixed baseline.
The native builder comparison completes three runs.

## Public reader and image-builder packages for #2288

A local Cargo patch is not included when Cargo packages a dependent crate.
The sandbox package needs the timestamp fix as a normal registry dependency.
Publish a separately named fork and keep its Rust library name `ext4_view`.
Include the upstream source revision, package digest, license files, and timestamp change in the published archive.
The disk builder also needs a public 0.0.1 package because Cargo resolves optional dependencies in packaged features.
The package consumer must resolve both registry dependencies without the workspace patch.

The upstream superblock fixture uses Git Large File Storage (Git LFS).
A direct source download can return a short pointer file instead of the 1024-byte fixture.
Check its declared object hash before packaging and tests.
The signed timestamp reader passes the negative fractional timestamp `-1.5` through a built image.

## Verify the published packages on 15 December 2026

The focused boundary test must use `--test mod boundary::blocking_only_at_boundaries -- --exact`.
The exact master run passes one test, and the master Sandbox E2E run also passes.
These results complete the #2260 master acceptance.

A clean external Cargo project can compile both published disk crates without the workspace patch.
This proves registry resolution and crate compilation for `foundation_diskimage` 0.0.1 and `foundation_ext4_view` 1.0.1.
The exact-master packaged sandbox check also passes with the `images` feature after the Cargo cache is warm.
This verifies the packaged crate against the published dependencies.
Issue #2288 closes after this check and the signed timestamp regressions pass.

The Windows comparison records a completed same-candidate proof on `1217d48b6`.
Earlier progress lines that say the comparison remains open are stale.
The proof does not include a separate Windows run on the later `ff0e58a2` master revision.

## Linux Task 02 measurements on 15 December 2026

The pre-Task 02 operator completes the 143-file import on Dark Tower with the existing five-second call limit.
Fresh-store guest runs pass independent filesystem checks and all 143 payload digests.
The instrumented runs record peak memory, physical temporary allocation, and device writes.
The matched native-builder runs produce the same digest on each run and match the cross-platform output.
The comparison shows that the native path is faster and uses less temporary allocation on this fixture.
Guest-path elapsed time varies widely between runs; report each run and the median.

Linux cgroup version 2 rejects a process placed into a cgroup after subtree controllers are enabled there.
Use an empty parent cgroup for controller activation and a child cgroup for the measured process.
Fail the measurement if the process cannot enter the child cgroup.
