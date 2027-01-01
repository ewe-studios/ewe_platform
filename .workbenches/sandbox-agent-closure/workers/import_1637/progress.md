# import_1637 progress

14 December 2026 · 34 issues · 6 open · 28 closed · [Shared backlog](../../../resumables/sandbox-ai-rpc.progress.md)

## Current assignment

`tower_checks` owns the Tower queue and uses the assigned `foundation-diskimage` worktree.
Integrate through [draft #2177](https://github.com/ewe-studios/ewe_platform/pull/2177).
The tables match the shared queue and GitHub issue states.
The original `import_1637` test evidence stays in the dated sections below.

The [host queue](../host_specs/progress.md) owns [#944](https://github.com/ewe-studios/ewe_platform/issues/944), which is closed on master.
It also owns [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076). Tower verifies the release artifacts and the separate boot gate.
Tower verified #2218 timestamp handling and #2228 registry-test sizing on master. Both issues are closed.
Keep issues for branch-only fixes open until master verification passes. Issues [#2168](https://github.com/ewe-studios/ewe_platform/issues/2168), [#2198](https://github.com/ewe-studios/ewe_platform/issues/2198), and [#2275](https://github.com/ewe-studios/ewe_platform/issues/2275) remain open.

### Active release and storage follow-ups

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#2145](https://github.com/ewe-studios/ewe_platform/issues/2145) | high | Closed | The static resolver test passes on Dark Tower Arch. The exact hosted AMD64 package installs libkrun and verifies catalog assets on glibc 2.44. See [Arch package verification](#arch-packaged-operator-and-resolver-verification-on-14-december-2026). | Staged AMD64 operator crashes in host name resolution on Arch Linux |
| [#2146](https://github.com/ewe-studios/ewe_platform/issues/2146) | high | Closed | Master #2157 accepts the package root directory. The signed installer and packaged operator boot pass in run 49106191533. See [hosted release verification](#hosted-release-verification-on-14-december-2026). | Sandbox installer rejects the packaged archive root directory |
| [#2168](https://github.com/ewe-studios/ewe_platform/issues/2168) | low | Open | Topic fix and separate-context CLI test pass; await master verification. See [context export verification](#sandboxfile-export-context-on-14-december-2026). | Sandboxfile export fails when the context differs from the working directory |
| [#2141](https://github.com/ewe-studios/ewe_platform/issues/2141) | medium | Closed | Completed on master #2172. Native macOS, Linux, and Windows each pass 41 checks. Measured peak is 128 KiB per operation. | Bound memory use in BlobDelta file operations |
| [#2198](https://github.com/ewe-studios/ewe_platform/issues/2198) | low | Open | Tower implementation is commit [`0242ad2e1`](https://github.com/ewe-studios/ewe_platform/commit/0242ad2e1). Receipt-limit tests pass; await master verification. See [receipt-limit verification](#verification-receipt-limit-configuration-on-14-december-2026). | Configure the image verification receipt size limit |
| [#2275](https://github.com/ewe-studios/ewe_platform/issues/2275) | low | Closed | Master `673cf2719` has all five repaired links; the 49-file local-target scan finds no missing paths. | Repair spec 77 links to sandbox examples |
| [#2194](https://github.com/ewe-studios/ewe_platform/issues/2194) | high | Closed | Master includes the protected-home workflow. Replacement rehearsal `49106191533` passes the protected-home boot. See [hosted release verification](#hosted-release-verification-on-14-december-2026). | Use a protected home in the privileged sandbox release proof |

### Image import and storage

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#1637](https://github.com/ewe-studios/ewe_platform/issues/1637) | high | Closed | Draft package verification passed | Native libkrun image tar import times out during transfer |
| [#1685](https://github.com/ewe-studios/ewe_platform/issues/1685) | medium | Closed | Closed after native cold build and cleanup | Profile the slow Sandboxfile import of a local Docker image |
| [#1799](https://github.com/ewe-studios/ewe_platform/issues/1799) | medium | Open | Queued | Measure slow macOS image commit fallback on external HFS Plus |
| [#2218](https://github.com/ewe-studios/ewe_platform/issues/2218) | medium | Open | Assigned to `tower_checks`. Check that valid pre-epoch PAX timestamps survive independent ext4 traversal and publication. Keep the invalid timestamp case and typed rejection. | ext4-view rejects valid pre-epoch inode timestamps during image verification |
| [#2228](https://github.com/ewe-studios/ewe_platform/issues/2228) | low | Open | Assigned to `tower_checks`. Set a small explicit image size in both registry cache test imports. Keep the blob-retention assertions. | Bound registry blob cache tests to a small disk image |
| [#999](https://github.com/ewe-studios/ewe_platform/issues/999) | low | Closed | Formatter setup documented | foundation_sandbox: a real image import needs mkfs.ext4, which a macOS host lacks |
| [#998](https://github.com/ewe-studios/ewe_platform/issues/998) | low | Closed | Fix verified | foundation_sandbox: ImageSource::Alpine accepts only two pinned versions |
| [#995](https://github.com/ewe-studios/ewe_platform/issues/995) | medium | Closed | Key contract verified | foundation_sandbox: the image key derivation differs between feature 12 and the code |
| [#979](https://github.com/ewe-studios/ewe_platform/issues/979) | low | Closed | Closed on master | foundation_sandbox: create_blank borrows the artifact idle timeout for mkfs |
| [#855](https://github.com/ewe-studios/ewe_platform/issues/855) | low | Closed | Stream example updated | spec 77 feature 03: the download example points at a curl caller |
| [#854](https://github.com/ewe-studios/ewe_platform/issues/854) | low | Closed | Closed on master | sandbox: HostFs has no set_mode or remove_file for the artifact unpack |

### Image builds and nested guests

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#1631](https://github.com/ewe-studios/ewe_platform/issues/1631) | medium | Closed | Draft native verification passed | Metadata-only Sandboxfile builds require a runnable VM driver |
| [#1016](https://github.com/ewe-studios/ewe_platform/issues/1016) | low | Closed | Draft Linux and Mac tests passed | foundation_sandbox: the build cache eviction uses wall time |
| [#1015](https://github.com/ewe-studios/ewe_platform/issues/1015) | low | Closed | Draft cancellation tests passed | foundation_sandbox: dropping a BuildStream cancels only between steps |
| [#1014](https://github.com/ewe-studios/ewe_platform/issues/1014) | low | Closed | Verified error format | foundation_sandbox: the build errors carry the line only as an attachment |
| [#1616](https://github.com/ewe-studios/ewe_platform/issues/1616) | medium | Closed, retired | [Closed as retired](https://github.com/ewe-studios/ewe_platform/issues/1616#issuecomment-7663540591) | Nested host image selects x86-64 artifacts on ARM64 |
| [#1667](https://github.com/ewe-studios/ewe_platform/issues/1667) | medium | Closed, retired | [Closed as retired](https://github.com/ewe-studios/ewe_platform/issues/1667#issuecomment-7663541226) | Nested sandbox acceptance times out starting the parent container |

### Guest control and execution

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#1498](https://github.com/ewe-studios/ewe_platform/issues/1498) | medium | Closed | Closed after native Linux parallel tests | foundation_sandbox: the serve and slave tests fail intermittently under the parallel CI test step |
| [#1137](https://github.com/ewe-studios/ewe_platform/issues/1137) | low | Closed | Kiri QEMU run passes all 74 slave tests on files matching current master. The descriptor-based `openat2` fallback handles `ENOSYS`, so no test skip is needed. The owner accepted this result. | sandbox slave tests fail under emulation on a fixed 5 s call deadline |
| [#945](https://github.com/ewe-studios/ewe_platform/issues/945) | low | Open | Draft #2177 passes the current-state and saved-snapshot checks on Tower and Kiri. | foundation_sandbox: DockerHandle::container() reports stale creation time and state |
| [#923](https://github.com/ewe-studios/ewe_platform/issues/923) | low | Closed | Draft grace tests passed | foundation_sandbox: the terminate grace is a fixed 1 second in two drivers |
| [#902](https://github.com/ewe-studios/ewe_platform/issues/902) | low | Closed | Pin contract verified | foundation_sandbox: SendStream uses unsafe pin projection with a safety comment about boxing |
| [#900](https://github.com/ewe-studios/ewe_platform/issues/900) | low | Closed | Draft ARM64 verification passed | foundation_sandbox: the slave ignores the timeout_ms of an exec request |
| [#891](https://github.com/ewe-studios/ewe_platform/issues/891) | low | Open | Signals use the request identifier. The first event still lacks it. | foundation_sandbox: ContainerControlService::exec rebuilds the Command and discards exec_id |
| [#884](https://github.com/ewe-studios/ewe_platform/issues/884) | low | Closed | Closed on master | foundation_sandbox: the Unix socket bind deletes the socket file on any connect error |
| [#872](https://github.com/ewe-studios/ewe_platform/issues/872) | medium | Closed | Fix verified | foundation_sandbox: SandboxSpec::validate does not enforce Capabilities::max_vcpus |
| [#867](https://github.com/ewe-studios/ewe_platform/issues/867) | medium | Closed | Closed after native Linux serial tests | The Linux test run with --test-threads=1 hangs at the first slave test |

## Historical master closure audit

The 13 December 2026 audit uses master revision `89f1b1a30a6e6a5a8f664bb6b27f036329de84ca`.
The original audit counts 20 closed and six open follow-ups. The current tables give the later states.

- [#854](https://github.com/ewe-studios/ewe_platform/issues/854) uses injected file operations for the archive mode and removal.
  The five prior archive tests include preserved executable modes. The code uses the injected staging filesystem.
- [#979](https://github.com/ewe-studios/ewe_platform/issues/979) uses the separate `ImageLimits::format_timeout` field and its builder.
  The image store uses this field for the ext4 formatter deadline.
- [#884](https://github.com/ewe-studios/ewe_platform/issues/884) removes a refused Unix socket only if its identity stays the same.
  The prior macOS tests cover stale and live sockets, regular files, and a replacement file.
- [#867](https://github.com/ewe-studios/ewe_platform/issues/867) passes all 391 serial tests on native AMD64 Linux in 97.71 seconds.
  The original `slave::exec::drain_timeout` case passes in the full run.
- [#1498](https://github.com/ewe-studios/ewe_platform/issues/1498) passes all 391 parallel tests on the same native Linux build in 111.36 seconds.
  The four affected cases also pass three runs with four test threads.

The #891 request identifier reaches the command session. The test verifies a signal sent with that identifier.
The first wire event still lacks an identifier. Issue #891 tracks that case.
The #2141 repair and #2142 overlay change have independent memory proofs.

### BlobDelta memory on master

The native AMD64 probe uses the same master source, 64-kibibyte storage chunks, and a synthetic memory provider.
Each process loads its fixture before it resets the resident set size (RSS) peak.
The range read and range write each request four kibibytes. The rename changes the file name.
All 15 existing BlobDelta tests pass.

| File size in mebibytes | Extra peak read memory in kibibytes | Extra peak write memory in kibibytes | Extra peak rename memory in kibibytes |
| --- | ---: | ---: | ---: |
| 16 | 16,140 | 32,352 | 32,480 |
| 64 | 65,328 | 130,748 | 130,888 |
| 143 | 147,148 | 293,692 | 293,748 |

Memory increases with file size. The rename includes memory for the second stored copy until it removes the first copy.
The raw samples are in `import-1637-master/blob-delta-probe.tsv` on Dark Tower.
[#2141](https://github.com/ewe-studios/ewe_platform/issues/2141)

### Bounded BlobDelta repair

On 13 December 2026, Dark Tower compares the earlier master `60469ec6c` with the repair.
Each run uses 64-kibibyte blocks. The partial read and write each request four kibibytes.
The table shows additional resident set size (RSS) above the loaded fixture.

| File size in mebibytes | Master read / write / rename in kibibytes | Repair read / write / rename in kibibytes |
| --- | --- | --- |
| 16 | 16,092 / 32,452 / 32,324 | 128 / 184 / 128 |
| 64 | 65,308 / 130,652 / 130,812 | 128 / 128 / 128 |
| 143 | 147,436 / 293,788 / 293,724 | 128 / 128 / 128 |

Native Linux and Windows each pass 23 blob delta tests and 18 provider adapter tests.
Native Linux also passes all 98 downstream virtual file system tests.
Apple Silicon macOS passes all 41 tests at merged master revision `00b57f359`.
The fixed source and regression tests match the verified Linux and Windows candidate.
The failure checks cover a partial write, a rename before and after commit, and cleanup retry.
The legacy check reuses the original name and verifies that the moved file keeps its original data keys.
The raw samples are in `blob-delta-60469ec6c` on Dark Tower.
[#2141](https://github.com/ewe-studios/ewe_platform/issues/2141)

### Native Docker source replay

The #1685 Docker export retains the historical tag and matches its 251,666,944-byte archive size.
The export takes 1.3324 seconds. Docker client peak memory is 33,112 kibibytes.
The Dark Tower replay uses the static GNU operator at `eaf15050f` and Firecracker 1.18.0.
The import and build executor files match master. The first build starts outside the context.
It commits at 134.5447 seconds and then returns an export path error.
A repeat from the context publishes the cached result in 6.415 seconds.
A cold run from the context starts with an empty image store and the verified kernel and guest cache.
It reaches build commit at 136.7895 seconds and exits successfully at 143.1419 seconds.
The private virtualization control group peaks at 671,113,216 bytes.
The four-gibibyte portable disk passes all five read-only file system checks.
The disk digest is `cac8362c0887ff91600284be8884aefb7b883a17163871a0065da8f78e81d212`.
The image removal succeeds. The original Docker image remains available. The private control group is gone.
[Build guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#build-a-sandbox-image-from-a-local-docker-image) · [#1685](https://github.com/ewe-studios/ewe_platform/issues/1685)

Tower checks tracks the new output path issue independently of the inherited audit.
[Low-severity output path issue](https://github.com/ewe-studios/ewe_platform/issues/2168)

## Release checks

The signed preview installs and boots on Dark Tower Arch Linux. The static operator resolves the release server through getent.
An isolated check without getent preserves local installation with verified firmware and catalog.
The same Arch-built operator installs and boots with Debian 13 GNU C Library 2.41 and Dark Tower virtualization.
The local version 6 preset catalog installs with its checked archives and disposable signature.
The [staged release guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md) gives the install commands.
The first hosted package fails on a stale linked Firecracker dependency lock.
The fixed linked graph passes Cargo metadata verification with `--locked`.
The artifact-only workflow starts from master revision `60469ec6c`.
[Old package failure](https://github.com/ewe-studios/ewe_platform/actions/runs/49051188536/job/150885341522) · [Master package workflow](https://github.com/ewe-studios/ewe_platform/actions/runs/49058127975)

### Hosted artifacts on 13 December 2026

Run 49058127975 builds and verifies four platform packages and assembles a version 3 catalog.
The catalog includes four guests and four kernels. The preset map is empty.
Dark Tower verifies all 19 checksums from that run.
The exact hosted AMD64 package passes signed installation, both live guest boots, and the Sandboxfile check.
The hosted Arm64 package installs the checked assets in Kiri. The Kiri guest lacks the virtualization device.
The hosted proof rejects the runner-owned home when it starts the privileged libkrun installer.
The repair gives privileged checks a root-owned home and preserves the unsafe-path test.
The replacement rehearsal waits for its Ubuntu planner runner.
The release issue still requires the version 6 preset producer artifact, an approved producer run, and pinned Docker and Worker image digests.
[Boot failure](https://github.com/ewe-studios/ewe_platform/actions/runs/49058127975/job/151002780087) · [Repair branch](https://github.com/ewe-studios/ewe_platform/commit/57f53c18f7dd54a4806f860dcefb5ade087cab23) · [Replacement rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49106191533)

### Hosted release verification on 14 December 2026

Master revision [`c090346bcc07ddcfc483bcea092292d3f8973edc`](https://github.com/ewe-studios/ewe_platform/commit/c090346bcc07ddcfc483bcea092292d3f8973edc) includes both fixes.
The replacement rehearsal [`49106191533`](https://github.com/ewe-studios/ewe_platform/actions/runs/49106191533) passes package builds on Linux, macOS, and Windows.
Its signed installer test passes. The packaged operator installs and boots a Firecracker guest.
The workflow places the privileged home below `/var/lib/ewe-ci.LMToNB/` and keeps the unsafe `/tmp` rejection test.
This verifies the archive-root fix in [#2146](https://github.com/ewe-studios/ewe_platform/issues/2146) and the protected-home fix in [#2194](https://github.com/ewe-studios/ewe_platform/issues/2194).

### Arch packaged operator and resolver verification on 14 December 2026

Dark Tower runs Arch Linux kernel `7.2.3-arch1-3` with GNU C Library (glibc) `2.44`.
The package archive comes from hosted run [`49106191533`](https://github.com/ewe-studios/ewe_platform/actions/runs/49106191533).
Its SHA-256 digest is `692863b4c71f0d48fabb710883cc9a975376b120bba995682f65c06f84621217`.
I signed the exact archive with a disposable test key and verified its manifest before installation.
The isolated installer placed the packaged operator under the assigned EweStore lane.
The operator completed `install --driver=libkrun --release-catalog` and reported `libkrun ready`.
It verified the host hypervisor and installed the catalog guest and kernel assets.
The static GNU resolver regression test passes 1 test with `--target x86_64-unknown-linux-gnu` and target-specific `+crt-static` flags.
The test log is `/home/darkvoid/EweStore/workspace-tests/task02-2260-1217d48/static-gnu-dns.log`.
The operator log is `/home/darkvoid/EweStore/workspace-tests/task02-2260-1217d48/rehearsal/install-libkrun-complete.log`.
This verifies [#2145](https://github.com/ewe-studios/ewe_platform/issues/2145) on the reported host.

### Verification receipt limit configuration on 14 December 2026

`ImageLimits` now sets `verification_receipt_max_bytes` to 2,048 bytes by default.
The `with_verification_receipt_max_bytes` builder sets a custom read limit.
The verifier reads at most the configured limit plus one byte and ignores a larger receipt.
The new test proves that an oversized valid receipt triggers a full disk recheck.
The targeted test passes one case. The image store test suite passes 11 tests with locked offline dependencies.
See [issue 2198](https://github.com/ewe-studios/ewe_platform/issues/2198).

### Sandboxfile export context on 14 December 2026

The CLI now places `builds` under the selected build context.
The command-line regression builds from relative and absolute contexts outside the file provider root.
Both builds publish the disk and manifest inside their context.
The targeted test passes one case with locked offline dependencies.
The user guide documents both context forms and cleanup.
See [issue 2168](https://github.com/ewe-studios/ewe_platform/issues/2168).

### Docker container information

The Dark Tower run uses AMD64 Arch Linux and Docker Engine 29.7.2.
It tests the change on master baseline `11ac769c1`.
The 19 simulation tests pass. They verify creation time on launch and attach, stopped and paused states, and a daemon error.
The live test starts and stops an Alpine sandbox. It verifies a current state read and the typed error after the Docker removal.
The records are in `docker-info-11ac769c/sim-final.log` and `docker-info-11ac769c/docker-e2e.log` in the assigned Tower workspace.
[Container inspection guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#read-a-docker-containers-current-state) · [Issue 945](https://github.com/ewe-studios/ewe_platform/issues/945)

## Current work

Track the hosted release boot on the replacement rehearsal.
The [disk workbench](../../../foundation-diskimage/progress.md) records the three-platform baseline and Task 02 approval state.
The earlier [merged pull request #2121](https://github.com/ewe-studios/ewe_platform/pull/2121) keeps the #1637 fix and guide at `451f9744b`.
It also keeps the image phase evidence at `6246b6d31`.

## Evidence log

Record the issue, machine, revision, check, result and next action after each batch.
Link the user guide for each sandbox workflow. Report any shared file before you change it.
Keep blocked issues open. Confirm the remote change and GitHub state before you mark an issue complete.

### Apple Silicon image import diagnosis on 12 and 13 December 2026

- The machine is an Apple M5 with macOS 27.2.1. The initial diagnostics use `20cac7479`. The fix uses the pull request baseline `07adb46fc`.
- The physical checks use the preserved 150,026,240-byte synthetic archive. The original Ubuntu export is unavailable.
- The replay archive matches Secure Hash Algorithm 256 (SHA-256) digest `7548bbdd3d2760890416eb4e0d8d3b0e339656424628ae2a9d975c56158e996d`.
- The previous packaged operator returns exit code 125 after 8,388,608 bytes of read progress. A fresh store repeats the deadline near three mebibytes.
- The signed operator at `978046a77` starts libkrun through its own executable. Two fresh original imports fail during transfer at different read offsets.
- Fresh two-mebibyte controls reach commit. Fresh sixteen-mebibyte controls also reproduce the transfer deadline. An eight-mebibyte prefix reproduces with the previous operator.
- These runs use the default five-second remote procedure call (RPC) limit and 64-kibibyte requests. The work disk is 256 mebibytes.
- The first diagnostic guest build rejects the existing `slave` argument. The probe uses the argument handling already present in `978046a77`.
- The diagnostic guest completes the eight-mebibyte prefix with the combined operator. The original archive still times out.
- The historical `fix-stop-dropped-future` worktree keeps the operator and console records in `.tmp/issue-1637/evidence`. [Local sandbox guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#libkrun-on-linux-and-apple-silicon-macos)
- At offset 851,968, the paired trace records a host connection and flush and a guest virtual socket accept. The guest handler starts about five seconds later.
- The delayed request writes all 65,536 bytes immediately and emits a reply. The combined operator repeats this pattern at offset 13,565,952.
- At offset 29,491,200, the guest parses the request header and reads 32,768 body bytes. The next read parks for 4.995 seconds.
- At offset 41,877,504, three read-only polls during the wait report 30,114 bytes in the guest socket. The request still exceeds its deadline.
- Read-only filesystem and file checks pass for the two-mebibyte control and the eight-mebibyte prefix. All file hashes and metadata match the archives.
- Failed imports leave no image, tag, work file, or active guest files in the checked runs.
- At offset 49,872,896, the combined operator repeats the stall. The guest socket is readable immediately after wake registration.
- Three polls report 5,772 bytes queued during the 4.994-second wait. The guest writes the full chunk when the task resumes.
- The repair registers the wake callback, then checks readiness before it parks. It keeps the configured deadlines and request size.
- `request_body_arrives_during_read_waker_registration` fails before the repair. All three tests in `conn_io_fallback_tests` pass after it.
- The signed combined operator at `978046a77` uses the repaired guest and commits the exact archive in 98.950 seconds.
- The first repaired import matches all 143 input files. The read-only filesystem check passes, and the guest and work file are gone.
- The full native ConnectRPC suite passes 285 tests. All three tests in the regression target also pass on `07adb46fc`.
- The package builds with the full `operator-cli` feature. Install verifies its private firmware and installs the embedded Arm64 guest.
- The packaged operator uses the `f05732f2c` base with the repair. The guest dependency graph matches `07adb46fc`.
- The packaged operator imports the full archive in 165.820, 60.350, and 53.452 seconds. Each new store publishes one clean image.
- The 180-second proof cap first stops the host disk hash after clean guest shutdown. The work image contains all 143 correct files.
- A process sample confirms the host hashes the disk after the transfer. The proof harness uses a 360-second process cap.
- `image list` and `image rm` verify publication and cleanup. Failed transfers and the stopped proof leave no active guests.
- The packaged two- and sixteen-mebibyte controls commit and pass the file checks. The truncated archive returns a request error and leaves no state.
- Reproduce the workflow with the staged package on Apple Silicon. [Import guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md)

### Image phase checks

- The checks use pull request 2121 baseline `c91d48b5f` and the existing Apple M5 archive replay.
- After the 2 MiB replay stops its guest, the 256 MiB work disk begins commit at 28.183 seconds. The command ends at 170.537 seconds.
- A host process sample records the SHA-256 compression function in the commit hash. [Import guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md)
- The historical #1685 record describes guest writes after 17 minutes. The Docker export comparison reads a merged archive without writing a guest disk.
- Dark Tower no longer has the original log. Its Docker tag is present. The exported archive size is unverified.
- The hosted job at the historical revision stops at the Firecracker access check before import. [Hosted job](https://github.com/ewe-studios/ewe_platform/actions/runs/48126279843/job/147690026811)
- For #1685, measure Docker export, guest transfer and writes, guest shutdown, disk hash, and publication during one replay.
- The historical #1799 build takes 11,322.48 seconds. A sample records a four-gibibyte clone fallback during commit.
- The Sandboxfile commit starts with a snapshot copy. The store then hashes and publishes the disk.
- The import commit hashes its work disk and renames it into the store. A portable build export can also copy and hash the disk.
- The two attached physical external drives use Apple File System (APFS). A mounted HFS Plus disk image exercises the copy fallback on internal storage.
- The APFS control accepts the clone call. The HFS Plus disk image rejects clone and extent seeking. The native copy code then uses a full stream copy.
- Nine store tests pass on each control volume. The disk image unmounts, and its file is removed.
- On APFS, 75 image tests and 28 Sandboxfile tests pass. These tests use local fixtures and simulated guests. [Guest image guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md)
- For #1799, time the clone and copy on a disposable physical HFS Plus drive. Check the source and published disks after a failed copy.
- For #980, `ImageStore::resolve` checks the manifest format and architecture. Portable export also hashes the staged disk and rejects changed bytes.
- A verified public resolve reads the entire image. The default disk is four gibibytes. A build can resolve a base image more than once.
- Review when to pay for verification. Preserve the staged export check and cover same-length corruption in a resolve test.

### Guest processor and socket checks

- Baseline `53dcbb7cc` accepts requests above the driver processor limit. The new contract case fails before the repair.
- `SandboxSpec::validate` accepts the exact limit and rejects a larger request before driver preparation.
- The Apple M5 passes 11 contract and 110 control tests after the repair.
- The prior socket changes `48c3028d9` and `6d949f0f6` restrict removal to a refused connection and the original socket identity.
- Five Unix control socket tests pass on the Apple M5. They include stale, live, regular file, and replacement file cases. [Local sandbox guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md)
- Commit `783268f36` removes the nested host and its acceptance test. The associated #1616 and #1667 checks are retired with feature 11.

### Guest command deadline

- The Linux Arm64 check uses the local OrbStack engine and Rust 1.98.0 with its bundled linker.
- The existing guest lets a three-second command exit normally after a 100-millisecond request deadline.
- The repaired guest stops the process group at the request deadline and reaps the command.
- The connected caller receives a terminal `ExecTimeout` error. The host keeps its timer for older guests.
- All 18 guest execution tests and all 18 host execution tests pass on Linux Arm64. [Local sandbox guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#set-a-command-deadline-from-rust)

### Host timeout events and Linux test order

- A guest timeout reaches the host as a typed error. The host event stream keeps the terminal signal exit and marks the handle timed out.
- The old host event test fails before this compatibility repair. All 19 host execution tests pass on the Apple M5 afterward.
- The full Linux Arm64 serial run passes the original #867 stall point and completes all slave tests. Two source boundary checks fail.
- The first two parallel runs pass the four #1498 cases. An unrelated command test in the second run checks for its signal before the worker can send it.
- The test now waits for its terminal result before it checks the signal.
- A later parallel run passes 386 tests. It skips the two known source boundary assertions.
- The excluded assertions name `cli/hosts.rs` and `native/install/runtime_release.rs`. Their source behavior remains separate from these runtime tests.

### Sandboxfile cache order

- The build cache records use time through the injected clock. The timestamp format works across process restarts.
- With equal timestamps, the old eviction order depends on the file system directory order.
- The same fixture fails on Linux Arm64 before the repair and passes on the Apple File System.
- Eviction orders equal timestamps by the snapshot key. It keeps the original timestamp format and cache protection rules.
- The 29 Sandboxfile tests pass on each platform. [Guest image guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md)

### Sandboxfile metadata and error messages

- An unusable driver stops the metadata-only recipe before the repair. The new case adds `KERNEL packet-capture` to a local base.
- Driver selection starts at the first uncached step that writes the guest disk.
- The Apple M5 preview creates a real sixteen-mebibyte base and builds it with an empty driver registry.
- The portable output contains the kernel name and the original file. Its checksum and read-only file system check pass.
- Listing and removal confirm publication and cleanup. [Metadata build guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#record-a-kernel-name-for-a-local-image)
- `UnsupportedNetwork` and `ArtifactHashMismatch` keep their types. The full error message prints the step line attachment.

### Sandboxfile cancellation

- A gated RUN keeps its guest after the caller drops the progress stream on the old path.
- Dropping the stream now wakes the active build step. The build kills a live guest and removes its work file.
- The test confirms that only the original base remains. The build keeps snapshots from earlier completed steps.
- All 31 Sandboxfile tests pass on Linux Arm64 and macOS. [Build cancellation guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#cancel-a-build-from-rust)

### Image guards and formatter setup

- The Alpine error names both supported versions. The Apple M5 rejection test fails before the fix and passes afterward.
- A direct commit uses the first 32 characters of the disk digest. The test checks the stored key for known bytes.
- Imports use the source key and also record the disk digest.
- The Homebrew package contains `sbin/mkfs.ext4`. The Apple M5 build proof uses its staged formatter. [Image import guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md)
- `ImageLimits.format_timeout` supplies the existing independent format deadline.
- Native file operations apply archive modes and remove the downloaded archive before publication. The test checks both results.
- The artifact feature now links to the native streaming fetch code. Its tests check the status and bounded reads.
- On macOS, 76 image tests, five tar tests, and six fetch tests pass.

### Container execution checks

- The Docker fixture returns process identifier 42 from Exec Inspect. The handle reports zero before the fix and 42 afterward.
- All 16 Docker simulation tests pass on Apple Silicon. [Docker guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#docker-on-linux)
- Docker Engine signals the container main process. Per-command signaling needs a separate command owner. [Docker signal operation](https://docs.docker.com/reference/api/engine/version/v1.57/operations/ContainerKill/)
- The stream projection comment now names its pinned field contract. The local fetch stream test passes.
- The existing execution service forwards the request identifier. The local test uses that identifier to signal the scripted guest.

### Driver signal grace and emulated guest tests

- One host setting controls the wait from `SIGTERM` to `SIGKILL` for Firecracker and libkrun.
- The existing sandbox shutdown grace remains the earlier wait before `SIGTERM`.
- The driver fixtures record the requested waits of 10 and 20 milliseconds.
- Linux Arm64 passes 31 Firecracker driver tests. Apple Silicon passes 13 libkrun driver tests. [Stop guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#set-the-wait-before-a-forced-stop)
- The slave test client uses a fixed 60-second default and accepts `EWE_SANDBOX_TEST_RPC_TIMEOUT_SECONDS` on a slow test host.
- The 120-second override passes all 18 Linux Arm64 execution tests. An emulated Linux AMD64 run has 65 passes and three separate confinement failures.
- The emulated run reports no deadline failure. Current confinement failures remain visible.
- The initial review keeps the synchronous snapshot and calls for a separate current-state inspection. The proof is above.

### Issue 1137 emulation follow-up, 14 December 2026

The shared code still uses the configured five-second default for remote calls.
The slave test client uses a 60-second default and accepts `EWE_SANDBOX_TEST_RPC_TIMEOUT_SECONDS`.
The Linux slave falls back to a manual guest-root walk when `openat2` returns `ENOSYS`.
These fixes are present in the current master tree. This worktree has no changes to those files.
The prior AMD64 emulation summary reports 65 passes, three confinement failures, and no deadline failure.
It has no exact source revision or raw run log, so it cannot close the emulation acceptance.
The Mac has no `qemu-x86_64` executable. The Kiri ARM64 Docker daemon has an active Rust container.
Tower runs native AMD64 and does not reproduce AMD64 emulation on ARM64.
No assigned idle emulation lane was recorded before the fresh run below.

### Issue 1137 emulated test receipt, 15 December 2026

The fresh run uses source `5d6cc0f98748a0a74542f6a00d924f89dc10323d`.
The timeout, guest syscall fallback, and slave test files match current `origin/master` `ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868`.
Kiri runs Linux ARM64 and Docker QEMU emulates Linux AMD64.
The locked offline `slave::` test selection sets `EWE_SANDBOX_TEST_RPC_TIMEOUT_SECONDS=120`.
All 74 selected tests pass, including `slave::exec::exec_deadline_ends_the_process`.
No tests fail or skip. The `openat2` `ENOSYS` fallback passes its path tests.
The run takes 103.39 seconds after a 29 minute 9 second first build.
The raw log is `.tmp/1137-emulation-5d6cc0f98.log` in the assigned `foundation-diskimage` worktree.
The owner accepts the passing fallback instead of a named skip because the syscall path succeeds through the supported fallback.
Issue [#1137](https://github.com/ewe-studios/ewe_platform/issues/1137) is closed after this master-equivalent result.
