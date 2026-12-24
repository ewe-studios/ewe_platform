---
feature: "20. Build a named Firecracker kernel from a Kernelfile"
status: "implemented and verified"
crates: ["foundation_sandbox"]
---

# Build a named Linux kernel

The owner approves this feature and its implementation on December 8, 2026.

## Glossary

- A kernel starts the guest and manages its devices.
- A profile supplies a target architecture, a base Linux configuration, and required device settings.
- A fragment lists Linux configuration settings that the author wants to change.
- A lock file records exact build inputs and their checksums.
- A tag names a built kernel in the local sandbox cache.

## User story

An image author needs packet capture in two Firecracker guests.
The author adds one Linux setting, builds the kernel once, and names it in both guest images.

## Recipe and command

Save this recipe as `Kernelfile`.

```dockerfile
FROM linux:6.1.155
PROFILE firecracker/x86_64
CONFIG ./packet-capture.config
```

An author can also supply the complete secure web address of a Linux source archive.

```dockerfile
FROM "https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.1.155.tar.xz"
PROFILE firecracker/x86_64
CONFIG ./packet-capture.config
```

Read the quoted address literally. Record the address and archive checksum in the lock file.

An author can add `WITH_SHA` after the address to verify the first download.
Supply the Secure Hash Algorithm 256-bit (SHA-256) checksum of the compressed archive as 64 hexadecimal digits.

```dockerfile
FROM "https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.1.155.tar.xz" WITH_SHA c29387aeee085fbcbd91236224b9df805063bac43615e75cea2c6b29604a5c73
```

Check the supplied checksum and any existing lock before extracting the archive.
Reject malformed values at the recipe line.
On mismatch, preserve the lock file and the previous kernel tag.

Save this setting in `packet-capture.config`.

```text
CONFIG_PACKET=y
```

Run the released host command on an x86-64 Linux build host with the kernel build tools.

```sh
agent_sandbox kernel build --file Kernelfile --tag packet-capture
```

Use `KERNEL packet-capture` in each guest's [Sandboxfile](../14-sandboxfile-builder/feature.md).
Keep explicit kernel paths and the existing default kernel available to callers.

## Build portable kernel files

The operator can build for AMD64, Arm64, or both architectures from one recipe.
Run one of these commands in the directory containing the Kernelfile.

```sh
agent_sandbox kernel build --amd64
agent_sandbox kernel build --arm64
agent_sandbox kernel build --all
```

Each command uses the current directory for its `builds/` output.
These commands work without a tag. Tags remain available for local cache lookup.
Keep existing single-target recipes and explicit kernel paths working.
Select one architecture flag per invocation. Report conflicting flags before starting a build.
Resolve the profile, compiler, and configuration separately for each target.
Report an incompatible profile or a missing cross-compiler with the requested target name.

| Target | Boot file | Format |
| --- | --- | --- |
| AMD64 | `builds/amd64/vmlinux` | Executable and Linkable Format (ELF) kernel for x86-64 |
| Arm64 | `builds/arm64/Image` | Raw Arm64 Linux boot image |

Place the resolved configuration, build record, and checksums beside each kernel.
Use ordinary files that remain usable after moving the directory to another machine.
Check the architecture of each kernel before publishing it.
Report success for `--all` only after both targets pass verification.

A single-target Sandboxfile build exports its guest filesystem to `./builds/guest.ext4`.
The operator can copy that file with the kernel for the same architecture.
The kernel build preserves the guest disk. The image build preserves the kernel directories.
Record the guest architecture in the image build record.
A disk containing architecture-specific programs needs a kernel for the same architecture.

A Dockerfile can copy the kernel and guest disk from its build context.

```dockerfile
COPY builds/amd64/vmlinux /opt/sandbox/kernels/vmlinux
COPY builds/guest.ext4 /opt/sandbox/guest.ext4
```

On an AMD64 execution host, boot with a compatible guest filesystem.

```sh
agent_sandbox run --driver firecracker --kernel ./builds/amd64/vmlinux \
  --rootfs ./builds/guest.ext4 -- /bin/uname -m
```

The Sandboxfile supplies the guest filesystem separately.
Verify direct boot with the appropriate kernel and guest image for both architectures and both drivers.

```gherkin
Scenario: Export both kernels from one recipe
  Given the build host has both target toolchains
  When the operator runs agent_sandbox kernel build --all
  Then builds/amd64/vmlinux contains an AMD64 kernel
  And builds/arm64/Image contains an Arm64 kernel
  And each exported kernel matches its recorded checksum
  And a Docker build can copy the kernels without access to the sandbox cache

Scenario: Export one architecture
  Given an empty builds directory
  When the operator requests one architecture
  Then the builder exports only the requested target
```

