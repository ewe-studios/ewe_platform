# Native prototype results

## Terms

The fourth extended filesystem (ext4) holds the guest file tree.
A mebibyte (MiB) is 1,048,576 bytes. A kibibyte (KiB) is 1,024 bytes.
Resident set size (RSS) is the process memory in physical memory.
Secure Hash Algorithm 256-bit (SHA-256) gives the disk and file digests.

## Source and input

The image tests run on prototype revision `da302b7d76d739e05794385fd2a8f707b78b5c57`.
The copy repair is revision `9c5a11ed033433b55c74634cab75f01bd4d8b629`.
See [the copy repair](https://github.com/ewe-studios/ewe_platform/pull/2142).

The comparison archive contains 143 files, 150,026,240 archive bytes, and 149,946,368 payload bytes.
Its SHA-256 is `7548bbdd3d2760890416eb4e0d8d3b0e339656424628ae2a9d975c56158e996d`.
The explicit disks contain 268,435,456 bytes.
All three hosts produce SHA-256 `5875cab984d20ff9c847a6f2ed95b6d5332e4ac38d01481d3aa70e1768468eac`.

## Correctness and boots

| Host | Native image tests | Overlay tests | Observation |
| --- | --- | --- | --- |
| Apple M5 macOS | 10 passed | 98 passed | Native filesystem check and all 143 file contents, modes and ownership values match. |
| AMD64 Linux | 10 passed | 98 passed | Linux filesystem check passes. The reader verifies the Linux and Windows disks. |
| AMD64 Windows Server 2022 | 10 passed | 99 passed | The fixed and automatic disk digests match Linux. The Windows-only positional input/output case passes. |

Apple Silicon libkrun boots the composed Arm64 disk in 1.41 seconds, including the guest command and stop.
It reports Alpine 3.22.8, `aarch64`, and the expected payload metadata and digest.
AMD64 Firecracker 1.18.0 boots the Linux and Windows outputs in 0.869 and 0.864 seconds.
Both report Linux 6.1.155, `x86_64`, Alpine 3.22.8, and the expected 143 files.
The Firecracker boot does not change either disk's digest.

The first file has owner and group `0:0`, mode `644`, and 1,048,576 bytes.
Its SHA-256 is `0d8e8aaf6691eb643a9f9348b7a9bfcafe6595d5965e2cee1fa71acf01cbce44`.

The automated cases compare layered files, opaque directories, case, and byte names.
They check numeric ownership, mode, modification time, hard links, symbolic links, and device numbers.
They also check path rejection, cancellation, truncated input, capacity, and publication.

## Exact 256 MiB comparison

Each row gives three sequential runs with a fresh local destination.
The builder validates the image and hashes it before publication.
Both guest paths include hashing and the image store commit.
The Mac guest timings include the filesystem check. Linux checks the published guest disk after the timer stops.
The Windows reader verifies the image before publication. Linux runs the full filesystem and payload checks afterward.

| Host and path | Each run in seconds | Median in seconds | Peak memory for each run |
| --- | --- | --- | --- |
| Apple M5 host builder | 2.195, 2.202, 2.180 | 2.195 | 7,028,736, 7,028,736, 7,012,352 bytes |
| Apple M5 guest extraction | 19.735, 19.421, 19.715 | 19.715 | 448,741,376, 448,331,776, 448,888,832 bytes |
| AMD64 Linux host builder, release profile | 0.5202, 0.5185, 0.5182 | 0.5185 | 3,548, 3,688, 3,560 KiB |
| AMD64 Linux guest extraction, staged Firecracker fix | 191.7180, 202.3240, 226.3451 | 202.3240 | 233,896, 231,504, 227,388 KiB |
| AMD64 Windows host builder, test profile | 5.3386, 5.3166, 5.1554 | 5.3166 | 5,328, 5,324, 5,084 KiB working set |

The Mac uses native `e2fsck` 1.47.4 for both paths.
Its guest operator binary has SHA-256 `481daa5339eb7edc55ce2673ae07babcfda9c864ae83fe4f94fa95f1e6fbc8e2`.
The Mac builder uses the workspace test profile. Linux uses an optimized builder.
Linux process accounting gives the largest resident set size for a reaped process.
The guest boot proof uses separate runs.

The Mac allocates 150,044,672 bytes for each temporary builder disk.
Its anonymous payload file stores 149,946,368 bytes. The sampled paths exclude that file.
The guest temporary disks allocate 170,377,216, 171,175,936, and 170,377,216 bytes.
The Mac process accounting returns zero output blocks in these runs.
Separate host process samples record 300,023,808 bytes written in each of three builder runs.
One profiled guest extraction completes and records at least 149,614,592 bytes written.
Two profiled guest extractions reach the call deadline during upload and have no complete write measurement.

The Linux builder reports 299,986,944 bytes written and 299,986,944 bytes of peak physical temporary allocation on all three runs.
The Windows builder reports 299,977,882 bytes written on each run.
Its visible scratch file reaches 268,435,456 logical bytes. The unnamed payload file is outside that sample.

The earlier staged operator stops before unpack because the jail identity cannot write the blank disk.
The repaired staging build completes all three Linux guest runs. [Issue 2135](https://github.com/ewe-studios/ewe_platform/issues/2135)

| Linux guest measure | First run | Second run | Third run |
| --- | ---: | ---: | ---: |
| Filesystem bytes written | 370,601,984 | 370,647,040 | 370,675,712 |
| Peak combined image and jail allocation, in bytes | 373,448,704 | 374,497,280 | 374,497,280 |
| Peak control-group memory, in bytes | 625,647,616 | 623,669,248 | 619,876,352 |

The whole control group includes the operator, guest monitor, and charged file cache.
The consistency checker passes all three published disks. The reader verifies all 143 payload files on each disk.
The operator uses the fix files from `81e28c2f9`, which the integration branch includes at `7e966fa08`.
The executable SHA-256 is `8685825f9461c071e8341d861c6ea22c8fdcf54c94633ba668421fd4d16089e1`.
The complete source revision of the staging build is unavailable.
An early 150-second test limit stops a separate run at 137,363,456 bytes of input progress.
The table includes only complete runs with the repaired staging build.

## Automatic sizing and file distribution

The exact archive produces a 159,383,552-byte disk and 9,342,976 free bytes with automatic sizing.
The prototype compares that sizing in its own run. It does not mix it with the exact capacity timings.
The Linux run takes 0.689 seconds and peaks at 3,644 KiB.

The Linux builder processes one 143 MiB file in 0.520 seconds at 3,508 KiB RSS.
It processes 9,152 files of 16 KiB each in 0.590 seconds at 6,000 KiB RSS.
The Mac peaks at 6,963,200 resident bytes for one file and 7,045,120 resident bytes for 9,152 files.
The payload buffer stays at 32 KiB.

## Overlay copy repair

The old implementation requests the entire 34-byte fixture when the base file sets a seven-byte limit.
The new tests check short reads, preserve the mode, and verify visibility and cleanup after a failed or cancelled copy.

| Host | Baseline peak | Repair peak | Sample |
| --- | --- | --- | --- |
| Apple M5 macOS | 155,074,560 bytes | 5,111,808 bytes | One 143 MiB copy per revision. |
| AMD64 Linux | 152,804 KiB | 6,552 KiB | Median of three copies per revision. |
| AMD64 Windows | 152,888 KiB | 6,568 KiB | Median of three peak working sets per revision. |

These tests use a native base and a directory-backed writable layer.
See [backend buffering](https://github.com/ewe-studios/ewe_platform/issues/2141) for the BlobDelta follow-up.

## Prototype boundary

The crate accepts regular and gzip-compressed archives and reports unsupported metadata.
Extended attributes, archive sparse-file formats, and global archive extensions remain outside the prototype.
The image uses extents and has no journal. Unknown archive extensions fail before publication.
It accepts byte paths and Linux device records through its archive overlay.
The generic virtual filesystem interface uses Unicode strings and does not represent device records.
The sandbox importer continues to use the guest path.

The local continuous integration plan selects `foundation_diskimage` for the topic change.
Run [the native image check](stories/01-build-image/checks/01-native-image/check.md) to repeat the tests.
See the [Linux ext4 format](https://www.kernel.org/doc/html/latest/filesystems/ext4/) and
[the independent reader](https://docs.rs/ext4-view/1.0.0/ext4_view/) for the two implementations.

## Production integration baseline

Tests use master revision `00b57f3599967652d68168891b371de8c5caaea6` before Task 02 implementation.
Dark Tower verifies the archive digest and the 150,026,240-byte size.
The three fixtures contain 143 files, one file, and 9,152 files.
Each fixture contains 149,946,368 payload bytes.

| Native host | Checks | Result |
| --- | --- | --- |
| AMD64 Arch Linux | Image builder acceptance | 10 pass |
| AMD64 Arch Linux | Image and importer tests, excluding end-to-end tests | 80 pass |
| AMD64 Arch Linux | Sandboxfile tests | 31 pass |
| AMD64 Windows Server 2022 | Image builder acceptance | 10 pass |
| Apple Silicon macOS | Image builder acceptance | 10 pass |

All three hosts produce byte-identical 256 MiB disks from the fixed archive.
Linux checks all five filesystem stages and all 143 file digests and metadata values on both AMD64 disks.
The macOS tools perform the same filesystem and payload checks on the native output.
The builder records 7.387 seconds on Linux, 5.112 seconds on Windows, and 6.184 seconds on macOS.
Each builder uses the workspace test profile. The Mac process peaks at 7,028,736 resident bytes.
These are single fixture checks. Use the comparison above for paired measurements.

The Mac also composes a fresh boot disk with the Arm64 Alpine base, payload, and workspace layers.
The signed staged macOS operator starts and stops that disk with libkrun in 3.31 seconds.
The guest reports `aarch64`, Alpine 3.22.8, and 143 payload files.
It reads the expected first file digest, owner, group, and mode.
The read-only boot keeps the disk digest unchanged.

Dark Tower keeps the logs in the assigned lane at `integration-baseline-00b57f359`.
[Repeat the image check](stories/01-build-image/checks/01-native-image/check.md) · [Sandbox image guide](../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md)

## Task 02 native archive metadata check

On Apple Silicon macOS, all 13 crate acceptance tests pass with the pinned Rust nightly.
The fixture checks binary Linux file capabilities and user attributes through a second hard link.
It also checks binary Portable Operating System Interface (POSIX) access control lists and nanosecond modification times.
Three older sparse map forms and the GNU version 1.0 sparse format preserve data and holes.
Malformed metadata and limit failures preserve the previous disk.

Independent tools from `e2fsprogs` 1.47.4 confirm a clean fourth extended filesystem (ext4) image.
The tools read binary capability and user attribute values from the image and match them to the input bytes.
The tests also verify that input read requests respect the configured 31-byte buffer limit.
Unknown metadata and attributes that cannot fit one 4,096-byte attribute block return an unsupported data error.

Run the following commands in the assigned Mac worktree.
Set `EWE_TEST_E2FSPROGS_DIR` to the native tools directory to run the external checks.
Use the configured Cargo home for this worktree.

```sh
cargo +nightly-2026-09-20 test --locked --offline --profile uat -p foundation_diskimage
cargo +nightly-2026-09-20 clippy --locked --offline --profile uat -p foundation_diskimage --all-targets --no-deps -- -D warnings
cargo +nightly-2026-09-20 fmt -p foundation_diskimage -- --check
```

All three commands pass.
At this earlier milestone, production import, host checks, and guest boots remained open.
Later sections record those checks.
See the [metadata acceptance tests](../../backends/foundation_diskimage/tests/acceptance/scenarios.rs).

## Task 02 importer integration checks

The focused importer tests ran on Apple Silicon macOS with the pinned Rust nightly.
They use a fake Docker Engine and do not start a guest.

| Check | Result |
| --- | --- |
| `cargo check --offline -p foundation_sandbox --features images` | Pass |
| Importer tests with `images testing` | 14 passed |
| Registry `pull_import_ok` test | Pass |
| Registry `pull_fault_matrix` test | Pass |
| `git diff --check` | Pass |

The importer tests cover cache reuse, nested file read-back, invalid archive cleanup, staged publication, cancellation during a stalled Docker response, and typed timestamp rejection.
The registry import test uses the native builder and independent ext4 read-back.
The full registry filter was stopped during its first large blob-cache fixture after five minutes of CPU-bound work.
The 16 MiB cache test replacement passes all seven registry tests in 162.42 seconds on Apple Silicon.
The native Linux importer and guest proofs are recorded below.
The later `1217d48b6` section records the Windows output comparison.

The whole workspace format check reports pre-existing differences in unrelated crates.
The changed Rust files were formatted directly with rustfmt.

## Registry cache test size check

The registry cache retention tests now use a 16 MiB image size.
The recent-blob test passes in 20.21 seconds on Apple Silicon macOS.
All seven registry tests pass in 162.42 seconds.
The retention assertions remain unchanged.
[Issue 2228](https://github.com/ewe-studios/ewe_platform/issues/2228) records the original test cost.

## Linux release-layer repair

Candidate commit `cb0da4755bc25e79af480080128dcc9af4ca0f6d` restores cached-layer reading in Linux release Python staging.
The route applies the configured archive limit and decodes gzip layers.
The Mac-focused importer suite passes 14 tests in 73.37 seconds.
The native Linux UAT importer suite passes 14 tests in 8.41 seconds after compilation.
Both runs use the `images testing` feature set and one test thread.
The Linux run uses the isolated EweStore lane and the host e2fsprogs tools.
The changed Rust file passes `rustfmt --check` and `git diff --check`.
The workspace-wide format check still reports unrelated existing differences.
Issues [2228](https://github.com/ewe-studios/ewe_platform/issues/2228) and [2234](https://github.com/ewe-studios/ewe_platform/issues/2234) remain open until integration reaches master.

The native Linux guest proof passes on candidate `eb8ee827c` and is recorded below.
The later `1217d48b6` section records the Windows output comparison.

## Apple Silicon guest import

The Apple M5 runs macOS 27.2.1 and the signed operator from candidate `dec946bd06439779aa3ac222e33338809f98efdb`.
The operator imports and independently verifies `alpine-arm64.tar`.
The libkrun guest prints Alpine version `3.22.8`. Image removal removes the temporary tag.
This proof predates the signed timestamp patch.

## Signed importer timestamps

With the timestamp patch, the 15 focused importer tests pass on Apple Silicon with the pinned nightly and locked dependencies.
The accepted modification times include a negative fraction and both sides of the 2038 boundary.
An invalid archive timestamp returns a typed error before publication.
The independent reader still verifies the complete file tree.

The native `debugfs` tool checks the exact on-disk timestamp words on each published image.
It adds an invalid nanosecond value to a private copy, which the reader rejects.
No emulator or Docker Engine is necessary for this check.
The focused suite also passes all 15 tests on Dark Tower Linux in 9.23 seconds.
Both hosts run the external filesystem checks.
[Issue 2218](https://github.com/ewe-studios/ewe_platform/issues/2218)

## Native Linux guest import

Dark Tower runs the 7.2.3-arch1-3 Linux kernel on Arch Linux x86_64.
The importer and Firecracker checks use candidate `eb8ee827c1680058fd42948cee90924c8d9681a8`.
The isolated EweStore lane imports `alpine-amd64-base.tar` with a 256 MiB capacity.
Its SHA-256 digest is `8f31d09c90eae5e60fa8d6f193c919a9007b3a9d51e4d1341ef623f7a4aa2a7a`.
The image store records key `bc7b4a612e3ccac8b6ac7b9dbb1a215e`.
The independent image verifier accepts the published image.
`e2fsck` 1.47.4 passes all five filesystem checks.
It reports 534 of 544 files and 2,232 of 65,536 blocks.
`debugfs` reads `/etc/alpine-release` as `3.22.8`.
Firecracker 1.18.0 boots the image through the kernel-based virtual machine (KVM).
The guest prints `3.22.8` and exits in three seconds.
The image tag, temporary jail, and control group are removed after the boot.
No Docker service was used.
Evidence is in `/home/darkvoid/EweStore/workspace-tests/task02-accept-dec946bd0/evidence/`.
The active Windows guests were left untouched during this run.
The later `1217d48b6` section records the Windows output comparison.

## Importer boundary repair candidate

The `fix/2260-importer-async` candidate starts from master `c090346bc`.
The importer awaits `foundation_diskimage::build` through the existing cancellation race.
The disk builder uses `blocking::unblock` for filesystem work.
The `boundary::blocking_only_at_boundaries` test passes 1 test on the candidate.
The focused importer suite passes 15 tests, including stalled-body cancellation and cleanup.
The focused registry suite passes 7 tests, including both blob-retention cases.
These results cover the timestamp reader and registry cache fixes present at the candidate base.
The Linux-only release layer check passes on the Linux lane described above.
The later `1217d48b6` section records the Windows output comparison.
See [issue 2260](https://github.com/ewe-studios/ewe_platform/issues/2260).

## Master checks for issues 2218, 2228, and 2234

Master revision [`c090346bcc07ddcfc483bcea092292d3f8973edc`](https://github.com/ewe-studios/ewe_platform/commit/c090346bcc07ddcfc483bcea092292d3f8973edc) passes the focused importer suite on Apple Silicon.
The run passes 15 tests in 48.91 seconds, including signed times, epoch-extended times, invalid timestamp rejection, and stalled-source cancellation.
The registry suite passes 7 tests in 57.67 seconds, including recent-blob retention, old-blob removal, and unchanged retention assertions.
The same 15 importer tests pass on Dark Tower Linux at candidate [`1217d48b6714d902bd32c51136b4e08a6e03a02d`](https://github.com/ewe-studios/ewe_platform/commit/1217d48b6714d902bd32c51136b4e08a6e03a02d) in 8.41 seconds.
The candidate changes only the asynchronous wait inside `build_and_commit`.
The Linux release layer method and its cached-blob reader are unchanged from master.
The explicit Linux compile check passes in 41.87 seconds.
The Linux test and compile logs are in `/home/darkvoid/EweStore/workspace-tests/task02-2260-1217d48/`.
Three Windows guests were active on Dark Tower during this check. They were left running.
The later `1217d48b6` section records the Windows output comparison.

## Same-candidate cross-platform disk proof on 1217d48b6

The source revision is [`1217d48b6714d902bd32c51136b4e08a6e03a02d`](https://github.com/ewe-studios/ewe_platform/commit/1217d48b6714d902bd32c51136b4e08a6e03a02d).
The Linux source archive has SHA-256 `f0c084a96e939517475172c08e36e5eea8ab7e113c468319f55172b51a863df5`.
Mac, Linux, and Windows each pass all 13 `foundation_diskimage` tests with locked dependencies.
The Windows test command is `cargo +nightly-2026-09-20 test --locked --profile uat -p foundation_diskimage`.
The Linux and Mac test logs are in their assigned task lanes described below.

Each host built the 143-file fixture as a fixed 256 MiB image.
All three images are 268,435,456 bytes and have SHA-256 `5875cab984d20ff9c847a6f2ed95b6d5332e4ac38d01481d3aa70e1768468eac`.
Linux `e2fsck -f -n` and `verify_payload.py` accept the Mac and Windows images.
The checks match all 143 files and their metadata.
Windows also checks automatic sizing and a layered boot image.
Its three fixed-capacity runs take 5.192, 5.143, and 5.199 seconds.
Each run writes 299,977,882 bytes at the process I/O counter.
The measured process peaks are 4,824, 4,572, and 4,556 KiB.

The production Mac command `ewe_sandbox image import tar:./archive-143.tar --size-mib 256 --tag diskimage-proof` publishes the image.
`image list` and `image verify diskimage-proof` pass.
The first import takes 44.50 seconds with 20.8 MiB maximum resident memory.
The repeat import finds the stored image in 14.32 seconds.
The recorded image architecture is `aarch64` and its source digest is `7548bbdd3d2760890416eb4e0d8d3b0e339656424628ae2a9d975c56158e996d`.

The production CLI imports and verifies the Alpine guest image in isolated stores on both hosts.
Mac libkrun boots it with `/bin/cat /etc/alpine-release` and prints `3.22.8`.
Dark Tower Firecracker runs the same command and prints `3.22.8`.
The Mac boot log is `.tmp/task02-mac-1217d48/guest-boot.log` in the assigned worktree.
The Linux boot log is `/home/darkvoid/EweStore/workspace-tests/task02-2260-1217d48/firecracker-1217d48/firecracker-boot.log`.
Both use network-disabled, read-only guest execution.

## Exact-master boundary and published package checks on 15 December 2026

The exact master revision is [`ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868`](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
The boundary test command is:

```sh
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation-diskimage/cache cargo +nightly-2026-09-20 test --locked --offline --profile uat -p foundation_sandbox --test mod boundary::blocking_only_at_boundaries -- --exact
```

The command passes one test and filters 107 tests.
The compile takes 14 minutes and 32 seconds.
The `Sandbox E2E` workflow also passes on this exact revision in [run 49325908318](https://github.com/ewe-studios/ewe_platform/actions/runs/49325908318).
Issue [#2260](https://github.com/ewe-studios/ewe_platform/issues/2260) closes after these master checks.

An isolated temporary consumer resolves and compiles `foundation_diskimage` 0.0.1 and `foundation_ext4_view` 1.0.1 from crates.io.
The consumer uses no workspace patch and runs locked, offline with this worktree's Cargo home.
The temporary manifest uses these exact package constraints:

```toml
[dependencies]
foundation_diskimage = "=0.0.1"
ext4-view = { package = "foundation_ext4_view", version = "=1.0.1", features = ["std"] }
```

The consumer's main function names `foundation_diskimage::BuildError` and `ext4_view::Ext4`.
Offline lock generation selects 59 packages.
`cargo check --locked --offline` compiles the two published crates in 1 minute and 8 seconds.
The temporary project and its target directory are removed.

The packaged image-feature check passes with this command:

```sh
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation-diskimage/cache cargo +nightly-2026-09-20 package --locked --offline -p foundation_sandbox --features images
```

Cargo packages 453 files. The archive is 5.5 MiB, with a 1.2 MiB compressed package.
The verification build compiles the published disk crates and the packaged sandbox crate with `images`.
The command exits successfully in 1 minute and 24 seconds with the assigned offline Cargo home.
An earlier attempt stopped when MacSSD free space reached 4.3 GiB.
The later warm-cache run passed without changing the package source.
The package, published registry consumer, and signed timestamp regressions satisfy issue #2288.

## Windows evidence reconciliation

Earlier sections say that the Windows comparison remains open.
Those notes predate the completed cross-platform proof on candidate `1217d48b6`.
That proof records all 13 disk tests on Windows, matching 256 MiB images on all three hosts, Linux filesystem checks, and the Windows automatic-sizing cases.
The Windows result is complete for the same candidate as the Mac and Linux results.
No separate Windows test ran on exact master `ff0e58a2`.

The Mac native builder comparison completes three fixed-capacity runs in 5.083, 6.636, and 6.082 seconds.
Peak resident memory is 6.70, 6.74, and 6.72 MiB.
The historical guest operator SHA-256 is `481daa5339eb7edc55ce2673ae07babcfda9c864ae83fe4f94fa95f1e6fbc8e2`.
Three runs of that binary ended with `deadline_exceeded` at 14,680,064, 74,448,896, and 18,874,368 transferred bytes.
The historical record also has successful runs with this operator hash, so these outcomes do not identify a stable source cause.
The old binary's source build is not recorded.
Do not treat these runs as evidence that the fixed #1637 source fails.

The source-built baseline uses master revision `00b57f3599967652d68168891b371de8c5caaea6`.
This revision predates Task 02 and has the same post-registration readiness check as commit `451f9744b`, which fixed #1637.
The locked, offline `uat` build uses `images,cli,libkrun,libkrun-runner` and produces operator SHA-256 `2d31da81b43c81c93cabb1bdc19dedd59bb282b2aff85ef85589fb641aeea4a6`.
The temporary Mac operator is ad hoc signed with the existing hypervisor entitlement.
Three fresh guest imports complete in 99.527, 31.402, and 142.439 seconds.
Each output has 268,435,456 bytes, passes `e2fsck -f -n`, and matches all 143 files and metadata with `verify_payload.py`.
The output hashes differ because the guest path creates a new filesystem for each run.
These results confirm the fixed source baseline completes the import; they do not reproduce #1637.
The variable historical binary result remains unexplained and is not attributed to the repaired source.

The source-built guest output hashes are `5cb57eace2411e0fe3ad5504dec8324e8dce1849e59e5e1f1999489274f4a07a`, `35c72f1e9bb8a46a65dc35d6d55bdf8e12616b5845d7a3ace38c0c3a267cd6cd`, and `d5b57846508082709c57b6b19db56052209d2361709f84ceb78898413aa3dac0`.
The source archive build log and each guest output are under `.tmp/task02-fixed-baseline-00b57/` in the assigned worktree.
The `unpack_chunk` call uses the configured `rpc_timeout`, whose default is five seconds.
The baseline uses that production limit without changes.
The native builder comparison and three fixed-source guest imports pass.
The source-built guest measurements now include cgroup memory, temporary storage, and write bytes.

The assigned Dark Tower Windows outputs and logs are in `/home/darkvoid/EweStore/workspace-tests/foundation-diskimage.erRYisad/windows/task02win1217d48/`.
The matching Linux verification outputs are in `/home/darkvoid/EweStore/workspace-tests/foundation-diskimage.erRYisad/linux/task02win1217d48/`.
Linux test and boot artifacts are in `/home/darkvoid/EweStore/workspace-tests/task02-2260-1217d48/`.
Mac tests, production imports, boots, and comparisons are under `.tmp/task02-mac-1217d48/` in the assigned worktree.

These checks verify [issue 2218](https://github.com/ewe-studios/ewe_platform/issues/2218), [issue 2228](https://github.com/ewe-studios/ewe_platform/issues/2228), and [issue 2234](https://github.com/ewe-studios/ewe_platform/issues/2234) on the master code.

## Linux performance comparison on 15 December 2026

Both paths use Dark Tower, Firecracker 1.18.0, the same fresh 256 MiB stores, and the same 143-file archive.
The archive has 150,026,240 bytes and SHA-256 `7548bbdd3d2760890416eb4e0d8d3b0e339656424628ae2a9d975c56158e996d`.
The baseline operator uses source revision `00b57f3599967652d68168891b371de8c5caaea6`.
Its optimized executable has SHA-256 `016c94a46bf0fda711fc3571cadef210eb76dd6b3636d12a35ccc671089bad87`.
The matched Firecracker 1.18.0 binary has SHA-256 `b33f46cd6d88834cf6a4f8d184f08f219809c636236bffd286d233a60602a2ba`.
The native importer uses candidate `1217d48b6714d902bd32c51136b4e08a6e03a02d` and binary SHA-256 `2fe4963a9fd3cb6c0dade82a01d3aa5d78da17a6b1b7be4265aaddb8c0627c53`.
The static guest executable has SHA-256 `07ffa01f04df8f38e7ea87b5d8170beb4ecb345a7fed5a811c5edb1235b5de63`.
Its source differs from the baseline by the terminal-drain helper in `native/slave/sys.rs`.
That helper flushes terminal error output and does not change archive handling.

The table reports the three fully instrumented runs per path. Each run uses a fresh store and tag.
The elapsed interval includes import validation and publication, but excludes the independent filesystem checks.
The temporary allocation measures block allocation in the work and temporary directories.
Control-group write bytes include filesystem data and metadata writes reported for device `8:16`.

| Path and source | Elapsed seconds | Median | Peak control-group memory bytes | Peak temporary logical / allocated bytes | Device bytes written |
|---|---|---:|---:|---:|---:|
| Guest baseline `00b57f359`, runs 4–6 | 226.857, 84.603, 225.723 | 225.723 | 474,562,560; 465,252,352; 465,285,120 | 268,435,456 / 175,816,704 each | 204,943,360; 186,777,600; 212,312,064 |
| Native builder `1217d48b6`, runs 1–3 | 9.289, 9.293, 9.289 | 9.289 | 431,525,888; 431,861,760; 431,747,072 | 268,435,456 / 150,040,576; 268,435,456 / 150,044,672; 268,435,456 / 150,040,576 | 150,048,768 each |

The native builder median is 24.3 times faster on this fixture.
Its median peak control-group memory is 7.2 percent lower.
Its peak temporary block allocation is 14.7 percent lower, and device writes are 26.8 percent lower.
The guest baseline times vary widely, so the median does not describe a stable cold-start time.
The first guest-baseline run took 249.720 seconds. Its next two runs took 288.741 and 91.072 seconds.
Those exploratory runs did not record cgroup write bytes or allocated temporary blocks.
The first native-builder run took 9.289 seconds. Its two repeats took 9.293 and 9.289 seconds.

All six guest-baseline outputs pass `e2fsck -f -n` and match all 143 archive file digests.
The three native outputs also pass both checks and share SHA-256 `5875cab984d20ff9c847a6f2ed95b6d5332e4ac38d01481d3aa70e1768468eac`.
Guest baseline output hashes differ because each import creates a new ext4 file system.
Raw receipts and one-second storage samples are in `.tmp/task02-linux-performance/performance-20261215/`.
The same compact logs remain on Dark Tower under `/home/darkvoid/EweStore/workspace-tests/tower-task02-ff0e58a-disk-package/logs/performance-20261215/`.
