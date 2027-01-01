# host_specs progress

Use `.worktrees/sandbox-workstream` on `integration/sandbox-agent-closure` for [#2492](https://github.com/ewe-studios/ewe_platform/pull/2492).

14 December 2026 · [Shared handoff](../../../resumables/sandbox-ai-rpc.progress.md)

## PR 2438 Audit repair on 15 December 2026

Run [49446927823](https://github.com/ewe-studios/ewe_platform/actions/runs/49446927823) passes the sandbox end-to-end suite. The named published-service recovery test passes. The downloaded Firecracker demo job passes guest DNS, certificate validation, and HTTPS for both guests.
Audit run [49446927960](https://github.com/ewe-studios/ewe_platform/actions/runs/49446927960) fails the platform, proxy, sandbox, and sandbox Worker package checks. Issues #1574, #2439, #2440, #2442, #2443, #2448, and #2455 track the scoped findings.
Commit `5f1d30e93` fixes the large deployment futures, redundant TLS closures, Worker index variant size, Firecracker test lints, and missing test module gate. Commit `56de90f79` removed the stalled Docker export fixture, but the image import test still uses it.
Run [49457246490](https://github.com/ewe-studios/ewe_platform/actions/runs/49457246490) passes the 469-test sandbox suite, but the demo artifact job fails its CLI argument step because the fixture was missing. The local follow-up gates the fixture behind `images`. Docker-only strict Clippy passes. The exact CLI tests pass 31/31. The stalled-body cancellation test passes 1/1. The Linux-only `artifacts::kernelfile` test did not run on macOS.
Audit run [49457246470](https://github.com/ewe-studios/ewe_platform/actions/runs/49457246470) confirms that the Docker feature combination passes. It then fails the deployment platform CLI profile with 129 diagnostics, tracked in #2454. The sandbox Cloudflare profile fails because `ACCEPTED_CREATE_LABEL` is unused. Its local feature gate passes strict Cloudflare and Cloudflare testing profiles. The hosted check must verify the new fixes.

Audit job [152272531161](https://github.com/ewe-studios/ewe_platform/actions/runs/49461136394/job/152272531161) first fails the `libkrun`-only feature profile. Clippy reports `unnecessary_wraps` for `private_firmware` because that profile excludes its error path. Issue [#2456](https://github.com/ewe-studios/ewe_platform/issues/2456) tracks this finding. The fix gates the fallible helper to `control` plus a runtime feature. Strict Clippy passes for `libkrun` alone and for `control,libkrun,libkrun-runner,testing`. The hosted rerun must confirm the full feature powerset.

The following evidence predates the shared checkout.
Pull request [#2291](https://github.com/ewe-studios/ewe_platform/pull/2291) is merged.
The current draft is [#2321](https://github.com/ewe-studios/ewe_platform/pull/2321).
Preserve local fixtures when fetching or switching branches.
The tables use original issue titles from GitHub.

## Build and test hosts

Use Dark Tower and its EweStore build lanes for Linux and Windows checks.
Avoid Docker writes on Tower while its root filesystem has no space.
Use the Mac for native macOS, Apple Silicon, and required Mac container checks.
Use only Kiri for Mac containers. Kiri is ready on MacSSD. Verify the selected runtime before starting a Mac container.

## Current checks

The #2076 workflow saves its Cloudflare Worker image before any registry login. A separate `sandbox-preset-worker-image` job runs only for tag pushes matching `agent_sandbox-v*`. It uses the owner-reviewed `sandbox-image-push` environment, validates the exact account `agent-rpc-worker` path, and stores the digest returned by the push.
Checker commit `8fd145bd5` requests only push permission, keeps the password opaque, and validates login at the fixed registry root. This proves login only. It does not prove push permission or provider expiry. The synthetic suite passes 18 of 18 cases.
An unauthenticated request to `https://registry.cloudflare.com/v2/` returned HTTP 401 and the expected Basic challenge. No credential or image operation was used for this check.
The two earlier owner-approved issuance attempts remain unverified. Neither was confirmed stored. The permission and expiry remain unknown. A later owner-approved request created the protected temporary login used for one staging push.
The current branch also includes #2330 commits `628d07f43` and `4036292a6`. Both nested offline metadata checks pass. Run `49299052589` remains a historical Plan failure, and it needs a new full Plan run after these lock updates.
## Local Worker image candidate on 14 December 2026

I built the Worker image from exact source revision `570a25b7c9dec17cfca52b58b7384f33ff431dbd` on Kiri.
The guest uses toolchain 1.98.0 and Protocol Buffers compiler 36.2. It is a static x86-64 Linux guest.
The guest verifier passed. Its SHA-256 is `4a61c3c4636ee1dec455810c594953e10f6212a292a2816242bdccc18e039ab2`.
The image uses `infrastructure/sandbox_worker/Dockerfile` and Alpine 3.22. Docker reports `linux/amd64`.
The non-production local tag is `ewe-agent-rpc-worker:staging-2321-570a25b7c9de-20261214`.
The image ID is `sha256:b0a43d70878d43fbf98df0ab89af036b9dddc51068c188fe6cadf00dab0eed46`.
The BuildKit image manifest digest is `sha256:c02e0b2ac2a3a422f466a05862c776540e6d07b9cb9cd57d7764f67818644b07`.
The saved image tar SHA-256 is `eff1e6e7c8eb41868fe0299a935f33c5da1f131e1d32e3cc231bc927bbee5ee6`.
The image starts `agent_sandbox slave --listen tcp:0.0.0.0:1024`. Its guest help command passed.
The local image and tar are under `.tmp/worker-image-staging-2321-570a25b7c9de/`.
Tower verified the Kiri image and completed one approved local staging push.
The image was pushed as `registry.cloudflare.com/88ed2dbb1a668225d78a1fac7fc34d40/agent-rpc-worker:staging-2321-570a25b7c9de-20261214`.
The registry returned digest `sha256:f56dc61b86e9fc25c13c65dce3bc7e54bb6c66df95675cf6cc24c526d962f9b0`.
The protected secret metadata was checked at 14 December 2026 14:59:55 UTC. The local deadline is 14 March 2027.
The secret value is not recorded. No stable release tag, hosted release, or Worker deployment ran.

The CodeQL alert at the issuer success output is tracked in [the PR 2321 check record](../../must-fix.md).
Tower's CodeQL fix is included in checker commit `8fd145bd5`. Recheck CodeQL after integration.
WireGuard 0.0.12 is published. Pin commit `2e7137776` passes the offline operator CLI check.
The final independent registry-backed Sandbox consumer check remains open under #2320.

## Offline version 6 catalog check on 14 December 2026

The exact offline fixture check passes at the current integrated source.
`cargo test --locked --offline -p foundation_ci --test integration release_tools::sandbox_preset_manifest_completes_the_version_six_set -- --exact` passes 1 of 1.
It creates seven preset entries and validates the version 6 catalog with fixture archives and digest-pinned image references.
This checks the producer structure. It does not verify production archives, image digests, or registry uploads.
Manual run [49248867751](https://github.com/ewe-studios/ewe_platform/actions/runs/49248867751) passes package builds, both native preset builds, and boot proof.
The run uses `sandbox_only=true`. It skips private preset inputs and the version 6 catalog.
The owner-reviewed `sandbox-image-push` environment has reviewer `influx6` and tag rule `agent_sandbox-v*`.
It now holds a temporary login used for the one staging push. Its local deadline is 14 March 2027.
The release remains blocked on a successful stable-tag producer and version 6 catalog run.
The final registry-backed Sandbox package check remains open under #2320.

## Isolate the Cloudflare release destination on 14 December 2026

Master `673cf2719` uses the old `SANDBOX_PRESET_CLOUDFLARE_STAGING_REPOSITORY` variable in an unprotected legacy image job.
The follow-up uses `SANDBOX_RELEASE_CLOUDFLARE_IMAGE_REPOSITORY` only in the protected release path.
Master has no reference to the new variable name.
The variable points to `registry.cloudflare.com/88ed2dbb1a668225d78a1fac7fc34d40/agent-rpc-worker`.
The protected `sandbox-image-push` environment requires reviewer `influx6` and accepts `agent_sandbox-v*` tags.
It has no secrets. The repository has no Cloudflare secret names.
The workflow has no Cloudflare account token and no push credential was created.
The new variable does not change the behavior of current master.


The nested Firecracker lock and the Cloudflare registry pins are integrated on the follow-up branch.
All four locked metadata checks pass for the root, Firecracker, Sandbox demo, and Worker manifests.
The nested Firecracker workspace uses the versioned ext4-view workspace dependency. It does not need a local path patch.
`foundation-ci check-lockfiles` builds, then stops on the unrelated Foundation UI Component Explorer web lockfile.
Do not edit that UI lockfile in this sandbox task.

## Strict sandbox profiles on 14 December 2026

Draft `0b921332a` passes Linux strict all-targets Clippy for `cloudflare,testing`, `slave,cli,testing`, and `images,docker,testing,slave`.
The profile logs are in `/home/darkvoid/EweStore/workspace-tests/host-specs-1581-1626-draft-0b921332`.
The image importer passes all 15 tests. The invalid-timestamp regression confirms that no image publishes after rejection.
Mac master `c090346bc` passes all 30 `cli,testing` Create tests, including the three cases in #1736.
GitHub closed #1736 after this check. Issues #1660 and #1701 are closed after their exact master profiles passed.
Issue #1581 remains open until master verifies the draft fix. Issues #1626 and #1629 are closed after master and strict profile verification.

The Mac package build for `agent_sandbox-v0.0.10` passes at source `9d8169ee1`.
The archive inventory, internal checksums, installer, guest helper, private libkrun probe, and signing entitlement checks pass.
Draft release 481109904 contains the 58,520,507-byte archive and its checksum file.
The remote archive digest matches the local file: `51fd658fe708311c11247b8380194376233a27000083e11b1e37ea078b9b9967`.
The release stays unpublished, and no tag ref exists.
The Kiri Arm64 container can see the worktree, but it has no `/dev/kvm` device.
Use the approved Debian 13 nested host for Arm64 boot checks.
The first Kiri package attempt stopped before compilation because the container image lacks `rustup`.
The retry installs the pinned toolchain into a temporary build cache.

The candidate fix already used injected context identifiers for image test directories.
Its registry test already names the decoded byte count `uncompressed_bytes`.
I preserved both changes while I applied the remaining feature gates and assertion fix.

## Strict sandbox feature profiles on 14 December 2026

The #2132 failure came from helpers enabled without the features that contain their callers.
The private JSON helpers now require `deploy-cloudflare-cli` and `native-lan`.
`ImageStore::create_builder_output` now requires `images`.
On Apple Silicon, both locked all-targets Clippy profiles pass with `-D warnings`:

```sh
cargo clippy --locked --offline --profile uat -p foundation_sandbox --all-targets --no-default-features --features installer,guest-services,deploy-cloudflare-cli -- -D warnings
cargo clippy --locked --offline --profile uat -p foundation_sandbox --all-targets --no-default-features --features cli,deploy-cloudflare-cli,native-lan,artifacts -- -D warnings
```

The `images,testing` profile passes 15 importer tests and 7 registry tests.
The `cli,libkrun-runner` all-targets profile passes strict Clippy. Cargo reports one existing unused optional dependency warning.
The combined `foundation-ci check-lockfiles` passed at the earlier #191 checkpoint after the `foundation_tasks` feature boundary changed.
On the current follow-up, it stops at an unrelated Foundation UI example lockfile.
Issue [#2131](https://github.com/ewe-studios/ewe_platform/issues/2131) is closed after exact master verification. Issue [#2132](https://github.com/ewe-studios/ewe_platform/issues/2132) remains open pending hosted checks.

## Hosted failure repairs in draft #2177

The pinned formatter and strict Linux Clippy profiles pass after the crate cleanup.
For #2195, the old guest exits before its error reaches the serial console.
Dark Tower verifies the rebuilt static guest with the hosted Firecracker version, kernel, and root file system.
Saved receipts show all 16 invalid-listener trials passing. The invalid CLI argument and ordinary guest command checks also pass. The hosted replay runs at `511340bb8`.
See the [Firecracker guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#firecracker-on-amd64-linux).

## Verified and merged on 13 December 2026

### [#944](https://github.com/ewe-studios/ewe_platform/issues/944) command cancellation

Dark Tower Linux AMD64 passes 74 guest tests. An early cancellation skips launch.
The executor reaps the selected process and its child. A second command stays active.
A different sandbox cannot cancel the invocation. A disconnect preserves background execution.
Apple Silicon with an Arm64 Linux Docker guest passes the real managed Docker test.
The test cancels one group twice, confirms both exit results, and stops the sandbox.
The local guide describes per-command signals and background requests.

The combined #944/#945 test also passes on Apple Silicon with Kiri Docker 27.5.1 and Ubuntu 24.04 Arm64.
The initial debug guest exceeds the five-second upload budget. A copy with debug sections removed passes in 2.92 seconds.
The test checks the current container state, both command outcomes, and the stopped container.
All 19 Docker simulation tests pass on the same source.
Master `00b57f359` contains the verified managed cancellation change. GitHub records #944 as closed and completed.


Dark Tower boots both guest types and verifies firmware repair. Three startup tests pass for #1707.

The static Dark Tower operator reports 1024 virtual processors. The #2116 fix landed through #2121. GitHub records it as completed.

## Dark Tower on 12 December 2026

The static operator at `6cbd2e4ec` boots a jailed Firecracker guest and a libkrun guest.
Two clients enroll and list hosts while the listener runs. Strict certificate checks pass for both clients and the server.
Master retains the tested enrollment, certificate, and Firecracker startup code. Issues #1704, #1705, and #1707 are closed.

## Version 6 producer follow-up after merged #2291

The native preset jobs in run [49230574615](https://github.com/ewe-studios/ewe_platform/actions/runs/49230574615) failed on both Linux architectures.
The build script could not find `protoc` while compiling ConnectRPC sources.
The workflow now installs the pinned compiler before the package build.
The installer supports Linux x86-64 and Arm64 checksums from `mise.lock`.
Static workflow checks pass 4 tests. The selector passes 8 tests.
The manifest tool passes 3 tests. Credential helper fixtures pass 9 tests.
`actionlint` and `git diff --check` pass.
The next check is a `sandbox_only` workflow run on the verified follow-up head.
Run [49248867751](https://github.com/ewe-studios/ewe_platform/actions/runs/49248867751) passes package, both Linux preset builds, and boot proof.
The manual run skips preset input assembly, version 6 catalog generation, and image publication.
Candidate run [49232893067](https://github.com/ewe-studios/ewe_platform/actions/runs/49232893067) uses older head `67aca7e2`.
Its Linux and Windows package jobs pass. The macOS package job remains active.
The producer and catalog remain unverified until that hosted run succeeds.
Keep the draft release private. Do not issue a token or push an image.

The then-draft #2121 contained the package fixes for #2118 and #2120. Both issues are closed. All eight release tool tests pass on Dark Tower.
The full Apple Silicon package check passes with the Cloudflare command included for #2120. The later release rehearsal is tracked under #2076 and #2194. See the [sandbox guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md).

## Release checks on 13 December 2026

The historical Arm64 package compiles and uploads at `31f1bb5c6`. The installed boot in that run uses AMD64.
The owner accepts Debian Arm64 with nested virtualization on Apple M5. Verify the current signed candidate install before closure.
[Arm64 package](https://github.com/ewe-studios/ewe_platform/actions/runs/48689960928/job/149669039500) · [AMD64 boot](https://github.com/ewe-studios/ewe_platform/actions/runs/48689960928/job/149696141766)

The public v0.0.9 release has 32 assets. Its version 3 catalog has no preset namespaces.
The Worker archive, signed manifest, and named host example archive are absent. The three preset repository variables are absent.
A rehearsal needs a producer artifact with its run identifier, Docker image, and Worker image.
See the [staged release guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md).

The Pages installer returns HTTP 404. The master script accepts a read-only token for official GitHub metadata.
The released script passes the token by standard input and disables redirects on authenticated metadata requests.
The local stub verifies anonymous requests, bearer input, and rejection of the asset host.

The workspace and test crate use Rust 1.98. Open alerts remain for 13 root Cargo lock entries and five Firecracker host lock entries.
Compare each alert with its dependency path before closing #447.
[Repository alerts](https://github.com/ewe-studios/ewe_platform/security/dependabot)

## Build checks on 13 December 2026

Apple Silicon checks `foundation_sandbox/operator-cli` and `foundation_deployment_platform` together with the locked dependencies.
Strict minimal sandbox Clippy passes for all targets. Strict Clippy also passes for the runner-only sandbox library.
The release crate passes 22 tests. The draft contains four changes for the lints discovered in these profiles.
The complete feature matrix remains open.
The two Apple Silicon command profiles no longer report the unused host import.
They still fail strict Clippy on five other checks. Track their repair in #2132.

The Linux diagnostic job now calls the shared pinned compiler installer.
Dark Tower verifies its archive, runs compiler version 36.2, and generates the service descriptor.
Dark Tower runs all seven tests from the original named sandbox selector.


## Native dependency checks on 13 December 2026

The minimal WireGuard build reported two unused desktop network dependencies.
The draft enables the executor, native interfaces, and network dependency with the native mesh.
Apple Silicon builds the minimal, default, standalone WebTransport, and combined WebTransport profiles.
The minimal profile passes 12 configuration and three key tests. The native data-plane test passes.
Neither the old unused-import warning nor the raw-stream warning appears in these checks.

The kernel tunnel timer and relay frame limits remain fixed in source.
Check their configuration contract before modifying the poll loop or frame format.
Keep the outside-network WireGuard handshake and authenticated request for last.

Both Dark Tower Windows containers are active. Keep them unchanged until their owners confirm access.
The Windows staging builder and shutdown readiness still show the reported platform-specific gaps.
The linked operator supersedes the standalone network helper from #1430.

## Installer and readiness check

Apple Silicon builds the test installer with and without images. The guest download fixture only compiles with its reader.
Three control service tests pass. The create stream wakes once on readiness and returns when the source cannot wake it.
Dark Tower passes eight named kernel tests and checks the musl tunnel target. The ioctl request type matches libc.
The checksum-verified v0.0.9 installer keeps the metadata token off curl arguments and disables authenticated redirects.

## Public AMD64 package replay

Dark Tower verifies the v0.0.9 package checksums. The operator creates an Alpine base and commits the Sandboxfile output.
Firecracker boots the result and reads the added file. The test removes both tags and the temporary jail.
The successful replay uses the configured local developer mode with its explicit launch option.
See [the selected kernel guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#published-package-check).

Default jailed Docker import fails the private disk ownership check before unpack. The current static linked candidate reproduces it.
The Sandboxfile replay does not require that import path. The writable import disk lease was tracked separately in #2135. The later protected import verification closed that issue.
The published install also exceeds a 150-second deadline after it prints success in one isolated run. See #2139.
Compare the current signed candidate after the rehearsal.

Apple Silicon passes nine signing and 38 installer fixtures with OpenSSL 4.1.1.
The fixtures use disposable keys. They do not publish a release.

## Hosted follow-up and test results

The branch package rehearsal runs at revision `07eaaaa82`.
It only stages workflow artifacts. The release task requires a tag, and the Worker build uses dry-run mode.
Verify the current Arm64 package job and the AMD64 installed boot when the run completes.
[Sandbox package rehearsal](https://github.com/ewe-studios/ewe_platform/actions/runs/49004728114)

The Apple Silicon parallel Create group passes all 30 tests, including the three cases from #1736.
The hosted Linux diagnostic run passes with the configured test selector.
[Diagnostic run](https://github.com/ewe-studios/ewe_platform/actions/runs/49003116610)

## Release tool and native network review

All eight local release tool tests pass. The fixture verifies version 6 namespaces and a prepared Worker archive.
It also tests draft retry after a failed upload and promotion after signature verification.
The hosted preset producer inputs remain absent.

Dark Tower passes strict lint for the Linux installer test target with Docker test support.
The linked Firecracker and libkrun operator passes physical guest boot and private firmware repair.
At this checkpoint, the hosted Arm64 package and AMD64 install results were still pending. See the current release table in the shared handoff.

For #115, shared stream ownership now protects a live clone. The continuous integration matrix enables the netstack tests.
The mesh still removes suspect peers. Fixed timers, some single-peer routes, and ignored send errors remain.
The outside-network handshake and authenticated request remain the final checks.

## Browser login settings

The Cloudflare registration command passes its checked login seconds to the browser adapter.
Apple Silicon passes the command boundary check and all five managed access tests.
The command keeps its default and range. These tests use local fixtures.

## Windows build checks

The Windows GNU cross-check reproduces the staging directory and shutdown readiness warnings.
The corrected native filesystem and HTTP library profiles compile without those warnings.
The Unix staging mode and shutdown helper still compile on Apple Silicon.
The Windows operator graph drops the libkrun loader. Linux and macOS keep it.
The full Windows WireGuard cross-check needs the MinGW compiler. Native guest verification remains open.

## Checked Firecracker import disk lease

The linked preview imports tar and Docker sources, boots both images, reads each marker, and removes both images.
Dark Tower observes the monitor as non-root with a mode-0600 work disk.
The startup fault, cancellation, replacement, symlink, hard link, mode, and identity checks pass.
The work disk, control group, and identity reservation disappear during cleanup.
The protected Sandboxfile build and readback pass. Apple Silicon passes 12 importer tests.
[Linux import guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#import-on-a-linked-firecracker-host)

## Image verification on 13 December 2026

The Mac passes 92 image tests and the command test for #980.
The default uses a verified receipt for unchanged disks. Explicit verification rejects corrupt bytes under the manual policy.
The portable export check rejects a corrupt cached disk before publication.
See the [verification guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#verify-a-stored-image).

## Windows and operator version on 13 December 2026

A disposable Dark Tower guest runs Windows Server 2022, build 20348.
The locked Rust build of `foundation_wireguard` at `9e2020441` fails with 24 errors.
Unix-only descriptor imports and `TcpListener::as_raw_fd` remain unavailable for #529.
The Windows test exclusion remains necessary.

On Apple Silicon, `ewe_sandbox --version` exits successfully and prints the package version for #1848.
See the [staged release guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md).

## Arm64 package and dependency audits on 13 December 2026

The hosted Linux Arm64 release job at `07eaaaa82` produced the staged GNU package.
Its external checksum and all eight internal checksums pass.
An Arm64 Linux container runs the operator and loads its private firmware.
The probe reports zero virtual processors. The container has no Kernel-based Virtual Machine (KVM) device.
The staged GNU Arm64 archive also boots both drivers on nested Debian. Hosted signed release checks remain open.
[Hosted package job](https://github.com/ewe-studios/ewe_platform/actions/runs/49004728114/job/150731052673) · [Arm64 artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/49004728114/artifacts/16631412257)

The RustSec audit at `9bd273a8c` reports 48 workspace entries and 11 linked product entries for #447.
Both audits use advisory revision `9af89d8dc6de67777f9d58b78106c8add835ea2b`.
The workspace now requires Rust 1.98. Current findings still require package updates and dependency-path checks.
[Advisory database](https://github.com/RustSec/advisory-db/tree/9af89d8dc6de67777f9d58b78106c8add835ea2b)

## Guest-root link check on 13 December 2026

All 69 guest tests pass on native Linux Arm64 and emulated AMD64 for #2144.
The original three link tests still run. A new test distinguishes guest bytes from a matching outside file.
Forcing the kernel call to fail verifies the fallback. Removing the process descriptor view verifies its refusal.
[Guest link guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#run-a-program-through-a-guest-link)

## Storage boundary check on 13 December 2026

The hosted sandbox check reports #2154 after image verification imports platform metadata directly.
The file stamp now comes from the native virtual filesystem.
The storage boundary and all ten image store tests passed on Apple Silicon. GitHub later closed #2154.

## Wasmtime maintenance and release proof on 13 December 2026

Apple Silicon passes 18 Wasmtime and 232 platform tests. Eleven existing cases stay ignored.
Android and the full iOS example graph resolve Wasmtime 36.0.24.
The same advisory database reports 39 workspace findings after the patch. The Wasmtime findings fall from nine to zero.
The linked product still has eleven findings. Its lock has a separate repair.
The owner accepts the [Debian Arm64 boot on Apple M5](../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#feature-06-ordinary-arm64-activation-on-apple-m5).
The staged release must pass its own install and clean boot checks.

## Compatible dependency repairs on 13 December 2026

Apple Silicon passes 1,765 network and remote procedure call tests. Three existing cases stay ignored.
Dark Tower links the static Linux operator with the updated independent lock.
The operator loads private firmware, passes the driver checks, and boots the checked Alpine and agent disk.
The workspace audit falls from 48 to 29 findings. The linked Linux audit falls from 11 to two. The property list update removes two more workspace findings.
The remaining linked findings require elliptic-curve and WireGuard dependency updates for #447.
[Linked release guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#linux-execution-host)

## Evidence log

Record the issue, machine, revision, check, result and next action after each batch.
Link the user guide for each sandbox workflow. Report any shared file before you change it.
Keep blocked issues open. Confirm the remote change and GitHub state before you mark an issue complete.


### Operator and release packages

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#2120](https://github.com/ewe-studios/ewe_platform/issues/2120) | high | Closed | Completed after the package smoke included Cloudflare administration. Current staged release gates remain separate. | Include Cloudflare administration in the sandbox package smoke check |
| [#2118](https://github.com/ewe-studios/ewe_platform/issues/2118) | high | Closed | Completed after the release gate accepts the canonical guest asset. | Accept the canonical sandbox guest asset in the signed release gate |
| [#2116](https://github.com/ewe-studios/ewe_platform/issues/2116) | low | Closed | Completed after the Dark Tower probe reports 1024 virtual processors and preserves the configured scheduling limit. | Report the native libkrun virtual processor limit on Linux |
| [#2102](https://github.com/ewe-studios/ewe_platform/issues/2102) | high | Open | Signing and install fixtures pass | Keep Sandbox releases private until signature verification passes |
| [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) | high | Open | One owner-approved local staging push succeeded and its registry digest is recorded above. The temporary login remains in the protected environment until 14 March 2027. Stable-tag producer and version 6 catalog evidence remain pending. | Hosted preset catalog and worker archive do not match the version 6 catalog contract |
| [#2421](https://github.com/ewe-studios/ewe_platform/issues/2421) | medium | Closed | Fixed in [9e5786d0e](https://github.com/ewe-studios/ewe_platform/commit/9e5786d0e). Focused and full release installer tests pass. | Fix release installer fixture socket mode |
| [#2058](https://github.com/ewe-studios/ewe_platform/issues/2058) | low | Closed | Draft dependency graph passed | Windows operator profile reports libloading as an unused dependency |
| [#1848](https://github.com/ewe-studios/ewe_platform/issues/1848) | low | Closed | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1848#issuecomment-7663928142) | Expose the installed sandbox operator version |
| [#1845](https://github.com/ewe-studios/ewe_platform/issues/1845) | high | Open | Staged package and Arm64 boot pass | Install the required LLVM linker for static sandbox packages |
| [#1842](https://github.com/ewe-studios/ewe_platform/issues/1842) | high | Open | Staged package and Arm64 boot pass | Supply Linux UAPI headers for the static sandbox release operator |
| [#1840](https://github.com/ewe-studios/ewe_platform/issues/1840) | medium | Open | Public endpoint absent | Public Sandbox Pages installer still serves the old sample-script path |
| [#1828](https://github.com/ewe-studios/ewe_platform/issues/1828) | high | Open | Draft offline repair verified | Use the trusted private libkrun library directory during the host probe |
| [#1666](https://github.com/ewe-studios/ewe_platform/issues/1666) | medium | Closed | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1666#issuecomment-7663539915) | Released v0.0.8 guest rejects Sandboxfile ADD |
| [#1665](https://github.com/ewe-studios/ewe_platform/issues/1665) | medium | Closed | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1665#issuecomment-7663539176) | Let automated sandbox installs authenticate release metadata |
| [#1663](https://github.com/ewe-studios/ewe_platform/issues/1663) | low | Open | Unused helper absent | Firecracker build reports an unused network error helper |
| [#1660](https://github.com/ewe-studios/ewe_platform/issues/1660) | low | Closed | Exact master installer profile passes. | Gate the SandboxHost CLI import for macOS installer builds |
| [#1701](https://github.com/ewe-studios/ewe_platform/issues/1701) | low | Closed | Exact master native host profile passes. | Gate the sandbox host import by its command users |

### Firecracker startup and recovery

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#1598](https://github.com/ewe-studios/ewe_platform/issues/1598) | Unspecified | Open | Local linked boot passed | Build a self-contained sandbox host with vendored Firecracker source |
| [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580) | low | Open | Task 03 checks the surviving monitor and both socket owners. Linux Arm64 tests pass. Live restart proof remains open. | Firecracker cannot reattach an existing guest after a daemon restart |
| [#1430](https://github.com/ewe-studios/ewe_platform/issues/1430) | medium | Open | Linked route supersedes helper | foundation_sandbox: the test host cannot find the agent-fc-net binary |
| [#981](https://github.com/ewe-studios/ewe_platform/issues/981) | low | Closed | All nine named kernel checks pass on Linux. | foundation_sandbox: the kernel name resolves only the pinned Firecracker name |
| [#1792](https://github.com/ewe-studios/ewe_platform/issues/1792) | medium | Open | Historical package passed | Keep the Firecracker demo build usable when a runner has no Ubuntu package sources |
| [#1686](https://github.com/ewe-studios/ewe_platform/issues/1686) | medium | Open | Rule present; hosted replay pending | Keep KVM permissions during the hosted sandbox agent demo build |
| [#1707](https://github.com/ewe-studios/ewe_platform/issues/1707) | high | Closed | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1707#issuecomment-7657764916) | Preserve durable sandbox state during the Firecracker startup sweep |
| [#2195](https://github.com/ewe-studios/ewe_platform/issues/2195) | high | Closed | Master run [49144444898](https://github.com/ewe-studios/ewe_platform/actions/runs/49144444898) on `c090346bc` passes `firecracker::e2e::e2e_bad_listen_arg`; the test asserts the serial console contains the listener diagnostic. Tower's physical receipts also verify guest power-off and console output. | Keep Firecracker guest listener errors visible during startup |
| [#2204](https://github.com/ewe-studios/ewe_platform/issues/2204) | high | Closed | Master run [49144444898](https://github.com/ewe-studios/ewe_platform/actions/runs/49144444898) passes `standalone_slave_log_level_controls_only_standard_error`, `e2e_bad_listen_arg`, and `e2e_command`. The standalone test asserts debug and trace output appears only on standard error. | Restore standalone slave debug and trace output before listener parsing |
| [#2226](https://github.com/ewe-studios/ewe_platform/issues/2226) | high | Closed | On unchanged master `c090346bc`, full Android all-targets Clippy passes with `no-default-features --features android,testing`. All three Worker REST tests pass without `multi`, and all three binding tests pass with `multi`. CI allows the existing warning debt under #441, including the `Instant::now` test timer. | Gate Worker AI binding tests behind provider feature support |
| [#2006](https://github.com/ewe-studios/ewe_platform/issues/2006) | high | Open | The nested linked Firecracker workspace has `ext4-view` and `foundation_diskimage` lock entries. Its manifest patches `ext4-view` to the workspace reader. Targeted locked metadata, the source tree check, and the full CI lockfile check pass. Keep open for master verification. | Plan job fails on the nested sandbox_firecracker_host lockfile |
| [#2199](https://github.com/ewe-studios/ewe_platform/issues/2199) | low | Closed | The test comment and guide link to each other. The guide index links the Firecracker test directory to the guide. Master run `49144444898` passes the Linux KVM test. | Link the Firecracker listener test to its usage guide |

### Enrollment and readiness

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#1704](https://github.com/ewe-studios/ewe_platform/issues/1704) | high | Closed | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1704#issuecomment-7657763123) | Issue sandbox invites while the service runs |
| [#1705](https://github.com/ewe-studios/ewe_platform/issues/1705) | high | Closed | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/1705#issuecomment-7657764047) | Set the issuer key identifier on managed enrollment certificates |
| [#1594](https://github.com/ewe-studios/ewe_platform/issues/1594) | medium | Open | Legacy gap confirmed | Legacy native enrollment helper omits the required nonce |
| [#1967](https://github.com/ewe-studios/ewe_platform/issues/1967) | low | Open | Gap confirmed | Host credentials reuse the error-message size limit |
| [#1808](https://github.com/ewe-studios/ewe_platform/issues/1808) | medium | Open | Check evidence | WireGuard Create stream can miss the ready guest update |
| [#1250](https://github.com/ewe-studios/ewe_platform/issues/1250) | medium | Open | Mac readiness tests passed | create_with_progress has no readiness, so the create stream waits on a timer |
| [#1794](https://github.com/ewe-studios/ewe_platform/issues/1794) | medium | Open | Check evidence | Diagnose intermittent saved WireGuard probe timeout |

### WireGuard transport

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#2095](https://github.com/ewe-studios/ewe_platform/issues/2095) | low | Closed | Draft profiles passed | foundation_wireguard reports unused native dependencies without features |
| [#1249](https://github.com/ewe-studios/ewe_platform/issues/1249) | low | Open | Tower musl build passed | foundation_nativeapis: the TUN data plane does not build for musl (ioctl request type) |
| [#529](https://github.com/ewe-studios/ewe_platform/issues/529) | medium | Open | Native Windows failure reproduced | foundation_wireguard: does not compile on Windows (Unix-only fd and socket paths) |
| [#331](https://github.com/ewe-studios/ewe_platform/issues/331) | low | Closed | Linux imports are conditional on master. The Mac data plane check passes. | foundation_wireguard dataplane_tests has unused imports on non-Linux hosts |
| [#225](https://github.com/ewe-studios/ewe_platform/issues/225) | low | Open | Gap confirmed | wireguard poll timeouts are constants instead of configuration |
| [#224](https://github.com/ewe-studios/ewe_platform/issues/224) | low | Open | Gap confirmed | wireguard RelayFrame encode panics on a payload over 2048 bytes |
| [#222](https://github.com/ewe-studios/ewe_platform/issues/222) | low | Open | Warning absent on Mac | foundation_wireguard build reports an irrefutable if let warning in netio |
| [#115](https://github.com/ewe-studios/ewe_platform/issues/115) | medium | Open | Partly fixed; gaps remain | foundation_wireguard + netstack: tunnel flapping, misrouting, dead endpoint discovery, socket lifetime, const limits |

### Host creation and builds

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#944](https://github.com/ewe-studios/ewe_platform/issues/944) | low | Closed | Completed on master #2172. Dark Tower guest and Apple Silicon Kiri checks pass. | foundation_sandbox: DockerContainerOps::exec reports pid 0 and refuses signal |
| [#2154](https://github.com/ewe-studios/ewe_platform/issues/2154) | medium | Closed | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/2154#issuecomment-7663574156) | Keep image verification metadata inside the native file boundary |
| [#2144](https://github.com/ewe-studios/ewe_platform/issues/2144) | high | Closed | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/2144#issuecomment-7663573457) | Preserve guest-root path containment under Linux emulation |
| [#980](https://github.com/ewe-studios/ewe_platform/issues/980) | low | Closed | [Closed with evidence](https://github.com/ewe-studios/ewe_platform/issues/980#issuecomment-7663928823) | foundation_sandbox: ImageStore::resolve does not re-check the root image digest |
| [#1736](https://github.com/ewe-studios/ewe_platform/issues/1736) | high | Closed | Master `c090346bc` passes 30 `cli,testing` Create tests, including every reported case. | macOS sandbox Create tests hang in the CLI profile |
| [#1629](https://github.com/ewe-studios/ewe_platform/issues/1629) | high | Closed | Master package check and the exact CLI formatting check pass. Unrelated image import ordering remains outside this issue. | Malformed sandbox create arguments break dependent package builds |
| [#1626](https://github.com/ewe-studios/ewe_platform/issues/1626) | medium | Closed | Both strict all-targets Clippy profiles pass on master and the integrated branch. | Sandbox Clippy fails in feature combinations without the CLI |
| [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) | high | Open | Three Linux strict profiles pass. Image importer tests pass 15/15. Keep open until master verification. | Sandbox finite feature profiles expose strict Clippy failures |
| [#2128](https://github.com/ewe-studios/ewe_platform/issues/2128) | high | Closed | Draft Clippy passed | Check the static libkrun archive request without a constant assertion |
| [#2129](https://github.com/ewe-studios/ewe_platform/issues/2129) | high | Closed | Draft Clippy passed | Remove redundant must-use from the pinned sandbox image result |
| [#2130](https://github.com/ewe-studios/ewe_platform/issues/2130) | high | Closed | Draft Clippy passed | Document the errors from the no-TLS HTTPS fallback methods |
| [#2131](https://github.com/ewe-studios/ewe_platform/issues/2131) | high | Closed | Exact master `c090346bc` passes locked strict runner-only all-targets Clippy with `cli,libkrun-runner`. Cargo reports one existing optional dependency warning. | Initialize the retained libkrun firmware handle |
| [#2132](https://github.com/ewe-studios/ewe_platform/issues/2132) | high | Open | Both exact strict profiles pass on the integrated draft. Image importer 15/15 and registry 7/7 pass. Keep open pending hosted checks. | Restore strict lint checks for two sandbox CLI profiles |
| [#2134](https://github.com/ewe-studios/ewe_platform/issues/2134) | high | Closed | Draft profile checks passed | Gate the guest download fixture by the image installer |
| [#2135](https://github.com/ewe-studios/ewe_platform/issues/2135) | high | Closed | Draft physical verification passed | Lease the private writable disk for a jailed Firecracker image import |
| [#2137](https://github.com/ewe-studios/ewe_platform/issues/2137) | high | Closed | Draft boundary check passed | Keep Cloudflare browser timeout construction out of the CLI boundary |
| [#2138](https://github.com/ewe-studios/ewe_platform/issues/2138) | low | Open | Draft Windows cross-check passed | Keep the reactor out of the native VFS-only dependency graph |
| [#2139](https://github.com/ewe-studios/ewe_platform/issues/2139) | medium | Open | Published issue reproduced | Published Linux Firecracker installer can stay running after success |
| [#1572](https://github.com/ewe-studios/ewe_platform/issues/1572) | medium | Open | Mac dispatch tests passed | Local sandbox run requires a remote address |

### Platform dependencies

| Issue | Severity | GitHub | Work state | Source title |
| --- | --- | --- | --- | --- |
| [#447](https://github.com/ewe-studios/ewe_platform/issues/447) | high | Open | The compatible subset is on master through #2157. Workspace and linked Firecracker audits improved. Residual crypto and resolver upgrades remain open. | Dependencies: a stale rust-version makes the resolver hold back security fixes, so Dependabot fails on every run |
| [#2056](https://github.com/ewe-studios/ewe_platform/issues/2056) | low | Closed | Draft Windows cross-check passed | Windows build reports an unused mut in the native staging directory helper |
| [#2057](https://github.com/ewe-studios/ewe_platform/issues/2057) | low | Closed | Draft Windows cross-check passed | Windows build leaves ShutdownRequested unused in the HTTP server |
| [#1820](https://github.com/ewe-studios/ewe_platform/issues/1820) | low | Open | Isolated targets in use | Investigate Cargo dependency metadata mismatches between shared target snapshots |
| [#1693](https://github.com/ewe-studios/ewe_platform/issues/1693) | medium | Closed | Hosted and Tower checks passed | Install the Protocol Buffers compiler for Linux diagnostic tests |
| [#1588](https://github.com/ewe-studios/ewe_platform/issues/1588) | medium | Open | Tower strict check passed | Installer Linux test helpers fail the strict lint gate |

### Version 6 installer fixture checks on 15 December 2026

The focused version 6 producer fixture passes 1/1 and emits seven preset rows from synthetic archives and digest-pinned image references. It proves catalog structure only.
The `foundation_sandbox` release installer suite passes 7/7 with installer, images, testing, and libkrun features. This includes the version 6 install and catalog cache cases.
The first run found that the embedded catalog test server read accepted sockets in nonblocking mode. The fixture now switches each accepted stream to blocking mode before reading. The focused regression, full suite, formatting check, and `git diff --check` pass.
No production version 6 catalog or input manifest was generated. This run had no source-matched registry images. No credentials, upload, stable tag, or deployment was used. Keep #2076 open for the real producer and catalog proof.
Issue #2330 remains open. Both nested lock checks pass on this draft, but master still has the older lockfile. Verify after merge before closing it.