## Build contract

1. Read one `FROM` with a Linux version or a complete quoted archive address, one `PROFILE`, and zero or more ordered `CONFIG` entries.
2. Resolve fragment paths from the recipe directory. Report invalid instructions and paths with the recipe line number.
3. Start with the checked Linux source and Firecracker profile from the [existing kernel build](../../../../../backends/foundation_sandbox/examples/firecracker-sandbox-demo/kernel/build.sh).
4. Record the source version, source checksum, profile revision, profile checksum, and fragment checksums in the lock file.
5. Reuse locked inputs on later builds. Report a checksum mismatch before compiling or updating the tag.
6. Apply the profile and fragments in order. Resolve the final configuration with the Linux configuration tools.
7. Check each requested setting against the resolved configuration. Identify the setting and fragment when Linux changes its value.
8. Require the existing Firecracker boot, storage, console, socket, and network settings to remain built into the kernel.
9. Compile `vmlinux` and verify its release and target architecture.
10. Store the kernel, resolved configuration, and build record. Include the compiler version and output checksum.
11. Publish the tag only after verification. Preserve its previous kernel if a build fails.
12. Resolve the tag when Firecracker boots an image with that kernel name. An explicit kernel argument takes precedence.

```mermaid
flowchart LR
    Recipe[Kernelfile and fragments] --> Inputs[Locked source and profile]
    Inputs --> Build[Resolve configuration and compile]
    Build --> Store[Verified kernel and local tag]
    Store --> Guest[Firecracker guest]
    Image[Sandboxfile with KERNEL tag] --> Guest
```

The same tag lets two images select one verified kernel.

## Acceptance scenarios

```gherkin
Scenario: Build and select a custom kernel
  Given the checked Linux source and the Firecracker x86-64 profile
  When the author builds the packet-capture recipe
  Then the resolved configuration contains CONFIG_PACKET=y
  And the local tag identifies a kernel with the recorded checksum

Scenario: Build from a complete source address
  Given a recipe with the quoted address of the Linux 6.1.155 source archive
  When the author builds the kernel
  Then the builder uses that address literally
  And the lock file records that address and the archive checksum
  And a later build checks the archive against that checksum

Scenario: Verify an author-supplied archive checksum on the first build
  Given a source address with WITH_SHA and no lock file
  When the archive checksum matches the recipe
  Then the builder accepts the archive and records its verified checksum

Scenario: Reject an archive with the wrong checksum
  Given a source address with WITH_SHA
  When the downloaded archive differs from the supplied checksum
  Then the builder fails before extraction
  And the builder publishes neither a lock file update nor a kernel tag update

Scenario: Reject a configuration that prevents boot
  Given a tag that identifies a verified kernel
  When a fragment disables a required disk driver
  Then the build reports the conflicting setting
  And the tag still identifies the verified kernel

Scenario: Detect a changed input
  Given a lock file for the recipe
  When the downloaded source differs from its locked checksum
  Then the build fails before compilation
  And the tag retains its previous value

Scenario: Boot the kernel through the image manifest
  Given two guests whose image manifest names the custom kernel
  When the example starts both guests without an explicit kernel path
  Then the boot record identifies the built kernel by checksum
  And both guests report its release
  And the host receives a distinct Python service reply from each guest
  And the second service still responds after the first guest stops
```

## Delivery checks

- Test recipe parsing, lock reuse, configuration conflicts, tag replacement, and explicit kernel selection.
- Run the real boot scenario on a Linux host with Kernel-based Virtual Machine (KVM) access.
- Record the build and boot results. Include the exact revision, checksum, and test logs.
- Document the released command, build prerequisites, example recipe, output files, and image reference.

### Acceptance record (2026-12-12)

The hosted Linux job in
[run 47965744366](https://github.com/ewe-studios/ewe_platform/actions/runs/47965744366)
verifies the named-kernel acceptance row.
The job runs `examples/firecracker-sandbox-demo/kernel/build-named.sh` with `EWE_DEMO_NAMED_KERNEL=1`.
The recipe uses a quoted full source address with `WITH_SHA`.
The script builds the kernel, then checks the source checksum in the lock file.
The lock record holds the source address and the checksum.
A later build with a conflicting checksum fails against the lock.
The lock and the kernel tag keep their values.
The script also rejects a recipe that disables a required disk driver.
Two guests select the kernel by name and report Linux 6.1.155.
The Arm64 Firecracker boot passed on 2026-12-09 on an Apple M5 Linux host with KVM.
[Arm64 Firecracker acceptance](../../../../92-sandbox-and-agent-rpc-closure/progress.md#arm64-firecracker-acceptance).
Issue #1636 is closed.
