# Specification 99 progress

## Archive review on 21 December 2026

All 12 requirements pass. The December 16 installation and publication records close the December 15 packaging gap.
The [version 6 installation](../77-foundation-platform-sandbox/progress.md#linux-version-6-installation-on-16-december-2026) verifies the catalog and the Firecracker guest response.
The [signed release](../77-foundation-platform-sandbox/progress.md#published-version-0010-on-16-december-2026) includes both Linux operator packages and both guest executables.
See the [installation guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#verify-the-installed-agent-preset).

## 2026-12-07

Status is under review. Issue 1598 schedules the work for later.
The draft records the current runtime and API pin mismatch.
It now requires one stable release commit for the installer runtime, vendored source, and driver API.
The draft requires joint upgrades, regeneration, and continuous integration (CI) rejection of drift.
[Current pin mismatch](https://github.com/ewe-studios/ewe_platform/issues/1602)
The existing installer and Firecracker demo remain the available delivery paths.
The owner must review the open decisions before implementation starts.
[Scheduled issue](https://github.com/ewe-studios/ewe_platform/issues/1598)

## 2026-12-10

The owner approves implementation.
The integration branch records the upstream submodule at `90f750c9a2cf77a1857f70b997de928da6e315e3`.
This commit identifies the source import.
The worker checks stable release `v1.18.0` before updating the shared revision.
The linked host still needs build and guest tests on Linux AMD64 and Arm64.

### Shared stable revision

The installer, source submodule and generated interface select Firecracker 1.18.0.
The stable tag resolves to `eaf83bb718a559d324613d566eaf776b31a62340`.
The earlier source import stays in Git history.
The tag, source interface and published release digests agree.
The linked host acceptance remains in progress.

The exact follow-up build checks the stand-alone Firecracker and operator profiles.
The 30 Firecracker driver tests pass on Dark Tower.
The interface conversion produces 48 schemas and 27 paths and matches the tracked file.

### Linked runtime

The Linux product builds one executable in a separate Cargo workspace.
The private monitor and network helper run as processes of `ewe_sandbox`.
The embedded guest uses only `cli,slave`. It has no Firecracker dependency.
The build task verifies the upstream lockfile, interface and syscall policy files.
It applies three ordered patches before Cargo resolves the product lockfile.

Dark Tower runs the AMD64 hardware virtualization check.
The stable official monitor and linked monitor pass the same two-guest lifecycle.
Each Python service returns its own guest identifier on a separate published port.
The second service stays available after the first clean stop.
Both monitor processes, published ports and run directories close after stop.
The disk keeps its original digest.
The kernel reports seccomp mode 2 and one active filter on every monitor thread.

The linked staged operator installs and checks Firecracker without downloading an external monitor.
The named kernel reports Linux 6.1.155.
The private role fails when the process starts without its inherited channel.
The linked build has no shared Firecracker library.

The Apple M5 starts a separate Arm64 Linux test host.
Linux 6.12.121 reports Kernel-based Virtual Machine (KVM) application programming interface version 12.
The test creates and closes an empty KVM virtual machine.
Tower cross-builds the Arm64 GNU operator with Rust 1.98.0 and the Debian GNU linker.
The linker preserves the Cortex-A53 mitigation.
The exact executable SHA-256 is `179956219eb534b863108ef2b9cb0649da018bbc5b98535720c8c6c2947e21a3`.
The M5 Linux host runs both guests. Each service returns its own identifier.
Both monitor processes use the expected production filter.
The second service remains available after the first clean stop.
Both ports and processes close. The Python image digest remains unchanged.

Public releases continue to use the existing package.
A manual sandbox-only workflow can build the staged linked package.
The production review must select an upstream jailer or equivalent process constraints.
[Linked monitor shutdown defect](https://github.com/ewe-studios/ewe_platform/issues/1791)

### AMD64 package measurements

The comparison uses Rust 1.98.0 and the full GNU operator features.
Both host builds use release optimization, abort on panic, and remove debug symbols.
Transfer sizes use `gzip -n` for each file.

| File | Bytes | Compressed bytes |
| --- | ---: | ---: |
| External-monitor operator | 53,437,792 | 18,303,522 |
| Official Firecracker 1.18.0 executable | 3,921,872 | 1,580,645 |
| Linked operator | 60,154,960 | 20,632,905 |
| Embedded guest | 4,229,896 | 1,769,308 |
| Existing separate guest | 5,118,408 | 2,119,950 |
| Python guest image | 134,217,728 | 17,630,688 |

The sparse Python guest image uses 54,480,896 bytes on disk.
Both monitor routes use the same unchanged image.
The linked host adds 748,738 compressed bytes and removes the separate monitor download.
The Linux release stages a distinct standalone slave under the same operator tag.

A private host test without `/dev/kvm` fails before the monitor starts.
A malformed kernel fails after monitor startup and leaves no transient run directory.
A broken-pipe signal leaves the guest running. A hangup ends the monitor and helper.
A controller killed during a live guest also ends its monitor and helper.

### Arm64 package measurements

The Arm64 builds use the same Rust version and release settings as AMD64.
The GNU cross-build uses the Debian C library and keeps the Cortex-A53 mitigation.
The monitor and its Python guest run on the Apple M5 Linux test host.

| File | Bytes | Compressed bytes |
| --- | ---: | ---: |
| External-monitor operator | 49,576,832 | 17,794,960 |
| Official Firecracker 1.18.0 executable | 3,623,592 | 1,463,012 |
| Linked operator | 53,757,296 | 19,194,217 |
| Embedded guest | 3,584,608 | 1,663,526 |
| Existing separate guest | 4,299,976 | 1,989,035 |
| Python guest image | 134,217,728 | 17,936,601 |

The transferred Arm64 Python disk uses 134,217,728 bytes on disk.
The linked operator uses 63,755 fewer compressed bytes than the external pair.
These measurements use the first verified linked binaries before the KVM worker change.
The Arm64 guest repeats the two-service test with only the operator in its program directory.
Both guests report `aarch64` and Linux 6.1.155.

### Preview acceptance for the reviewed candidate

The candidate is `6aeccaa7b050c504e0945833c4bd52ef9f682bc3`.
The packaged AMD64 executable has SHA-256
`69a7bec7a5e354c1ec4b7ed9fee95d259918c40a92c8312d3d21d0b16229d885`.
The rebuilt Arm64 executable has SHA-256
`c467d07152928556afcd3fbeff89158d9d48441d4ba0911570d76412e5616867`.

| Acceptance check | Evidence and scope |
| --- | --- |
| Linked host and public commands | The staged package installs its guest and boots without an external monitor. Public help omits the private role. Direct execution of that role fails. |
| Build targets | The complete GNU operator builds for AMD64 and Arm64 with Rust 1.98.0. The linked workspace is excluded from the platform workspace. |
| Existing driver | All 14 focused Linux libkrun driver tests pass. The Tower has no system libkrun library for a physical boot. |
| Shared stable revision | The package, installed external override, submodule and driver use Firecracker 1.18.0 from the same stable commit. |
| Drift rejection | The check rejects a different submodule revision, a changed API digest and a changed filter. All 41 nested locks pass. Continuous integration (CI) compares regenerated driver files with Git. |
| Runtime API | Each networked guest uses instance inspection, machine configuration, boot source, disk, network, virtual socket and instance start. The configured guest then accepts execution and stop. |
| Kernel refusal | The AMD64 package rejects an absent device and a device that refuses the KVM control call. It starts no monitor and creates no transient run. |
| Network continuity | The AMD64 package and tested Arm64 host return both guest identifiers on separate loopback ports. The second guest remains available after the first stops. |
| Startup and timeout | An invalid kernel and a paused monitor both fail on AMD64. The timeout occurs during application programming interface (API) startup. Both children and transient files are gone. |
| Signals and controller exit | A broken-pipe signal leaves the guest active. Hangup and controller loss stop the linked monitor and helper. Restart removes the stale run directory. |
| Installed override | The same AMD64 package selects the verified upstream executable with `EWE_FIRECRACKER`. Both guests pass the same network and clean-stop checks. |
| Production filters | Both architecture builds use the recorded upstream policy bytes. The host reports seccomp mode 2 and one filter for each checked monitor thread. |
| Lean guest | The locked `cli,slave` dependency trees exclude Firecracker and deployment crates. Both static executables run the guest command path. |
| Packaging decision | The tables give measured binary and disk sizes. The full operator and standalone slave share one release tag. Public tag authorization and linked host confinement remain separate. |

The physical tests use the production syscall filters in preview packages.
They do not validate a production jailer or equivalent filesystem and identity isolation.
Per-stage cancellation coverage remains separate from the proven startup, timeout and controller failures.
No linked public release is enabled.

The exact Arm64 candidate runs on the Apple M5 Debian host with kernel 6.12.121 and nested KVM.
Both guests report Arm64 and Linux 6.1.155. Each service returns its own identifier.
The second service stays reachable after the first guest stops. Both ports then close.
Both monitor processes and transient directories disappear. The source disk keeps its checksum.

## Consolidated preview verification

The integration keeps the external Firecracker monitor as the default for tag builds.
The linked preview requires the manual sandbox-only and linked-preview switches.
Root metadata and all 41 nested lock checks pass. The Firecracker-only profile compiles.
The operator profile passes strict lint. All 31 Firecracker driver tests pass.
The cancellation test covers four progress stages and the unconsumed ready result.
It checks the monitor, run directory, and a later successful launch.

The exact packaging source is `b75e49d0b41cf717aaa35601f6052b7166b38f4f`.
The packaged linked AMD64 executable has SHA-256
`6cd7e37b76663b6af0a983451e0ef1c17ab7333afab21cb6e410ef8f25e7c1d7`.
The staged guest installs after the output replacement fixture changes its source copy.
The static executable has the expected architecture and guest command interface.
Both physical Tower guests return their own responses and clean up their processes and ports.
The separate Arm64 proof applies to the reviewed worker binary recorded above.

The physical cancellation check confirms a bound port before the client disconnects during Booting.
The monitor and helper then exit. The run directory and port are removed.
The same controller reuses the port to boot and stop a guest with Linux 6.1.155.
The temporary Arm64 Linux host shut down. Its raw disks and temporary boot files are removed.
The ordinary AMD64 archive passes its checksum and installs the external Firecracker monitor.

## Reporter lock and musl build

The separate linked product lock includes the operator's Cloudflare zone dependency.
Locked root and product metadata pass. The plan selects the sandbox package.
All 41 nested lockfiles pass. GNU operator strict lint and 31 driver tests pass.
The static end-to-end guest builds for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`.
Both guest files pass the static executable and architecture checks.
[Musl build issue](https://github.com/ewe-studios/ewe_platform/issues/1800) · [Linked lock issue](https://github.com/ewe-studios/ewe_platform/issues/1801)

## Standalone slave release asset

The Linux package stages the full operator archive and the standalone slave as two release assets.
Both assets use the same tag and have their own checksums.
The standalone asset runs in containers and guest operating systems.
The full operator also carries its lean embedded boot guest.

The staged AMD64 standalone executable has SHA-256
`3d664dc88f69e592a97fe5e48bd062dd497755b7c9bcc37f264b8e107d63fcb7`.
The staged Arm64 standalone executable has SHA-256
`e1d9c1554266bf03f4aa764b02660c2cd6b50ef5009ecea4555843c810986ad8`.
Both static files match their expected architectures. Both accept service manifests and reject operator commands.
The AMD64 package test also runs commands and manifest services.
The Arm64 interface check runs inside a Linux Arm64 container on the Apple M5.

## Check the guest on its operating system

The package script checks the guest executable format, architecture, dependency graph, and checksum on Linux and macOS.
Linux builds also run the guest command checks on the matching architecture.
The focused shell check covers macOS Arm64 and both Linux host targets.
The actual Arm64 Linux guest passes the static check on the Apple M5.
The old invocation fails on macOS. The corrected gate passes with the same file.
The command checks run with that file in an Arm64 Linux container.
The hosted package matrix checks the complete archive.
[macOS package defect](https://github.com/ewe-studios/ewe_platform/issues/1807)

## Approve the linked jailer plan

The owner approves linked jailer implementation and verification.
The operator will use its own static executable for the jailed monitor.
The pinned upstream jailer starts the same pilot monitor bytes on AMD64 Linux.
The jailed pilot API answers with version 1.18.0 and the fixture removes its resources.
The full operator and real two-guest confined run remain in progress.
[Approved linked jailer plan](linked-jailer.md)

### Linux tunnel request type

Issue #1815 has a portable request type at the Linux tunnel boundary.
The GNU build passes strict lint and seven data-plane tests.
Two existing privileged tests stay ignored.
Both AMD64 and Arm64 static linked operators compile with this change.

### Linked jailer acceptance

The staged static operator uses Firecracker and the upstream jailer at 1.18.0.
The ordinary GNU operator keeps its existing drivers.
The host administrator controls direct launch. The request uses `--unjailed`
only when that host allows it.

An isolated AMD64 test on Dark Tower installs the verified jailer from the
official archive with a staged release catalog. Both guests boot and publish
distinct responses. Stopping one leaves the other ready. The test checks
separate root inodes, user and group identifiers, cgroups, and monitor filters.
Stopping both removes their monitors, sockets, ports, cgroups, and jail roots.
The operator uses the actual running build after the executable path changes.

A damaged or absent jailer fails with no direct launch. A later valid create
succeeds. Killing the isolated controller also cleans up its guest.
A host that denies direct launch rejects the flag before deployment upload.
An allowed direct deploy succeeds. Repeating that deploy without the flag
starts a jailed replacement, even when the uploaded disk bytes are identical.
The AMD64 direct create and run commands and the jailed run command also pass.

The exact macOS package check for issue #1807 passes on `629891632`.
The [release validation](https://github.com/ewe-studios/ewe_platform/actions/runs/48459481180)
passes all four platforms, catalog verification, and an installed AMD64 boot.

The equivalent Arm64 test passes in a disposable Debian Linux 6.12.121 host
on Apple M5. The host creates a real kernel virtual machine (KVM) before
testing its two guests. Both guests report Arm64 and Python 3.12.16.
The patched host gives the selected identity access to its private tunnel
device before the jailer starts. Issue #1823 tracks that correction.
The staged operator checks the matching official Arm64 jailer.

| Check | AMD64 on Dark Tower | Arm64 in Apple Virtualization |
|---|---|---|
| Default jailed create and one-shot run | Pass | Pass |
| Authorized direct create and one-shot run | Pass | Pass |
| Default and authorized direct deploy | Pass | Pass |
| Authenticated network request without direct permission | Rejected before preparation | Rejected before preparation |
| Flag used with Docker | Rejected | Rejected |
| Missing or damaged jailer | Rejected with no fallback | Rejected with no fallback |
| Failed launch recovery and controller-exit cleanup | Pass | Pass |
| Two published services and independent stop | Pass | Pass |

The tested AMD64 operator digest is
`0d17b13c5b5f4b5105e4e8624412fe3b6991b1effbd3e25c59ce7e001e4bb78c`.
The tested Arm64 operator digest is
`1171f72c8027e37a9cb36a05cc60f293d03610bfc72d06a1dc3ad5b3cf5a6251`.
This records staged static runtime acceptance. The full GNU release still
needs a verified production packaging choice that retains libkrun.

### Linked hardware probe request type

Issue #1800 verifies the request type correction in `1ea14128be`.
The hosted [static guest build](https://github.com/ewe-studios/ewe_platform/actions/runs/48468715564/job/148887983854)
passed at `8c0e8f99b`. A later trace assertion in that job failed separately.
The [downloaded Firecracker demo](https://github.com/ewe-studios/ewe_platform/actions/runs/48468715564/job/148896517679)
passed at the same revision.
The exact GNU operator from `1850c477e` passed
`install --driver firecracker --check` on a physical Linux host.
It reported linked Firecracker 1.18.0, an available kernel virtual machine
(KVM), and successful attachment of a private network device.
Its SHA-256 is `7f1a5deefa13cfe43a704b7b85ecbaba0ed6194729a74812e1ffbdbb8171e061`.

## Full operator archive experiment

The static linked operator and its private GNU libkrun companion pass on clean Debian 13.
The hosts use the GNU C library version 2.41 and have no global libkrun installation.
The AMD64 host uses a hardware-accelerated nested Linux guest on Dark Tower.
The Arm64 host uses Apple Virtualization on M5.
Both hosts create a Kernel-based Virtual Machine (KVM) through interface version 12.

The archive contains the full operator, one private host runner, libkrun, and its firmware.
Both builds use libkrun 1.19.4 at revision `728df8125077d0db44265f6e997c72b81b65c015` with block and network support.
Both use firmware version 5.5.0 from the signed Debian package index.
Each extraction verifies all four regular file digests and administrator ownership.
The private runner loads archived libkrun and firmware.
The operating system supplies the loader, C library, and compiler runtime.

| Debian 13 host | Archive bytes | Secure Hash Algorithm 256 (SHA-256) digest |
|---|---:|---|
| AMD64 | 30,088,763 | `0fa4d3382e8d2c754e791a56f0081daedfd2058f15aa7ebb32b5c95bcff22beb` |
| Arm64 | 38,683,980 | `2b7008d5f60bf0523138aad2e2b4bf786bfe7d0c27b629584e409dc6ab544df7` |

The installed operator checks both drivers through the ordinary installer.
Default Firecracker launches the same executable through the verified upstream jailer.
The test checks the monitor executable identity, jail root, and active syscall filters.
The libkrun test checks the runner and library mappings.
Both guests run Python 3.12.16.
Normal stop removes the guest resources and leaves an empty list.

The Arch Linux experiment verifies both package forms on the same AMD64 host.
The static archive with a private companion is 30,607,923 bytes.
The GNU archive with a protected loader and libraries in each jail is 34,360,376 bytes.
Both run Firecracker and libkrun without library overrides.
The Debian experiments verify the smaller layout against a common baseline.

The public package and downloader keep their current behavior.
The installation and update of a protected package prefix still need owner approval.
The ordinary user install must continue to support clients and authorized direct launch.

## Firecracker image build launch modes (#1834 and #1835)

The installer now tests a real ADD step with the same launch request as the final guest.
The GNU preview used explicit direct mode. The host also rejected that request when its policy denied it.
The static operator used its default jail policy.
Both installed AMD64 operators built the image and ran its added program.
Both retained the source image's owner, mode, and digest.
A jailed RUN step returned its deliberate exit code 42 and removed its private snapshot and jail.
The focused Sandboxfile simulator passes all 12 tests. Linux operator strict lint passes.

### Sandbox 0.0.9 version preparation

The sandbox crate now declares version 0.0.9 for the operator and Linux guest.
The package tag for the next release is `agent_sandbox-v0.0.9`.
Locked Cargo metadata passes for the root and all four affected nested workspaces.
The tag workflow checks that the verified source is part of remote master.
The package and publication checks are pending.

## Versioned Linux release package

The owner approves the static full Linux operator and its private GNU libkrun runner.
The downloader checks the archive, verifies every package member, and publishes one version directory.
The command link selects the complete version. An older version remains available to active processes.
The public 0.0.8 single-executable archive still installs in the legacy layout.
The installer fixture verifies fresh installation, reinstall, update, malformed members, and checksum failure.

The AMD64 0.0.9 package command completes on Dark Tower.
It checks the operator and standalone slave, builds both guests and kernels, and builds the tagged operator.
Verify the AMD64 archive with SHA-256 `896edb25ecc569e2845989128fe4b88b729652d1426245b709dc5c831e642cd7`.
Verify the standalone AMD64 slave with SHA-256 `b54094cb951851bc39df92dcbfb157248f583b563c0b7ff7964e8481d96c19d3`.
The installed AMD64 archive passes default jailed Firecracker, libkrun, and a real ADD step.
The isolated Debian 13 test guest uses GNU C library 2.41 and has no global libkrun.
The local catalog uses the newly built AMD64 assets and prior verified Arm64 archives.
It is a test fixture, separate from the hosted release matrix.

The Arm64 archive combines the cross-built 0.0.9 operator and runner with the verified private runtime libraries.
The archive uses the earlier pinned Arm64 firmware and libkrun builds.
The Debian 13 guest on Apple M5 verified default jailed Firecracker, libkrun, a real ADD step, and cleanup.
The Arm64 archive SHA-256 is `9b87df2e2d663ed91c6fe54b850cd2b89cf5f447a3140107424d11aaff599907`.
The standalone Arm64 slave SHA-256 is `84d3afa0da43d319383290fe06f9fdfe7e0715bbd3f3dcfc885ad14c0f1a306a`.
The hosted matrix still checks the native Arm64 package recipe.

The integrated Linux source passes strict lint, five boundary tests, and twelve Sandboxfile tests.
Three linked-jailer tests also pass.

Run the nonpublishing package matrix on the signed integration candidate before creating the public tag.

### Production release package runner checks

The production-shaped check at `d2b75a939` reached the package matrix.
The AMD64 job stopped at Linux tool installation. The Arm64 job stopped during
the static operator build. The catalog and installed boot require both package
jobs. [Release check 48504990895](https://github.com/ewe-studios/ewe_platform/actions/runs/48504990895)

Both Linux package jobs now use Ubuntu 24.04. The full Linux package build
gets the Linux user-space application programming interface (UAPI) headers in
a separate include directory. The installer, catalog, and boot steps remain
in the workflow. Hosted validation is pending.
[#1792](https://github.com/ewe-studios/ewe_platform/issues/1792)
[#1842](https://github.com/ewe-studios/ewe_platform/issues/1842)

### LLVM linker for static release packages

Both Linux package jobs at `c9be94f63` passed tool installation and kernel
header setup. They reached the static operator link. The runner could not
find the LLVM linker (LLD). The release recipe now installs LLD and exposes
the compiler's target-prefixed linker name. Hosted packaging is pending.
[#1845](https://github.com/ewe-studios/ewe_platform/issues/1845)

### Arm64 release operator link

The Arm64 package linked its operator and verified the private runtime libraries.
The package guard rejected an ELF interpreter in the operator (issue #1855).
The production Arm64 build now tells the compiler driver to omit the interpreter.
The existing guard still checks the packaged executable.

An Arm64 link probe reproduced the guard failure and passed after the fix.
Five shell checks verified which build commands receive the linker option.
A hosted package replay remains necessary.

### Verify the packaged runtime without a source toolchain

The production-shaped check at `9bc27b9f` built all four archives and verified the release catalog.
The installed-boot job called the optional Ubuntu source example setup (issue #1868).
That command required Cargo before the ordinary runtime install ran.

The workflow now installs the packaged runtime and catalog without the optional setup.
It retains Firecracker, libkrun, and the Sandboxfile program build and boot checks.
The operator guide identifies the optional build-tool command separately.

[Production-shaped check](https://github.com/ewe-studios/ewe_platform/actions/runs/48534129013)

A separate Linux host installed the exact staged packages and catalog with Cargo and rustup unavailable.
It booted libkrun and the Firecracker 6.1.155 guest.
It built the guide program from its Sandboxfile and booted the resulting image.
Both guest drivers stopped and left no test jail or child control group.

### Production package and installed boot verification

The nonpublishing workflow passed on commit `43cdf55350e82f01b094c8d841f4b66a0a79e3ea`.
It built packages for Linux x86-64, Linux Arm64, macOS Arm64, and Windows x86-64.
It assembled the version 3 catalog with four image archives and four kernel archives.
The catalog checksum is `1022633964c25c5b0dc758bf701e782770f497333a5b4abea009042d08c5cdc4`.
[Nonpublishing release workflow](https://github.com/ewe-studios/ewe_platform/actions/runs/48548562287)

The installed Linux x86-64 operator verified both drivers.
The libkrun guest returned `libkrun-guest`.
Firecracker returned Linux `6.1.155` and `release-guest` from a jailed guest.
The installed operator built an image with a Sandboxfile `ADD` step.
The built guest returned `Hello from your program.`.
[Installed boot job](https://github.com/ewe-studios/ewe_platform/actions/runs/48548562287/job/149205942564)

A separate local run installed the same archive and catalog with Cargo and rustup unavailable.
It repeated both driver checks and the Sandboxfile check.
The local test removed its private jail and control group.
The staged macOS install passed signature verification and opened `ewe_sandbox` from a new Zsh session.
This workflow did not publish a release.

## Published release 0.0.9

The signed tag names master commit `31f1bb5c64c015f09e31ee09ab961ab1f303700c`.
The four platform packages, catalog, installed guest test, and release attachment passed.
The public release has 32 assets.
[Release workflow](https://github.com/ewe-studios/ewe_platform/actions/runs/48689960928) ·
[Public release](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.9)

A fresh macOS home installed the public operator and opened its command help.
Dark Tower installed the public catalog and fetched the runtime assets.
The jailed Firecracker guest returned Linux `6.1.155` and Alpine `3.22.8`.
The libkrun guest returned `libkrun-release`.
The test confirmed cleanup of the private jail and control group.

## 2026-12-12

### Release manifest signing

The `scripts/sandbox/sign-release.sh` script builds `operator-release.json`.
It hashes each release asset as a stream and sorts the entries by name.
It signs the manifest with ML-DSA-65.
It verifies the signature with the public key in the same run.
It uploads only the manifest and the signature with `gh release upload`.
The script fails closed. It publishes nothing when a check fails.
The limits are options. `--max-asset-bytes` defaults to 268435456 bytes.
`--max-manifest-bytes` defaults to 1048576 bytes.

The public key is `scripts/sandbox/release-key.pub`.
The key ID is `58299b457800e7e0a3a6b696b5c5f2fa09f1fbef28d334ffc1058c16108f14cc`.
The private key is the document item `ewe-platform-release-signing-key`
in the `ewe-platform-release` vault.
The read-only service account `ewe-platform-release-signer` has `read_items`
access to that vault.
The release workflow uses the `OP_SERVICE_ACCOUNT_TOKEN` secret and the
`RELEASE_SIGNING_KEY_OP_REF` repository variable.

The `ci/test_sign_release.py` test generates a throwaway ML-DSA-65 key.
It checks the manifest, the signature, and these failures: an absent key, a bad
public key, a changed asset, an asset above the limit, and an upload without a
verified signature.
All seven tests pass.

The `release.yaml` publish job installs OpenSSL 3.5, runs the script test, and
signs the tagged release. It fails with a clear error when the secret or the
variable is absent. It does not publish an unsigned release silently.
The `docs/release-signing.md` guide records both signing tracks.
The `docs/releasing.md` file names the secret, the variable, and the guide.

Remaining work:

1. The owner must add the GitHub secret and the repository variable.
2. The install-time trust set and the signature check are a separate change.
   [Installer signature gap](https://github.com/ewe-studios/ewe_platform/issues/1991)

### Installer signature verification

The installer now verifies the signed release manifest before any install.
[Issue 1991](https://github.com/ewe-studios/ewe_platform/issues/1991) is closed.
The code is `scripts/sandbox/install-release.sh`.
The tests are `ci/test_sandbox_package_install.py`.

The installer does these steps in order:

1. It checks for OpenSSL 3.5 or later and stops on an older version or LibreSSL.
2. It checks the protected prefix. A protected prefix is root owned, mode `0755`,
   has no group or other write, and has no symbolic link in a parent.
3. It takes an install lock. The default wait is 60 seconds.
4. It downloads `operator-release.json` and its signature first.
5. It verifies the ML-DSA-65 signature and the key identifier with the committed
   public key at `scripts/sandbox/release-key.pub`.
6. It checks the tag, the architecture, the asset names, and the limits.
7. It verifies the archive SHA-256 against the manifest.
8. It verifies every member against `SHA256SUMS`.
9. It stages the version on the same file system as the version directory.
10. It moves one `current` link with an atomic replace and a directory sync.
11. It records `install.json` with the member digests and the source manifest.
12. It keeps the verified package when the runtime setup fails.

The installer also adds these options:

- `--rollback` re-verifies the previous version and then activates it.
- `--allow-downgrade` accepts a lower version.
- `--prune --keep N` removes the oldest versions after activation. The default N
  is 5.
- Limit options cover the archive, the member, the manifest, the lock, the
  download, the retries, the GitHub API response, and the OpenSSL check.

The test suite has 19 tests. The tests use a throwaway ML-DSA-65 key, a fake
`gh`, and local files. They never contact 1Password or GitHub.
The tests pass on macOS 27.2.1 (Arm64) with OpenSSL 4.1.1.
The tests also pass on Linux amd64 in the CI image with OpenSSL 3.6.4 built
from source.
The Linux fail-closed check passes in the same image with OpenSSL 3.0.13.
The CI image refuses the install before any download.

The release workflow `sandbox-proof` job installs OpenSSL 3.5.9, runs the
installer tests, and signs a proof manifest with a throwaway key.
It passes `--manifest` and `--public-key` to the two installer checks.
It also installs with the proof key beside a copied installer.
This check proves the adjacent-key path of the public artifact.

The public installer artifact now holds `release-key.pub` and
`release-key.pub.sha256` beside `install-release.sh`.
The installer reads the adjacent key by default.
It checks the key before the first download.
A missing key or a key that is not ML-DSA-65 stops the install.
The `attach-binaries` task requires and uploads the key with the release.
[Issue 2002](https://github.com/ewe-studios/ewe_platform/issues/2002) is closed.

The test suite has 23 tests. It passes on macOS 27.2.1 (Arm64) with OpenSSL
4.1.1. It also passes on Dark Tower (Linux kernel 7.2.3, AMD64) with OpenSSL
3.6.4 and Python 3.14.7.
The `release_tools::attach_binaries_checks_both_standalone_slaves_before_upload`
integration test passes with the key in the attachment allowlist.

Remaining work:

1. The owner must approve the first public tag that uses the verified install
   path.

### Installer trust set and legacy adoption

The installer now reads a trust set. The default is one key at
`scripts/sandbox/release-key.pub`.
The optional `scripts/sandbox/release-keys/` directory adds every `.pub` file.
Each extra `--public-key FILE|DIRECTORY` option also adds keys.
The manifest `key_id` value selects the matching key.
A key ID that matches no key stops the install. This is a fail-closed rule.

The default keeps the active key first. The old key stays in the trust set
during a rotation.
A rollback and a repeat install of an older tag verify the older signature with
the older key.
The installer records the selected key ID in `install.json`.

A version directory that the old installer made has no `install.json`.
The new installer adopts it only after these checks:
the signed manifest and archive verify;
every member matches the verified stage in size, digest, and mode;
`SHA256SUMS` matches the staged file;
the directory holds no extra member.
The installer then writes the stored manifest, its signature, and `install.json`.
A mismatch stops the install and writes no `install.json`.

The tests are in `ci/test_sandbox_package_install.py`. They add eight tests to
the existing 19:
- a previous key verifies after a rotation, for rollback and a repeat install;
- a trust-set directory is accepted;
- the default `release-keys/` directory is trusted;
- an unknown key ID fails closed;
- a single-key install keeps its key ID;
- a legacy directory is adopted after verification;
- a changed legacy member is not adopted;
- an unexpected legacy member is not adopted.

This branch adds four key tests:
- the adjacent key is used by default;
- a missing key is rejected before any download;
- a non-ML-DSA-65 key is rejected;
- `--public-key` overrides a wrong adjacent key.

The complete 31-test suite passes on macOS 27.2.1 (Arm64) with OpenSSL 4.1.1.
Dark Tower runs Linux 7.2.3 (AMD64) with OpenSSL 3.6.4 and Python 3.14.7.
It passes all 31 tests.
The no-cargo-or-rustup test uses a private bin directory with symlinks to the
required tools. It keeps the rest of PATH without cargo or rustup.
Master #2054 adds this fix.
[Test environment limit](https://github.com/ewe-studios/ewe_platform/issues/2044) is closed.
The tests use throwaway ML-DSA-65 keys and local files.
They never contact 1Password or GitHub.

With the old installer from `origin/master`, 7 of the 8 new tests fail.
The single-key test passes, as intended.

The `--help` line stays unchanged because the release workflow asserts it exactly.
The extended `--public-key` forms are documented in `docs/release-signing.md`
and in a comment below the usage function.

### Branch merge and owner decisions

The branch merges `origin/master`, the master-red repair branch (pull request #1975),
and the owner decisions branch.
The earlier work-in-progress commit repeated driver, test and package changes that
`origin/master` already contained. The merge keeps the master versions.
The master-red repair supplies the linked lockfile fix and the bindgen fix.

The owner decisions replace the open questions in the requirements.
Decision 1 sets Debian 13 with GNU C Library 2.41 as the Linux baseline.
Decision 2 sets the ML-DSA-65 release signature and the installer update rules.
Decision 3 keeps each public tag under owner authorization. No tag is authorized yet.

### Linked driver verification on Dark Tower

Dark Tower runs Linux kernel 7.2.3 on AMD64 and provides `/dev/kvm`.
The checkout uses the repository toolchain `nightly-2026-09-20`.
The test command enables the default features and the `testing` feature.
It runs the integration test target with a Firecracker filter.

| Check | Result |
|---|---|
| Firecracker driver tests | 31 passed |
| Linked jailer tests | 3 passed |
| Firecracker body tests | 9 passed |
| Firecracker error tests | 5 passed |
| Firecracker network test | 1 passed |
| Firecracker source test | 1 passed |
| Real-program test | Returned early because `firecracker` is not on the command path |

The run does not start a real guest. The real-program test returns early when the
program is absent, so its pass result does not prove a monitor test.

### Build and drift checks

| Check | Command | Result |
|---|---|---|
| Firecracker-only profile | `cargo check --locked -p foundation_sandbox --no-default-features --features firecracker` | Passed |
| Lean guest graph | `cargo tree --locked -p foundation_sandbox --no-default-features --features cli,slave` | No `firecracker` or `foundation_deployment` crate |
| Source preparation | `foundation_ci sandbox-prepare-firecracker` | Passed. It applied three ordered patches. |
| Product lock | `cargo metadata --locked --manifest-path infrastructure/sandbox_firecracker_host/Cargo.toml` | Passed |
| Nested lockfiles | `foundation_ci check-lockfiles` | All passed, including the linked product |

The Firecracker-only profile printed two warnings at the verification commit.
Pull request #1989 removed the dead-code warning for `release_root`.
The unused `foundation_logging` dependency warning remains.
[Warning issue](https://github.com/ewe-studios/ewe_platform/issues/2009)

### Acceptance status

| Acceptance row | Status in this change |
|---|---|
| Linked host | Previous physical evidence. The current run uses simulation only. |
| Public interface | Previous physical evidence. Public help omits the private role. |
| Build matrix | Passed for AMD64 compile and the lean guest graph. Arm64 boot keeps the earlier evidence. |
| Shared stable revision | Passed. Source preparation checked the 1.18.0 commit and its digests. |
| Drift rejection | Passed. The source check and every nested lockfile pass. |
| Runtime and generated API | Passed for the simulated driver and the generated calls in the tests. |
| Kernel refusal | Previous physical evidence on AMD64. |
| Network continuity | Previous physical evidence on AMD64 and Arm64. |
| Process lifecycle | Previous physical evidence. The cancellation test covers four launch stages. |
| Security policy | Previous physical evidence. The release records the upstream jailer constraints. |
| Lean guest | Passed for the dependency graph. The guest boot keeps the earlier evidence. |
| Packaging | Previous evidence. Release 0.0.9 stages the operator and standalone slave under one tag. |

The physical two-guest check still needs a staged 1.18.0 package and its guest assets.
The private jail and the public tag remain owner decisions.

### Stage and verify the signed draft

The release workflow stages the verified assets on a private draft.
It checks the local signature and the uploaded envelope digests before promotion.
A retry adds missing assets and keeps matching assets.
A changed asset or a bad signature stops promotion.
See [issue #2102](https://github.com/ewe-studios/ewe_platform/issues/2102).

The pending version 6 preset rehearsal and public tag authorization remain open.

The nine signing tests and 31 installer tests pass on macOS with OpenSSL 4.1.1.
The release attachment test also passes. It checks failed upload and exact draft retry.
The test promotes the verified draft once.

### Prepare a static libkrun package

The Mac build compiles libkrun 1.19.8 with the pinned Rust and Zig tools.
The Linux build compiles libkrun 1.19.4 on Debian 13.
A native Linux Rust check links the archive with only the system libraries.
The check opens the private firmware and creates a libkrun context.

On Apple Silicon, the staged runner reports static libkrun and opens the private firmware.
The installed Alpine guest prints the expected reply and exits successfully.
The proof uses the signed release operator with the new private runner.
The next check uses a staged operator that installs the private runtime.

The macOS archive contains both firmware license files.
All 32 signed installer tests pass, including the new Linux and macOS inventories.

### Verify the private macOS installation

Use the [Apple Silicon installation guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#apple-silicon-execution-host).
The Apple M5 check uses macOS 27.2.1 and a clean home directory.
It uses the signed staged operator from `59bcec757` and the runner built at `8172c7dd3`.
The runner links libkrun 1.19.8 and uses firmware 5.6.4.

The bare `install` command verifies the private runtime and reports 64 virtual processors.
The second install keeps the same runtime generation.
After the source package moves, the standalone operator verifies the installed runtime.
The Alpine guest prints `ready` and stops successfully.
The host observes the private firmware file mapped into the runner process.

The doctor reports the missing firmware path and exits with status 125 after the test removes that file.
The standalone operator repairs the runtime while the original package path is absent.
The replacement firmware has the original Secure Hash Algorithm 256 (SHA-256) digest.
The doctor and guest boot both pass after repair.
The host observes the replacement private firmware in the running process.
The runner has no loader environment variables on either boot.

### Verify the two-executable package

Dark Tower builds the Linux product with Firecracker 1.18.0 and libkrun 1.19.4 in one static operator.
The Linux artifact has no executable interpreter and no required shared library.
Both Linux guest builds have static linkage. The AMD64 guest passes the standalone release test.

The clean Linux install selects Firecracker and installs the verified private libkrun firmware.
The operator keeps the same runtime generation on repeat install.
After the package moves, the standalone operator boots jailed Firecracker and libkrun guests.
The libkrun child opens firmware from the active private directory and has no loader environment variables.
The doctor reports a removed firmware file and returns status 125.
Repair restores the original digest and the next guest boots successfully.
See the [linked Firecracker guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-run-linked-firecracker.md).

Apple M5 builds the full macOS archive and verifies all package file digests.
The staged operator reports static libkrun and passes the ordinary install and repeat install checks.
See the [Apple Silicon installation guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#apple-silicon-execution-host).

All eight release tools tests pass with the canonical standalone guest asset name.
The owner accepts the earlier Debian Arm64 boot on Apple M5 with nested virtualization.
Verify installation and clean boot with the current signed release.
See the [accepted Arm64 boot](../100-sandbox-hosts-and-deployment/progress.md#feature-06-ordinary-arm64-activation-on-apple-m5).

### Verify the native libkrun processor limit

The linked Dark Tower operator reports 1024 virtual processors through its private firmware probe.
The diagnostic keeps this count. The sandbox configuration accepts at most 255 virtual processors.
The driver regression passes on Linux. See [issue 2116](https://github.com/ewe-studios/ewe_platform/issues/2116).

## Historical Arm64 package coverage

The December 11 Arm64 release package builds and uploads successfully. The installed boot in that release uses AMD64.
Verify current GNU Arm64 packaging and boot on Arm64 before closing both package issues.
[Arm64 package](https://github.com/ewe-studios/ewe_platform/actions/runs/48689960928/job/149669039500) · [AMD64 boot](https://github.com/ewe-studios/ewe_platform/actions/runs/48689960928/job/149696141766)

### Standalone runtime download and repair

The Apple Silicon fixture builds and signs the operator, then starts a loopback release endpoint.
The standalone operator installs verified firmware and boots a Linux guest.
The test preserves the installed version after an interrupted update and after a bad signature.
It removes one firmware file, repairs the runtime from the private copy, and boots the guest again.
The filesystem boundary check fails on the previous code and passes with the fixture key injected.

[Staged release guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#apple-silicon-execution-host) · [#2136](https://github.com/ewe-studios/ewe_platform/issues/2136)

### Signed preview package

All 39 signed package tests pass on macOS.
Dark Tower installs the exact AMD64 preview archive from the failed hosted boot job.
The installed operator digest matches the hosted archive member.
[Installed preview guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#install-the-signed-preview-package) · [Hosted boot failure](https://github.com/ewe-studios/ewe_platform/actions/runs/49004728114/job/150761265740) · [#2146](https://github.com/ewe-studios/ewe_platform/issues/2146)

### Virtualized Arm64 Linux release package boot

The Apple M5 runs a disposable Debian 13 Arm64 host with nested virtualization.
The Linux kernel creates a virtual machine through the Kernel-based Virtual Machine (KVM) device.
The staged Arm64 operator boots the Alpine and agent preset disks with jailed Firecracker and libkrun.
The guests report Arm64, Alpine 3.22.8, and the expected kernel releases 6.1.155 and 6.12.62.
The agent command runs inside each preset guest. The original disk digests match after both runs.
[Nested Arm64 setup](../../../ci/sandbox-agent-demo/nested-arm64.md) · [Hosted Arm64 package](https://github.com/ewe-studios/ewe_platform/actions/runs/49004728114/job/150731052673)

## Accepted Arm64 release rehearsal on Apple M5

The owner accepts Debian 13 Arm64 with nested virtualization on Apple M5.
The host exposes Kernel-based Virtual Machine (KVM) application programming interface version 12.
The GNU Arm64 operator from rehearsal 49004728114 matches SHA-256 `8173703fcb136c885306d232124892cfb68889f2efa0a87ac41a2d6a87d53559`.
It boots the minimal Alpine image and the earlier agent preset with Firecracker 1.18.0 and libkrun.
Hosted signed publication and exact current preset installation remain separate gates.
[Arm64 package job](https://github.com/ewe-studios/ewe_platform/actions/runs/49004728114/job/150731052673)

### Static GNU host name resolution

The Dark Tower static Linux resolver check keeps IPv4, IPv6, scoped address and port behavior.
A private mount hides getent. The second check reports a typed error for a host name and resolves a numeric address.
The release package uses the same static Rust compiler target feature for the operator and its dependencies.
The linked Dark Tower operator has no executable interpreter or required shared library.
Its Secure Hash Algorithm 256 (SHA-256) digest is `3c1100f89e46337001eb729917458ed91d1b39a39c6e7fa4e036c1e43ed30216`.
The signed preview installs on Arch Linux with GNU C Library (glibc) 2.44.
The process trace confirms the host getent tool resolves `api.github.com`.
Install and doctor checks pass. The installed catalog matches the local version 6 file.
The libkrun guest reports Linux 6.12.62 and Alpine 3.22.8. The agent program runs and the disk digest is unchanged.
With getent absent, the packaged install uses the verified bundled firmware and local catalog.
The [artifact-only workflow](https://github.com/ewe-studios/ewe_platform/actions/runs/49051188536) checks the consolidated hosted package and installed boot.
[Installation guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#linux-execution-host) · [#2145](https://github.com/ewe-studios/ewe_platform/issues/2145)

## Linked dependency maintenance on Dark Tower

The independent Linux lock updates the host transport, data format, and URL packages.
The static AMD64 operator digest is `48a3b6e19e717269b0ee0b637e5764dd34096c958b57e8afc2a92458ed1d2b8d`.
The executable has no ELF interpreter or dynamic library dependency.
It verifies private firmware and passes the libkrun check. The guest prints Alpine 3.22.8 and Linux 6.12.62.
The read-only guest disk keeps its original checksum. The test uses the verified release guest executable.
[Linked package guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#linux-execution-host) · [#447](https://github.com/ewe-studios/ewe_platform/issues/447)

### Artifact-only workflow from master

The first preview pipeline stops on the stale linked dependency lock.
The corrected package graph passes Cargo metadata verification with `--locked`.
The earlier draft run is superseded before it obtains a runner.
The current manual workflow uses master revision `60469ec6c`.
The manual workflow keeps its archives as GitHub Actions artifacts.
[First package failure](https://github.com/ewe-studios/ewe_platform/actions/runs/49051188536/job/150885341522) · [Superseded draft run](https://github.com/ewe-studios/ewe_platform/actions/runs/49055360558) · [Master workflow](https://github.com/ewe-studios/ewe_platform/actions/runs/49058127975)

### Local master release gate

Dark Tower verifies the linked graph with Rust 1.98 and `cargo metadata --locked` on master `60469ec6c`.
All 39 signed installer tests pass with OpenSSL 3.6.4.
The current release tool writes version 6 from the saved native inputs and Worker archive.
The seven preset records and all 23 archive checksum files pass.
The catalog matches the verified local rehearsal byte for byte.
Its Secure Hash Algorithm 256 (SHA-256) digest is `86ebadde34edaf8dbdf4acac87af9b0a118d7e808d2ce38197d9ee5a3ca0513c`.
The catalog uses the local Docker fixture reference. Hosted version 6 still needs the approved registry reference and producer artifact.
[Catalog issue](https://github.com/ewe-studios/ewe_platform/issues/2076) · [Artifact-only workflow](https://github.com/ewe-studios/ewe_platform/actions/runs/49058127975)

### Protected home for the installed artifact boot

The hosted rehearsal builds all four packages and assembles a version 3 catalog with four guests and four kernels.
Its 19 asset checksums pass. The release attachment job skips.
Signed package installation and Firecracker installation pass in the hosted boot job.
The privileged libkrun installer rejects the runner-owned home under `/tmp`.
The boot job now gives privileged commands one root-owned home under its protected directory in `/var/lib`.
The job uses that home to check the cached catalog and guest cleanup.
The explicit rejection of the unsafe package location stays in the job.
Dark Tower checks the complete hosted artifact set and installs the signed package as its build user.
The Tower root directory has mode 0555. The package installer requires mode 0755 for a privileged install.
The replay places the verified package in a protected private mount for the root runtime check.
The original home fails. The protected home passes both driver installations and the exact catalog comparison.
The host boots the two drivers. The Firecracker Sandboxfile build prints the example greeting.
The proof finds no stale guest records, jail entries, or control groups.
[Boot job](https://github.com/ewe-studios/ewe_platform/actions/runs/49058127975/job/151002780087) · [Installation guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#linux-execution-host) · [#2194](https://github.com/ewe-studios/ewe_platform/issues/2194)

## Current acceptance review on 15 December 2026

The [final review](#archive-review-on-21-december-2026) supersedes the packaging result below.

This table maps each acceptance requirement to its current evidence record.
Historical checks remain valid for unchanged requirements. The current follow-up adds a hosted operator-exit recovery check.

| Requirement | Current proof | Status |
|---|---|---|
| Linked host | The linked host install and boot receipts appear in [linked runtime](progress.md#linked-runtime) and [accepted Arm64 release rehearsal](progress.md#accepted-arm64-release-rehearsal-on-apple-m5). | Verified in prior receipts |
| Public interface | Package and command checks appear in the [preview acceptance](progress.md#preview-acceptance-for-the-reviewed-candidate). The private role remains absent from public help. | Verified in prior receipts |
| Build matrix | AMD64 and Arm64 linked package and boot evidence appears in the [linked runtime](progress.md#linked-runtime) and Arm64 rehearsal sections. Unsupported targets use separate feature checks. | Verified in prior receipts |
| Shared stable revision | The shared pin is Firecracker 1.18.0 at `eaf83bb718a559d324613d566eaf776b31a62340`, recorded in [requirements](requirements.md#evidence-and-design-limits). | Verified |
| Drift rejection | The release pin, generated API, and installer input checks are recorded in the [preview acceptance](progress.md#preview-acceptance-for-the-reviewed-candidate). | Verified in prior receipts |
| Runtime and generated API | Runtime operations and generated interface checks are recorded in the [preview acceptance](progress.md#preview-acceptance-for-the-reviewed-candidate). | Verified in prior receipts |
| Kernel refusal | The no-KVM and malformed-kernel refusal cases are recorded in the [preview acceptance](progress.md#preview-acceptance-for-the-reviewed-candidate). | Verified in prior receipts |
| Network continuity | The two-guest service and published-port checks are recorded in the [linked runtime](progress.md#linked-runtime). | Verified in prior receipts |
| Process lifecycle | Hosted run [49331097441](https://github.com/ewe-studios/ewe_platform/actions/runs/49331097441), job `151800186990`, passes `firecracker::e2e::e2e_recover_surviving_guests_after_operator_exit`. It ran with `EWE_SANDBOX_E2E_REQUIRED=1`, the packaged Linux guest, and Firecracker. The suite reports 461 passed and 0 failed. | Verified |
| Security policy | Seccomp mode 2 and one active monitor filter are recorded for AMD64 and Arm64 in the [linked runtime](progress.md#linked-runtime). | Verified in prior receipts |
| Lean guest | Guest startup and command execution appear in the [linked runtime](progress.md#linked-runtime) and [accepted Arm64 release rehearsal](progress.md#accepted-arm64-release-rehearsal-on-apple-m5). | Verified in prior receipts |
| Packaging | Run [49345326158](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158) builds all four packages and native preset disks, assembles a version 3 catalog, and passes the hosted installed-artifact boot. A local signed-package install, staged guest install, doctor check, and Alpine boot also pass on Apple Silicon. | Partial. Version 6 inputs remain open |

The hosted #1580 test proves that the surviving guest remains available after its operator exits.
It does not replace the separate network, security, and packaging receipts above.
The current-source release rehearsal passes its hosted boot job. It does not produce version 6 preset inputs. No release tag or public release is authorized.

## Release draft signature gate, 15 December 2026

The release workflow stages all sandbox assets while the release remains a draft.
It creates and verifies the signed manifest before it uploads the signature and promotes the draft.
The `publish_sandbox` command verifies the staged assets and envelope before it sets `draft=false`.
The current branch matches master for the workflow, attachment command, release tests, and signing script.
The focused release-tools integration test passes 8 of 8 cases.
It checks that invalid signatures and failed uploads leave the draft unchanged.
It also retries the same draft and promotes it once after verification.
The signing-script fixture passes 9 of 9 cases.
Issue [#2102](https://github.com/ewe-studios/ewe_platform/issues/2102) is closed with this evidence.
No real signing key, stable tag, or public release was used.

## Current-source sandbox-only rehearsal, run 49345326158

The manifest-matched label is `agent_sandbox-v0.0.10` at source `b9b978b8`.
The plan and AMD64, Arm64, macOS, and Windows package jobs pass.
Both native preset jobs pass. The catalog job creates version 3 with four guests and four kernels.
The private preset inputs and Worker image push jobs skip because this manual run has no private registry inputs.
The hosted installed-artifact boot job passes on Linux AMD64. It installs the signed package, checks both drivers, and boots the packaged guest with Firecracker and libkrun.
The job also builds the guide Sandboxfile and prints the expected greeting.
The Worker archive checksum passes at `4e7e8567483a2fab49864f82cd8188918c2a4b8e117eeec858e7ed5501f9372f`.
The version 3 catalog has no Worker preset digest because private version 6 inputs were skipped.
No tag, public release, or Worker deployment is authorized.

The local Apple Silicon install uses the staged version 3 catalog from this run.
The catalog digest is `b53767bc375accc10b1987bd6ef32368a455790c2013f3b63d9185385ff95986`.
The installed cache stores the matching catalog at `config/ewe_sandbox/cache/verified-release/sandbox-release-catalog.json`.
The install verifies and installs the aarch64 guest and libkrun kernel from the staged assets.
The installed operator passes all six `doctor --driver libkrun` checks.
The `ewe/alpine:3.22.8` guest boots and prints `ready` with `run --driver libkrun`.
This proves staged package, catalog, guest, and kernel installation on Apple Silicon.
It does not prove the version 6 preset catalog. Hosted installation and boot pass in the linked job above.
