# Specification 99 learnings

## Archive review on 21 December 2026

The December 15 rehearsal used catalog version 3. The [release verification](progress.md#archive-review-on-21-december-2026) checks version 6 with an installed guest.

## 2026-12-07

The installer pins Firecracker `1.15.0` at upstream release commit `7db02adc28eaeb5f54a0d4a8c312e7e9954070b6`.
The generated application programming interface (API) uses a different `1.19.0-dev` source pin.
The current pins differ. They can move independently and leave the driver without a matching runtime contract.
The target uses one stable commit for the installer, vendored source, and generated driver API.
Joint upgrades and a drift check keep the three inputs aligned.
[Current pin mismatch](https://github.com/ewe-studios/ewe_platform/issues/1602)
[Installer artifact definition](https://github.com/ewe-studios/ewe_platform/blob/39752cbac41d1b5ea08c8ca81583c4d2c5781513/backends/foundation_sandbox/src/native/install/artifact.rs) · [API description pin](../../../backends/foundation_sandbox/specs/README.md)

Both Firecracker libraries export one API server module.
The full startup sequence lives in the binary and applies process-wide settings.
A linked child must preserve that sequence. The adapter remains untested.
[Development library](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/src/lib.rs) · [Development startup](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/src/main.rs)

The [stable library](https://raw.githubusercontent.com/firecracker-microvm/firecracker/7db02adc28eaeb5f54a0d4a8c312e7e9954070b6/src/firecracker/src/lib.rs) and [stable startup](https://raw.githubusercontent.com/firecracker-microvm/firecracker/7db02adc28eaeb5f54a0d4a8c312e7e9954070b6/src/firecracker/src/main.rs) have the same startup boundary.

The development source is commit `778a26c0594c80025ed798088a66c2511ba618de`.
The downloaded archive has the Secure Hash Algorithm 256-bit (SHA-256) digest below.
Record a new digest if the owner selects another source artifact.

```text
8e0d3140fadf1dc4cf5140cd0607c64d6bfb776fc3def16088fc01d7acefc591
```

[Review archive](https://codeload.github.com/firecracker-microvm/firecracker/tar.gz/778a26c0594c80025ed798088a66c2511ba618de)

The stable archive has this SHA-256 digest.

```text
6f4a82e16ff3e5067d5b40e95b8c32088c7ab7a6a0a6db77387dbc3371fef4ac
```

[Stable archive](https://codeload.github.com/firecracker-microvm/firecracker/tar.gz/7db02adc28eaeb5f54a0d4a8c312e7e9954070b6)

Both upstream builds permit an empty secure computing mode (seccomp) filter for debug or unlisted targets.
A successful build does not prove that the release applies a production filter.
The controller needs a bounded way to stop a child if signal handling does not finish.
[Development build](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/src/firecracker/build.rs) · [Stable build](https://raw.githubusercontent.com/firecracker-microvm/firecracker/7db02adc28eaeb5f54a0d4a8c312e7e9954070b6/src/firecracker/build.rs) · [Production guidance](https://raw.githubusercontent.com/firecracker-microvm/firecracker/778a26c0594c80025ed798088a66c2511ba618de/docs/prod-host-setup.md)

The current helper starts a child and stays active to transfer network frames.
Its process boundary can remain if both roles enter the same executable.
This proposal still needs native launch and cleanup checks.
[Repository helper](../../../backends/foundation_sandbox/src/native/firecracker_network.rs)

The demo at commit `af4e4543c` proves an older Linux guest route with `agent-slave`.
The image and upload bundle sizes do not show each executable's cost.
The lean `agent_sandbox slave` build and the linked host both need separate measurements.
[Older hosted demo](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113)

## 2026-12-10

The platform workspace includes directories that match `infrastructure/*`.
A plain Git checkout leaves a directory for the Firecracker submodule.
Cargo tries to load its missing manifest during package discovery.
The upstream repository also defines its own workspace.
Exclude `infrastructure/firecracker` from the platform workspace in both checkout forms.
[Build failure](https://github.com/ewe-studios/ewe_platform/issues/1786)

The tracked Secure Shell (SSH) source and the Hypertext Transfer Protocol Secure
(HTTPS) source resolve the stable 1.18.0 tag to the same commit.
The credential-free checkout can override the Git address for one command.
The drift check compares the Git index to the release manifest without downloading the submodule.

The interface generator adds an Enclave feature for the stable application programming interface.
The Linux Firecracker driver also uses the log-tail helper with its native-only feature enabled.
The control feature previously hid this helper from that build.
[Firecracker-only build failure](https://github.com/ewe-studios/ewe_platform/issues/1789)

### GNU monitor compatibility

A manual static archive fails to share one Rust dependency graph with the host operator.
The Linux product workspace generates one lockfile and links the upstream monitor library.
The existing GNU operator keeps its libkrun adapter.

Firecracker supplies production policy files for the MUSL targets.
The linked GNU build uses the identical policy bytes for each architecture.
Some GNU C library wrappers use different Linux operations.
The monitor uses the permitted event wait and terminal operations.
It renders monitor logs in Coordinated Universal Time (UTC) without changing the process environment.
The GNU thread join waits for completion without the blocked futex operation.
The monitor signals only the captured live vCPU thread identifier using the existing policy.

The AMD64 comparison uses the official 1.18.0 release and the linked operator.
Both show active seccomp filters and stop two distinct guests cleanly.
A successful boot alone misses runtime policy failures during shutdown.
[Linked monitor shutdown defect](https://github.com/ewe-studios/ewe_platform/issues/1791)

The Linux helper still creates private namespaces when host networking is selected.
Those namespaces and the upstream syscall policy do not provide the upstream jailer configuration.
The linked monitor still needs a production decision for its filesystem, identity and resource constraints.

| Local patch | Purpose | Upstream status |
| --- | --- | --- |
| `01-linked-monitor.patch` | Expose startup. Select the original architecture policy. Use UTC for monitor logs. | Local product adapter. |
| `02-event-wait.patch` | Use the permitted event wait and terminal operations in the GNU build. | Local compatibility patch. |
| `03-monitor-join.patch` | Preserve thread completion and the permitted vCPU signal during stop. | Local compatibility patch. |

The native file interface opens regular files. It does not expose a character-device descriptor.
The linked probe resolves the device with the injected filesystem.
The Valtron background worker opens the device and makes both KVM control calls.
The asynchronous caller waits for the result and reports a checked driver error.

## 2026-12-12

The branch was 339 commits behind `origin/master` and held one work-in-progress commit.
That commit repeated linked driver, test and package changes that master already had.
Five files conflicted. The merge kept the master version in each file.
Sync a long-running branch before more work. An early merge removes duplicate work.

A macOS checkout cannot hold both `LEARNINGS.md` and `learnings.md` in one directory.
Git tracks both names, but the file system uses one physical file.
A merge that deletes the duplicate stops on the shared file.
Pull request #1975 removes the duplicate and folds its text into one file.
Before that fix lands, build the merge commit with Git plumbing, then reset the worktree.

The linked product needs the master-red repair.
The lockfile fix refreshes the product lock after the dependency change.
The bindgen fix removes a second incompatible `syn` version.

The Firecracker-only feature tree compiled with two warnings at the verification commit.
Pull request #1989 removed the dead-code warning.
The unused dependency warning remains.
CI does not test that exact tree.
A remaining warning can hide a future regression.
[Warning issue](https://github.com/ewe-studios/ewe_platform/issues/2009)

The real-program test prints a reason and returns when `firecracker` is not on the
command path.
A pass result from that test does not prove a real monitor test.
Read the test output to record a skip as a skip.

Dark Tower ran 51 Firecracker tests with the `testing` feature.
The driver and linked jailer tests pass.
The source preparation applies three ordered patches and verifies the pinned digests.
The linked product lock and all nested lockfiles pass.

## Keep ownership across the boot result

The launch task releases its cleanup guard before it reports Booting.
A dropped launch at that point keeps the run directory and can leave its monitor active.
Keep the guard in the ready handle until explicit cleanup finishes.
Keep the writable root lock until the monitor exit.
The direct task test drops the launch at each published stage and before it accepts the ready result.
It also checks that the next launch can start and clean up.

Keep device open and control calls inside the existing operating-system device boundary.
The asynchronous driver resolves the device through the injected filesystem.
A background worker checks the interface version and creates an empty test machine.

The linked preview uses an independent manual switch that defaults to off.
The ordinary package checks continue to use the external monitor.
[Boot cancellation defect](https://github.com/ewe-studios/ewe_platform/issues/1795)

## Keep the packaged guest immutable

Cargo stores build outputs in a shared directory.
A build can replace the guest between the package checksum and the operator compile.
The operator then embeds bytes that do not match its checksum.
Use a private copy for architecture checks, checksum, compilation and install comparison.
The regression replaces an isolated output copy after staging and runs the packaged installer.
[Guest packaging defect](https://github.com/ewe-studios/ewe_platform/issues/1796)

## Keep the reporter graph and device request portable

The address reporter adds a Cloudflare zone dependency to the full operator.
The linked operator has a separate workspace. Its lock must contain the same dependency edge.
The nested lock check detects the missing edge.

The end-to-end guest enables Firecracker so it can run a nested control plane.
Musl uses an integer device request. The GNU library uses an unsigned long.
Use the `libc` request type so both builds keep the same Kernel-based Virtual Machine (KVM) commands.
[Musl build issue](https://github.com/ewe-studios/ewe_platform/issues/1800) · [Linked lock issue](https://github.com/ewe-studios/ewe_platform/issues/1801)

## A cross-built guest needs a Linux runtime

The macOS package build produces a static Linux Arm64 executable.
The format and architecture checks pass on macOS, but the kernel cannot run the guest.
Use the compiler host target to select runtime checks.
Keep static checks on each host that embeds a Linux guest.
[macOS package defect](https://github.com/ewe-studios/ewe_platform/issues/1807)

## Match the running executable through the upstream jailer

The jailer accepts a regular executable and copies it into the new filesystem root.
It strips inherited descriptors and places its identifier and timing arguments before the child arguments.
With a private process namespace, it writes the monitor process identifier and exits.
The monitor's API can answer after the original launcher process has exited.
Use the running image and the monitor's own process identity in the approved linked plan.
[Approved linked jailer plan](linked-jailer.md)

Linux libc declares different request argument types for its device control call.
Musl uses a narrower value than GNU libc. The tunnel code converts its request
values before it opens the control socket and retains the same Linux operations.

### Use the running static executable under the upstream jailer

The jailer copies the operator into its private filesystem root. Its argument
prefix contains the sandbox identifier and three timing values.
The operator processes this private entry before normal command parsing.
An isolated supervisor stages `/proc/self/exe` under a protected directory.
This procedure retains the running build after replacement of the original path.

The upstream jailer exits after starting a new process namespace.
The supervisor takes the actual monitor identifier from that jail.
It verifies cgroup membership and holds the monitor descriptor.
The controller connection controls the monitor lifetime across controller exit.

The jail root must allow device creation and use. A `nodev` mount prevents
Firecracker from opening the KVM device. Guest data staged from a private
read-only disk remains private inside its own jail.
An explicitly writable disk must grant the selected identity access to its
original inode. The supervisor does not change durable image ownership.

Debian Arm64 rejects attachment to the private TAP device after the monitor
changes identity. Set the device owner and group while the privileged
supervisor still holds access to the private network namespace.
The AMD64 kernel permits attachment without that assignment.
Both patched hosts start their real networked guests and use the same
upstream syscall filters.

### Hardware probe portability

GNU and musl declare different types for the device control request.
The linked Firecracker probe uses `libc::Ioctl` for both requests.
A hosted static build checks the musl declaration.
The physical GNU installation check exercises both requests against the kernel.

## Use a private libkrun runner with the static linked operator

A statically linked MUSL operator cannot load a GNU libkrun library in its own process.
A small GNU companion runs libkrun outside the jailed Firecracker process.
The package places the companion next to the operator.
A relative loader path locates libraries inside the protected package.

The isolated GNU operator also boots both drivers on AMD64.
Its Firecracker jail needs a matching loader and three protected libraries.
Each jail verifies those four file digests.
The static operator keeps those files outside the jail and produces a smaller archive.

The existing libkrun probe does not carry the private library lookup used by launch.
Issue [#1828](https://github.com/ewe-studios/ewe_platform/issues/1828) tracks that mismatch.
The experiment resolves the packaged libraries through a fixed executable loader path.
The real process maps both libkrun and its firmware from that path.

The ARM test builds libkrun 1.19.4 from its pinned source with block and network support.
It verifies firmware 5.5.0 against the signed Debian package index.
The clean Debian host supplies only its dynamic loader, C library, and compiler runtime.
The first test lacked delegated control group controllers in the guest host's root.
Enabling those controllers in the disposable Linux host lets the same archive pass.

## A confined build temporarily owns a private snapshot (#1835)

The image builder creates a private disk for each changing step.
The VMM must write this disk using its assigned identity inside the jail.
Only the verified inode from the new private build directory may change ownership.
The supervisor restores ownership after it stops the guest and before the builder publishes the snapshot.
The public sandbox request does not encode this permission.
Ordinary writable disks still require access for the assigned identity.

### Sandbox package and crate versions

The operator and the guest handshake read the version from the sandbox crate.
A release tag alone does not change these reported versions.
The root and four nested lockfiles each carry the sandbox crate version.
The two direct sandbox dependencies use the same version requirement.

## The full Linux package has two executable roles

The version directory contains a static linked operator and a GNU libkrun runner.
The runner uses the two checked libraries under its version directory.
The Linux loader resolves those libraries through the runner's fixed relative search path.
The release verifies the executable architecture, shared library dependencies, and GNU C library baseline.

Firmware extraction must use the packaging account inside the container (#1837).
The root extraction left directories that the packaging account could not remove.
The corrected command builds the archive and removes the temporary files.

The boot-free Python build maps an ordinary user to user identifier (UID) zero (#1839).
The mapped user cannot act as root on the host.
The package checks the kernel's UID map before it enforces host-root ownership.
The real root invocation still rejects a package under an unsafe parent.
The rootless build succeeds with the same archived operator bytes.

### Release runner image and Linux kernel headers

The AMD64 runner on Ubuntu 26.04 fetched only the Microsoft package index.
Package installation then stopped because it could not find `libelf-dev`.
The Ubuntu 24.04 Arm64 runner installed the recipe tools in the same run.
[AMD64 job](https://github.com/ewe-studios/ewe_platform/actions/runs/48504990895/job/149010762672)

The Arm64 musl compiler could not find `linux/types.h` in `userfaultfd-sys`.
A clean Ubuntu 24.04 AMD64 container reproduced the missing header.
A separate include directory for the Linux kernel headers let musl compile
without adding the GNU C library headers to its search path.
[Arm64 job](https://github.com/ewe-studios/ewe_platform/actions/runs/48504990895/job/149010762721)

### Static Rust link on Ubuntu 24.04

The package passes `-fuse-ld=lld` to musl-gcc. GNU binutils alone do not
satisfy that option. The same Rust 1.98.0 static target reproduced the
failure on a clean Ubuntu 24.04 AMD64 container. It linked and ran after
LLD installation. The Arm64 target linked and ran in instruction emulation
when the compiler could find its target-prefixed linker on the path.
[Package run](https://github.com/ewe-studios/ewe_platform/actions/runs/48509548108)

### Arm64 musl compiler driver

Ubuntu 24.04 Arm64 musl development package version 1.2.4-2 specifies an ELF interpreter for static links.
The Arm64 release runner passed the private runtime checks before the operator guard found the interpreter.
A Rust Arm64 link probe reproduced the interpreter.
The link option to omit it removed the program header, and the original guard passed.

The package applies this option to the final operator through the musl compiler driver.
The guest, GNU preview, and other configured linkers keep their existing build commands.

### Runtime installation and example build tools

The packaged Linux operator uses verified guest and kernel archives.
Its normal install needs the host runtime tools, including the ext4 file system utility.
The optional source example builds a guest program and requires an Ubuntu AMD64 toolchain.
The installed-boot workflow needs the normal install.

### Separate runtime checks from build prerequisites

The package build can use Cargo to build release artifacts.
The installed runtime check uses the packaged binary and the verified catalog.
An isolated host check masks Cargo and rustup before it installs either runtime.
Both drivers and a sandbox image build work with staged release artifacts in that environment.

## Public release catalog and jailed startup

The stable Linux package linked Firecracker from source.
Its matching jailer started the monitor from an administrator-owned install directory.
The public catalog checksum was `fd9f6e749db32ff93c2fc848a50f5abd6c6a4b842c15cb9f9ec6bccc0287eb89`.
The catalog contained four guest images and four kernel entries. It contained no workload presets.
[Release assets](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.9)

## 2026-12-12

### Release manifest signing

OpenSSL 3.5 adds ML-DSA. The command `openssl pkeyutl -sign -rawin` signs the exact manifest bytes.
The `-rawin` option is required for ML-DSA. The verify command uses the same option.
The private key is an ML-DSA-65 key. The public key is in the repository.

The key ID is the SHA-256 of the public key in DER form.
The computed key ID matched the owner key ID
`58299b457800e7e0a3a6b696b5c5f2fa09f1fbef28d334ffc1058c16108f14cc`.

A Mac can select LibreSSL as the default `openssl`.
LibreSSL has no ML-DSA support. The script rejects LibreSSL and requires OpenSSL
3.5 or later.
This Mac uses OpenSSL 4.1.1. The tests use its ML-DSA-65 support.

Ubuntu 24.04 supplies OpenSSL 3.0. The release job builds OpenSSL 3.5.9 from the
official source archive and puts it first on the path.
The source build uses `no-shared` and `no-tests`. The installed `openssl`
binary is then self-contained.

The 1Password document item uses
`op document get <item> --vault <vault> --out-file <file> --file-mode 0600`.
An `op://vault/item/field` reference uses `op read`.
The service account token stays in the `OP_SERVICE_ACCOUNT_TOKEN` environment
variable. The script never prints the token or the private key.

Verification rebuilds the manifest and compares it byte for byte with the signed
file. This detects a changed asset without a JSON parser.
Signing to a temporary file and moving it into place after verification prevents
an unverified signature file.

The release job signs every regular file in `dist`.
The `attach-binaries` task rejects an unexpected file in `dist`, so the manifest
lists the same files that the release contains.

The nearest script-test convention is `ci/test_sandbox_package_install.py`.
The new `ci/test_sign_release.py` follows it: Python `unittest`, a temporary
directory, and a subprocess call to the shell script.
The test uses a fake `gh` and never contacts GitHub or 1Password.

## 2026-12-12

The installer must check the protected prefix before the manifest download.
A protected install under `/tmp` must fail before the network work starts.
The check walks every existing parent with `lstat`. A symbolic link, a
non-directory, a non-root owner, or a mode other than `0755` stops the install.

A signed manifest changes the local archive contract.
An unpublished package now needs `--manifest` and `--signature`.
The adjacent `.sha256` file is no longer the trust source.
The signed manifest is the only source for the archive digest.

The archive kind comes from its contents, not the target name.
A `<directory>/SHA256SUMS` member marks a versioned Linux package.
Without that member, the installer uses the single-executable path.
The macOS archive keeps that path and its code-signature check.

A gzip archive is not byte-identical across runs because the header holds a
time stamp.
An installed version is therefore immutable by the signed archive digest.
A second install of the same tag with a different archive stops.
Use the same archive and manifest for a deliberate repeat install.

The runner libraries load from the version directory.
The installer rejects an unexpected file or directory in that version.
An unexpected library could change a later execution.

The install lock is an advisory `flock` on `<package-dir>/.install.lock`.
Two concurrent installs serialize. A held lock reports a timeout after
`--lock-seconds`.

The CI image has OpenSSL 3.0.13. It cannot check ML-DSA-65.
The installer therefore stops before it reads a manifest in that image.
The release proof job installs OpenSSL 3.5.9 to exercise the signed path.

The old installer made version directories without `install.json`.
The new installer stops on such a directory when the operator repeats the tag.
A new tag installs normally. A later fix should verify the old directory
against the new signed stage and add `install.json`.
[Legacy version directory](https://github.com/ewe-studios/ewe_platform/issues/2004)

The public installer artifact must hold `release-key.pub` and its checksum.
A user who downloads only the installer cannot verify a manifest without it.
The installer reads the key beside itself and checks it before the first download.
A missing key or a non-ML-DSA-65 key stops the install before network work.
The release attaches the key, so the user needs no repository checkout.
Every attached release asset needs a `.sha256` companion.
The `attach-binaries` task rejects an asset without one.
[Public installer key](https://github.com/ewe-studios/ewe_platform/issues/2002)

### Installer trust set and legacy adoption

The manifest `key_id` lets the installer select a key from a trust set.
Read the key ID from the manifest, find the matching trusted key, then verify
the signature with that key. Do not try every key. A try-every-key loop hides
which key failed, and it costs one verification for each key.
Parse the manifest bytes before the signature check only to learn the key ID.
Do not trust any other manifest value before the signature verifies.
The key ID is a hash of the public key in DER form, so a duplicate key has one
ID. Deduplicate keys by that ID.

The default trust set keeps one key. A file or a directory can add keys.
A directory option reads only regular `.pub` files and skips symbolic links.
An optional `release-keys/` directory next to the primary key gives the owner a
rotation path with no new command-line argument.

A legacy version directory holds the archive members and `SHA256SUMS`.
It has no `.install` directory and no `install.json`.
The old installer wrote exactly that layout.
The new installer compares the old directory with the verified stage. It checks
the file set, the size, the digest, the mode, and `SHA256SUMS`.
Then it writes the metadata and re-runs the normal installed-member check.
An interrupted adoption can leave `.install` without `install.json`.
The next adoption accepts those metadata files only when they match the stage.
An extra file or a changed member stops the install and writes no `install.json`.

The legacy fixture in the test writes the archive members by hand.
Do not run the new installer to make the fixture because that writes
`install.json` and hides the legacy case.
The rotation test must sign an older tag again before a repeat install, because
the manifest fixture path is shared. A second signing call with the old key
restores that file.

All 31 installer tests pass on macOS with OpenSSL 4.1.1.
Dark Tower passes all 31 tests with OpenSSL 3.6.4.
The no-cargo-or-rustup test uses a private bin directory with symlinks to the
required tools. It keeps the rest of PATH without cargo or rustup.
A host that puts bash and python3 beside cargo no longer loses them.
Master #2054 adds this fix.
[Test environment limit](https://github.com/ewe-studios/ewe_platform/issues/2044) is closed.
Each test uses a throwaway ML-DSA-65 key and local files.

Run the new tests against the old installer to prove the red state.
Seven of the eight trust-set tests fail there.
The single-key test passes because the default behavior stays the same.
Two of the four key tests fail there: the missing-key test and the wrong-key-type
test. The adjacent-key and override tests pass because the default key path was
already adjacent.

### Keep the release draft through signature verification

The attachment command previously made the release public before the signing step.
A later signing failure could leave the installer without a verified manifest.
Draft staging and public promotion now use separate commands.
A retry verifies an existing signature against the rebuilt manifest.
This works when the signature upload succeeds before the manifest upload.
See [issue #2102](https://github.com/ewe-studios/ewe_platform/issues/2102).

### Link libkrun without a loader search variable

The private runner can link libkrun statically on Linux and macOS.
Link-time optimization combines the Rust runtime with libkrun in one object.
The application then defines some of the same symbols.
Disable link-time optimization for the archive and the runner to keep the symbols separate.

The macOS libkrun build embeds a Linux initialization program.
The macOS C compiler cannot build that Linux program without a cross compiler.
The release verifies Zig and uses its Linux Arm64 target for initialization.
The release archive omits the compiler and cache.

The pinned libkrun source still loads firmware by its shared library name.
The runner first opens the verified firmware sibling by absolute path.
The macOS firmware uses the same install name as the upstream loader request.

### Observe the private runtime on Apple Silicon

The installed runner loads firmware from the private runtime after the extracted package moves.
The process environment has no loader search variables.
The macOS open-file listing shows the absolute private firmware path in the running process.
This verifies the path that the loader uses during guest boot.

The doctor detects a missing firmware file before it starts the runner.
It reports the full private path and returns command failure status 125.
The standalone operator restores the file from the private repair copy.
The operator verifies the file digest before it selects the replacement runtime.

### Keep one operator inside the Firecracker jail

The Firecracker jail starts the operator after it changes the root directory.
The production policy checks for a statically linked executable.
A static musl trial on Dark Tower cannot open the pinned firmware shared library.
The static GNU C library can open that firmware because it has no required shared libraries.
The full linked product boots both drivers with the GNU C library linked statically.
The Linux guest keeps static musl linkage.

The release attachment gate checks the canonical standalone guest asset names.
The package smoke checks the public Cloudflare command with the other operator commands.
See [issue 2118](https://github.com/ewe-studios/ewe_platform/issues/2118) and [issue 2120](https://github.com/ewe-studios/ewe_platform/issues/2120).

### Keep the native libkrun processor count

The Linux libkrun probe can return more than 255 virtual processors.
A conversion to an eight-bit value previously changed the observed count of 1024 to zero.
Retain the full probe count for diagnosis. Cap the count at the sandbox configuration boundary.

## Distinguish Arm64 packaging from installed boot

A successful Arm64 package upload verifies the build and inventory for that architecture.
An AMD64 boot in the same run does not exercise the Arm64 executable or virtual machine.

### Runtime release fixture key

The release reader received a path to a fixture public key and read that path directly.
The loopback test harness now supplies the public key text.
The production operator still uses its compiled public verification key.

[#2136](https://github.com/ewe-studios/ewe_platform/issues/2136)

### Validate the package command output

The package command writes a directory header for the archive root.
The signed installer admits that exact directory and checks the files below it.
The manual tag `agent_sandbox-v0.0.0` uses the current package layout.
Published releases through `agent_sandbox-v0.0.9` keep their legacy inventory rules.
The installer fixture includes the root directory header.
[#2146](https://github.com/ewe-studios/ewe_platform/issues/2146)

### Resolve host names with the host C library

The static GNU operator can load an incompatible host Name Service Switch (NSS) module during network lookup.
The GNU Linux resolver calls the host getent utility with an absolute path and an empty environment.
The utility uses the host network lookup configuration and reads its own C library.
The operator reads the results in order and waits for the utility to exit.
A missing utility returns a typed input and output error. Numeric addresses still resolve.
[#2145](https://github.com/ewe-studios/ewe_platform/issues/2145)
The runtime can keep its verified bundled firmware when a network lookup fails.

## Verify the linked dependency graph separately

Resolve and audit the linked operator lock independently from the workspace lock.
The installer requires a catalog with the operator release tag.
The physical dependency check uses an explicit verified disk and kernel after private firmware installation.

### Check the linked dependency graph before package creation

The package job reads the Firecracker host lock independently of the workspace lock.
Cargo rejects a stale linked lock before it writes the archive.
The linked metadata check passes on the corrected draft. Start the replacement workflow from master.

The current master release tool reproduces the local catalog bytes from the same saved artifacts.
The archive checks verify that inventory. Hosted assembly still needs the approved registry reference and producer artifact.

### Keep privileged release proof data under a protected home

The privileged libkrun installer checks ownership and permissions of its runtime directory and all parents.
Changing only the package destination leaves the runtime home under the runner-owned directory.
Use the protected home for installs, boots, and checks of the catalog and state.
Use the privileged reader to check the guest record directory.
[Issue #2194](https://github.com/ewe-studios/ewe_platform/issues/2194)

## Current hosted recovery and release review on 15 December 2026

The hosted Firecracker test proves recovery by name, not only by a successful job summary.
Run 49331097441 prints `firecracker::e2e::e2e_recover_surviving_guests_after_operator_exit ... ok`.
The job sets `EWE_SANDBOX_E2E_REQUIRED=1` and uses the packaged Linux guest and Firecracker binary.
A successful sandbox-only job does not prove the version 6 preset catalog when registry inputs are absent.
Keep the catalog, signature, installer, and boot results separate in the release record.

## Release draft signing checks, 15 December 2026

The release-tool fixture checks draft state across stage, signature failure, upload failure, retry, and promotion.
The signing-script fixture checks the signature envelope and resume behavior with test keys.
These checks prove the release state machine without a live signing key or public release.
The manual sandbox-only rehearsal uses a temporary test key only in its isolated job.

## Install from the assembled staged catalog

The sandbox-only workflow can assemble a version 3 catalog without private registry inputs.
The catalog includes four guests and four kernels. It does not include the version 6 preset inventory.
Place the catalog, checksum, guests, and kernels in one staged directory for local installation.
On Apple Silicon, the signed operator installs the aarch64 guest and libkrun kernel from that directory.
The installed operator then passes doctor and boots Alpine 3.22.8.
Hosted run [49345326158](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158), job `151910553191`, also installs the signed package and boots with both drivers.
The hosted job runs the guide Sandboxfile and prints its expected greeting.
Neither result proves the version 6 producer because private registry inputs are absent.
